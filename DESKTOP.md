# Foldergram Desktop

This branch contains the Tauri 2 desktop shell that was built on top of the Foldergram fork. The desktop shell starts a bundled Node.js runtime, launches the local server and opens the Foldergram UI in a WebView2 window.

## What is included

- `src-tauri/` — Tauri Rust shell, window setup and NSIS bundle configuration
- `client/` and `server/` — the synchronized web application sources used by the desktop build
- `scripts/copy-client-dist.mjs` — copies the built client into the desktop runtime resources
- `.cargo/` — local Cargo mirror configuration used during development

## What is not included

- `node_modules/`, `client/dist/`, `src-tauri/target/` and other build outputs
- `desktop-runtime/` and `release-assets/`, which are generated resources and installer artifacts
- `runtime/node/node.exe`, the bundled Node.js binary used by the final installer

Because the bundled Node.js binary is not committed, building a runnable installer requires placing a Windows x64 `node.exe` under `runtime/node/` first.

## Build on Windows

Requirements:

- Node.js 22 LTS
- pnpm 10
- Rust stable with the MSVC target
- WebView2 / NSIS available to the Tauri bundler

```bash
pnpm install
pnpm build:server
pnpm build:client
node scripts/copy-client-dist.mjs
pnpm tauri build
```

The desktop shell starts Node with hidden windows and terminates the server process tree when the window closes. It intentionally uses the native Windows title bar.
