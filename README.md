# CosRelight 漫修

**为漫展与 Cosplay 照片打造的 Windows AI 自动修图工作台** —— Rust + Tauri 2 + 外部图像大模型（New API）。

[![Build Windows x64](https://github.com/Songxwn/cosrelight/actions/workflows/build-windows.yml/badge.svg)](https://github.com/Songxwn/cosrelight/actions/workflows/build-windows.yml)
[![Latest Release](https://img.shields.io/github/v/release/Songxwn/cosrelight?color=ff6fae)](https://github.com/Songxwn/cosrelight/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-8f8cff.svg)](LICENSE)

> **下载：** [最新 GitHub Release](https://github.com/Songxwn/cosrelight/releases/latest) —— 提供 NSIS 安装包（`*-setup.exe`，推荐）、MSI 安装包与免安装便携版 `portable.exe`，均为 `x86_64` Windows。

![CosRelight 修图台](docs/screenshots/studio.png)

CosRelight 参考了开源项目 [yeliannaa/natural-shaping](https://github.com/yeliannaa/natural-shaping) 的 Cosplay 修图方法论：**先定本轮目标与保护点，再做自然精修或高 P，最后用同裁剪对照验收**。它把「审片 → 方案 → 精修 → 验收」做成了可批量执行的桌面流水线，通过 **New API** 接入你自己的外部图像大模型（GPT Image、Gemini 图像模型、Qwen-Image-Edit、SeedEdit、Flux Kontext 等，取决于你的 New API 渠道）。

高P 提供两种方向：**CG 电影感（默认）** 以参考照片中人物的脸为身份依据，把原片转成写实三维 CG 动画电影剧照——通透瓷肌、大眼双眼皮与成束睫毛、略挺鼻梁、清晰水光唇、PBR 次表面散射皮肤、分束发光发丝、85mm 浅景深；**无底线美颜** 则按摄影师明确授权，放开脸型与身材比例进行极致重塑。界面右上角「日志」实时显示与大模型的交互过程；主界面不展示你的 API 地址。

---

## 为什么是 CosRelight

漫展返图最难的不是「让照片变好看」，而是**批量、稳定地变好看，同时守住该守的、放开想放的**。

- **方案卡先行**：四套方案（自然精修 / 高 P 成片 / 漫展净场 / 氛围感写真）每一步都内置「本轮目标、必须守住、明确避免」；高P 可选择 CG 电影感或无底线美颜，切换后方案卡同步变化。
- **三套保真 + 高P 双契约**：自然精修、漫展净场、氛围感写真使用完整的身份/结构保护契约；高P 的 CG 电影感使用严格身份保真契约，无底线美颜使用明确授权的放开契约——不会互相污染。
- **批量流水线**：多选或拖入原片 → 选方案 → 「同步全部」铺到整条队列 → 一键批量精修；随时可停止，已完成的成片不受影响。
- **同裁剪对照**：先按选定画幅裁切再送修；修前预览与成片天然对齐，拖动中线即可核对眼型、嘴角、指尖与道具连接。
- **模型交互日志**：实时展示提示词摘要、请求端点路径、模型、协议、重试、自动回退、响应耗时与保存结果；支持按当前照片筛选、复制、清空与本机历史恢复。
- **隐私优先**：主界面只显示「New API 已配置 / 未配置」，不展示 API 地址；日志与错误信息自动隐藏 URL 与 `sk-` 密钥；API Key 存入 Windows 凭据管理器。
- **双协议 New API**：同时支持 `/v1/images/edits` 与 `/v1/chat/completions` 两条图像链路，按模型自动选择，端点不匹配时自动回退。
- **尽量用 Rust**：桌面端、相机 RAW 显影、New API 协议、日志、EXIF 方向、裁切缩放、预览、导出、配置与状态全部由 Rust 后端完成；前端为无构建步骤的原生 HTML/CSS/JS，安装包小、启动快。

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

| New API 连接设置（仅设置弹窗显示地址） | 导出与高级设置 |
| --- | --- |
| ![设置](docs/screenshots/settings.png) | ![导出设置](docs/screenshots/settings-export.png) |

> 截图使用浏览器预览模式（`ui/mock.js`）生成，示例照片来自参考项目的公开演示素材，详见 [docs/demo/README.md](docs/demo/README.md)。

---

## 功能特性

### 修图工作台

- **导入**：多选文件对话框、整窗拖放；支持 JPG / JPEG / PNG / WebP / BMP / TIFF / GIF，以及 29 种相机 RAW 扩展名（CR2 / CR3 / CRW / NEF / NRW / ARW / RAF / ORF / RW2 / PEF / DNG / SRW / 3FR / IIQ / X3F 等）。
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
- **画幅**：原幅、4:5、3:4、1:1、16:9、9:16；非原幅时可选裁切重心（居中 / 偏上 / 偏下），先裁切再送修，保证同裁剪对比。
- **对照视图**：原图 / 对比 / 成片三态；可拖动中线、双击复位；失败时在画面底部显示可读原因并支持单张重试。
- **队列与批量**：逐张执行、实时进度与计时、停止批量（会中止正在进行的 HTTP 请求）、失败项定位、从队列移除（不删除成片与原始文件）。
- **自动保存与版本记录**：成片按 `{原名}_CosRelight_{方案}_{时间戳}.{jpg|png}` 保存到成片目录，同名自动追加序号；每次精修都会追加到该照片的版本记录。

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
  - `开始`：方案、高P 方向、原片/送修/上传尺寸、导出设置、模型、协议；
  - `提示词`：编译后字符数、采用的契约类型、补充要求字符数与提示词前 320 字摘要；
  - `请求`：`POST /v1/images/edits` 或 `POST /v1/chat/completions`、模型、`size` 或 `modalities`、上传体积、提示词字符数与等待状态；
  - `重试`：`size` 被拒后去掉参数重试、`modalities` 被拒后去掉字段重试；
  - `回退`：协议或端点不匹配时切换另一协议的原因；
  - `响应`：HTTP 200、图片来源方式（base64 直出 / data URL / 图片 URL 下载）、图片体积、耗时；
  - `整理` / `保存` / `完成`：实际协议、模型原始返回与成片尺寸、成片文件名、版本数与总耗时；
  - `失败` / `已停止`：错误原因与取消说明；`连接测试` 与 `模型列表` 也会记录。
- 支持「全部 / 当前照片」筛选、长详情点击展开、复制全部日志、清空日志。日志实时通过 Tauri 事件流推送，并追加写入应用数据目录下的 `interaction.log.jsonl`（自动轮转，最多保留约 200–400 条，重启后恢复）。
- **隐私**：日志不含 Base URL、完整请求 URL、API Key 或 Authorization 头；前后端双重脱敏，把任何 `http(s)://...` 与 `sk-...` 替换为 `[地址已隐藏]` / `[Key已隐藏]`。

### 隐私：主界面不显示 API 地址

- 主界面右上角只显示「New API 已配置」或「New API 未配置」状态胶囊，不显示域名、IP、端口或路径；API 地址只在「设置」弹窗的 Base URL 输入框中出现。
- 使用指南中的示例改为占位符 `https://你的-New-API-域名`；错误消息不再拼接 reqwest 原始错误里的请求 URL。
- 日志与复制出的日志文本在 Rust 后端和前端各做一次脱敏；API Key 只存入 Windows 凭据管理器，不写入 `config.json`、不进入日志。

### 导出与本地数据

- 成片格式：JPG（质量 80–100 可调）或 PNG。
- 成片尺寸：模型原尺寸（推荐）、匹配原图像素、2K 长边（2048）、3K 长边（3072）。
- 上传前长边：1024 / 1536（默认）/ 2048，原片（普通图片按 EXIF、相机 RAW 按 RAW 方向元数据）会先摆正、按画幅裁切，再等比压缩为高质量 JPG 上传。
- 本地默认目录：
  - 成片：`%USERPROFILE%\Pictures\CosRelight`
  - 应用数据：Tauri 应用数据目录（通常为 `%APPDATA%\com.songxwn.cosrelight`），包含 `config.json`、`library.json`、`interaction.log.jsonl`、`originals/`、`previews/`。
- API Key 存入 **Windows 凭据管理器**（服务名 `CosRelight.newapi`）；若系统凭据库不可用，才回退到本机应用数据目录下的配置文件中。
- 队列、选项与历史在重启后恢复；上次意外中断的「处理中」照片会自动恢复为待修。

### 设置保存与 API Key 状态（v0.1.3）

- **关闭即保存**：设置窗口内任何修改都会被标记为「有未保存的更改」。点击「关闭」、右上角 `X`、按 `Esc` 或点击遮罩关闭时，如果表单通过校验，会自动调用保存并提示「设置已保存到本机，重启应用后仍然有效」；如果校验不通过（例如 Base URL 为空），窗口会保持打开并定位到错误字段，不会丢失输入。
- **回车保存**：在 Base URL、API Key、模型、超时等输入框或下拉框中按 `Enter` 可直接保存并关闭。
- **放弃更改**：存在未保存修改时，底部会出现「放弃更改」链接，点击可丢弃本次编辑。
- **API Key 状态一目了然**：
  - `● 已保存 · 留空保持不变`：凭据库中已有 Key；输入框故意留空且不回显，留空保存不会覆盖旧 Key（输入框下方有明确说明）。
  - `● 未保存 · 必填`：尚未保存 Key。
  - `● 将保存新 Key` / `● 将替换为新 Key`：已输入新 Key，保存后写入（或先清除再写入）Windows 凭据管理器。
  - `● 保存后将清除已保存的 Key`：已点击「清除已保存的 Key」；单独清除 Key 现在可以直接保存，不需要同时填写新 Key。
- **修复边界缺陷**：此前同时执行「清除旧 Key + 输入新 Key」时，后端会清除旧 Key 却忽略新 Key；v0.1.3 改为先清除再写入新 Key，并同步修正前端校验与模拟后端。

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

- `CosRelight_0.2.0_x64-setup.exe`（**NSIS 安装包，推荐**）：当前用户安装，无需管理员权限，安装 WebView2 引导与简体中文界面。
- `CosRelight_0.2.0_x64_zh-CN.msi`：MSI 安装包，适合需要 MSI 分发的场景。
- `CosRelight_0.2.0_x64_portable.exe`：免安装便携版，需要系统已安装 WebView2 Runtime。

系统要求：Windows 10 / 11 x64；可访问你的 New API 服务。安装包未做商业代码签名，首次运行如出现 SmartScreen 提示请核对下载来源并选择「仍要运行」。

> 构建完全在 **GitHub Actions 的 `windows-latest`** 上完成，本地不参与编译。

### 2. 配置 New API

1. 打开应用右上角「设置」。
2. 填写 Base URL 与 API Key，点击「测试连接」（只调用 `/v1/models`，不消耗生图额度）。
3. 点击「拉取令牌下的模型」，从推荐项里选择修图模型（或手动输入）；协议保持「自动推荐」。
4. 按需修改成片目录、格式、尺寸与上传长边。点击「保存设置」、按回车、点击「关闭」，或直接按 `Esc` / 点遮罩关闭窗口，都会自动保存已修改且通过校验的设置。API Key 状态会明确显示「已保存 / 未保存 / 将保存新 Key / 将替换为新 Key」；已保存的 Key 出于安全不回显，留空表示保持不变。如需清除 Key，点击「清除已保存的 Key」后关闭即可；也可在清除后直接输入新 Key 完成替换。

### 3. 开始返图

1. 在修图台点击「选择原片」，或把多张图片直接拖入窗口。
2. 在右侧选择方案，按需填写「补充要求」。选择「高P 成片」时，在方案卡顶部选择「CG 电影感」（默认）或「无底线美颜」。需要整场统一风格时保持「同步全部」开启；要逐张定制时关闭它。
3. 选择画幅（非原幅时可选裁切重心），点击「批量精修全部」或「仅修当前照片」。
4. 点击精修后主画面会直接进入「AI 精修 HUD」：实时显示提示词、请求、重试、回退、响应耗时与保存过程，四阶段轨道与计时同步推进；也可点 HUD 的「展开日志」或右上角「日志」查看完整日志。日志不会显示你的 API 地址或密钥。
5. 精修完成后拖动画面中线对比原图与成片，重点检查：**眼型与眼神、嘴角与笑容、手指数量与握点、发饰/武器/服装纹样、服装文字与 Logo、鞋跟与地面接触**。
6. 成片已自动保存在成片目录；在「作品库」可以回看、回到修图台对比，或直接在资源管理器中定位文件。

**快捷键**：`Ctrl + O` 导入原片 · `←` / `→` 切换队列照片 · `Ctrl + Enter` 批量精修 · `Ctrl + L` 打开 / 收起模型交互日志 · `Ctrl + ,` 打开设置 · `Esc` 关闭弹窗或日志。

---

## 构建与发布：全部在 GitHub Actions 完成

工作流：[`.github/workflows/build-windows.yml`](.github/workflows/build-windows.yml)

- **触发**：
  - push 到 `main`：运行单元测试 → 构建 NSIS + MSI + 便携版 → 上传为工作流产物 `CosRelight-windows-x64`；
  - push `v*` 标签（如 `v0.2.0`）：在以上步骤之后，自动创建 GitHub Release 并附上全部安装包；
  - 也支持在 Actions 页面手动 `workflow_dispatch`。
- **运行环境**：`windows-latest`，Rust stable + `x86_64-pc-windows-msvc`，Tauri CLI 2（仅作为打包 CLI，通过 npm 全局安装）。
- **流程**：
  1. `cargo test --lib --target x86_64-pc-windows-msvc`：运行 Rust 单元测试（三套保真契约、高P CG 身份保真契约、高P 无底线授权契约、日志脱敏与轮转、Base URL 规范化、New API 响应解析、画幅裁切、缩放、Base64、预览序列化、相机 RAW 扩展名识别与损坏文件错误隔离等）。
  2. `tauri build --target x86_64-pc-windows-msvc`：编译 Rust release 二进制，并用 Tauri Bundler 生成 NSIS 与 MSI 安装包。
  3. 收集 `*-setup.exe`、`*.msi`，并把 `cosrelight.exe` 复制为 `CosRelight_<版本>_x64_portable.exe`。
  4. 上传工作流 artifact；版本标签时通过 `softprops/action-gh-release` 发布 Release。
- **版本号位置**：`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 与工作流中便携版文件名里的版本需同步更新。

无需在本地安装 Rust 或 Node，也不需要本地打包。

### 验证记录

- **GitHub Actions（Windows x64）**：`cargo test --lib` 全部通过（含高P 双方向提示词与日志脱敏/轮转测试，以及 RAW 扩展名识别、选择器列表去重与损坏 RAW 文件错误隔离测试），NSIS / MSI / portable 构建成功。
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
│     ├─ presets.rs                      # 四套方案、高P 双方向提示词与保护/风格契约
│     ├─ logging.rs                      # 交互日志脱敏、持久化、轮转与 Tauri 事件推送
│     ├─ image_ops.rs                    # EXIF 方向、裁切、缩放、编码、预览、Base64
│     ├─ raw_ops.rs                      # 相机 RAW 扩展名、rawler 显影、统一导入解码
│     ├─ config.rs                       # 配置、默认值、Base URL 规范化、凭据库
│     ├─ library.rs                      # 队列持久化、预览文件管理
│     └─ models.rs                       # DTO 与数据结构（含 LogEntry）
└─ ui/
   ├─ index.html / styles.css / app.js   # 桌面界面（无构建步骤）
   ├─ mock.js                            # 仅浏览器预览模式使用的模拟后端
   └─ favicon.svg
```

### 关键实现说明

- **Rust 后端命令**：`get_bootstrap`、`save_settings`、`test_connection`、`list_models`、`pick_images`、`pick_output_dir`、`import_images`、`update_photo_options`、`remove_photo`、`clear_library`、`get_photo_preview`、`begin_batch`、`cancel_batch`、`retouch_photo`、`open_output_dir`、`open_file_location`、`clear_logs`。
- **精修流水线**（`commands::run_retouch`）：
  1. 读取工作副本（普通图片解码 / 相机 RAW 显影）并按方向元数据摆正；
  2. 按所选画幅先裁切（非原幅）得到同裁剪基准；
  3. 压缩上传副本为高质量 JPEG；
  4. 编译提示词：自然/净场/氛围使用「方案 + 保护契约」；高P 按 `highpVariant` 选择「CG 电影感 + 风格转换契约」或「无底线美颜 + 开放授权契约」，再附加画幅与补充要求；
  5. 通过 `newapi::generate_retouch` 调用 New API，协议层在每个关键点发出 `TraceEvent`（请求、重试、回退、响应），Rust 侧 `logging::emit` 脱敏、落盘并通过 `cosrelight-log` 事件推送给前端；
  6. 轮询取消标记，可中止在途请求；
  7. 将结果回裁到目标比例，按导出尺寸设置缩放；
  8. 另存成片到成片目录，并记录保存/完成日志；
  9. 刷新「同裁剪原图 / 成片」预览并更新队列历史。
- **RAW 输入**：`raw_ops.rs` 提供 `RAW_EXTENSIONS`、`is_raw_image`、`picker_extensions` 与 `decode_raw_to_image`；`import_one`、`ensure_before_preview`、`run_retouch` 统一通过 `load_input_normalized` 取图，普通图片走 `image` + EXIF，相机 RAW 走 `rawler`（白平衡、去马赛克、色彩校准、sRGB、方向元数据）。`pick_images` 的文件对话框过滤器与导入校验共用同一扩展名列表。
- **日志事件**：`cosrelight-log` 由 Tauri `Emitter` 广播；前端 `window.__TAURI__.event.listen` 接收并实时插入抽屉；浏览器预览模式由 `ui/mock.js` 的 `onLog` 回调模拟同一结构。
- **隐私脱敏**：`logging::sanitize_log_text` 在写入/广播前把 URL 与 `sk-` 令牌替换为占位符；前端 `redactLogText` 再次处理历史日志与复制文本；`reqwest` 原始错误不再拼入用户可见消息。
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

- 主界面只显示 New API 的配置状态，不显示 API 地址；API 地址只在「设置」弹窗中可见。交互日志、复制的日志文本、错误提示与本机 `interaction.log.jsonl` 都会脱敏 URL 与 `sk-` 密钥。
- 只有在你点击精修或测试连接后，才会向**你在设置中配置的 New API 服务**发出请求；请确认你有权上传该照片，并了解该服务的日志与数据政策。
- 模型调用费用由你的 New API 令牌与上游渠道结算；CosRelight 不代管 Key，也不收取费用。
- 不同图像模型对五官、手部、服装纹样与文字的保真度不同。**AI 结果仍可能重绘细节**，交付前请按界面指南逐项复核；建议首次使用先拿 1–2 张试跑。
- CosRelight 不提供也不内置任何图像模型，不绕过任何服务条款。

## License

本项目代码以 [MIT](LICENSE) 许可发布 © 2026 Songxwn。第三方依赖保留各自许可；相机 RAW 显影使用 [rawler](https://crates.io/crates/rawler)（LGPL-2.1），其版权与许可归原作者所有。
