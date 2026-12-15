<div align="center">

# Foldergram 修改版 v1.1

**给本地收藏的视频做一个稳定、可离线浏览的入口：基于开源项目 [Foldergram](https://github.com/foldergram/foldergram) 1.4.2 的本地修改版，重点强化 Reels 短视频浏览体验。**

[![版本](https://img.shields.io/badge/fork-v1.1-4fc08d?style=flat-square)](README.md)
[![上游版本](https://img.shields.io/badge/upstream-v1.4.2-blue?style=flat-square)](https://github.com/foldergram/foldergram)
[![桌面端](https://img.shields.io/badge/Windows-desktop-blue?style=flat-square)](https://github.com/Platinum-stack/foldergram-modified/releases/tag/v1.1.0-desktop)
[![Node.js](https://img.shields.io/badge/Node.js-22%20LTS-green?style=flat-square)](https://nodejs.org/)
[![Vue](https://img.shields.io/badge/Vue.js-3-4fc08d?style=flat-square)](https://vuejs.org/)
[![License](https://img.shields.io/badge/License-AGPL_v3-blue.svg?style=flat-square)](LICENSE)

</div>

---

## 为什么做这个项目

起因很实际：抖音和 B 站上有些视频会因为各种说不清的原因下架，收藏过的视频说没就没；等哪天想再看时，标题忘了、链接失效了，怎么搜都找不到。那种“明明我收藏过，却再也看不了”的感觉挺难受的。

所以想找一个本地化的“刷视频”项目：把已经保存到本地的视频整理成类似短视频 App 的信息流，想看的时候直接打开，不依赖平台今天还在不在。问 AI 找了几个方案，但都差点意思：有的偏下载器，只负责抓视频；有的偏网盘或文件管理器，缺少“刷”的感觉；还有的部署和交互都太重，不像一个顺手的本地播放器。

后来看到 [Foldergram](https://github.com/foldergram/foldergram)：本地优先、自托管，把本地文件夹映射成 Instagram 风格的画廊，已经有 Home 信息流、Reels 视频流和 Library 浏览，方向是对的。但实际用下来，Reels 体验还不够顺手：滑动时背景切换生硬、首帧等待明显、音量设置记不住、全屏播放不够稳定。

于是基于 Foldergram 1.4.2 做了这个本地修改版，并借助 AI 一点点改前端和播放器：让本地视频像刷短视频一样顺滑，同时保留原文件仍在原目录、服务端数据格式不变。这个项目首先是给自己用的，也顺手补了一个 Windows 桌面端，让以后打开它就像打开一个普通应用。

## 这是什么

本项目是从开源项目 [foldergram/foldergram](https://github.com/foldergram/foldergram) 修改而来的个人使用版本，称为 **Foldergram 修改版 1.1**。

上游 Foldergram 是一个本地优先、自托管的照片/视频画廊：把本地文件夹映射成 Instagram 风格的 App Folder 主页，提供 Home 信息流、Reels 视频流、Library 浏览、轮播帖子、只读 Immich 集成等功能。上游代码基线为 **v1.4.2**，许可证为 **AGPL-3.0**。

本修改版完整保留了上游的架构、数据格式和运行方式，主要改动集中在前端 Reels 页面与本地视频播放体验。

## Windows 桌面端

本项目提供 Windows x64 桌面端轻量版。桌面端使用 **Tauri 2 + WebView2** 做窗口外壳，内部启动自带的 Node.js 运行时、服务端和前端页面，不需要另行安装 Node.js、pnpm 或 ffmpeg。桌面端与网页版共用同一套服务端和前端代码，视频播放、索引扫描和转码能力一致。

**下载：**

- [Foldergram Desktop 1.1 Windows x64 安装版](https://github.com/Platinum-stack/foldergram-modified/releases/download/v1.1.0-desktop/Foldergram-Desktop-1.1-x64-download-bootstrapper-setup.exe)

安装包通过 GitHub Releases 分发。如果电脑已安装 WebView2 且版本足够，安装时只做版本检查；如果没有安装或版本过低，安装程序会联网下载 WebView2 引导程序并安装运行时，因此安装过程需要保持联网。

安装说明：

1. 运行 `-setup.exe`，默认仅为当前用户安装，不需要管理员权限。
2. 安装包未签名，Windows SmartScreen 提示时选择「更多信息」→「仍要运行」。
3. 安装后请按本机情况修改安装目录内 `.env` 的 `DATA_ROOT`、`GALLERY_ROOT` 等路径。
4. 桌面端启动后不显示命令行窗口；关闭窗口时会一起结束内置服务端进程。

## 界面预览

以下截图已对视频画面和作者文字做模糊处理，仅展示页面布局与交互结构。

| Reels 视频页 | 全屏状态（收起左侧栏） |
| --- | --- |
| ![Reels 视频页](docs/media/01-reels.png) | ![全屏状态，收起左侧栏](docs/media/02-reels-fullscreen-collapsed.png) |

## 与上游 Foldergram 的区别

| 模块 | 上游 Foldergram 1.4.2 | 本修改版 1.1 |
| --- | --- | --- |
| Reels 背景 | 当前视频的海报做静态模糊背景 | 滑动过程中由预览卡片驱动模糊背景，双层交叉淡入，跟手切换 |
| 封面预载 | 仅按需加载当前可见项 | 预载当前项前后 3 张封面，上限 240 张，减少滑动空白闪烁 |
| 视频预载 | 主要依赖当前 Video 的按需流式播放 | 当前视频开始播放后，相邻 Reel 可提前建立会话并缓冲首帧；失败重试次数受限，避免抢占转换器 |
| 加载反馈 | 播放前显示加载 spinner | 移除 spinner，封面保留到首帧出现；失败时才显示错误与重试 |
| 音量恢复 | 播放器初始化时音量逻辑不完善 | `createVideoMuteStorage` 支持读取已保存音量，Home/Post/Reels/Stories 四类播放器统一恢复 |
| 全屏播放 | 依赖浏览器/播放器原生能力 | Reels 播放器新增页面全屏按钮；进入全屏时冻结 deck 的 snap 和自动切换，退出后重新对齐 |
| 首页侧栏 | 随页面滚动 | Home 右侧推荐栏改为 sticky，长列表浏览时保持在视口内 |
| 音量控件 | 直接使用静音按钮 | Home 信息流改用 `VolumeControl`，可调音量而不只是静音 |
| 横屏 Reels 操作栏 | 固定配色 | 横屏桌面操作栏改为跟随主题文字色，并保留阴影保证可读性 |
| 信息侧栏 | 较窄、滚动条可见 | Reels 信息侧栏加宽、提高高度上限并隐藏滚动条 |
| 桌面端 | 无 | Tauri 2 + WebView2 Windows 轻量版，内置 Node 与服务端 |
| 测试 | 上游测试 | 针对音量恢复、加载占位、全屏切换等改动补充/调整测试 |

### 改动范围

相对初始导入的上游代码，本版本共修改 15 个前端文件，主要集中在：

- `client/src/components/ReelDeck.vue`
- `client/src/components/ReelPlayerCard.vue`
- `client/src/components/LocalVideoFeedback.vue`
- `client/src/utils/local-video-provider.ts`
- `client/src/utils/video-mute.ts`
- `client/src/views/ReelsView.vue`
- `client/src/views/HomeView.vue`
- 以及上述组件对应的测试文件

### 未改动的部分

以下内容与上游 1.4.2 保持一致：

- 服务端 API、SQLite 索引与扫描逻辑
- `data/gallery`、`data/db`、`data/thumbnails`、`data/previews`、`data/hls-cache` 的目录约定
- 环境变量与 `.env.example` 的配置格式
- 轮播帖子、App Folder、Library、登录/权限、Immich 只读集成
- 前端框架与依赖：Vue 3、Vite、Pinia、Vidstack、Vitest
- AGPL-3.0 许可证与上游版权声明

## 功能

保留上游全部核心能力：

- 本地优先的照片/视频画廊，原文件保持在原目录
- 多个本地媒体库来源
- Instagram 风格 Home 信息流、App Folder 主页、Library 浏览
- 独立 `/reels` 视频流，支持首页浮层打开
- 轮播帖子、 Stories、收藏与点赞
- 本地视频按需流式播放
- 可选只读 Immich 集成
- admin / viewer / public 访问模式
- 中文等多语言界面

本版额外强化：

- 更顺滑的 Reels 滑动预览与背景切换
- 相邻视频提前缓冲，减少滑动后的首帧等待
- 音量设置持久恢复
- 无加载转圈，封面自然过渡到视频
- Reels 页面全屏按钮与全屏时的稳定布局
- Windows 桌面端一键安装运行

## 目录与数据

默认数据目录来自 `.env.example`：

```text
data/
├── gallery/       # 原始照片和视频
├── db/            # SQLite 索引库
├── thumbnails/    # 缩略图和视频海报
├── previews/      # 预览文件
└── hls-cache/     # 临时视频分片缓存
```

`GALLERY_ROOT` 只需要读权限；数据库、缩略图、预览和流式缓存目录需要写权限。

## 从源码运行

环境要求：

- Node.js 22 LTS 或更高版本
- pnpm 10（推荐）或 npm
- 如需视频播放与动画 AVIF 序列处理，需要 `ffmpeg` 和 `ffprobe`

```bash
git clone <your-fork-url>
cd foldergram
cp .env.example .env
pnpm install
pnpm dev
```

开发端口：

- 客户端：`http://localhost:4141`（占用时顺延到 4144）
- API：`http://localhost:4140`
- 文档：`http://localhost:4145`

生产构建：

```bash
pnpm build
pnpm start
```

然后打开 `http://localhost:4141`。

> 注意：生产模式由 `client/dist` 提供页面。修改前端源码后需要执行 `pnpm build:client` 或 `pnpm build`，并强制刷新浏览器，页面才会显示新代码。

## Docker 本地构建

本修改版没有发布独立镜像，可使用仓库内的 Compose 文件本地构建：

```bash
docker compose -f docker-compose.yml -f docker-compose.local.yml up -d --build
```

默认端口为 `4141`。如果要使用上游官方镜像，请改用：

```bash
docker compose up -d
```

## 测试

```bash
pnpm test
```

也可以只跑客户端测试：

```bash
pnpm test:client
```

## 版本说明

- **1.1**：当前版本。基于上游 1.4.2，完成 Reels 播放体验、音量恢复、全屏控制与首页侧栏等修改，并提供 Windows 桌面端轻量版。
- **上游 1.4.2**：本项目的代码基线，未包含本修改版的 Reels 定制。

## 致谢与许可

本项目基于 [foldergram/foldergram](https://github.com/foldergram/foldergram) 修改，感谢上游作者与贡献者。

本项目沿用上游的 [AGPL-3.0 许可证](LICENSE)。修改版保留上游版权与许可证声明；任何分发或公开部署都应遵守 AGPL-3.0。
