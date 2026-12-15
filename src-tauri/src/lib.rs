use std::{
    env,
    ffi::OsString,
    fs,
    io::{Error, ErrorKind},
    net::TcpStream,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use tauri::{Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};

const CREATE_NO_WINDOW: u32 = 0x08000000;
type ServerPid = Arc<Mutex<Option<u32>>>;

fn server_port() -> u16 {
    env::var("FOLDERGRAM_DESKTOP_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(4141)
}

fn configured_path(name: &str) -> Option<PathBuf> {
    let value = env::var_os(name)?;
    if value.is_empty() {
        return None;
    }
    let path = PathBuf::from(value);
    if path.is_absolute() {
        return Some(path);
    }
    env::current_dir().ok().map(|directory| directory.join(path))
}

fn desktop_data_root(app: &tauri::App) -> PathBuf {
    configured_path("DATA_ROOT").unwrap_or_else(|| {
        app.path()
            .app_local_data_dir()
            .unwrap_or_else(|_| env::temp_dir().join("foldergram-desktop"))
            .join("data")
    })
}

fn settings_directory(app: &tauri::App) -> PathBuf {
    app.path()
        .app_local_data_dir()
        .unwrap_or_else(|_| env::temp_dir().join("foldergram-desktop"))
}

fn saved_gallery_root(app: &tauri::App) -> Option<PathBuf> {
    let text = fs::read_to_string(settings_directory(app).join("gallery-root.txt")).ok()?;
    let value = text.trim_start_matches('\u{feff}').trim();
    if value.is_empty() {
        return None;
    }
    let path = PathBuf::from(value);
    path.is_absolute().then_some(path)
}

fn save_gallery_root(app: &tauri::App, path: &Path) -> std::io::Result<()> {
    let directory = settings_directory(app);
    fs::create_dir_all(&directory)?;
    fs::write(directory.join("gallery-root.txt"), path.to_string_lossy().as_bytes())
}

fn desktop_gallery_root(app: &tauri::App) -> std::io::Result<PathBuf> {
    if let Some(configured) = configured_path("GALLERY_ROOT") {
        fs::create_dir_all(&configured)?;
        return Ok(configured);
    }

    let saved = saved_gallery_root(app);
    if let Some(path) = saved.as_ref().filter(|path| path.is_dir()) {
        return Ok(path.clone());
    }

    // Nothing is indexed until the viewer picks a folder. The choice is stored
    // next to the app data so later launches reopen the same gallery.
    let dialog = match saved.as_ref() {
        Some(path) => rfd::FileDialog::new().set_directory(path),
        None => rfd::FileDialog::new(),
    };
    match dialog.set_title("选择相册文件夹").pick_folder() {
        Some(path) => {
            save_gallery_root(app, &path)?;
            fs::create_dir_all(&path)?;
            Ok(path)
        }
        None => {
            rfd::MessageDialog::new()
                .set_title("Foldergram")
                .set_description("需要选择相册文件夹才能使用 Foldergram，程序将关闭。")
                .set_level(rfd::MessageLevel::Info)
                .show();
            std::process::exit(0);
        }
    }
}

fn apply_server_environment(
    command: &mut Command,
    resource_dir: &Path,
    port: u16,
    data_root: &Path,
    gallery_root: &Path,
) {
    let mut path_entries = vec![
        resource_dir.join("runtime").join("ffmpeg"),
        resource_dir.join("runtime").join("node"),
    ];
    if let Some(existing) = env::var_os("PATH") {
        path_entries.extend(env::split_paths(&existing));
    }
    let path = env::join_paths(path_entries)
        .unwrap_or_else(|_| env::var_os("PATH").unwrap_or_else(OsString::new));

    command
        .env("NODE_ENV", "production")
        .env("SERVER_PORT", port.to_string())
        .env("PATH", path)
        .env("DATA_ROOT", data_root)
        .env("GALLERY_ROOT", gallery_root)
        .env("DB_DIR", data_root.join("db"))
        .env("THUMBNAILS_DIR", data_root.join("thumbnails"))
        .env("PREVIEWS_DIR", data_root.join("previews"))
        .env("HLS_CACHE_DIR", data_root.join("hls-cache"));
}

fn normalize_windows_path(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(plain) = text.strip_prefix(r"\\?\") {
        PathBuf::from(plain)
    } else {
        path
    }
}

fn server_dir(dir: &Path) -> Option<PathBuf> {
    let direct = dir.join("server").join("dist");
    if direct.is_dir() {
        return Some(direct);
    }
    let nested = dir.join("desktop-runtime").join("server").join("dist");
    nested.is_dir().then_some(nested)
}

fn has_server(dir: &Path) -> bool {
    server_dir(dir).is_some()
}

fn node_executable(resource_dir: &Path) -> PathBuf {
    for candidate in [
        resource_dir.join("runtime").join("node").join("node.exe"),
        resource_dir.join("node").join("node.exe"),
    ] {
        if candidate.is_file() {
            return candidate;
        }
    }
    PathBuf::from("node")
}

fn spawn_server(
    resource_dir: &Path,
    port: u16,
    data_root: &Path,
    gallery_root: &Path,
) -> std::io::Result<Child> {
    let server_dir = server_dir(resource_dir)
        .ok_or_else(|| Error::new(ErrorKind::NotFound, "server resources not found"))?;
    let migrate_script = server_dir.join("scripts").join("migrate.js");
    let index = server_dir.join("index.js");
    let node = node_executable(resource_dir);
    let watchdog = resource_dir.join("runtime").join("node").join("parent-watchdog.mjs");

    let mut migration = Command::new(&node);
    migration
        .creation_flags(CREATE_NO_WINDOW)
        .arg(&migrate_script)
        .current_dir(resource_dir);
    apply_server_environment(&mut migration, resource_dir, port, data_root, gallery_root);
    let status = migration.status()?;

    if !status.success() {
        return Err(Error::new(ErrorKind::Other, "database migration failed"));
    }

    let mut server = Command::new(&node);
    server
        .creation_flags(CREATE_NO_WINDOW)
        .current_dir(resource_dir)
        .env("FOLDERGRAM_PARENT_PID", std::process::id().to_string());
    apply_server_environment(&mut server, resource_dir, port, data_root, gallery_root);
    if watchdog.is_file() {
        server.arg("--import").arg("./runtime/node/parent-watchdog.mjs");
    }
    server.arg(&index).spawn()
}

fn kill_process_tree(pid: u32) {
    let status = Command::new("taskkill")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    match status {
        Ok(status) if status.success() => eprintln!("[desktop] stopped server tree {pid}"),
        Ok(status) => eprintln!("[desktop] taskkill {pid} exited with {status}"),
        Err(error) => eprintln!("[desktop] failed to stop server tree {pid}: {error}"),
    }
}

fn wait_for_server(port: u16) {
    for _ in 0..40 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let mut resource_dir = app.path().resource_dir().ok();
            if !resource_dir.as_ref().is_some_and(|dir| has_server(dir)) {
                if let Some(base) = resource_dir.clone() {
                    let nested = base.join("_up_");
                    if has_server(&nested) {
                        resource_dir = Some(nested);
                    }
                }
            }
            if !resource_dir.as_ref().is_some_and(|dir| has_server(dir)) {
                let exe_dir = env::current_exe().ok().and_then(|path| {
                    path.parent().map(|parent| parent.to_path_buf())
                });
                resource_dir = exe_dir.and_then(|dir| {
                    if has_server(&dir) {
                        Some(dir)
                    } else {
                        let nested = dir.join("_up_");
                        has_server(&nested).then_some(nested)
                    }
                });
            }
            let resource_dir = normalize_windows_path(
                resource_dir
                    .ok_or_else(|| Error::new(ErrorKind::NotFound, "resource directory not found"))?,
            );
            let port = server_port();
            let data_root = normalize_windows_path(desktop_data_root(app));
            let gallery_root = normalize_windows_path(desktop_gallery_root(app)?);
            for directory in [
                data_root.clone(),
                data_root.join("db"),
                data_root.join("thumbnails"),
                data_root.join("previews"),
                data_root.join("hls-cache"),
                gallery_root.clone(),
            ] {
                fs::create_dir_all(directory)?;
            }

            let server = spawn_server(&resource_dir, port, &data_root, &gallery_root)?;
            let server_pid: ServerPid = Arc::new(Mutex::new(Some(server.id())));
            app.manage(server);
            app.manage(server_pid);
            wait_for_server(port);

            let url = format!("http://127.0.0.1:{port}/")
                .parse()
                .expect("valid local URL");

            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("Foldergram")
                .inner_size(1440.0, 900.0)
                .resizable(true)
                .build()?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let app = window.app_handle();
                let pid = app
                    .try_state::<ServerPid>()
                    .and_then(|state| state.lock().ok().and_then(|mut pid| pid.take()));
                if let Some(pid) = pid {
                    kill_process_tree(pid);
                }
                app.exit(0);
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building Foldergram Desktop")
        .run(|app, event| {
            if matches!(event, RunEvent::Exit | RunEvent::ExitRequested { .. }) {
                let pid = app
                    .try_state::<ServerPid>()
                    .and_then(|state| state.lock().ok().and_then(|mut pid| pid.take()));
                if let Some(pid) = pid {
                    kill_process_tree(pid);
                }
            }
        });
}
