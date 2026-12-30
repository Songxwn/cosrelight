# CosRelight 漫修

**为漫展与 Cosplay 照片打造的 Windows + Android ARM64 AI 自动修图工作台** —— Rust + Tauri 2 + 外部图像大模型（New API / 阿里云百炼）。

[![Build Windows & Android](https://github.com/Songxwn/cosrelight/actions/workflows/build-windows.yml/badge.svg)](https://github.com/Songxwn/cosrelight/actions/workflows/build-windows.yml)
[![Latest Release](https://img.shields.io/github/v/release/Songxwn/cosrelight?color=ff6fae)](https://github.com/Songxwn/cosrelight/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-8f8cff.svg)](LICENSE)

> **下载：** [最新 GitHub Release](https://github.com/Songxwn/cosrelight/releases/latest) —— Windows x64 提供 NSIS 安装包（`*-setup.exe`，推荐）、MSI 安装包与免安装便携版 `portable.exe`；Android 提供 ARM64 APK（`*_android-arm64.apk`）。

![CosRelight 修图台](docs/screenshots/studio.png)

CosRelight 参考了开源项目 [yeliannaa/natural-shaping](https://github.com/yeliannaa/natural-shaping) 的 Cosplay 修图方法论：**先定本轮目标与保护点，再做自然精修或高 P，最后用同裁剪对照验收**。它把「审片 → 方案 → 精修 → 验收」做成了可在 Windows 与 Android 上批量执行的工作流：既可以通过 **New API** 接入你自己的网关与外部图像大模型（GPT Image、Gemini 图像模型、Qwen-Image-Edit、SeedEdit、Flux Kontext 等），也可以直接选择 **阿里云百炼** 平台调用千问图像模型（qwen-image-3.0-pro / 2.0-pro 等）。

高P 提供两种方向：**CG 电影感（默认）** 以参考照片中人物的脸为身份依据，把原片转成写实三维 CG 动画电影剧照——通透瓷肌、大眼双眼皮与成束睫毛、略挺鼻梁、清晰水光唇、PBR 次表面散射皮肤、分束发光发丝、85mm 浅景深；**无底线美颜** 则按摄影师明确授权，放开脸型与身材比例进行极致重塑。v0.3.0 新增 **「拉近人物 · 放大主体」** 选项（先裁近人物再送修，同裁剪对比依然成立）与 **多候选成片**（默认一次输出 2 张，可选 1–6 张，生成后在画面下方点选最满意的一张）。**v0.4.0** 新增：**参考图送修**（可选附加一张风格参考图，只参考色调、光影、妆感与成片质感，人物、服装、姿态与背景仍以原片为准）、**检查 GitHub 更新并一键下载安装**，以及 **桌面配置二维码 → Android 扫码导入**（手动生成，不在主界面展示地址）。**v0.4.1** 修复 Android 扫码闪退：移除依赖 Google Play services 的官方扫码插件，改为自包含 CameraX + ZXing 实现。**v0.4.2** 修复 Windows 应用内自动更新在替换已安装 exe 时无法自动重新启动的问题（助手改为从缓存副本运行），并在启动时清理更新缓存。界面右上角「日志」实时显示与大模型的交互过程；主界面不展示你的服务地址。

---

## 为什么是 CosRelight

漫展返图最难的不是「让照片变好看」，而是**批量、稳定地变好看，同时守住该守的、放开想放的**。

- **方案卡先行**：四套方案（自然精修 / 高 P 成片 / 漫展净场 / 氛围感写真）每一步都内置「本轮目标、必须守住、明确避免」；高P 可选择 CG 电影感或无底线美颜，切换后方案卡同步变化。
- **三套保真 + 高P 双契约**：自然精修、漫展净场、氛围感写真使用完整的身份/结构保护契约；高P 的 CG 电影感使用严格身份保真契约，无底线美颜使用明确授权的放开契约——不会互相污染。
- **批量流水线**：多选或拖入原片 → 选方案 → 「同步全部」铺到整条队列 → 一键批量精修；随时可停止，已完成的成片不受影响。每张照片默认生成 **2 张候选成片**，可选 1–6 张，在候选条中点选最终成片。
- **拉近人物 · 放大主体**：可选的修图选项；默认关闭以保留原构图，开启后先按裁切重心把画面裁到约 85%（人物放大约 18%），再按画幅送修，提示词同步要求模型保持这一更近构图。
- **参考图送修（v0.4.0）**：每张照片可附加一张风格参考图（支持 JPG / PNG / WebP / TIFF 与相机 RAW），以图 1 原片 + 图 2 参考图一起送修；提示词严格限定参考图只提供色调、白平衡、光影、肤质、妆面与成片氛围，禁止照搬或替换参考图里的人物、服装、姿态与背景；支持「同步全部」铺到整条队列。
- **GitHub 自动更新（v0.4.0）**：启动后自动检查 GitHub Release，也可点顶部「检查更新」或设置里的「检查更新」手动触发；发现新版本弹窗展示更新说明、安装包与大小，点击「立即下载并更新」自动下载并校验 SHA-256：Windows 静默安装后自动重启，Android 下载 APK 并打开系统安装器（覆盖安装保留数据）。
- **手机扫码导入配置（v0.4.0）**：桌面端「设置 → 手机扫码导入配置」手动生成配置二维码；Android App 扫码后导入平台、地址、模型、协议、两个平台的 API Key 与导出偏好，无需手动抄写。二维码包含 API Key 明文，只在手动点击时生成，关闭弹窗即清除，不写入日志。
- **同裁剪对照**：先按选定画幅裁切（及可选的拉近人物）再送修；修前预览与成片天然对齐，拖动中线即可核对眼型、嘴角、指尖与道具连接。
- **模型交互日志**：实时展示提示词摘要、参考图、候选生成进度、请求端点路径、模型、协议、重试、自动回退、响应耗时与保存结果；支持按当前照片筛选、复制、清空与本机历史恢复。
- **隐私优先**：主界面只显示「New API / 百炼 已配置 / 未配置」，不展示服务地址；日志与错误信息自动隐藏 URL 与 `sk-` 密钥；Windows 版把两个平台的 API Key 分别存入 Windows 凭据管理器，Android 版存入应用私有配置。检查更新只访问公开的 GitHub Release 接口；配置二维码仅在手动生成时包含 Key 明文。
- **双平台接入**：**New API** 同时支持 `/v1/images/edits` 与 `/v1/chat/completions` 两条图像链路，按模型自动选择、端点不匹配时自动回退；**阿里云百炼** 使用 DashScope 原生多模态生成接口，一次请求可返回多张候选图，老模型不支持 `n>1` 时自动降级为逐张生成。
- **Windows 与 Android ARM64**：同一套 Rust 后端与静态前端；Windows 提供安装包 / 便携版，Android 提供 arm64-v8a APK（底部导航 + 单列响应式布局 + 系统 SAF 文件选择器 + RAW 输入）。
- **尽量用 Rust**：桌面端、Android 端、相机 RAW 显影、New API / 百炼协议、日志、EXIF 方向、裁切缩放、预览、导出、配置与状态全部由 Rust 后端完成；前端为无构建步骤的原生 HTML/CSS/JS，安装包小、启动快。

## 界面预览

| 修图台 · 高P 双方向（主界面不显示 API 地址） | 精修进行中 · 主屏 HUD 实时日志 |
| --- | --- |
| ![修图台](docs/screenshots/studio.png) | ![精修 HUD](docs/screenshots/hud.png) |

| 完整模型交互日志抽屉 · 自动隐藏地址与密钥 | 高P 方案卡（CG 电影感 / 无底线美颜） |
| --- | --- |
| ![模型交互日志](docs/screenshots/logs.png) | ![修前方案卡](docs/screenshots/plan.png) |

| 作品库 · 悬停看原图 | 使用指南 · 高P 双方向 |
| --- | --- |
| ![作品库](docs/screenshots/gallery.png) | ![使用指南](docs/screenshots/guide-details.png) |

| 接入设置（New API / 阿里云百炼） | 阿里云百炼平台设置 |
| --- | --- |
| ![设置](docs/screenshots/settings.png) | ![百炼设置](docs/screenshots/settings-bailian.png) |

| 导出与高级设置 | 拉近人物 + 2 张候选成片（真实 WebView2 构建） |
| --- | --- |
| ![导出设置](docs/screenshots/settings-export.png) | ![拉近人物与候选成片](docs/screenshots/subject-zoom.png) |

| 百炼 3 张候选成片 · 点选切换（真实 WebView2 构建） | Android 风格手机布局（390×844 浏览器视口） |
| --- | --- |
| ![百炼候选成片](docs/screenshots/bailian-candidates.png) | ![手机修图台](docs/screenshots/mobile-studio.png) |

| 手机 · 候选成片与队列 | 手机 · 设置（阿里云百炼） |
| --- | --- |
| ![手机候选成片](docs/screenshots/mobile-candidates.png) | ![手机设置](docs/screenshots/mobile-settings-bailian.png) |

| 参考图送修（v0.4.0） | 手机 · 参考图卡片（390×844） |
| --- | --- |
| ![参考图送修](docs/screenshots/reference.png) | ![手机参考图](docs/screenshots/mobile-reference.png) |

| 检查 GitHub 更新 · 一键下载并安装 | 手机 · 更新弹窗（Android ARM64） |
| --- | --- |
| ![检查更新](docs/screenshots/update.png) | ![手机更新](docs/screenshots/mobile-update.png) |

| 手机扫码导入配置（手动生成二维码） | 手机 · 扫码导入配置 |
| --- | --- |
| ![配置二维码](docs/screenshots/config-qr.png) | ![手机扫码导入](docs/screenshots/mobile-settings-transfer.png) |

> 截图使用浏览器预览模式（`ui/mock.js`）或真实 WebView2 构建产物 + 本地 mock 网关生成，示例照片来自参考项目的公开演示素材，详见 [docs/demo/README.md](docs/demo/README.md)。手机截图来自 390×844 浏览器视口，用于展示 Android 响应式布局，并非实体 Android 设备截图。`config-qr.png` 为真实 WebView2 构建产物截图（使用占位示例地址与演示用非真实 Key，由 Rust `qrcode` 生成可扫描二维码）；`update.png` / `mobile-update.png` / `reference.png` / `mobile-reference.png` / `mobile-settings-transfer.png` 为浏览器预览模式界面演示，其中更新版本号为模拟数据，真实更新由 GitHub Release 实时读取。

---

## 功能特性

### 修图工作台

- **导入**：多选文件对话框、整窗拖放（Windows）；Android 使用系统 SAF 文件选择器（内容 URI 会按原文件名复制到应用私有缓存后导入）。支持 JPG / JPEG / PNG / WebP / BMP / TIFF / GIF，以及 29 种相机 RAW 扩展名（CR2 / CR3 / CRW / NEF / NRW / ARW / RAF / ORF / RW2 / PEF / DNG / SRW / 3FR / IIQ / X3F 等）。
- **原片安全**：普通图片按 EXIF、相机 RAW 按 RAW 方向元数据自动摆正；原始文件原样复制为工作副本，**原片永不被改写**，成片始终另存。RAW 在本地由 Rust 显影为 8-bit sRGB 用于预览、送修与成片。
- **四套内置方案（高P 含两种方向）**：
  | 方案 | 适合场景 | 核心动作 |
  | --- | --- | --- |
  | 自然精修 | 场照直出、日常返图 | 提亮脸颈与双手、统一肤色、保留肤质与妆感、压暗抢眼背景 |
  | 高P 成片 · CG 电影感（默认） | 参考图同款通透高P、CG 电影化正片 | 严格保脸型/五官比例/特征点；提亮去灰、冷调瓷肌、眼略大 + 双眼皮/成束睫毛、鼻梁略挺、清晰水光唇、PBR 次表面散射皮肤、分束发光发丝、85mm 浅景深 |
  | 高P 成片 · 无底线美颜 | 明确要求放开重塑脸型与身材 | 授权放开脸型/五官/身材比例：小 V 脸、大眼、挺鼻、饱满唇、瓷白肌、天鹅颈、细腰、长腿；守住角色造型、手部结构与成片质量 |
  | 漫展净场 | 人挤人、灯牌抢镜 | 移除/弱化路人与杂物、压顶灯与灯牌、重建可信场馆纵深、守住角色与道具 |
  | 氛围感写真 | 外景、棚拍、角色叙事 | 柔光包裹、空气感与景深、按角色色板调色、不添无关元素 |
- **高P 方向切换**：选中「高P 成片」后，在方案卡顶部切换「CG 电影感」/「无底线美颜」，会立即更新方案卡、提示词与日志记录的方向；支持「同步全部」铺到整队。
- **补充要求**：每张照片可单独写，也可一键同步整条队列；提供「提亮脸部 / 压暗灯牌 / 去掉路人 / 保留道具 / 清理飞丝」快捷片段；会追加到高P 方向提示词之后，但不会覆盖当前方向的核心契约。
- **画幅与拉近人物**：原幅、4:5、3:4、1:1、16:9、9:16；裁切重心可选居中 / 偏上 / 偏下。开启「拉近人物 · 放大主体」后，先按画幅与重心裁切，再把画面裁到约 85%（人物放大约 18%）；裁切重心在拉近时也控制纵向锚点，修前与成片始终同裁剪。
- **输出张数（默认 2 张）**：在「成片设置」选择 1–6 张候选；每张候选都单独请求模型并计费。完成后画面下方出现「候选成片」条，缩略图 + 尺寸 + 序号，一键点选切换；选中的候选同步为成片路径、after 预览与作品库封面，并持久化到 `library.json`。
- **对照视图**：原图 / 对比 / 成片三态；可拖动中线、双击复位；失败时在画面底部显示可读原因并支持单张重试。候选 >1 时角标显示「候选 1/N」。
- **队列与批量**：逐张执行、实时进度与计时、停止批量（会中止正在进行的 HTTP 请求并丢弃本轮未完成的候选）、失败项定位、从队列移除（不删除成片与原始文件）。
- **自动保存与版本记录**：单张候选按 `{原名}_CosRelight_{方案}_{时间戳}.{jpg|png}` 保存；多张候选追加 `_1`、`_2`… 后缀，同名自动追加序号。每张候选都会追加到该照片的版本记录，最新一轮候选独立保存在 `candidates` 列表中。

### 拉近人物与多候选成片（v0.3.0）

| 拉近人物 + 2 张候选（New API） | 3 张候选 + 候选条（阿里云百炼） |
| --- | --- |
| ![拉近人物与候选成片](docs/screenshots/subject-zoom.png) | ![百炼候选成片](docs/screenshots/bailian-candidates.png) |

> 上图为真实 WebView2 构建产物 + 本地 mock 网关的验证截图，成片画面由 mock 返回示例图，仅用于验证构图裁切、候选生成、点选切换与界面链路。

- **拉近人物 · 放大主体**：位于「成片设置」中的开关，默认关闭。开启后后端 `crop_subject_zoom` 先按裁切重心从当前画幅中裁出约 85% 的中心/上/下锚点窗口（线性放大 1/0.85 ≈ 1.18 倍），再按「发送给模型的长边」压缩上传；New API 提示词追加 `SUBJECT SCALE (mandatory)` 要求模型保持更近构图、不拉远不重新裁切；百炼精简中文提示词包含「人物已预先拉近放大」。修前预览与成片使用同一拉近构图。
- **输出张数**：默认 **2 张**，可选 1–6 张，与「同步全部」联动。**New API** 的 Images / Chat 两种协议都按候选逐张请求（每次 `n=1`），兼容只支持单图的网关与模型；若后续候选失败，已成功的候选会保留并记录警告，全部失败才判定失败。**阿里云百炼** 首次请求直接发送 `parameters.n = 输出张数`（qwen-image 2.0/2.1/3.0 系列支持 1–6 张），一次请求返回多张；若老模型返回 `n must be 1` 等参数拒绝，会自动改为逐张 `n=1` 请求补齐。
- **候选条**：即使刷新页面或重启 exe 后，候选列表、选中序号、每张候选的缩略图（保存于 `previews/{id}_cand_{i}_thumb.jpg`）、成片路径都会恢复。`select_candidate` 命令从所选候选文件重新生成 after 预览与作品库缩略图并落盘。
- **取消语义**：精修中途停止会中止在途请求并丢弃本轮尚未保存的候选，照片恢复为待修；之前已完成的成片与历史版本不受影响。

### 参考图送修（v0.4.0）

| 桌面端 · 参考图卡片 | 手机 · 参考图卡片 |
| --- | --- |
| ![参考图送修](docs/screenshots/reference.png) | ![手机参考图](docs/screenshots/mobile-reference.png) |

- **位置与操作**：在「成片设置」下方新增「参考图 · 可选 · 风格参考」区域。点击「添加参考图」选择一张图片（支持 JPG / PNG / WebP / BMP / TIFF / GIF 与相机 RAW，自动按 EXIF / RAW 方向摆正），生成卡片显示缩略图、原文件名与规范化尺寸；可「更换」或「移除」。点击缩略图也可更换。
- **只参考风格，不换人**：参考图与原片一起发送——**原片始终是图 1，参考图是图 2**。New API 提示词追加 `REFERENCE IMAGE (style reference, Image 2)` 段落、百炼中文提示词追加「【参考图说明】」段落：只借鉴参考图的色调、白平衡、光影柔硬、对比与通透感、肤质光泽、妆面质感与成片氛围；人物身份、脸型五官、发型发色、表情姿态、服装道具与背景全部以图 1 原片为准；禁止照搬或替换参考图里的人物、脸、发型、服装、姿势、构图、背景、文字或水印，不要输出两个人。参考图风格若与当前保真/高P 契约冲突，以当前方案契约为准。
- **存储与隐私**：参考图导入时规范为长边不超过 2048 的 JPEG，保存在应用数据目录的 `references/` 下；缩略图保存在 `previews/reference_{id}_thumb.jpg`。照片的 `referencePath` / `referenceName` / `referenceWidth` / `referenceHeight` 持久化到 `library.json`，重启后保留；`referenceThumb` 与其它预览一样不写入 `library.json`。预览/成片对比仍使用原片裁切（参考图不参与修前/成片同裁剪画面）。
- **同步全部**：开启「同步全部」时，添加 / 更换 / 移除参考图会应用到队列中的所有照片（共享同一份存储的参考图文件）；关闭后只影响当前照片。新导入的照片会继承当前照片的参考图与选项。参考图文件的垃圾回收会保留仍被其他照片引用的文件。
- **协议细节**：
  - **New API · Images API**：带参考图时优先以 `image[]` 同时上传原片与参考图（OpenAI 多图编辑格式）；若网关返回 400/422，自动改用 `image`（原片）+ `image[]`（参考图）兼容格式重试一次；仍失败则在「自动推荐」协议下回退 Chat 兼容，并在错误中提示将协议改为「自动推荐 / Chat 兼容」或移除参考图。不带参考图时仍发送单个 `image` 字段，与旧版完全一致。
  - **New API · Chat 兼容**：`messages[0].content` 依次为 `text`、原片 `image_url`、参考图 `image_url`（均为 data URL）；提示词明确标注 Image 1 / Image 2。
  - **阿里云百炼**：`input.messages[0].content` 依次为 `{image: 原片}`、`{image: 参考图}`、`{text: 中文精简提示词}`；`parameters.n` 多候选逻辑不变。
  - 请求与日志中会显示「参考图「文件名」（仅风格参考，上传 W×H · KB）」「原片 + 参考图」「image=data URL ×2（原片 + 参考图）」等状态；日志不记录图片内容或密钥。
- **边界**：参考图依赖所选模型 / 网关具备多图输入能力，不同模型对「只迁移风格」指令的遵循程度不同；首次使用建议先以 1 张图、1–2 张候选试跑，放大核对人物身份、服装与道具是否仍来自原片。若参考图文件在磁盘上被手动删除，精修会明确报错「参考图文件不存在，请移除参考图或重新选择」。

### 检查 GitHub 更新与一键安装（v0.4.0）

| 桌面端 · 更新弹窗 | 手机 · 更新弹窗 |
| --- | --- |
| ![检查更新](docs/screenshots/update.png) | ![手机更新](docs/screenshots/mobile-update.png) |

- **检查方式**：应用启动后约 2 秒自动请求 GitHub 公开接口 `GET https://api.github.com/repos/Songxwn/cosrelight/releases/latest`（无需 Token，不发送任何用户数据、照片或 API Key）；顶部「检查更新 / 新版本 vX.Y.Z」按钮与「设置 → 高级与隐私 → 检查更新」可随时手动检查。没有更新时提示「当前已是最新版本」；有新版本时顶部按钮高亮并显示新版本号，点击打开更新弹窗。
- **更新弹窗**：展示当前版本、最新版本、发布日期、Release 说明、匹配当前平台的安装包名与大小、是否公布 SHA-256；提供「立即下载并更新」「稍后」「在浏览器打开发布页」「重新检查」。
- **下载与校验**：点击更新后后端重新读取最新 Release，确认版本未变化，按平台选择资产（Windows：`*_x64-setup.exe`；Android：`*_android-arm64.apk`），下载到应用缓存目录 `updates/`，并校验文件大小与 GitHub 公布的 `digest`（`sha256:`）。校验失败、大小不符或下载中断都会中止更新并保留已有安装；已下载且校验仍有效的安装包会直接复用（例如 Android 首次去开启「安装未知应用」权限后再次点击无需重新下载）。
- **Windows 自动安装**：下载校验完成后，后端启动当前 exe 的隐藏助手进程（`cosrelight.exe --apply-update <installer> <parent_pid> <relaunch>`）并退出主程序；助手等待主进程结束，运行 NSIS 安装包 `/S` 静默安装（当前用户安装，无需管理员权限），删除临时安装包并重新启动 `%LOCALAPPDATA%\CosRelight\cosrelight.exe`。设置、队列、作品库与凭据保留。
- **Android 自动安装**：下载 APK 到应用缓存目录后，通过自包含的轻量原生插件 `UpdaterPlugin.kt`（注入到生成的 Android 工程）以 `FileProvider` + `ACTION_VIEW`（MIME `application/vnd.android.package-archive`）打开系统安装器；首次使用需要在系统设置中允许 CosRelight「安装未知应用」，插件会自动跳到该设置页并返回中文提示。覆盖安装保留数据，请勿卸载旧版。该功能在 Android 清单中声明 `REQUEST_INSTALL_PACKAGES` 权限。
- **边界**：GitHub 未认证接口有频率限制（约 60 次/小时/IP），超限或网络不可达会给出中文提示，可稍后重试或前往 Release 页面手动下载；自动检查失败不打扰主流程。Windows 更新未做商业代码签名，系统可能显示 SmartScreen 提示；Android 安装始终由系统安装器让用户确认。当前平台没有匹配安装包时弹窗会提示并引导到发布页。

### 手机扫码导入配置（v0.4.0；v0.4.1 修复 Android 扫码闪退）

| 桌面端 · 设置第 04 节（手动生成） | 桌面端 · 配置二维码弹窗 |
| --- | --- |
| ![设置扫码导入](docs/screenshots/settings-transfer.png) | ![配置二维码](docs/screenshots/config-qr.png) |

- **桌面端手动生成**：仅在 Windows 桌面端「设置 → 手机扫码导入配置」显示「生成配置二维码」按钮；点击后 Rust 后端用 `qrcode` 生成 SVG 二维码（弹窗内白色底、模块深色，适中纠错等级 M），同时显示摘要（当前平台、New API / 百炼是否含 Key）与载荷字节数。**二维码不持久化、不写日志**；关闭弹窗即从内存与 DOM 清除。
- **二维码内容**：紧凑 JSON `{app:"cosrelight", v:1, p, u, m, pr, bu, bm, k1, k2, f, z, e, q, t}`，包含当前平台、New API Base URL / 模型 / 协议、百炼服务地址 / 模型、两个平台已保存的 API Key、导出格式 / 尺寸、上传长边、JPG 质量与请求超时；**不包含**照片、队列、成片目录（手机端保持自己的平台专属成片目录）与日志。
- **安全警告**：二维码包含 API Key 明文。设置页与二维码弹窗均明确警告：仅在自己信任的手机上扫描，不要截图、投屏、发到群里或公开分享；拿到二维码的人可以使用 Key 产生费用。
- **Android 扫码（v0.4.1 自包含实现，不依赖 Google 服务）**：手机端「设置 → 手机扫码导入配置 → 扫描二维码导入」调用 Rust 命令 `scan_qr` → 注入的原生插件 `android-patch/QrScannerPlugin.kt`（CameraX 预览 / 帧分析 + ZXing core 纯 Java QR 解码，仅识别 QR）。**v0.4.0 使用的官方 barcode-scanner 插件依赖 Google Play services 的 ML Kit 条码模型**，在缺少 Google 服务的手机上点击扫码会在初始化识别器时闪退；v0.4.1 已完全移除该依赖（Cargo 依赖、Capability 与 ML Kit 原生库），改为纯 CameraX + ZXing，因此无需 Google Play 服务、也不读取网络状态。首次会请求相机权限；权限被拒绝、取消扫码（画面底部「取消扫码」按钮）或相机启动失败都会通过 `invoke.reject` 转成友好提示，回到设置页而不会崩溃。扫码成功后自动校验二维码并导入，然后重新打开「连接设置」便于点「测试连接」；相机预览覆盖在 WebView 上方，含顶部提示与取消按钮。
- **导入规则**：校验 `app=cosrelight`、版本 `v=1`、当前平台必填地址与模型、Key 中无空白/控制字符且长度受限；不相关或损坏的二维码返回友好错误（不回显二维码原文，避免意外泄露其他二维码内容）。只合并非空字段：二维码里为空的 Key 不会清除手机已有 Key；本地成片目录永不覆盖；导入成功后配置写入手机端自己的 `config.json` / 凭据存储，不上传到任何服务器。相机权限仅用于扫码，应用不拍照、不录像、不读取相册。

### 阿里云百炼平台（v0.3.0 / 参考图 v0.4.0）

- 在「设置 → 修图平台」选择 **阿里云百炼**，填写服务地址与百炼 API Key。默认服务地址 `https://dashscope.aliyuncs.com`；也支持新加坡 `https://dashscope-intl.aliyuncs.com` 或业务空间专属域名 `https://{WorkspaceId}.cn-beijing.maas.aliyuncs.com` / `https://{WorkspaceId}.ap-southeast-1.maas.aliyuncs.com`（推荐，按阿里云文档可获得更好稳定性）。可直接粘贴域名、`/api/v1`、`/compatible-mode/v1` 或完整多模态生成端点，程序会自动规范化。
- **调用接口**：`POST {base}/api/v1/services/aigc/multimodal-generation/generation`
  - Header：`Authorization: Bearer <API Key>`、`Content-Type: application/json`。
  - Body：`model` + `input.messages[0].content = [{image: "data:image/jpeg;base64,..."}, {text: "..."}]` + `parameters: { n, size: "1024*1536", watermark: false, prompt_extend: false }`；`n` 为输出张数（1–6），`prompt_extend=false` 避免详细修图指令被改写。
  - 上传 JPEG 长边按设置压缩；百炼要求单图 ≤10 MB，超出时会自动再缩到 3072 / 2048 长边并降低质量，仍超出则给出中文错误。
  - 响应 `output.choices[0].message.content[].image` 为临时图片 URL（有效期 24 小时）；后端立即下载并保存，下载结果 URL 时不携带 API Key。
- **中文精简提示词**：百炼使用 `presets::build_bailian_prompt`，把方案目标 / 必须守住 / 避免项（高P 按 CG / 无底线方向切换）、画幅、拉近人物与摄影师补充要求压缩成约 600–1500 字符的中文提示词，适配 qwen-image 的 Token 上限（2.0 系列 1300 Token，3.0 系列最高 4.5k Token）；补充要求优先保留，末尾构图要求不会被截断。
- **模型**：内置快捷项 `qwen-image-3.0-pro`（默认）、`qwen-image-3.0`、`qwen-image-2.1-pro`、`qwen-image-2.1-turbo`、`qwen-image-2.0-pro`、`qwen-image-2.0`，可直接输入其他百炼模型 ID。点「加载百炼图像模型」会请求 `GET /api/v1/models?capabilities=IG&page_size=100` 并合并在线返回的图像模型；若该域名不支持模型管理接口，会自动改用 `/compatible-mode/v1/models` 验证鉴权并保留内置图像模型清单。
- **测试连接**：只读模型列表验证 Key，不生成图片、不消耗生图额度；当前模型不在列表但属于内置百炼图像模型时仍提示可用。
- **与 New API 配置互不覆盖**：两个平台各自保存 Base URL、模型与 Key（Windows 凭据管理器分别为 `CosRelight.newapi` 与 `CosRelight.bailian`；Android/Linux 为 `api_key_fallback` 与 `api_key_fallback_bailian`）。在设置里切换平台会载入各自保存的值，未保存的草稿在本次弹窗内切换时也会保留。

### Android ARM64（v0.3.0 / v0.4.0 扫码与更新 / v0.4.1–v0.4.2 扫码修复）

| 手机修图台（390×844） | 手机 · 参考图卡片 | 手机 · 扫码导入配置 |
| --- | --- | --- |
| ![手机修图台](docs/screenshots/mobile-studio.png) | ![手机参考图](docs/screenshots/mobile-reference.png) | ![手机扫码导入](docs/screenshots/mobile-settings-transfer.png) |

- **构建产物**：`CosRelight_0.4.2_android-arm64.apk`，仅包含 `arm64-v8a`，最低 Android 7.0（API 24），targetSdk 37，`versionName 0.4.2`、`versionCode 4002`；由 GitHub Actions 的 `ubuntu-latest` 任务使用 Android SDK / NDK 27 + Tauri 2 Android 工具链构建，`zipalign -P 16` 做 16 KB 页对齐后由 `apksigner` 签名（APK Signature Scheme v2 + v3 验证通过）。原生库为 `lib/arm64-v8a/libcosrelight_lib.so` 以及 CameraX 1.5.1 自带的 `libimage_processing_util_jni.so` / `libsurface_util_jni.so`（均仅 `arm64-v8a`；v0.4.1 已移除 ML Kit / Play Services 依赖，扫码使用 CameraX + ZXing core 纯 Java/Kotlin 实现）。
- **权限说明（无短信；v0.4.1 仅网络 + 相机 + 安装更新）**：用 `androguard` 解析发布 APK 的实际合并清单，权限为：
  - `android.permission.INTERNET`：访问 New API / 阿里云百炼 / GitHub Release；
  - `android.permission.REQUEST_INSTALL_PACKAGES`：用于应用内更新下载 APK 后打开系统安装器（首次需在系统设置允许「安装未知应用」）；
  - `android.permission.CAMERA`：**仅**用于扫描桌面端配置二维码，不拍照、不录像、不读取相册；
  - `com.songxwn.cosrelight.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`：AndroidX 自动生成的签名级内部权限。
  - v0.4.1 已不再包含 `VIBRATE` 与 `ACCESS_NETWORK_STATE`（它们来自被移除的官方扫码 / ML Kit 依赖）。**没有** `SEND_SMS` / `READ_SMS` / `RECEIVE_SMS` / 联系人 / 存储 / 定位等权限，也没有任何短信相关组件或调用。若手机上出现含“短信”的系统弹窗，请先核对 APK 来源与 SHA-256（见 Release），并保留截图确认触发步骤——CosRelight 自身不会申请短信权限。
- **v0.4.1 扫码闪退修复**：v0.4.0 的官方 `tauri-plugin-barcode-scanner` 使用 `play-services-mlkit-barcode-scanning`（依赖 Google Play services 动态下载的条码模型），在无 Google 服务的手机上点击扫码会在初始化识别器时闪退。v0.4.1 移除该插件及 `capabilities/mobile.json`，改为 CI 注入的自包含 `android-patch/QrScannerPlugin.kt`（CameraX 1.5.1 + `com.google.zxing:core:3.5.3`），在 Android 清单直接声明 `CAMERA` 权限（`uses-feature camera.any required=false`）；Rust 侧 `qr_scanner.rs` 通过 `PluginHandle::run_mobile_plugin_async("scanQr")` 调用，原生插件内部处理运行时相机权限、全屏相机预览 + 取消按钮、Y 平面亮度下采样旋转与 ZXing 解码，所有失败路径都 `invoke.reject` 成中文提示，不会抛出未捕获异常。`UpdaterPlugin.kt` 继续提供 `installApk`（FileProvider + 系统安装器）与 `openUrl`（打开发布页），均只由 Rust 后端调用。
- **v0.3.1 导航修复**：设置弹层在手机上显示时，底部导航保持在弹层之上且可点击：点任意 Tab（修图台 / 作品库 / 指南）或再次点「设置」即可离开设置并回到主页面；已修改且校验通过的设置会自动保存，校验未通过（例如新平台未填 Key）的草稿会提示并放弃，不再把人困在设置里。Android 系统返回键/手势也会关闭当前设置或确认弹窗（通过 History API 哨兵）而不会退出应用；X、关闭按钮与底部安全区在 360×640 短屏上也保持可点。
- **签名**：仓库 Secrets `ANDROID_KEYSTORE_BASE64`（PKCS#12 签名密钥）与 `ANDROID_KEYSTORE_PASSWORD` 保存固定签名密钥，后续版本可覆盖升级；若 Secrets 未配置，CI 会临时生成一次性密钥并在日志中说明（此时跨版本升级需先卸载旧版）。
- **移动端界面**：`max-width: 900px` 断点把左侧导航变为底部固定导航（修图台 / 作品库 / 指南 / 设置），顶栏吸顶并隐藏次要按钮文字；修图台改为单列（舞台 → 候选条 → 队列 → 成片设置 → 参考图），查看器高度自适应，弹窗为底部抽屉式，设置表单、使用指南、作品库与日志抽屉均适配窄屏与安全区（`env(safe-area-inset-*)`）；无横向溢出。
- **文件导入**：Android 使用 `tauri-plugin-android-fs` 的 Storage Access Framework 选择器（`*/*`，保证 CR2 / NEF 等 RAW 也能选到），通过 `get_name` 取原始文件名、`open_file_readable` 读取内容 URI，复制到应用私有 `picked/` 缓存后按原文件名导入；导入/设为参考图结束即清理缓存。
- **成片与本地数据**：Android 默认成片目录为应用专属外部目录 `Android/data/com.songxwn.cosrelight/files/Pictures/CosRelight`（无需存储权限，可在应用内作品库查看，或连接电脑 / 文件管理器取出）；设置中该目录只读显示。「打开成片目录 / 在资源管理器中显示」在 Android 上隐藏。API Key 保存在应用私有配置（`config.json` 的 fallback 字段，位于应用沙箱内），不写入日志；扫码导入的 Key 同样写入该私有配置。
- **已知边界**：CI 中没有实体 Android 设备或模拟器，因此 APK 的构建、签名、v2/v3 校验、`arm64-v8a` 原生库、Kotlin 插件编译与 16 KB 对齐已自动验证，UI 在 390×844 移动视口完成浏览器自动化验证，但 **系统 SAF 选择器、真实 Android WebView 启动、相机扫码（CameraX + ML Kit）、系统 APK 安装器与真机性能**尚未在实体设备上实测；建议安装后先用 1 张照片试跑，并在真机确认相机权限与「安装未知应用」流程。Android release 按 Tauri 默认禁止明文 HTTP 流量，New API / 百炼请使用 HTTPS 地址（配置二维码请使用 HTTPS 服务地址）。

### 相机 RAW 输入（v0.2.0）

![相机 RAW 批量精修](docs/screenshots/raw.png)

> 上图为真实 WebView2 构建产物的验证截图：5 张相机 RAW（CR2 / NEF / ARW / ORF / DNG）经本地 mock 网关批量完成，NEF 单独设为 4:5。成片画面由 mock 网关返回示例图，仅用于验证 RAW 导入、显影、裁切、上传、导出与界面链路。

- **支持格式（29 种扩展名，大小写不敏感）**：`3FR` `ARI` `ARW` `CR2` `CR3` `CRM` `CRW` `DCR` `DCS` `DNG` `ERF` `FFF` `IIQ` `KDC` `MEF` `MOS` `MRW` `NEF` `NRW` `ORF` `ORI` `PEF` `QTK` `RAF` `RAW` `RW2` `RWL` `SRW` `X3F`。文件选择对话框、整窗拖放与后端导入校验共用同一份扩展名列表。
- **本地显影**：使用纯 Rust 库 `rawler 0.8` 完成传感器数据解码、白平衡、去马赛克、有效区域裁切、色彩校准与 sRGB 伽马转换，再按 RAW 方向元数据旋转，输出 8-bit sRGB。不需要安装相机厂商软件、LibRaw 或 dcraw，也不会把 RAW 文件原样传给模型。
- **与普通图片一致的流水线**：RAW 原文件被原样复制到应用数据目录作为工作副本（SHA-256 与源文件一致）；导入即生成 1600 px 对比图与 480 px 缩略图；队列、画幅选项、历史版本与重启恢复完全一致。点「开始精修」时才从 RAW 工作副本重新显影、按所选画幅裁切并压缩为上传用高质量 JPEG；预览被删除后也会从 RAW 工作副本重新生成。
- **错误隔离**：损坏文件、改名的非 RAW 文件或暂不受支持的相机型号会逐张返回中文错误，不影响同批其他照片导入。RAW 解码边界用 `catch_unwind` 包裹（release 配置保留 `panic = "unwind"`），解码器异常不会导致应用退出。
- **性能参考**：本机用 5 张真实相机 RAW（Canon 350D CR2、Nikon D50 NEF、Sony A100 ARW、Olympus E-1 ORF、Panasonic LX1 DNG，合计约 43 MB、约 3700 万像素）测试：全部导入（含 5 次完整显影与预览生成）约 2.4 秒；批量显影、裁切、上传并生成 5 张成片约 6.4 秒（含本地 mock 网关每张 0.25 秒模拟延迟，取决于 CPU 与 RAW 像素）。
- **边界**：显影采用 `rawler` 的通用色彩与去马赛克管线，不做逐相机风格匹配、镜头校正、HDR 合并，也不提取 RAW 内嵌预览图；极新机型或特殊压缩可能不受支持。正式返图前建议先用 1–2 张确认色彩、方向与构图，必要时先用相机厂商软件转成 DNG / TIFF。

### 高P 的两种方向

高P 为了同时满足「参考图同款通透 CG 高P」与「放开重塑」两类诉求，拆成两个互不冲突的方向；未指定时默认 **CG 电影感**。

**1. CG 电影感（默认）** —— 以输入照片中人物的脸为身份依据，只改变表现方式，不改变「是谁」：

- **严格保留**：脸型轮廓、五官相对位置与比例、眼睛与眉毛走向、痣与面部特征点、发型与发色，保持身份可辨识；同时保持原有姿态、表情、视线方向、服装与背景不变。
- **风格转换**：写实三维 CG 动画电影风格；整体提亮去灰，通透冷调柔光，瓷白发光肌与柔和水光妆面，参考「High-P v8」式顶级 Cosplay 高P 成片气质（干净冷调、清澈大眼、精致眼妆、水光渐变唇、蓬松发光发丝与梦幻虚化背景）。
- **仅允许的细节增强**：眼睛在原有基础上略微放大，并加清晰双眼皮与成束睫毛；鼻梁略微挺拔；嘴唇轮廓更清晰；皮肤改为带次表面散射与细腻毛孔的 PBR 写实材质；头发改为分束建模发丝并带高光与透光边缘。
- **镜头与渲染**：85mm 人像镜头、柔和侧前主光 + 轮廓光、浅景深、电影级 CG 渲染质感、真实摄影质感与 PBR 材质。
- 原始中文要求会以「导演原始要求」原文附在高P 提示词内，日志中可查看提示词摘要。

**2. 无底线美颜** —— 摄影师明确授权的放开模式：

- **放开重塑**：不再保留原始脸型与身材比例，按二次元审美极致重塑小 V 脸、大眼双眼皮、挺鼻、饱满水光唇、瓷白无瑕肌、天鹅颈、窄肩、细腰、修长美腿与理想头身比。
- **仍然守住**：角色识别（发色色系、瞳色、妆容母题、服装轮廓与道具、握持关系）、五指与关节等基本解剖结构、单张成片完整性；拒绝文字水印、拼贴、多指、道具融化等崩坏。

### 主屏精修 HUD（v0.1.2）

- 开始精修后，主画面立即切换为充满科技感的「AI 精修 HUD」，**无需手动打开日志抽屉**：
  - 旋转能量核心与渐变标题「AI 精修进行中」、当前照片 / 高P 方向 / 批次序号 `SEQ 01 / 04`、实时计时 `T+`；
  - 四阶段轨道：`PROMPT 提示词编译` → `REQUEST 模型请求` → `RENDER 整理成片` → `DELIVER 保存完成`，随日志实时点亮为进行中 / 已完成；
  - 霓虹四角、呼吸网格、扫描光束与横向激光扫描线、上升粒子、电流波纹、渐变光晕；
  - `LIVE MODEL TRACE` 实时日志控制台：每条日志带时间、阶段徽标、主消息与详情，最新行高亮、自动滚动、最多保留 9 行；底部有阶段说明、流动进度条、闪烁光标与实时行数。
- 精修过程中，日志直接在主屏滚动显示；点击控制台「展开日志」可同时在右侧打开完整日志抽屉；点击「停止」会立即中止请求。
- 精修完成 / 失败 / 停止后 HUD 自动收起，回到成片对比或错误提示；完整日志仍保留在日志抽屉与 `interaction.log.jsonl`。
- 直接开始精修时，已打开的侧边日志抽屉会自动收起，避免遮挡主屏 HUD 与操作区。

### 模型交互日志

- 精修时主屏默认显示 HUD 实时日志；右上角「日志」按钮（快捷键 `Ctrl + L`）随时打开完整日志抽屉，用于按当前照片筛选、回看历史、复制与清空。
- 记录内容：
  - `开始`：方案、高P 方向、是否拉近人物、候选张数、原片/送修（含 85% 拉近）/上传尺寸、导出设置、平台、模型、协议；
  - `提示词`：编译后字符数、采用的契约类型、平台、补充要求字符数与提示词前 320 字摘要；
  - `候选`：多候选时显示「开始生成候选成片 i/N」；后续候选失败时显示保留数量与原因；
  - `请求`：New API 的 `POST /v1/images/edits` 或 `POST /v1/chat/completions`，或百炼的 `POST /api/v1/services/aigc/multimodal-generation/generation`（模型、`n`、`size=宽*高`、`prompt_extend=false`、`watermark=false`）、上传体积、提示词字符数与等待状态；
  - `重试`：`size` 被拒后去掉参数重试、`modalities` 被拒后去掉字段重试、百炼 `n>1` 被拒后切换逐张候选请求；
  - `回退`：New API 协议或端点不匹配时切换另一协议的原因；
  - `响应`：HTTP 200、候选进度 `i/N`、图片来源方式（base64 直出 / data URL / 图片 URL 下载）、图片体积、耗时；
  - `整理` / `保存` / `完成`：实际协议、候选总数与已选项、模型原始返回与成片尺寸、每张候选文件名、版本数与总耗时；
  - `失败` / `已停止`：错误原因与取消说明；`连接测试` 与 `模型列表` 也会记录（百炼使用「百炼连接测试」「百炼图像模型列表」文案）。
- 支持「全部 / 当前照片」筛选、长详情点击展开、复制全部日志、清空日志。日志实时通过 Tauri 事件流推送，并追加写入应用数据目录下的 `interaction.log.jsonl`（自动轮转，最多保留约 200–400 条，重启后恢复）。
- **隐私**：日志不含 Base URL、完整请求 URL、API Key 或 Authorization 头；前后端双重脱敏，把任何 `http(s)://...` 与 `sk-...` 替换为 `[地址已隐藏]` / `[Key已隐藏]`。

### 隐私：主界面不显示 API 地址

- 主界面右上角只显示「New API 已配置 / 未配置」或「百炼 已配置 / 未配置」状态胶囊，不显示域名、IP、端口或路径；服务地址只在「设置」弹窗的输入框中出现。
- 使用指南中的示例改为占位符 `https://你的-New-API-域名` 与百炼默认/业务空间域名；错误消息不再拼接 reqwest 原始错误里的请求 URL 或百炼接口地址。
- 日志与复制出的日志文本在 Rust 后端和前端各做一次脱敏；Windows 版 API Key 只存入 Windows 凭据管理器（两个平台分别存储），不写入 `config.json`、不进入日志；Android 版保存在应用沙箱内的应用私有配置，同样不进入日志。

### 导出与本地数据

- 成片格式：JPG（质量 80–100 可调）或 PNG。
- 成片尺寸：模型原尺寸（推荐）、匹配原图像素、2K 长边（2048）、3K 长边（3072）。
- 上传前长边：1024 / 1536（默认）/ 2048，原片（普通图片按 EXIF、相机 RAW 按 RAW 方向元数据）会先摆正、按画幅裁切（可选再拉近到 85%），再等比压缩为高质量 JPG 上传；百炼图片超过 10 MB 时会自动再压缩。
- 默认输出张数：**2 张候选**（可选 1–6 张）；单张候选文件名 `{原名}_CosRelight_{方案}_{时间戳}.{jpg|png}`，多张候选追加 `_1`、`_2`…。
- 本地默认目录：
  - Windows 成片：`%USERPROFILE%\Pictures\CosRelight`
  - Android 成片：`Android/data/com.songxwn.cosrelight/files/Pictures/CosRelight`（应用专属外部目录）
  - Windows 应用数据：Tauri 应用数据目录（通常为 `%APPDATA%\com.songxwn.cosrelight`），包含 `config.json`、`library.json`、`interaction.log.jsonl`、`originals/`、`previews/`（含候选缩略图 `{id}_cand_{i}_thumb.jpg`）；Android 为应用私有数据目录。
- Windows API Key 存入 **Windows 凭据管理器**：New API 为服务名 `CosRelight.newapi`、百炼为 `CosRelight.bailian`（用户名均为 `api_key`）；若系统凭据库不可用，才回退到本机配置。Android 与 Linux 无桌面凭据库，直接保存在应用私有配置的 `apiKeyFallback` / `apiKeyFallbackBailian` 字段中。
- 队列、选项、候选列表、选中候选与历史在重启后恢复；上次意外中断的「处理中」照片会自动恢复为待修。

### 设置保存与 API Key 状态（v0.1.3）

- **关闭即保存**：设置窗口内任何修改都会被标记为「有未保存的更改」。点击「关闭」、右上角 `X`、按 `Esc` 或点击遮罩关闭时，如果表单通过校验，会自动调用保存并提示「设置已保存到本机，重启应用后仍然有效」；如果校验不通过（例如服务地址为空或新平台尚未填写 Key），窗口会保持打开并定位到错误字段，不会丢失输入。切换「修图平台」同样属于未保存修改，可通过「放弃更改」丢弃。
- **回车保存**：在 Base URL、API Key、模型、超时等输入框或下拉框中按 `Enter` 可直接保存并关闭。
- **放弃更改**：存在未保存修改时，底部会出现「放弃更改」链接，点击可丢弃本次编辑。
- **API Key 状态一目了然**：
  - `● 已保存 · 留空保持不变`：凭据库中已有 Key；输入框故意留空且不回显，留空保存不会覆盖旧 Key（输入框下方有明确说明）。
  - `● 未保存 · 必填`：尚未保存 Key。
  - `● 将保存新 Key` / `● 将替换为新 Key`：已输入新 Key，保存后写入（或先清除再写入）Windows 凭据管理器。
  - `● 保存后将清除已保存的 Key`：已点击「清除已保存的 Key」；单独清除 Key 现在可以直接保存，不需要同时填写新 Key。
- **修复边界缺陷**：此前同时执行「清除旧 Key + 输入新 Key」时，后端会清除旧 Key 却忽略新 Key；v0.1.3 改为先清除再写入新 Key，并同步修正前端校验与模拟后端。

### 接入平台：New API 与阿里云百炼（v0.3.0）

在「设置 → 修图平台」选择 **New API / One API** 或 **阿里云百炼**。两个平台各有一套保存的 Base URL、模型与 API Key，切换平台不会覆盖另一平台的配置。

| 字段 | New API | 阿里云百炼 |
| --- | --- | --- |
| 服务地址 | `https://your-newapi.example.com`、`http://192.168.1.20:3000`，带不带 `/v1` 均可；可直接粘贴 `.../v1/images/edits`，程序会自动规范化 | `https://dashscope.aliyuncs.com`（默认）、`https://dashscope-intl.aliyuncs.com`，或业务空间专属域名 `https://{WorkspaceId}.cn-beijing.maas.aliyuncs.com`；可粘贴 `/api/v1`、`/compatible-mode/v1` 或完整生成端点，自动规范化 |
| API Key | New API 令牌（`sk-...`）；测试连接与拉取模型可先用表单里的新 Key，保存后才落盘到 `CosRelight.newapi` | 百炼 API Key（同一地域、同一业务空间）；写入 `CosRelight.bailian` |
| 修图模型 | 手动输入或点「拉取令牌下的模型」从 `GET /v1/models` 读取 | 默认 `qwen-image-3.0-pro`；内置 6 个快捷项，也可手动输入；「加载百炼图像模型」合并在线模型列表 |
| 接口协议 | `自动推荐`（默认）/ `Images API` / `Chat 兼容` | 固定使用 DashScope 原生多模态生成接口 |
| 测试连接 | 只读 `GET /v1/models` | 只读 `GET /api/v1/models?capabilities=IG&page_size=100`，失败时回退 `/compatible-mode/v1/models` |
| 单张请求超时 | 30–900 秒，默认 300 秒 | 同左 |

> 百炼的北京与新加坡地域拥有独立的 API Key 与请求地址，不可混用；使用业务空间专属域名时请填写对应的 Workspace ID。

**阿里云百炼请求细节**

- `POST {base}/api/v1/services/aigc/multimodal-generation/generation`；`model` 为百炼模型 ID（如 `qwen-image-3.0-pro`、`qwen-image-2.0-pro`、`qwen-image-3.0`）。
- `input.messages` 仅一条 `user` 消息，`content` 为 `[{ "image": "data:image/jpeg;base64,..." }, { "text": "<中文精简提示词>" }]`；附加参考图时为 `[{image: 原片}, {image: 参考图}, {text: 中文提示词}]`，提示词包含「【参考图说明】」。
- `parameters`：`n` = 输出张数（1–6）、`size` = `1024*1536` / `1536*1024` / `1024*1024`（按目标画幅方向）、`watermark: false`、`prompt_extend: false`。不开启提示词智能改写，避免身份保护与构图指令被覆盖。
- 响应图片 URL 仅 24 小时有效，后端会立即下载；返回码非 2xx 或 JSON 中 `code` 非空时给出中文错误并保留截断后的上游信息；401/403 不会重复请求计费。
- 若模型只支持单图（返回 400/422 且错误为 `n must be 1` 等参数错误），自动改为逐张 `n=1` 请求并补齐候选；若某张候选失败，已成功候选保留并在日志中警告。

**New API 接入细节**

在「设置 → 修图平台 → New API / One API」中填写服务地址、API Key 与模型；协议与超时说明如下。

**协议细节**

- **Images API**：`POST {root}/images/edits`（`root` 已含 `/v1`），`multipart/form-data` 字段为 `model`、`prompt`、`n=1`、`size` 与 `image`（上传前转为 JPEG）。输出 N 张候选时逐张候选发起 N 次请求。
  - 带参考图时优先以 `image[]` 发送两张图（`cosplay.jpg` 原片 + `reference.jpg` 参考图）；若网关 400/422 拒绝，自动改用 `image` + `image[]` 兼容格式重试一次；仍失败则标记可回退并在「自动推荐」下尝试 Chat，同时提示改用「自动推荐 / Chat 兼容」或移除参考图。不带参考图时仍只发送单个 `image`。
  - `size` 按目标画幅方向取 `1024x1024` / `1024x1536` / `1536x1024`；若网关返回 400/422 且明确指出尺寸参数问题，会自动去掉 `size` 重试一次。
  - 兼容 `data[0].b64_json` 与 `data[0].url`（URL 会用同一 Bearer 令牌下载）；`data` 为对象或数组均可。
- **Chat 兼容**：`POST {root}/chat/completions`，`messages` 中放 `text` 与 `image_url`（data URL），`stream=false`，并附带 `modalities:["image","text"]`；若网关因 `modalities` 返回 400/422，会自动去掉该字段重试一次；输出 N 张候选时同样逐张请求。
  - 带参考图时 `content` 为 `[text, image_url(原片), image_url(参考图)]`，提示词包含 `REFERENCE IMAGE (style reference, Image 2)` 段落。
  - 解析 `choices[].message.images[].image_url.url`、`choices[].message.content` 字符串或数组中的 `image_url` / base64 源、Markdown 图片、`data:image/...;base64,...`，也兼容返回 Images 风格 `data` 的中转。
- **自动推荐与回退**：模型名包含 `gemini` / `banana` 时先试 Chat，其余先试 Images；仅在 404/405，或 400/422 且错误文本指向端点/协议不支持（如 `not supported`、`unsupported`、`无可用渠道`、`image_url`、`modalities` 等）时切换另一协议；带参考图时 Images 多图字段被拒（400/422/404/405）也会在「自动推荐」下回退到 Chat。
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

从 [Releases](https://github.com/Songxwn/cosrelight/releases/latest) 下载对应平台的产物：

**Windows x64**

- `CosRelight_0.4.2_x64-setup.exe`（**NSIS 安装包，推荐**）：当前用户安装，无需管理员权限，安装 WebView2 引导与简体中文界面；也是应用内自动更新的安装包格式。
- `CosRelight_0.4.2_x64_zh-CN.msi`：MSI 安装包，适合需要 MSI 分发的场景。
- `CosRelight_0.4.2_x64_portable.exe`：免安装便携版，需要系统已安装 WebView2 Runtime。

**Android ARM64**

- `CosRelight_0.4.2_android-arm64.apk`：仅 `arm64-v8a`，最低 Android 7.0（API 24），targetSdk 37。下载到手机后允许「安装未知应用」并安装；首次启动无需额外存储权限。成片保存在应用专属目录，可在应用内「作品库」查看。扫码导入配置需要相机权限（v0.4.1 起无需 Google 服务），应用内更新需要允许「安装未知应用」。release 版本禁止明文 HTTP，请配置 HTTPS 的 New API 网关或阿里云百炼地址。

Windows 系统要求：Windows 10 / 11 x64；可访问你的 New API 服务或阿里云百炼；检查更新还需要能访问 GitHub。Windows 安装包未做商业代码签名，首次运行如出现 SmartScreen 提示请核对下载来源与 SHA-256 后选择「仍要运行」。Android APK 使用仓库固定的发布签名密钥签名（v2 + v3 方案验证通过），首次安装同样需要确认系统未知来源提示。

> 构建完全在 **GitHub Actions** 上完成（Windows 使用 `windows-latest`，Android 使用 `ubuntu-latest`），本地不参与编译。v0.4.0 起，已安装的旧版本可在应用内点击「检查更新 → 立即下载并更新」自动升级到新 Release（Windows 静默安装并重启；Android 下载 APK 后由系统安装器覆盖安装）。

### 2. 配置接入平台（New API 或阿里云百炼）

1. 打开应用右上角（Android 为底部导航「设置」或顶栏齿轮）「设置」。
2. 在「修图平台」选择 **New API / One API** 或 **阿里云百炼**。
   - **New API**：填写 Base URL（如 `https://your-newapi.example.com`）与令牌 Key，点「测试连接」（只读取 `/v1/models`，不消耗生图额度），再点「拉取令牌下的模型」选择模型；协议保持「自动推荐」。
   - **阿里云百炼**：填写服务地址（默认 `https://dashscope.aliyuncs.com`，推荐业务空间专属域名）与百炼 API Key，点「测试连接」验证鉴权，再点「加载百炼图像模型」或直接选择 `qwen-image-3.0-pro` / `qwen-image-2.0-pro` 等快捷项。
3. 按需修改成片目录（Android 为只读的应用专属目录）、格式、尺寸与上传长边。点击「保存设置」、按回车、点击「关闭」，或直接按 `Esc` / 点遮罩关闭窗口，都会自动保存已修改且通过校验的设置。API Key 状态会明确显示「已保存 / 未保存 / 将保存新 Key / 将替换为新 Key」；已保存的 Key 出于安全不回显，留空表示保持不变。如需清除 Key，点击「清除已保存的 Key」后关闭即可；也可在清除后直接输入新 Key 完成替换。
4. **手机扫码导入（可选）**：桌面端在「设置 → 手机扫码导入配置」点击「生成配置二维码」，Android 手机打开「设置 → 手机扫码导入配置 → 扫描二维码导入」扫描即可；二维码含 API Key 明文，用完请立即关闭，不要截图或分享。

### 3. 开始返图

1. 在修图台点击「选择原片」/「导入原片」，或把多张图片直接拖入窗口（Windows）。Android 使用系统文件选择器，可多选图片与相机 RAW。
2. 在右侧（Android 向下滚动）选择方案，按需填写「补充要求」。选择「高P 成片」时，在方案卡顶部选择「CG 电影感」（默认）或「无底线美颜」。需要整场统一风格时保持「同步全部」开启；要逐张定制时关闭它。
3. 在「成片设置」选择画幅与裁切重心；按需打开「拉近人物 · 放大主体」；在「输出张数」选择 1–6 张（**默认 2 张**，每张候选单独计费）。需要让模型参考某张成片的色调、光影与质感时，在「参考图」区点击「添加参考图」选择图片（可用「更换」「移除」；开启「同步全部」时同步到整条队列）。点击「批量精修全部」或「仅修当前照片」。
4. 点击精修后主画面会直接进入「AI 精修 HUD」：实时显示提示词、参考图、候选进度、请求、重试、回退、响应耗时与保存过程，四阶段轨道与计时同步推进；也可点 HUD 的「展开日志」或右上角「日志」查看完整日志。日志不会显示你的服务地址或密钥。
5. 精修完成后，若生成多张候选，在画面下方的「候选成片」条点选最满意的一张；拖动画面中线对比原图与成片，重点检查：**眼型与眼神、嘴角与笑容、手指数量与握点、发饰/武器/服装纹样、服装文字与 Logo、鞋跟与地面接触**。使用参考图时还要确认人物身份、服装与道具仍来自原片，而不是参考图。
6. 选中的成片已自动保存在成片目录并同步到作品库；在「作品库」可以回看、回到修图台对比，Windows 上可直接在资源管理器中定位文件。
7. **检查更新**：应用启动后会自动检查 GitHub 最新 Release；发现新版本时顶部会高亮显示「新版本 vX.Y.Z」，点击后「立即下载并更新」即可自动下载、校验并安装（Windows 自动重启；Android 打开系统安装器，按提示覆盖安装）。也可随时点顶部「检查更新」或设置里的「检查更新」。

**快捷键**：`Ctrl + O` 导入原片 · `←` / `→` 切换队列照片 · `Ctrl + Enter` 批量精修 · `Ctrl + L` 打开 / 收起模型交互日志 · `Ctrl + ,` 打开设置 · `Esc` 关闭弹窗或日志。

---

## 构建与发布：全部在 GitHub Actions 完成

工作流：[`.github/workflows/build-windows.yml`](.github/workflows/build-windows.yml)

- **触发**：
  - push 到 `main`：并行运行 Windows 与 Android 任务，分别上传工作流产物 `CosRelight-windows-x64` 与 `CosRelight-android-arm64`；
  - push `v*` 标签（如 `v0.4.0`）：两个构建任务都成功后，`release` 任务下载并合并两边产物，自动创建 GitHub Release 并附上全部安装包与 APK；应用内更新直接读取该 Release 的 `tag_name`、`body`、`assets[].digest` 与 `browser_download_url`，无需额外更新服务器；
  - 也支持在 Actions 页面手动 `workflow_dispatch`。
- **运行环境**：Windows 任务使用 `windows-latest` + Rust stable (`x86_64-pc-windows-msvc`)；Android 任务使用 `ubuntu-latest` + Rust stable (`aarch64-linux-android`) + 预装 Android SDK / NDK 27 + JDK 17；Tauri CLI 2 仅作为打包 CLI 通过 npm 全局安装。
- **Windows 流程**：
  1. `cargo test --lib --target x86_64-pc-windows-msvc`：运行 Rust 单元测试（方案契约、参考图提示词与 Image 1/Image 2 约束、日志脱敏与轮转、URL 规范化、New API / 百炼响应解析、New API 双图 Chat 载荷、参考图协议回退提示、百炼请求构造与参考图多图载荷、画幅裁切、拉近人物裁切、Base64、二维码载荷校验 / 导入 / SVG 生成、GitHub Release 解析与版本比较 / 资产选择 / SHA-256 校验、预览序列化、候选缩略图与参考图缩略图剥离、RAW 扩展名识别与损坏文件隔离、扫码错误映射等，共 **62 项**）。
  2. `tauri build --target x86_64-pc-windows-msvc`：编译 Rust release 二进制，并用 Tauri Bundler 生成 NSIS 与 MSI 安装包。
  3. 收集 `*-setup.exe`、`*.msi`，并把 `cosrelight.exe` 复制为 `CosRelight_<版本>_x64_portable.exe`。
- **Android 流程**：
  1. `tauri android init --ci --skip-targets-install` 生成 Android Studio 工程，并用 `tauri icon icons/icon.png` 写入启动图标。
  2. **注入原生插件、权限与扫码依赖**：把 `android-patch/UpdaterPlugin.kt` 与 `android-patch/QrScannerPlugin.kt` 复制到生成的工程包目录（与 `MainActivity.kt` 同目录）；在 `AndroidManifest.xml` 的 `INTERNET` 旁加入 `REQUEST_INSTALL_PACKAGES` 与 `CAMERA`，并声明 `android.hardware.camera.any`（`required=false`）；在 `app/build.gradle.kts` 注入 CameraX 1.5.1（core / camera2 / lifecycle / view）与 `com.google.zxing:core:3.5.3`。不依赖 Google Play services / ML Kit；`tauri-plugin-android-fs` 由 Cargo 依赖自动合并其清单。
  3. 从仓库 Secrets `ANDROID_KEYSTORE_BASE64`（PKCS#12）与 `ANDROID_KEYSTORE_PASSWORD` 还原固定发布签名密钥并转换为 JKS；未配置 Secrets 时临时生成一次性 JKS 作为回退。
  4. `tauri android build --apk --target aarch64 --ci` 编译 `aarch64-linux-android` release `.so` 并打包 universal APK（仅 arm64-v8a）。
  5. `zipalign -P 16 -f 4` 对齐后由 `apksigner` 使用 v2/v3 方案签名，`apksigner verify --verbose --print-certs` 验证，再检查 `lib/arm64-v8a/*.so`、16 KB 对齐与 `aapt2 dump badging`，收集为 `CosRelight_<版本>_android-arm64.apk`。
- **版本号位置**：`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`、`ui/app.js` / `ui/mock.js` 默认版本，以及工作流中便携版与 APK 文件名里的版本需同步更新（Android `versionCode` 由 Tauri 按版本号自动推导）。

无需在本地安装 Rust、Node、Android SDK 或 JDK，也不需要本地打包。

### 验证记录

- **v0.4.2 Windows 应用内自动更新重启修复验证**：
  - **真实应用内更新实测（v0.4.0 → GitHub v0.4.1）**：在安装的 v0.4.0 上执行「检查更新 → 立即下载并更新」，实际从 GitHub Release 下载 `CosRelight_0.4.1_x64-setup.exe`（5.4 MB），核对 GitHub 公布的 SHA-256 通过后由隐藏助手静默安装；安装后 exe 版本与注册表均变为 `0.4.1`，`config.json`、凭据与队列数据在测试前后按字节恢复一致。该实测同时暴露出 **v0.4.0/v0.4.1 的助手从已被 NSIS 覆盖的安装 exe 自身运行**，导致安装完成后无法自动重启（且临时安装包可能残留在缓存目录）。
  - **v0.4.2 修复**：`spawn_windows_update_helper` 先把当前 exe 复制为缓存目录的 `CosRelightUpdateHelper.exe`，由副本执行 `--apply-update`；主程序退出增加 `app.exit(0)` 后的强制退出兜底；助手安装成功后重试清理安装包并重试启动 `relaunch` 路径；应用启动时清理上次更新遗留的缓存文件。用已安装 exe 的副本 + 0.4.1 安装包直接实测修复后的助手：约 5 秒内自动启动更新后的应用（Responding=True）、安装包被删除、助手退出码 0。由于旧版 v0.4.0/v0.4.1 仍携带旧助手，**从 v0.4.0/v0.4.1 应用内升级到 v0.4.2 时可能仍需手动重新打开一次应用**；升级到 v0.4.2 之后的未来版本将正常自动重启。
  - **GitHub Actions**：Windows `cargo test --lib` **62 项全部通过**；Windows 与 Android v0.4.2 安装包 / APK 构建、v2+v3 签名、16 KB 对齐全部通过。
- **v0.4.1 Android 扫码闪退修复验证**：
  - **原因与修复**：v0.4.0 的官方 `tauri-plugin-barcode-scanner 2.5.3` 依赖 `com.google.android.gms:play-services-mlkit-barcode-scanning`（需要 Google Play services 动态下载条码模型），在缺少 Google 服务的手机上点击扫码时会在初始化识别器阶段闪退。v0.4.1 移除该 Cargo 依赖、`capabilities/mobile.json` 与官方插件注册，改为 CI 注入的自包含 `android-patch/QrScannerPlugin.kt`（CameraX 1.5.1 + ZXing core 3.5.3，纯 Java/Kotlin）；Rust 新增 `qr_scanner.rs` 与 `scan_qr` 命令，原生插件内部处理相机权限、全屏预览 + 取消按钮、Y 平面亮度下采样与旋转、ZXing QR 解码（约 80ms 节流），所有错误/取消/权限拒绝均以 `invoke.reject` 返回中文提示。
  - **GitHub Actions**：Windows `cargo test --lib` **62 项全部通过**（新增扫码错误映射单测）；NSIS / MSI / portable 构建成功。Android 任务成功编译 Rust 与 `UpdaterPlugin.kt` / `QrScannerPlugin.kt`，签名（v2 + v3）、16 KB 对齐与校验通过。用 `androguard` 解析实际 APK：`package com.songxwn.cosrelight`、`versionName 0.4.1`、`versionCode 4001`、`minSdk 24`、`targetSdk 37`，仅 `arm64-v8a`；权限仅为 `CAMERA`、`INTERNET`、`REQUEST_INSTALL_PACKAGES` 与 AndroidX 签名级内部权限（已无 `VIBRATE`、`ACCESS_NETWORK_STATE`，**仍无任何短信 / 联系人 / 存储 / 定位权限**）；`android.hardware.camera.any` 标记为 `required=false`；DEX 中确认存在 `QrScannerPlugin` 与 `UpdaterPlugin`，且不再包含 `barcodescanner` / `mlkit` 插件；原生库为 `libcosrelight_lib.so` 与 CameraX 自带的 `libimage_processing_util_jni.so` / `libsurface_util_jni.so`。
  - **浏览器 mock 回归 9 项全部通过**（Android 390×844 触摸视口，替换后的 `scan_qr` 单命令链路）：版本 `v0.4.1`；无旧 `plugin:barcode-scanner` 调用残留；相机权限被拒时提示「需要相机权限」并重新打开设置页；权限为 `prompt` 时授权后扫码导入成功（平台 / 模型 / Key / 导出偏好生效）；取消扫码提示「已取消扫码」并回到设置；不相关二维码友好报错并回到设置；设置文案注明「无需 Google 服务」；无横向溢出与运行时报错。
  - **边界**：没有实体 Android 设备/模拟器，新的 CameraX + ZXing 扫码插件仅通过 CI 编译、APK 结构/权限校验与 mock 流程验证，尚未在真机上实扫；如仍有异常，请提供手机型号、Android 版本与 `adb logcat` 崩溃堆栈以便继续定位。
- **v0.4.0 参考图 / GitHub 更新 / 扫码导入配置验证**：
  - **GitHub Actions（Windows + Android）**：Windows 任务 `cargo test --lib` **61 项全部通过**，NSIS / MSI / portable 构建成功；Android 任务成功编译 Rust 与注入的 `UpdaterPlugin.kt`，APK 签名（v2 + v3）、16 KB 对齐与校验通过。用 `androguard` 解析实际 APK：`package com.songxwn.cosrelight`、`versionName 0.4.0`、`versionCode 4000`、`minSdk 24`、`targetSdk 37`，仅 `arm64-v8a`；权限为 `INTERNET`、`REQUEST_INSTALL_PACKAGES`、`CAMERA`、`VIBRATE`、`ACCESS_NETWORK_STATE` 与 AndroidX 签名级内部权限，**无任何短信 / 联系人 / 存储 / 定位权限**；DEX 中确认存在 `com.songxwn.cosrelight.UpdaterPlugin` 与 `BarcodeScannerPlugin`。
  - **浏览器 mock 回归 40 项全部通过**（桌面 1440×920 + 移动 390×844 触摸视口）：参考图添加 / 卡片 / 同步全部 / 关闭同步后仅移除当前照片 / 重新开启同步全部复制 / 精修日志与请求记录；更新按钮手动检查「已是最新」、模拟新版本弹窗、下载进度、Windows 重启流程与 Android 安装器流程；设置中检查更新、桌面生成二维码弹窗（含明文 Key 警告、重试、关闭清除）；Android 扫码权限拒绝、扫码导入配置、导出偏好与 Key 状态生效、不相关二维码拒绝并返回设置、取消扫码；全程无运行时报错与横向溢出。
  - **真实 WebView2 构建产物 48 项全部通过**（Windows 便携版 exe + 本地 mock New API 8790 / 本地 mock 百炼 8791，不调用真实计费渠道；测试前备份并清空测试 appdata 与凭据，结束后按 SHA-256 与凭据 blob 原样恢复）：
    - **New API Images + 参考图**：后端收到两张 JPEG——`image[]`（`cosplay.jpg` 原片 `1024×1536`，由 1600×2400 fit 到长边 1536）与 `image[]`（`reference.jpg` 参考图 `1024×1536`，未随原片裁切）；提示词 3830 字符，含 `REFERENCE IMAGE (style reference, Image 2)`、`STYLE REFERENCE ONLY` 与用户补充要求，且位于 `PROTECTION CONTRACT` 之前；`promptUsed` 与 `versions[].referenceName=ref.jpg` 落盘；成片文件存在。
    - **New API Chat + 参考图**：`/v1/chat/completions` 的 `content` 为 `[text, image_url 原片, image_url 参考图]`，两个 data URL 解码均为 `1024×1536`。
    - **自动回退与兼容重试**：多图网关连续拒绝 `image[]` 双图后，请求序列为 `images/edits → images/edits → chat/completions`，回退后的 Chat 仍携带原片 + 参考图；仅拒绝 `image[]` 字段的网关首次 `image[]×2` 被拒后以 `image + image[]` 重试成功且不触发 Chat。
    - **阿里云百炼 + 参考图**：单次 POST，`content` 依次为原片 JPEG、参考图 JPEG、中文提示词（540 字符，含「【参考图说明】」「图1 是待修原片」「图2 是风格参考图」「只参考图2 的色调」「不要输出两个人」）；`model=qwen-image-3.0`、`parameters.n=1`、`size=1024*1536`、`prompt_extend=false`、`watermark=false`；结果 URL 下载请求不带 `Authorization`；两个平台 Key 分别存入 `CosRelight.newapi` / `CosRelight.bailian`。
    - **失败与恢复**：删除参考图文件后精修返回「参考图文件不存在，请移除参考图或重新选择」；重新附加参考图后恢复成功。
    - **配置二维码**：`generate_config_qr` 返回 SVG data URL；真实 WebView2 中把 SVG 绘到 canvas 后用 OpenCV `QRCodeDetector` **成功解码**，payload 257 字节，包含 `app=cosrelight`、`v=1`、当前平台、两套 Base URL / 模型、两枚 Key 与全部导出偏好；`import_config_from_qr` 导入后平台 / 偏好切换、两枚新 Key 写入凭据管理器、`outputDir` 保持本地值、空 Key 不清除已有 Key、无关 / 错误 app / 缺地址二维码均返回友好错误；导入配置后重启，参考图、候选、缩略图与导入设置全部保留，重启后再次精修仍发送原片 + 参考图并使用导入的新 Key。
    - **更新检查**：真实应用调用 `check_github_update` 成功读取公开最新 Release（发布前为 v0.3.1），返回 `currentVersion=0.4.0`、`hasUpdate=false`；发布 v0.4.0 后自动检查应返回最新版本为 0.4.0 且无更新。
    - **日志隐私**：交互日志包含参考图、双图上传、回退与重试等记录，全程不含 `sk-` 测试 Key、`127.0.0.1`、`localhost`、`8790/8791`；`config.json` 与 `library.json` 不含明文 Key，`library.json` 不含预览 data URL；`referenceThumb` 在启动时由磁盘重新附加。
  - **Windows 自更新助手实测**：以测试用父进程 PID 调用 `cosrelight.exe --apply-update <CosRelight_0.4.0_x64-setup.exe> <pid> <relaunch>`，助手等待父进程退出后静默运行 NSIS 安装（`/S`），将本机已安装版本从 `0.3.1` 升级为 `0.4.0`、删除临时安装包并自动重新启动应用，助手退出码 0；注册表卸载项显示 `CosRelight 0.4.0`。
  - **边界**：发布 v0.4.0 时暂无更新版本可供点击验证完整下载链路（该链路的真实测试见上方 v0.4.2 记录）；下载、SHA-256 校验、资产选择由 Rust 单元测试覆盖，UI 进度与 Android 安装流程由浏览器 mock 覆盖。Android 的相机扫码（CameraX + ZXing）与系统 APK 安装器已编译进 v0.4.1/v0.4.2 APK，但仍未在实体设备上实扫验证。
- **v0.3.1 Android 设置页返回修复验证**：
  - 移动视口（390×844 与 360×640，触摸）**18 项回归检查全部通过**：设置弹层底边位于底部导航之上（弹层 776 px < 导航顶 779 px），底部导航保持最上层可点；点「修图台 / 作品库 / 指南」Tab 或再次点「设置」可关闭设置并切换页面；修改后校验通过的设置会随导航离开自动保存，校验失败（切到百炼未填 Key）的草稿在通过底部导航或系统返回离开时会提示并放弃，不阻塞返回；`history.back()` 系统返回可关闭设置与确认弹窗且页面不跳转；弹层关闭后 History 哨兵正确清理（反复开关不增长历史）；360×640 短屏下 X、关闭按钮、底部导航均在可视区且可点。
  - 权限核对：用 `androguard` 解析发布 APK 的二进制 `AndroidManifest.xml`，权限仅为 `android.permission.INTERNET` 与 AndroidX 签名级 `com.songxwn.cosrelight.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`；无 `SEND_SMS` / `READ_SMS` / `RECEIVE_SMS` 或任何短信相关组件。
- **GitHub Actions（v0.3.0，Windows + Android）**：
  - Windows 任务：`cargo test --lib` 全部通过（含新增的配置双平台 / 分平台 Key 回退、百炼请求载荷 / 多图响应 / 错误解析、百炼中文提示词预算、拉近人物 85% 裁切锚点、候选缩略图落盘与剥离等测试），NSIS / MSI / portable 构建成功。
  - Android 任务：`tauri android build --apk --target aarch64` 成功；APK 约 18 MB，`package com.songxwn.cosrelight`、`versionName 0.3.0`、`versionCode 3000`、`targetSdkVersion 37`，仅包含 `lib/arm64-v8a/libcosrelight_lib.so`；`zipalign -P 16` 对齐检查通过，`apksigner verify` 确认 **APK Signature Scheme v2 + v3** 均验证通过并使用仓库固定签名密钥。
- **v0.3.0 浏览器交互与移动视口验证（`ui/mock.js` + Microsoft Edge）**：
  - **桌面 31 项检查全部通过**：版本 `v0.3.0`；默认输出 2 张、拉近人物默认关闭；开启拉近后出现「已开启」提示与裁切重心；模拟精修产出 2 张候选并可切换候选 2（角标、元数据、after 预览与 mock 状态同步）；设置切换到百炼后的默认地址 / 模型 / 端点预览 / Key 状态、无 Key 拦截、测试连接、加载百炼模型、快捷项选择、关闭自动保存；切回 New API 保留其 URL / 模型 / 已保存 Key；未保存的百炼草稿在切换平台往返后保留；百炼平台下输出 3 张候选并出现百炼端点日志；全程无运行时报错。
  - **移动视口（390×844，DPR 2，触摸）全部通过**：无横向溢出；左侧导航变为底部固定导航（位于视口底部，高约 65 px），顶栏吸顶；查看器宽 370 px、高约 388 px；设置弹窗宽 390 px 且位于底部导航上方；作品库、指南、日志抽屉、候选条与设置页截图人工检查正常，无运行时报错。该检查用于验证 Android 响应式 CSS / 交互，不等同于实体 Android WebView 运行。
- **v0.3.0 真实 WebView2 构建产物 64 项全部通过**（Windows 便携版 exe + 本地 mock New API 8790 + 本地 mock 百炼 8791，不调用真实计费渠道）：
  - **New API + 拉近人物 + 2 张候选**：1600×2400 测试竖图，开启「拉近人物」、输出 2 张；逐张核对 mock 收到 2 次 `POST /v1/images/edits`，均携带 `Bearer sk-newapi-e2e`、`model=gpt-image-1`、`size=1024x1536`，提示词含 `SUBJECT SCALE (mandatory)` 与 `pre-cropped about 15% closer`；上传 JPEG 解码尺寸均为 `1024×1536`（1600×2400 → 85% 裁切 1360×2040 → fit 1536）；导出 2 个不同文件 `..._1.jpg` / `..._2.jpg`（1024×1536）；候选条 2 张，默认选 1，点击候选 2 后 `selectedCandidate` 变为 1、`outputPath` 切到 `_2.jpg`，after 预览亮度从候选 1 切换为候选 2 的视觉特征；`config.json` 无明文 Key，Windows 凭据管理器仅写入 `CosRelight.newapi` 测试 Key。
  - **阿里云百炼 + 3 张候选**：设置切换到百炼，无 Key 时测试连接被拦截；填写 Key 后测试连接成功（6 个模型）、加载百炼图像模型、选择 `qwen-image-3.0` 并保存；`config.json` 保留 New API 配置并写入 `provider=bailian`、`bailianBaseUrl`、`bailianModel`，两个平台 Key 分别保存在 `CosRelight.newapi` / `CosRelight.bailian`。
  - 第二张 1600×2400 测试图关闭拉近、输出 3 张：mock 收到 1 次 `POST /api/v1/services/aigc/multimodal-generation/generation`，`Authorization: Bearer sk-bailian-e2e`、`model=qwen-image-3.0`、`parameters.n=3`、`size=1024*1536`、`prompt_extend=false`、`watermark=false`；`input.messages[0].content` 为 `[image(data:image/jpeg;base64,…), text]`，上传 JPEG 为 `1024×1536`；中文精简提示词 327 字符，含方案描述与「【构图】」，不含英文拉近指令；mock 一次返回 3 个图片 URL，后端全部下载并导出 3 个不同文件 `..._1.jpg` / `_2.jpg` / `_3.jpg`（1024×1536）；点击候选 3 后 `selectedCandidate=2`、`outputPath` 切到 `_3.jpg`，after 预览亮度与候选 3 一致；交互日志与日志抽屉含百炼端点路径、`成片候选 3/3 已保存`，且全程不含 `127.0.0.1`、服务地址或任何测试 Key。
  - **百炼 `n>1` 兼容回退**：将模型改为 `qwen-image-single-test`、对第一张图输出 2 张候选：mock 记录请求 `n` 依次为 `2`（返回 `InvalidParameter: n must be 1`）、`1`、`1`，后端日志记录「百炼多图参数 n 被拒绝，改为逐张生成候选成片」并成功返回 2 张候选，证明老模型也能按设置的张数补齐。
  - **真实进程重启验证 20 项全部通过**：关闭并重新启动 exe 后，两张照片、完成状态、当前平台百炼、两份连接配置与两枚凭据均在；`library.json` 保留第一张 2 个候选（选中 1、拉近人物开启）与第二张 3 个候选（选中 3、拉近关闭）；候选条 3 张缩略图全部正常加载，候选 3 的 after 预览与落盘成片视觉一致；重启后点选候选 1 仍会更新 `selectedCandidate`、`outputPath`、预览并落盘；切换回 New API 仍读取到各自的 Base URL / 模型 / 已保存 Key，百炼与 New API 测试连接都成功（百炼测试模型不在列表时显示警告而非错误）；放弃切换后当前平台仍为百炼，日志仍无地址与密钥。
  - **说明**：真实 WebView2 验证使用 Windows 构建产物；Android APK 的构建 / 签名 / 结构校验在 CI 完成，未在实体 Android 设备上运行。
- **v0.2.0 相机 RAW 输入验证**（真实构建产物 + 本地 mock 网关，不调用任何真实计费渠道；测试用 RAW 来自 raw.pixls.us 的公开 CC0 样张，不随仓库分发）：
  - **浏览器交互检查 9 项全部通过**：版本 `v0.2.0`、空队列工具栏 / 拖放遮罩 / 使用指南的 RAW 文案、设置中「RAW 显影结果」上传说明、设置关闭自动保存回归、浏览器模拟导入回归，且无运行时报错。
  - **真实 WebView2 构建产物 37 项全部通过**：全新测试配置下依次导入 `IMG_1707.CR2`（Canon 350D，3456×2304）、`DSC_5155.NEF`（Nikon D50，3008×2000）、`_DSC0258.ARW`（Sony A100，3880×2600）、`E_1__C106743_gredos.ORF`（Olympus E-1，2560×1920）与 `P1080763.dng`（Panasonic LX1，3840×2160），5 次完整显影 + 预览生成合计 **2.39 秒**，全部成功；原样工作副本与源 RAW 的 SHA-256 完全一致。
  - 损坏的 `broken.CR2`、改名为 `.ARW` 的 WebP 与 `notes.txt` 三项均被逐张拒绝并返回可读中文错误，应用保持运行；五张 RAW 的 1600 px 对比图与 480 px 缩略图均为有效 JPEG、长边精确符合预览档位、非黑图且比例与解码尺寸一致。
  - 重新加载 WebView 后 5 张 RAW 从队列恢复，首张 `IMG_1707.CR2` 自动选中并显示解码像素尺寸；关闭「同步全部」后把 `DSC_5155.NEF` 设为 **4:5**，批量精修 5 张全部完成（约 **6.42 秒**，本地 mock 每张 0.25 秒延迟），主屏 HUD 正常出现并收起。
  - mock 网关逐张核对真实请求：5 次 `POST /v1/images/edits` 均携带保存的测试 Key、`model=gpt-image-1` 与完整提示词；`size` 依次为 `1536x1024`、`1024x1536`（NEF 4:5）、`1536x1024`、`1536x1024`、`1536x1024`；上传 JPEG 解码尺寸依次为 `1536×1024`、`1229×1536`（NEF 4:5 裁切）、`1536×1029`、`1536×1152`、`1536×864`，均为非空 RGB JPEG。
  - 5 张成片全部写入测试成片目录：`1536×1024`、NEF `819×1024`、ORF `1365×1024`、DNG `1536×864` 等，与同裁剪逻辑一致；after 预览尺寸对应正确；逐个点击队列中的 5 张 RAW 都能加载原图 / 成片预览；交互日志记录每张 RAW 的解码像素尺寸，且全程不含 API 地址、`127.0.0.1` 或测试 Key。
  - **真实进程重启验证 15 项全部通过**：关闭并重新启动便携版 exe 后，5 张 RAW 均为已完成状态、4:5 选项与成片尺寸保留；启动前删除 ARW 的两份 before 预览，重启后点选 ARW 即从应用数据目录中的 RAW 工作副本重新显影，恢复 `1600×1072` 对比图与 `480×322` 缩略图并正常显示；NEF 切到「成片」视图正常；设置窗口 Base URL / 模型 / 成片目录保留、API Key 显示「已保存」且输入框留空，测试连接成功从 Windows 凭据管理器取回 Key。
  - **RAW 方向元数据验证通过**：把测试 DNG 的 IFD0 `Orientation` 从 1 改为 6 后导入，识别尺寸由 3840×2160 正确旋转为 **2160×3840**，预览为 `900×1600` 竖幅并人工确认画面方向正确。
- **v0.1.3 设置保存验证**：
  - 浏览器交互自动化 23 项全部通过：关闭按钮 / `X` / `Esc` / 遮罩自动保存、回车保存、非法输入阻止关闭并保留草稿、放弃更改、Key 未保存 / 已保存 / 将保存 / 将替换 / 将清除状态、单独清除 Key、清除并替换新 Key、重开弹窗字段回显与 Key 留空说明。
  - 真实 WebView2 构建产物 24 项全部通过（本地 mock 网关记录实际 `Authorization` 头）：首次填写后点「关闭」即写入 `config.json` 与 Windows 凭据管理器，且 `config.json` 不含明文 Key；重开弹窗 Base URL / 模型回显、Key 显示「已保存」且输入框留空；测试连接实际发送 `Bearer sk-first-key-111`；空 Base URL 关闭被阻止且可「放弃更改」；模型输入框回车保存；清除旧 Key + 输入新 Key 后实际发送 `Bearer sk-replacement-222`（修复前会被忽略）；单独清除 Key 后凭据被移除、顶部变为「未配置」；重新输入 Key 后回车保存并实际发送 `Bearer sk-final-key-333`；`Esc` 自动保存超时设置。
  - **真实进程重启验证 5 项全部通过**：关闭并重新启动 exe 后，顶部仍显示「New API 已配置」且不显示地址，设置弹窗中 Base URL / 模型 / 超时 420 秒均保留，Key 状态为「已保存」，测试连接从 Windows 凭据管理器取回 Key 并实际发送 `Bearer sk-final-key-333`。
- **v0.1.2 主屏 HUD 验证**（真实 WebView2 构建产物 + 浏览器交互自动化）：
  - 开始精修后主屏立即出现 `.processing-hud`，日志无需打开抽屉即可在画面内滚动；侧边日志抽屉保持关闭；
  - 四阶段轨道按 `开始/提示词 → 请求 → 响应/整理 → 保存/完成` 实时点亮，计时、照片/高P 方向/`SEQ 01 / 04` 批次徽标、阶段说明与行数同步更新；
  - 18 个粒子、扫描光束、横向激光、四角霓虹与旋转能量核心等特效正常渲染；日志行带时间、阶段徽标、主消息与详情，并随事件实时追加；
  - HUD「展开日志」可在精修中同时打开完整日志抽屉；「停止」可立即中止并恢复主界面；精修结束后 HUD 自动收起并回到成片对比；
  - 1200×760 小窗口下 HUD 控制台、阶段轨道与标题不重叠、不溢出；真实 WebView2 构建产物 + 本地 mock 网关（1.6s 模拟生成延迟）中 29 项 HUD / 日志 / 取消 / 持久化检查全部通过。
- **v0.1.0 真实桌面端到端验证**（构建出的便携版 exe 在 Windows 11 WebView2 中运行，连接本地 mock New API，不调用任何真实计费渠道）：配置测试/模型拉取、凭据库、EXIF 方向、4:5 同裁剪导出、Images URL 返回、Chat Markdown 返回、自动回退、`size`/`modalities` 重试、批量、失败重试、取消在途请求（约 0.3s）、重启持久化。
- **v0.1.1 真实桌面端到端验证**（同样使用构建产物 + 本地 mock 网关）：
  - 全新启动：主界面只显示「New API 未配置」；配置后只显示「New API 已配置」，主界面 / 使用指南中均不出现已配置的 API 地址、示例域名或 API Key；`config.json` 不含 Key，Windows 凭据管理器可读到 `CosRelight.newapi`。
  - 高P CG 方向（默认）：日志实时流式出现（开始 / 提示词 / 请求 / 响应 / 整理 / 保存 / 完成），模型实际收到的提示词包含 `CINEMATIC CG STYLE TRANSFER`、`High-P v8`、`STYLE-TRANSFER CONTRACT`、用户中文原始要求（保留脸型轮廓、五官相对位置与比例、眼眉走向、痣与特征点、发型发色、姿态/表情/视线/服装/背景不变、双眼皮与成束睫毛、次表面散射、85mm 浅景深等），不含无底线或普通保真契约。
  - 高P 无底线方向：切换后卡片、日志与请求提示词同步切换为 `NO-HOLDS-BARRED UNLIMITED BEAUTY` / `UNLIMITED BEAUTY CONTRACT` / 中文无底线要求，不再包含 CG 契约或普通保真契约。
  - 交互日志：实时事件推送、Images 协议自动回退的「回退」日志、`size` 被拒后的「重试 + 不带 size 重试请求」日志、失败错误详情、取消「已停止」日志；`interaction.log.jsonl` 落盘，重启后恢复 42 条历史；「当前照片」筛选生效；「清空日志」同时清空抽屉与后端文件；全程日志与落盘文件均不含 API 地址、`http(s)://` 或 `sk-` 密钥。
  - 真实请求侧：CG 提示词 4593 字符、无底线提示词 3915 字符均由 mock 网关核对；Images 回退 Chat、size 重试、慢请求取消（0.36s 中止且无成片）均通过。
  - 说明：验证脚本最后一处断言把回退场景的提示词误期望为 CG 契约（该场景实际处于已切换的无底线方向），网关日志确认请求顺序为 Images 404 → Chat 200；其余 48 项断言全部通过。

> 以上验证基于本地 mock 网关，用于确认隐私、提示词、日志与协议流程；不同真实 New API 渠道/模型的实际出图效果与限额需以你的环境为准。高P 的 CG 电影感提示词已按参考效果与文字要求写入，但实际画面质量取决于所选图像模型对长提示词的遵循能力，建议先用 1–2 张试跑。

### 可选的本地开发

```powershell
# 仅预览界面（不调用真实计费平台，使用 ui/mock.js 与 docs/demo 示例图）
python -m http.server 8765 --bind 127.0.0.1
# 打开 http://127.0.0.1:8765/ui/index.html
# 手机布局：浏览器开发者工具切到 390×844 触摸视口

# 真实桌面开发（需要 Rust stable + Tauri CLI 2 + WebView2）
cd src-tauri
cargo test --lib
tauri dev

# Android 本地开发（需要 Android Studio SDK / NDK 27 与 aarch64-linux-android 目标）
cd src-tauri
tauri android init --ci
tauri android dev
```

`ui/` 是纯静态 HTML / CSS / JS，没有前端构建步骤；`withGlobalTauri` 已开启，前端通过 `window.__TAURI__.core.invoke` 调用 Rust 命令。`src-tauri/gen/android` 与签名密钥不提交到仓库，由 CI 按 `tauri.conf.json` 与仓库 Secrets 生成。

---

## 项目结构

```text
cosrelight/
├─ .github/workflows/build-windows.yml   # Windows x64 + Android ARM64 测试、打包、上传与 Release
├─ docs/
│  ├─ demo/                              # 浏览器预览用示例图（不打包进安装程序）
│  ├─ screenshots/                       # README 与文档截图
│  └─ icon.png
├─ scripts/make_icons.py                 # 应用图标生成脚本（Pillow + numpy）
├─ android-patch/
│  ├─ UpdaterPlugin.kt                   # CI 注入：安装 APK / 打开链接原生插件
│  └─ QrScannerPlugin.kt                 # CI 注入：CameraX + ZXing 扫码（无 Google 服务依赖）
├─ src-tauri/
│  ├─ Cargo.toml
│  ├─ tauri.conf.json                    # 窗口、bundle（NSIS/MSI）、图标
│  ├─ capabilities/default.json          # 桌面端默认权限
│  ├─ icons/
│  └─ src/
│     ├─ main.rs / lib.rs                # 入口（含 --apply-update 助手）、AppState、命令与插件注册
│     ├─ commands.rs                     # 导入、队列、选项、参考图、精修、候选切换、二维码、更新、扫码等命令
│     ├─ newapi.rs                       # New API Images / Chat / Models、参考图双图上传与回退、逐张候选
│     ├─ bailian.rs                      # 阿里云百炼多模态生成、参考图多图、多候选、模型探测与解析
│     ├─ presets.rs                      # 四套方案、高P 双方向、参考图说明段、百炼中文精简提示词
│     ├─ updater.rs                      # GitHub Release 检查、版本比较、资产选择、SHA-256、下载与 Windows 助手
│     ├─ config_qr.rs                    # 配置二维码载荷序列化、SVG 生成、校验与导入
│     ├─ qr_scanner.rs                   # Android 扫码插件桥接（run_mobile_plugin_async + 错误映射）
│     ├─ logging.rs                      # 交互日志脱敏、持久化、轮转与 Tauri 事件推送
│     ├─ image_ops.rs                    # EXIF 方向、裁切、拉近人物、缩放、编码、预览、Base64
│     ├─ raw_ops.rs                      # 相机 RAW 扩展名、rawler 显影、统一导入解码
│     ├─ config.rs                       # 双平台配置、Base URL 规范化、分平台凭据存储与指定平台写入
│     ├─ library.rs                      # 队列持久化、候选 / 参考图缩略图与预览文件管理
│     └─ models.rs                       # DTO 与数据结构（含 PhotoCandidate、参考图字段、LogEntry）
└─ ui/
   ├─ index.html / styles.css / app.js   # Windows 与移动端响应式界面（无构建步骤）
   ├─ mock.js                            # 仅浏览器预览模式使用的模拟后端（双平台、参考图、更新、扫码导入）
   └─ favicon.svg
```

### 关键实现说明

- **Rust 后端命令**：`get_bootstrap`、`save_settings`、`test_connection`、`list_models`、`pick_images`、`pick_reference_image`、`pick_output_dir`、`import_images`、`update_photo_options`、`set_photo_reference`、`clear_photo_reference`、`copy_reference`、`remove_photo`、`clear_library`、`get_photo_preview`、`begin_batch`、`cancel_batch`、`retouch_photo`、`select_candidate`、`open_output_dir`、`open_file_location`、`clear_logs`、`check_github_update`、`download_and_install_update`、`open_update_page`、`generate_config_qr`、`import_config_from_qr`、`scan_qr`。
- **精修流水线**（`commands::run_retouch`）：
  1. 读取工作副本（普通图片解码 / 相机 RAW 显影）并按方向元数据摆正；
  2. 按所选画幅先裁切（非原幅）得到同裁剪基准；若开启「拉近人物」，再以裁切重心为纵向锚点裁出约 85% 窗口并放大约 18%；
  3. 压缩上传副本为高质量 JPEG（百炼自动确保 ≤10 MB）；若照片附加了参考图，再读取 `references/` 中的规范 JPEG、按上传长边压缩为第二张图（不参与原片裁切）；
  4. 编译提示词：New API 使用 `presets::build_prompt_with_reference`（高P 双契约、拉近人物追加 `SUBJECT SCALE`、有参考图追加 `REFERENCE IMAGE (style reference, Image 2)` 且放在契约之前）；百炼使用 `presets::build_bailian_prompt` 追加「【参考图说明】」并保持 1500 字符预算；
  5. 按 `cfg.provider` 分派：`newapi::generate_retouch_candidates` 按候选逐张请求（Images 带参考图时 `image[]` → `image + image[]` 兼容重试，Chat 使用双 `image_url`，自动推荐下回退），`bailian::generate_retouch_candidates` 一次请求 `n=输出张数` 并在 `n` 被拒或数量不足时逐张补齐；协议层在关键点发出 `TraceEvent`，`logging::emit` 脱敏、落盘并通过 `cosrelight-log` 推送给前端；
  6. 轮询取消标记，可中止在途请求（取消时本轮候选全部丢弃，照片恢复待修）；
  7. 对每张返回图片回裁到目标比例、按导出尺寸缩放并另存为候选成片（`_1`、`_2`…），记录保存/候选日志；
  8. 写入 `candidates` 列表与 `versions` 历史（含 `referenceName`），默认选中候选 1；生成候选缩略图并刷新同裁剪「原图 / 成片」预览；
  9. `select_candidate` 根据点选结果重新生成 after 预览与缩略图，更新 `selectedCandidate`、`outputPath`、尺寸并落盘。
- **参考图存储**：`set_photo_reference` 将选中图片解码、摆正、限制长边 2048 并编码为 JPEG 存入 `references/{uuid}.jpg`，生成 `previews/reference_{stem}_thumb.jpg`；同步多张照片共享同一 blob，`gc_reference_files` 只清理不再被任何照片引用的 blob 与缩略图。
- **自更新与扫码**：`updater.rs` 用 `reqwest` 读取 GitHub API、`sha2` 校验 `digest`；`config_qr.rs` 用 `qrcode` 生成配置二维码；Windows 下载 NSIS 安装包后由 `lib.rs::run_update_helper`（`main.rs` 拦截 `--apply-update`）等待父进程退出、执行 `/S` 安装并重新启动；Android 通过注入的 `UpdaterPlugin` 使用 `FileProvider` 打开系统安装器，通过注入的 `QrScannerPlugin`（CameraX + ZXing，无 Google 服务依赖）提供相机预览与 QR 解码；`qr_scanner.rs` 用 `run_mobile_plugin_async("scanQr")` 调用并把取消 / 权限 / 相机错误映射为中文提示。
- **双平台与凭据**：`config.rs` 保存 `provider`、两套 Base URL / 模型与分平台 fallback；Windows 下 `keyring` 仅在 release 构建写入 `CosRelight.newapi` / `CosRelight.bailian`（单元测试使用内存 fallback，不触碰真实凭据），Android/Linux 直接使用应用私有配置 fallback；`store_api_key_for` 供二维码导入按平台分别写入。
- **RAW 输入**：`raw_ops.rs` 提供 `RAW_EXTENSIONS`、`is_raw_image`、`picker_extensions` 与 `decode_raw_to_image`；`import_one`、`ensure_before_preview`、`run_retouch` 统一通过 `load_input_normalized` 取图，普通图片走 `image` + EXIF，相机 RAW 走 `rawler`（白平衡、去马赛克、色彩校准、sRGB、方向元数据）。Windows 的 `pick_images` 使用 `rfd` 文件对话框并共用同一扩展名列表；Android 使用 `tauri-plugin-android-fs` 选择并复制内容 URI 到 `picked/` 缓存。
- **候选缩略图**：`library.rs` 管理 `{id}_cand_{i}_thumb.jpg`；候选 `thumb` 是瞬时 data URL，写入 `library.json` 前会被剥离，`get_bootstrap` 与 `select_candidate` 时重新附加。
- **Android 入口**：`lib.rs` 按 `cfg(target_os = "android")` 注册 `tauri-plugin-android-fs`、自更新的 `cos-updater` 插件与扫码的 `cos-qr` 插件；`AppState::new` 在 Android 上使用应用专属外部 `Pictures/CosRelight` 作为默认成片目录，并在启动时清理中断导入遗留的 `picked/` 缓存。
- **日志事件**：`cosrelight-log` 由 Tauri `Emitter` 广播；前端 `window.__TAURI__.event.listen` 接收并实时插入抽屉；浏览器预览模式由 `ui/mock.js` 的 `onLog` 回调模拟同一结构。
- **隐私脱敏**：`logging::sanitize_log_text` 在写入/广播前把 URL 与 `sk-` 令牌替换为占位符；前端 `redactLogText` 再次处理历史日志与复制文本；`reqwest` 原始错误不再拼入用户可见消息。
- **取消**：前端「停止」调用 `cancel_batch` 设置原子标记；Rust 侧在发送请求时使用 `tokio::select!` 轮询标记（约 120ms），命中后立即丢弃在途请求并返回取消标记；当前照片恢复为待修，批量循环停止。
- **重试**：Images 协议仅在错误明确指向 `size` 参数时去掉 `size` 重试；Chat 协议仅在 400/422 时去掉 `modalities` 重试；百炼仅在 `n>1` 被 400/422 参数错误拒绝时改为逐张 `n=1` 请求；跨协议回退只发生在 New API 协议/端点不匹配类错误。
- **预览数据**：Rust 生成 1600px（对比大图）与 480px（缩略图）两档 JPEG，以 data URL 返回 WebView；候选条使用 480px 候选缩略图；避免给 WebView 授予任意文件系统访问权限（未启用 asset protocol）。

---

## 设计说明与参考

- 方法论与方案结构参考了 **[yeliannaa/natural-shaping](https://github.com/yeliannaa/natural-shaping)**：
  - 新图精修先明确目标、保护点与避免项；
  - 自然档与高 P 档分开，保留本人神态、眼型、嘴角与真实肤质；
  - 妆造、服装、道具、手部握点与遮挡关系优先保护；
  - 用同裁剪的修前 / 修后对照做验收，而不是重新配准。
- 本项目是独立的跨平台软件实现（Windows x64 / Android ARM64），与参考项目无隶属关系，也不包含其 Codex Skill、PhotoCraft 或 Photoshop 脚本；提示词、协议适配、图像处理、Android 适配与 UI 均为本仓库原创实现。
- 演示素材来源与版权说明见 [docs/demo/README.md](docs/demo/README.md)。

## 隐私、费用与边界

- 主界面只显示当前平台的配置状态（「New API 已配置 / 未配置」或「百炼 已配置 / 未配置」），不显示服务地址；地址只在「设置」弹窗中可见。交互日志、复制的日志文本、错误提示与本机 `interaction.log.jsonl` 都会脱敏 URL 与 `sk-` 密钥。
- 只有在你点击精修或测试连接后，才会向**你在设置中配置的平台服务**（New API 网关或阿里云百炼）发出请求；请确认你有权上传该照片，并了解该服务的日志与数据政策。
- 模型调用费用由你的 New API 令牌与上游渠道，或你的阿里云百炼账号结算；按成功生成的图片张数计费。默认输出 2 张候选、调高输出张数、开启拉近人物或附加参考图都会增加耗时与相应费用。CosRelight 不代管 Key，也不收取费用。
- 参考图会随原片一起发送给你配置的平台服务；请只使用你有权使用的参考图片，并了解「参考图只迁移风格」依赖模型遵循指令，交付前仍需核对人物身份与服装道具。
- 检查更新只访问公开的 GitHub Release API；配置二维码包含 API Key 明文，仅在你手动点击生成时出现，关闭弹窗即清除且不写入日志，请勿截图或分享。自动更新下载的安装包会按 GitHub 公布的 SHA-256 校验；Windows 安装包未做商业代码签名。
- 不同图像模型对五官、手部、服装纹样与文字的保真度不同。**AI 结果仍可能重绘细节**，交付前请按界面指南逐项复核；建议首次使用先拿 1–2 张试跑。
- CosRelight 不提供也不内置任何图像模型，不绕过任何服务条款。

## License

本项目代码以 [MIT](LICENSE) 许可发布 © 2026 Songxwn。第三方依赖保留各自许可；相机 RAW 显影使用 [rawler](https://crates.io/crates/rawler)（LGPL-2.1），其版权与许可归原作者所有。
