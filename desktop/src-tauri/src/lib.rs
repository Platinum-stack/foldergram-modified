use std::{
    env,
    io::{Error, ErrorKind},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command},
    thread,
    time::Duration,
};

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

fn server_port() -> u16 {
    env::var("FOLDERGRAM_DESKTOP_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(4141)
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

fn spawn_server(resource_dir: &Path, port: u16) -> std::io::Result<Child> {
    let server_dir = server_dir(resource_dir)
        .ok_or_else(|| Error::new(ErrorKind::NotFound, "server resources not found"))?;
    let migrate = server_dir.join("scripts").join("migrate.js");
    let index = server_dir.join("index.js");
    let node = node_executable(resource_dir);

    let status = Command::new(&node)
        .arg(&migrate)
        .current_dir(resource_dir)
        .env("NODE_ENV", "production")
        .env("SERVER_PORT", port.to_string())
        .status()?;

    if !status.success() {
        return Err(Error::new(ErrorKind::Other, "database migration failed"));
    }

    Command::new(&node)
        .arg(&index)
        .current_dir(resource_dir)
        .env("NODE_ENV", "production")
        .env("SERVER_PORT", port.to_string())
        .spawn()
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

            let server = spawn_server(&resource_dir, port)?;
            app.manage(server);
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
        .run(tauri::generate_context!())
        .expect("error while running Foldergram Desktop");
}
