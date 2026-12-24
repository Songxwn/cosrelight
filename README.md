# CosRelight 漫修

**为漫展与 Cosplay 照片打造的 Windows AI 自动修图工作台** —— Rust + Tauri 2 + 外部图像大模型（New API）。

[![Build Windows x64](https://github.com/Songxwn/cosrelight/actions/workflows/build-windows.yml/badge.svg)](https://github.com/Songxwn/cosrelight/actions/workflows/build-windows.yml)
[![Latest Release](https://img.shields.io/github/v/release/Songxwn/cosrelight?color=ff6fae)](https://github.com/Songxwn/cosrelight/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-8f8cff.svg)](LICENSE)

> **下载：** [最新 GitHub Release](https://github.com/Songxwn/cosrelight/releases/latest) —— 提供 NSIS 安装包（`*-setup.exe`，推荐）、MSI 安装包与免安装便携版 `portable.exe`，均为 `x86_64` Windows。

![CosRelight 修图台](docs/screenshots/studio.png)

CosRelight 参考了开源项目 [yeliannaa/natural-shaping](https://github.com/yeliannaa/natural-shaping) 的 Cosplay 修图方法论：**先定本轮目标与保护点，再做自然精修或高 P，最后用同裁剪对照验收**。它把「审片 → 方案 → 精修 → 验收」做成了可批量执行的桌面流水线，通过 **New API** 接入你自己的外部图像大模型（GPT Image、Gemini 图像模型、Qwen-Image-Edit、SeedEdit、Flux Kontext 等，取决于你的 New API 渠道）。

---

## 为什么是 CosRelight

漫展返图最难的不是「让照片变好看」，而是**批量、稳定地变好看，同时不把本人修成另一张脸，不把道具和服装纹样重画**。

- **方案卡先行**：四套方案（自然精修 / 高 P 成片 / 漫展净场 / 氛围感写真）每一步都内置「本轮目标、必须守住、明确避免」，不靠一句空泛的「帮我美化」。
- **保真铁律写进每一次提示词**：身份与神态、眼型与嘴角、手指与握点、妆发与角色标记、服装道具、画幅构图、真实肤质，全部作为强约束随图发送。
- **批量流水线**：多选或拖入原片 → 选方案 → 「同步全部」铺到整条队列 → 一键批量精修；随时可停止，已完成的成片不受影响。
- **同裁剪对照**：先按选定画幅裁切再送修；修前预览与成片天然对齐，拖动中线即可核对眼型、嘴角、指尖与道具连接。
- **双协议 New API**：同时支持 `/v1/images/edits` 与 `/v1/chat/completions` 两条图像链路，按模型自动选择，端点不匹配时自动回退。
- **尽量用 Rust**：桌面端、New API 协议、EXIF 方向、裁切缩放、预览、导出、配置与状态全部由 Rust 后端完成；前端为无构建步骤的原生 HTML/CSS/JS，安装包小、启动快。

## 界面预览

| 修前方案卡（展开） | 作品库 · 悬停看原图 |
| --- | --- |
| ![修前方案卡](docs/screenshots/plan.png) | ![作品库](docs/screenshots/gallery.png) |

| New API 与导出设置 | 使用指南 |
| --- | --- |
| ![设置](docs/screenshots/settings.png) | ![使用指南](docs/screenshots/guide-details.png) |

> 截图使用浏览器预览模式（`ui/mock.js`）生成，示例照片来自参考项目的公开演示素材，详见 [docs/demo/README.md](docs/demo/README.md)。

---

## 功能特性

### 修图工作台

- **导入**：多选文件对话框、整窗拖放；支持 JPG / JPEG / PNG / WebP / BMP / TIFF / GIF。
- **原片安全**：自动按 EXIF 方向摆正，复制工作副本到应用数据目录；**原片永不被改写**，成片始终另存。
- **四套内置方案**：
  | 方案 | 适合场景 | 核心动作 |
  | --- | --- | --- |
  | 自然精修 | 场照直出、日常返图 | 提亮脸颈与双手、统一肤色、保留肤质与妆感、压暗抢眼背景 |
  | 高 P 成片 | 正片交付、棚拍 | 重设主光与轮廓光、强化妆面发丝、统一角色色板、保留本人 |
  | 漫展净场 | 人挤人、灯牌抢镜 | 移除/弱化路人与杂物、压顶灯与灯牌、重建可信场馆纵深、守住角色与道具 |
  | 氛围感写真 | 外景、棚拍、角色叙事 | 柔光包裹、空气感与景深、按角色色板调色、不添无关元素 |
- **补充要求**：每张照片可单独写，也可一键同步整条队列；提供「提亮脸部 / 压暗灯牌 / 去掉路人 / 保留道具 / 清理飞丝」快捷片段。
- **画幅**：原幅、4:5、3:4、1:1、16:9、9:16；非原幅时可选裁切重心（居中 / 偏上 / 偏下），先裁切再送修，保证同裁剪对比。
- **对照视图**：原图 / 对比 / 成片三态；可拖动中线、双击复位；失败时在画面底部显示可读原因并支持单张重试。
- **队列与批量**：逐张执行、实时进度与计时、停止批量（会中止正在进行的 HTTP 请求）、失败项定位、从队列移除（不删除成片与原始文件）。
- **自动保存与版本记录**：成片按 `{原名}_CosRelight_{方案}_{时间戳}.{jpg|png}` 保存到成片目录，同名自动追加序号；每次精修都会追加到该照片的版本记录。

### 导出与本地数据

- 成片格式：JPG（质量 80–100 可调）或 PNG。
- 成片尺寸：模型原尺寸（推荐）、匹配原图像素、2K 长边（2048）、3K 长边（3072）。
- 上传前长边：1024 / 1536（默认）/ 2048，原片会先按 EXIF 摆正、按画幅裁切，再等比压缩为高质量 JPG 上传。
- 本地默认目录：
  - 成片：`%USERPROFILE%\Pictures\CosRelight`
  - 应用数据：Tauri 应用数据目录（通常为 `%APPDATA%\com.songxwn.cosrelight`），包含 `config.json`、`library.json`、`originals/`、`previews/`。
- API Key 存入 **Windows 凭据管理器**（服务名 `CosRelight.newapi`）；若系统凭据库不可用，才回退到本机应用数据目录下的配置文件中。
- 队列、选项与历史在重启后恢复；上次意外中断的「处理中」照片会自动恢复为待修。

### New API 接入

在「设置 → New API 连接」中填写：

| 字段 | 说明 |
| --- | --- |
| Base URL | `https://your-newapi.example.com`、`http://192.168.1.20:3000`，带不带 `/v1` 均可；甚至可直接粘贴 `.../v1/images/edits`，程序会自动规范化 |
| API Key | New API 令牌（`sk-...`）；测试连接与拉取模型可先用表单里的新 Key，保存后才落盘 |
| 修图模型 | 可手动输入，也可点「拉取令牌下的模型」从 `GET /v1/models` 读取并点选推荐项 |
| 接口协议 | `自动推荐`（默认）/ `Images API` / `Chat 兼容` |
| 单张请求超时 | 30–900 秒，默认 300 秒 |

**协议细节**

- **Images API**：`POST {root}/v1/images/edits`，`multipart/form-data` 字段为 `model`、`prompt`、`n=1`、`size` 与 `image`（上传前转为 JPEG）。
  - `size` 按目标画幅方向取 `1024x1024` / `1024x1536` / `1536x1024`；若网关返回 400/422 且明确指出尺寸参数问题，会自动去掉 `size` 重试一次。
  - 兼容 `data[0].b64_json` 与 `data[0].url`（URL 会用同一 Bearer 令牌下载）；`data` 为对象或数组均可。
- **Chat 兼容**：`POST {root}/v1/chat/completions`，`messages` 中放 `text` 与 `image_url`（data URL），`stream=false`，并附带 `modalities:["image","text"]`；若网关因 `modalities` 返回 400/422，会自动去掉该字段重试一次。
  - 解析 `choices[].message.images[].image_url.url`、`choices[].message.content` 字符串或数组中的 `image_url` / base64 源、Markdown 图片、`data:image/...;base64,...`，也兼容返回 Images 风格 `data` 的中转。
- **自动推荐与回退**：模型名包含 `gemini` / `banana` 时先试 Chat，其余先试 Images；仅在 404/405，或 400/422 且错误文本指向端点/协议不支持（如 `not supported`、`unsupported`、`无可用渠道`、`image_url`、`modalities` 等）时切换另一协议。
  - **401 / 403 / 429 / 5xx / 超时不会触发第二次请求**，避免重复计费。
  - 网关以 HTTP 200 返回 `{ "error": ... }` 时也会按失败处理。
- **错误提示**：对 401（Key 无效/过期）、403（无权限）、404（接口或模型不存在）、429（限流/额度不足）、5xx（上游异常）给出中文提示，并附上截断后的上游错误正文，便于排查。

**模型与协议选择参考**（以你的 New API 实际渠道为准）

| 常见模型 | 建议协议 |
| --- | --- |
| `gpt-image-1` / `gpt-image-*`、`qwen-image-edit*`、`doubao-seededit*`、`flux-kontext*`、`seedream*` | 自动推荐（走 Images API）或手动 Images |
| `gemini-*-image*`、`nano-banana*` | 自动推荐（走 Chat 兼容）或手动 Chat |
| 其他 OpenAI 兼容图像模型 | 先选自动推荐；失败时根据错误信息切换协议 |

> 不同 New API 渠道对同一模型的协议实现可能有差异，以你部署的 New API 渠道配置为准。

---

## 安装与快速上手

### 1. 安装

从 [Releases](https://github.com/Songxwn/cosrelight/releases/latest) 下载任一 Windows x64 产物：

- `CosRelight_0.1.0_x64-setup.exe`（**NSIS 安装包，推荐**）：当前用户安装，无需管理员权限，安装 WebView2 引导与简体中文界面。
- `CosRelight_0.1.0_x64_zh-CN.msi`：MSI 安装包，适合需要 MSI 分发的场景。
- `CosRelight_0.1.0_x64_portable.exe`：免安装便携版，需要系统已安装 WebView2 Runtime。

系统要求：Windows 10 / 11 x64；可访问你的 New API 服务。安装包未做商业代码签名，首次运行如出现 SmartScreen 提示请核对下载来源并选择「仍要运行」。

> 构建完全在 **GitHub Actions 的 `windows-latest`** 上完成，本地不参与编译。

### 2. 配置 New API

1. 打开应用右上角「设置」。
2. 填写 Base URL 与 API Key，点击「测试连接」（只调用 `/v1/models`，不消耗生图额度）。
3. 点击「拉取令牌下的模型」，从推荐项里选择修图模型（或手动输入）；协议保持「自动推荐」。
4. 按需修改成片目录、格式、尺寸与上传长边，点击「保存设置」。

### 3. 开始返图

1. 在修图台点击「选择原片」，或把多张图片直接拖入窗口。
2. 在右侧选择方案，按需填写「补充要求」。需要整场统一风格时保持「同步全部」开启；要逐张定制时关闭它。
3. 选择画幅（非原幅时可选裁切重心），点击「批量精修全部」或「仅修当前照片」。
4. 精修完成后拖动画面中线对比原图与成片，重点检查：**眼型与眼神、嘴角与笑容、手指数量与握点、发饰/武器/服装纹样、服装文字与 Logo、鞋跟与地面接触**。
5. 成片已自动保存在成片目录；在「作品库」可以回看、回到修图台对比，或直接在资源管理器中定位文件。

**快捷键**：`Ctrl + O` 导入原片 · `←` / `→` 切换队列照片 · `Ctrl + Enter` 批量精修 · `Ctrl + ,` 打开设置 · `Esc` 关闭弹窗。

---

## 构建与发布：全部在 GitHub Actions 完成

工作流：[`.github/workflows/build-windows.yml`](.github/workflows/build-windows.yml)

- **触发**：
  - push 到 `main`：运行单元测试 → 构建 NSIS + MSI + 便携版 → 上传为工作流产物 `CosRelight-windows-x64`；
  - push `v*` 标签（如 `v0.1.0`）：在以上步骤之后，自动创建 GitHub Release 并附上全部安装包；
  - 也支持在 Actions 页面手动 `workflow_dispatch`。
- **运行环境**：`windows-latest`，Rust stable + `x86_64-pc-windows-msvc`，Tauri CLI 2（仅作为打包 CLI，通过 npm 全局安装）。
- **流程**：
  1. `cargo test --lib --target x86_64-pc-windows-msvc`：运行 Rust 单元测试（提示词保护契约、Base URL 规范化、New API 响应解析、画幅裁切、缩放、Base64 等）。
  2. `tauri build --target x86_64-pc-windows-msvc`：编译 Rust release 二进制，并用 Tauri Bundler 生成 NSIS 与 MSI 安装包。
  3. 收集 `*-setup.exe`、`*.msi`，并把 `cosrelight.exe` 复制为 `CosRelight_<版本>_x64_portable.exe`。
  4. 上传工作流 artifact；版本标签时通过 `softprops/action-gh-release` 发布 Release。
- **版本号位置**：`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 与工作流中便携版文件名里的版本需同步更新。

无需在本地安装 Rust 或 Node，也不需要本地打包。

### 验证记录

- **GitHub Actions（Windows x64）**：`cargo test --lib` 全部通过，NSIS / MSI / portable 构建成功。
- **真实桌面端到端验证**（使用构建出的便携版 exe 在 Windows 11 WebView2 中运行，连接本地 mock New API，不调用任何真实计费渠道）：
  - 设置测试与模型拉取、Base URL 规范化、Key 写入 Windows 凭据管理器且不落入 `config.json`；
  - EXIF Orientation 6 照片导入后按 648×1080 竖幅处理；
  - 4:5 画幅 + 偏上重心先裁切后导出（719×899，同裁剪对比）；
  - Images 协议 multipart 上传、`size` 参数、保护契约写入、`b64_json` 与 URL（Bearer 下载）两种返回；
  - Chat 协议 `modalities` + `text` / `image_url` 内容、Markdown data URL 返回解析；
  - 自动回退（Images 404 → Chat 400 去 `modalities` 重试 → 200）与 `size` 被拒后去参重试；
  - 批量 3 张、失败提示与单张重试、停止批量（在途请求约 0.3s 内中止且不产生成片）；
  - 重启后队列、配置与凭据持久化；`library.json` 不包含预览 data URL。

> 以上验证基于本地 mock 网关，用于确认协议与流程；不同真实 New API 渠道/模型的实际出图效果与限额需以你的环境为准。

### 可选的本地开发

```powershell
# 仅预览界面（不调用真实 New API，使用 ui/mock.js 与 docs/demo 示例图）
python -m http.server 8765 --bind 127.0.0.1
# 打开 http://127.0.0.1:8765/ui/index.html

# 真实桌面开发（需要 Rust stable + Tauri CLI 2 + WebView2）
cd src-tauri
cargo test --lib
tauri dev
```

`ui/` 是纯静态 HTML / CSS / JS，没有前端构建步骤；`withGlobalTauri` 已开启，前端通过 `window.__TAURI__.core.invoke` 调用 Rust 命令。

---

## 项目结构

```text
cosrelight/
├─ .github/workflows/build-windows.yml   # Windows x64 测试、打包、上传与 Release
├─ docs/
│  ├─ demo/                              # 浏览器预览用示例图（不打包进安装程序）
│  ├─ screenshots/                       # README 与文档截图
│  └─ icon.png
├─ scripts/make_icons.py                 # 应用图标生成脚本（Pillow + numpy）
├─ src-tauri/
│  ├─ Cargo.toml
│  ├─ tauri.conf.json                    # 窗口、bundle（NSIS/MSI）、图标
│  ├─ capabilities/default.json
│  ├─ icons/
│  └─ src/
│     ├─ main.rs / lib.rs                # 入口、AppState、命令注册
│     ├─ commands.rs                     # 导入、队列、选项、精修、打开目录等命令
│     ├─ newapi.rs                       # New API Images / Chat / Models 协议与解析
│     ├─ presets.rs                      # 四套方案、保护契约与提示词编译
│     ├─ image_ops.rs                    # EXIF 方向、裁切、缩放、编码、预览、Base64
│     ├─ config.rs                       # 配置、默认值、Base URL 规范化、凭据库
│     ├─ library.rs                      # 队列持久化、预览文件管理
│     └─ models.rs                       # DTO 与数据结构
└─ ui/
   ├─ index.html / styles.css / app.js   # 桌面界面（无构建步骤）
   ├─ mock.js                            # 仅浏览器预览模式使用的模拟后端
   └─ favicon.svg
```

### 关键实现说明

- **Rust 后端命令**：`get_bootstrap`、`save_settings`、`test_connection`、`list_models`、`pick_images`、`pick_output_dir`、`import_images`、`update_photo_options`、`remove_photo`、`clear_library`、`get_photo_preview`、`begin_batch`、`cancel_batch`、`retouch_photo`、`open_output_dir`、`open_file_location`。
- **精修流水线**（`commands::run_retouch`）：
  1. 读取工作副本并按 EXIF 方向摆正；
  2. 按所选画幅先裁切（非原幅）得到同裁剪基准；
  3. 压缩上传副本为高质量 JPEG；
  4. 编译「方案 + 画幅 + 补充要求 + 保护契约」提示词；
  5. 调用 New API 生成，轮询取消标记，可中止在途请求；
  6. 将结果回裁到目标比例，按导出尺寸设置缩放；
  7. 另存成片到成片目录；
  8. 刷新「同裁剪原图 / 成片」预览并更新队列历史。
- **取消**：前端「停止」调用 `cancel_batch` 设置原子标记；Rust 侧在发送请求时使用 `tokio::select!` 轮询标记（约 120ms），命中后立即丢弃在途请求并返回取消标记；当前照片恢复为待修，批量循环停止。
- **重试**：Images 协议仅在错误明确指向 `size` 参数时去掉 `size` 重试；Chat 协议仅在 400/422 时去掉 `modalities` 重试；跨协议回退只发生在协议/端点不匹配类错误。
- **预览数据**：Rust 生成 1600px（对比大图）与 480px（缩略图）两档 JPEG，以 data URL 返回 WebView；避免给 WebView 授予任意文件系统访问权限（未启用 asset protocol）。

---

## 设计说明与参考

- 方法论与方案结构参考了 **[yeliannaa/natural-shaping](https://github.com/yeliannaa/natural-shaping)**：
  - 新图精修先明确目标、保护点与避免项；
  - 自然档与高 P 档分开，保留本人神态、眼型、嘴角与真实肤质；
  - 妆造、服装、道具、手部握点与遮挡关系优先保护；
  - 用同裁剪的修前 / 修后对照做验收，而不是重新配准。
- 本项目是独立的桌面软件实现，与参考项目无隶属关系，也不包含其 Codex Skill、PhotoCraft 或 Photoshop 脚本；提示词、协议适配、图像处理与 UI 均为本仓库原创实现。
- 演示素材来源与版权说明见 [docs/demo/README.md](docs/demo/README.md)。

## 隐私、费用与边界

- 只有在你点击精修后，照片（以及提示词）才会发送到**你在设置中配置的 New API 服务**；请确认你有权上传该照片，并了解该服务的日志与数据政策。
- 模型调用费用由你的 New API 令牌与上游渠道结算；CosRelight 不代管 Key，也不收取费用。
- 不同图像模型对五官、手部、服装纹样与文字的保真度不同。**AI 结果仍可能重绘细节**，交付前请按界面指南逐项复核；建议首次使用先拿 1–2 张试跑。
- CosRelight 不提供也不内置任何图像模型，不绕过任何服务条款。

## License

[MIT](LICENSE) © 2026 Songxwn
