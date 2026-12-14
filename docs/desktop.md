# Windows 桌面端说明

桌面端是 Foldergram 修改版 v1.1 的 Windows 打包形态，使用 **Tauri 2 + WebView2**。

## 运行方式

桌面外壳只负责：

1. 启动内置的 Node.js 运行时；
2. 运行服务端数据库迁移与主服务；
3. 打开一个 WebView2 窗口指向 `http://127.0.0.1:<port>/`。

实际业务逻辑、SQLite 索引、扫描、转码、前端页面仍与仓库源码完全一致。桌面端不修改上游数据格式，也不需要额外安装 Node、pnpm 或 ffmpeg。

## 下载版本

只发布轻量版：

- [Foldergram Desktop 1.1.0 Windows x64 轻量版](https://gitee.com/Platinum-stack/foldergram/releases/download/v1.1.0-desktop/Foldergram-Desktop-1.1.0-x64-download-bootstrapper-setup.exe)

轻量版安装包约 **48 MB**，内置 Node.js、服务端依赖和前端构建产物。

WebView2 运行时不内嵌：

- 已安装 WebView2 且版本足够时，安装过程只做版本检查；
- 未安装或版本过低时，安装程序会联网下载 WebView2 引导程序并安装运行时；
- 因此安装过程需要保持联网。

## 安装

运行 `-setup.exe`：

1. 如果 Windows SmartScreen 提示未知发布者，选择「更多信息」→「仍要运行」。
2. 安装程序默认为当前用户安装，不需要管理员权限。
3. 卸载旧版后再安装新版，避免残留资源目录造成路径混乱。

安装后请检查 `.env`：

- `DATA_ROOT`：SQLite、缩略图、预览和 HLS 缓存根目录
- `GALLERY_ROOT`：只读相册目录
- `SERVER_PORT`：桌面端默认使用 `4141`，可通过 `FOLDERGRAM_DESKTOP_PORT` 覆盖

## 桌面端源码

`desktop/` 目录包含：

- `desktop/src-tauri/`：Tauri 2 Rust 外壳、配置、capabilities、图标
- `desktop/scripts/copy-client-dist.mjs`：构建时把前端产物复制进桌面资源目录
- `desktop/.cargo/config.toml`：rsproxy 与 MinGW 工具链配置示例
- `desktop/.npmrc`：npm 镜像配置示例

分发二进制时，需要按仓库的 AGPL-3.0 许可证提供源码；本目录即为桌面外壳部分的源码。

## 构建要点

构建环境与资源较多，简要步骤如下：

1. 准备 Node 22 LTS、pnpm 10、Rust stable 与 C 工具链。无管理员权限时可使用 MSYS2 + MinGW-w64 的 GNU 工具链。
2. 构建前端与服务端：

   ```bash
   pnpm build:server
   pnpm build:client
   ```

3. 用 `pnpm --filter ./server deploy --prod --legacy` 生成服务端生产依赖，并将 Node 运行时、完整服务端、`client/dist` 与 `.env` 放入桌面资源目录。
4. 在 `desktop/src-tauri` 下执行 `pnpm tauri build`。
5. WebView2 安装模式由 `tauri.conf.json` 的 `bundle.windows.webviewInstallMode` 控制；本仓库轻量版使用：

   ```json
   {
     "bundle": {
       "windows": {
         "webviewInstallMode": {
           "type": "downloadBootstrapper"
         }
       }
     }
   }
   ```

> 注意：`.cargo/config.toml` 和 `.npmrc` 中的镜像、工具链路径按本机环境调整；不要把这些本机绝对路径视为通用配置。
