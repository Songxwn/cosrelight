/*
 * CosRelight browser preview mock.
 *
 * Only used when the UI is opened in a normal browser (no Tauri runtime). The
 * packaged desktop app talks to the Rust backend through `window.__TAURI__`.
 * The demo photos live in docs/demo and are credited in docs/demo/README.md.
 */
(() => {
  const CANCEL_MARKER = "__COSRELIGHT_CANCELLED__";
  const img = (name) => `../docs/demo/${name}`;

  const PRESETS = [
    {
      id: "natural",
      slug: "natural",
      name: "自然精修",
      en: "Natural Polish",
      tagline: "保真 · 清透 · 像没修过一样好看",
      description:
        "保留原妆、神态与真实肤质，只把暗处的脸、肤色断层和抢眼杂物收干净。适合漫展场照直出与日常返图。",
      accent: "#6fe3c1",
      icon: "feather",
      tags: ["场照返图", "保留本人", "轻量"],
      goals: ["提亮脸、颈与双手，统一肤色", "细修临时瑕疵，保留真实肤质", "压暗抢眼背景与杂乱高光"],
      protects: ["眼型、瞳色、嘴角与神态", "妆面、发色分区与发际线", "服装结构、道具与握点"],
      avoids: ["塑料磨皮与网红模板脸", "改变五官比例或添加饰物"],
    },
    {
      id: "highp",
      slug: "highp",
      name: "高P 成片",
      en: "High-P · CG & Unlimited",
      tagline: "CG 电影感 · 无底线美颜",
      description:
        "两种高P方向：CG 电影感（默认）以原片人物为身份依据，把照片渲染成写实三维 CG 动画电影剧照——通透提亮、瓷白发光肌、眼睛略大并加双眼皮与成束睫毛、鼻梁略挺、唇形更清晰、PBR 次表面散射皮肤、分束发光发丝、85mm 浅景深，同时严格保留脸型轮廓、五官比例、痣与特征点、姿态、服装与背景；无底线美颜则放开脸型与身材比例，按二次元审美极致重塑。",
      accent: "#ff7eb6",
      icon: "sparkles",
      tags: ["高P", "CG 电影感", "无底线美颜"],
      goals: ["提亮去灰：瓷白通透肌、冷调柔光、干净高光", "眼略大 + 清晰双眼皮与成束睫毛，鼻梁略挺、唇更清晰", "PBR 次表面散射皮肤、分束发光发丝、85mm 浅景深"],
      protects: ["脸型轮廓、五官相对位置与比例、眼眉走向、痣与特征点", "发型发色与身份辨识度；姿态、表情、视线不变", "服装、背景与角色道具不变"],
      avoids: ["换脸或改变五官相对位置", "改变姿态、服装、背景或添加文字水印"],
    },
    {
      id: "convention",
      slug: "clean",
      name: "漫展净场",
      en: "Convention Cleanup",
      tagline: "去路人 · 压灯牌 · 保留现场感",
      description:
        "专治漫展人挤人、灯牌抢镜和顶灯过曝：弱化或移除背景路人、杂物和刺眼彩光，重建干净通透的场馆背景，人物与道具原样守住。",
      accent: "#7db8ff",
      icon: "users",
      tags: ["去路人", "压顶灯", "清背景"],
      goals: ["移除或弱化背景路人与杂物", "压低灯牌、LED 与顶灯的高光", "重建干净、透视可信的背景"],
      protects: ["人物轮廓内的一切造型细节", "道具外形、握点与遮挡关系", "场馆真实纵深与光向"],
      avoids: ["删掉角色、武器或服装部件", "把场馆改成无关的摄影棚"],
    },
    {
      id: "dreamy",
      slug: "dreamy",
      name: "氛围感写真",
      en: "Dreamy Atmosphere",
      tagline: "柔光 · 日系空气感 · 角色色板",
      description:
        "为角色定制柔和的逆光、空气感与清透色板，像真人版动画电影的一帧。适合外景、棚拍与需要氛围叙事的成片。",
      accent: "#c7a0ff",
      icon: "moon",
      tags: ["氛围", "柔光", "电影感"],
      goals: ["柔光包裹人物，发丝有通透轮廓", "按角色气质设计清透色板", "简化背景，营造空气感与景深"],
      protects: ["本人神态、眼型与妆面识别", "角色配色、道具与发饰", "自然肤质与真实材质对比"],
      avoids: ["全图糊成一片或过度磨皮", "添加无关花瓣、羽毛或光斑"],
    },
  ];

  let counter = 0;
  let cancelled = false;
  let logSeq = 0;
  const api = { isMock: true, onLog: null };

  function nowFull() {
    const d = new Date();
    return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
  }

  function emitLog(level, stage, message, detail = null, photo = null) {
    if (typeof api.onLog !== "function") return;
    logSeq += 1;
    api.onLog({
      id: `mock-log-${Date.now()}-${logSeq}`,
      ts: nowFull(),
      level,
      stage,
      photoId: photo ? photo.id : null,
      photoName: photo ? photo.name : null,
      message,
      detail,
    });
  }

  const HIGHP_LABEL = { cg: "CG 电影感", unlimited: "无底线美颜" };

  const settings = {
    provider: "newapi",
    baseUrl: "https://newapi.example.com",
    model: "gpt-image-1",
    protocol: "auto",
    bailianBaseUrl: "https://dashscope.aliyuncs.com",
    bailianModel: "qwen-image-3.0-pro",
    outputDir: "F:\\Pictures\\CosRelight",
    exportFormat: "jpg",
    exportSize: "native",
    inputEdge: 1536,
    jpegQuality: 93,
    requestTimeoutSecs: 300,
    hasApiKey: true,
    hasApiKeyNewapi: true,
    hasApiKeyBailian: false,
    apiRoot: "https://newapi.example.com/v1",
  };

  const seedLibrary = () => [
    {
      id: "demo-exusiai",
      name: "能天使_漫展场照_01.webp",
      sourcePath: "D:\\漫展返图\\能天使_漫展场照_01.webp",
      storedPath: "",
      width: 1440,
      height: 2160,
      createdAt: "2026-12-24 13:40",
      status: "done",
      error: null,
      presetId: "highp",
      customPrompt: "压暗石墙反光，提亮脸和红调发束，保留露齿笑、肩扣纹样与光环。",
      aspect: "original",
      cropFocus: "center",
      promptUsed: "",
      outputPath: "F:\\Pictures\\CosRelight\\能天使_漫展场照_01_CosRelight_highp_20261224_134812.jpg",
      outputWidth: 1024,
      outputHeight: 1536,
      editedAt: "2026-12-24 13:48:12",
      durationMs: 18420,
      modelUsed: "gpt-image-1",
      protocolUsed: "images",
      zoomSubject: false,
      outputCount: 2,
      candidates: [],
      selectedCandidate: 0,
      versions: [],
      _before: img("exusiai-before.webp"),
      _after: img("exusiai-after.webp"),
    },
    {
      id: "demo-rosmontis",
      name: "迷迭香_浅色棚拍_04.webp",
      sourcePath: "D:\\漫展返图\\迷迭香_浅色棚拍_04.webp",
      storedPath: "",
      width: 1600,
      height: 1200,
      createdAt: "2026-12-24 13:52",
      status: "done",
      error: null,
      presetId: "natural",
      customPrompt: "减轻脸部灰冷感，让白发、沙发与蕾丝分层；降低红牌的抢眼程度，保留白十字和握持关系。",
      aspect: "original",
      cropFocus: "center",
      promptUsed: "",
      outputPath: "F:\\Pictures\\CosRelight\\迷迭香_浅色棚拍_04_CosRelight_natural_20261224_140128.jpg",
      outputWidth: 1024,
      outputHeight: 768,
      editedAt: "2026-12-24 14:01:28",
      durationMs: 15780,
      modelUsed: "gpt-image-1",
      protocolUsed: "images",
      zoomSubject: false,
      outputCount: 2,
      candidates: [],
      selectedCandidate: 0,
      versions: [],
      _before: img("rosmontis-before.webp"),
      _after: img("rosmontis-after.webp"),
    },
    {
      id: "demo-dusk",
      name: "夕_场馆场照_07.webp",
      sourcePath: "D:\\漫展返图\\夕_场馆场照_07.webp",
      storedPath: "",
      width: 1620,
      height: 2700,
      createdAt: "2026-12-24 14:04",
      status: "pending",
      error: null,
      presetId: "convention",
      customPrompt: "弱化身后的路人，压低顶灯与右侧灯牌，保留场馆纵深、眼型与发饰。",
      aspect: "original",
      cropFocus: "center",
      promptUsed: null,
      outputPath: null,
      outputWidth: null,
      outputHeight: null,
      editedAt: null,
      durationMs: null,
      modelUsed: null,
      protocolUsed: null,
      zoomSubject: false,
      outputCount: 2,
      candidates: [],
      selectedCandidate: 0,
      versions: [],
      _before: img("dusk-before.webp"),
      _after: img("dusk-after.webp"),
    },
    {
      id: "demo-yao",
      name: "瑶_法杖竖幅_02.webp",
      sourcePath: "D:\\漫展返图\\瑶_法杖竖幅_02.webp",
      storedPath: "",
      width: 1540,
      height: 2160,
      createdAt: "2026-12-24 14:07",
      status: "pending",
      error: null,
      presetId: "dreamy",
      customPrompt: "",
      aspect: "original",
      cropFocus: "center",
      promptUsed: null,
      outputPath: null,
      outputWidth: null,
      outputHeight: null,
      editedAt: null,
      durationMs: null,
      modelUsed: null,
      protocolUsed: null,
      zoomSubject: false,
      outputCount: 2,
      candidates: [],
      selectedCandidate: 0,
      versions: [],
      _before: img("yao-before.webp"),
      _after: img("yao-after.webp"),
    },
  ];

  let library = seedLibrary();

  const MODELS = [
    "gpt-image-1",
    "gpt-image-1.5",
    "gpt-image-4",
    "gemini-2.5-flash-image",
    "gemini-3-pro-image-preview",
    "qwen-image-edit",
    "qwen-image-edit-plus",
    "doubao-seededit-3.0-i2i",
    "flux-kontext-pro",
    "seedream-4.0",
    "gpt-4o",
    "claude-sonnet-4.5",
    "deepseek-v3.2",
  ];

  const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

  function apiRoot(base) {
    let b = String(base || "").trim().replace(/\/+$/, "");
    if (!b) return "";
    if (!/^https?:\/\//i.test(b)) b = `https://${b}`;
    b = b.replace(/\/(images\/edits|images\/generations|chat\/completions|models)$/i, "");
    return /\/v1$/i.test(b) ? b : `${b}/v1`;
  }

  const BAILIAN_MODELS = [
    "qwen-image-3.0-pro",
    "qwen-image-3.0",
    "qwen-image-2.1-pro",
    "qwen-image-2.1-turbo",
    "qwen-image-2.0-pro",
    "qwen-image-2.0",
  ];

  function bailianEndpoint(base) {
    let b = String(base || "").trim().replace(/\/+$/, "");
    if (!b) return "";
    if (!/^https?:\/\//i.test(b)) b = `https://${b}`;
    b = b.replace(/\/api\/v1\/services\/aigc\/multimodal-generation\/generation$/i, "");
    b = b.replace(/\/compatible-mode\/v1$/i, "").replace(/\/api\/v1$/i, "");
    return `${b.replace(/\/+$/, "")}/api/v1/services/aigc/multimodal-generation/generation`;
  }

  function pad(n) {
    return String(n).padStart(2, "0");
  }

  function stamp() {
    const d = new Date();
    return `${d.getFullYear()}${pad(d.getMonth() + 1)}${pad(d.getDate())}_${pad(d.getHours())}${pad(d.getMinutes())}${pad(d.getSeconds())}`;
  }

  function nowText() {
    const d = new Date();
    return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
  }

  function toUi(item, full = false) {
    const { _before, _after, ...rest } = item;
    return {
      ...rest,
      zoomSubject: !!item.zoomSubject,
      outputCount: item.outputCount || 2,
      selectedCandidate: item.selectedCandidate || 0,
      candidates: (item.candidates || []).map((c) => ({ ...c, thumb: c.thumb || null })),
      error: rest.error ?? null,
      beforeThumb: _before || rest.beforeThumb || null,
      afterThumb: item.outputPath ? _after || null : null,
      beforePreview: full ? _before || null : null,
      afterPreview: full && item.outputPath ? _after || null : null,
    };
  }

  function outputDims(aspect) {
    const raw = String(aspect || "original");
    const m = raw.match(/^(\d+):(\d+)$/);
    if (!m) return null;
    const rw = Number(m[1]);
    const rh = Number(m[2]);
    if (!rw || !rh) return null;
    if (rw >= rh) return { width: 1536, height: Math.round((1536 * rh) / rw) };
    return { width: Math.round((1536 * rw) / rh), height: 1536 };
  }

  const handlers = {
    async get_bootstrap() {
      settings.hasApiKey = settings.provider === "bailian" ? !!settings.hasApiKeyBailian : !!settings.hasApiKeyNewapi;
      settings.apiRoot = settings.provider === "bailian" ? bailianEndpoint(settings.bailianBaseUrl) : apiRoot(settings.baseUrl);
      return {
        version: "0.3.0",
        platform: "windows",
        settings: { ...settings },
        presets: PRESETS,
        library: library.map((item) => toUi(item)),
        logs: [],
      };
    },

    async save_settings({ input }) {
      const provider = input.provider === "bailian" ? "bailian" : input.provider === "newapi" ? "newapi" : settings.provider;
      settings.provider = provider;
      if (provider === "bailian") {
        if (input.baseUrl) settings.bailianBaseUrl = input.baseUrl;
        if (input.model) settings.bailianModel = input.model;
      } else {
        if (input.baseUrl) settings.baseUrl = input.baseUrl;
        if (input.model) settings.model = input.model;
        if (input.protocol) settings.protocol = input.protocol;
      }
      for (const key of ["outputDir", "exportFormat", "exportSize", "inputEdge", "jpegQuality", "requestTimeoutSecs"]) {
        if (input[key] !== undefined && input[key] !== null && input[key] !== "") {
          settings[key] = input[key];
        }
      }
      const flag = provider === "bailian" ? "hasApiKeyBailian" : "hasApiKeyNewapi";
      if (input.clearApiKey) settings[flag] = false;
      if (input.apiKey && input.apiKey.trim()) settings[flag] = true;
      settings.hasApiKey = !!settings[flag];
      settings.apiRoot = provider === "bailian" ? bailianEndpoint(settings.bailianBaseUrl) : apiRoot(settings.baseUrl);
      await delay(180);
      return { ...settings };
    },

    async test_connection({ input }) {
      const provider = input.provider === "bailian" ? "bailian" : input.provider === "newapi" ? "newapi" : settings.provider;
      const isBailian = provider === "bailian";
      const base = (input.baseUrl || (isBailian ? settings.bailianBaseUrl : settings.baseUrl) || "").trim();
      const savedFlag = isBailian ? settings.hasApiKeyBailian : settings.hasApiKeyNewapi;
      const key = (input.apiKey || "").trim() || (savedFlag && !input.clearApiKey ? "saved" : "");
      const fail = (message) => {
        emitLog("error", "test", isBailian ? "百炼连接测试失败" : "New API 连接测试失败", message);
        throw message;
      };
      if (!base) fail(isBailian ? "请先填写阿里云百炼服务地址，例如 https://dashscope.aliyuncs.com" : "请先填写 New API 地址，例如 https://your-newapi.example.com");
      if (!key) fail(isBailian ? "请先填写百炼 API Key（sk-...）" : "请先填写 API Key（sk-...）");
      if (/fail|invalid/i.test(base)) fail(isBailian ? "无法连接阿里云百炼服务，请检查服务地址、网络或代理设置。" : "无法连接 New API 服务器，请检查网络、代理与 New API 设置。");
      if (/bad|invalid/i.test(key)) fail(isBailian ? "百炼 API Key 无效或已过期（HTTP 401）: InvalidApiKey" : "API Key 无效或已过期（HTTP 401）: Invalid token");
      await delay(720);
      const model = (input.model || (isBailian ? settings.bailianModel : settings.model) || "").trim();
      const catalogue = isBailian ? BAILIAN_MODELS : MODELS;
      const matched = catalogue.includes(model);
      emitLog(
        "success",
        "test",
        isBailian ? "百炼连接测试成功" : "New API 连接测试成功",
        isBailian
          ? `GET /api/v1/models（capabilities=IG）· ${catalogue.length} 个模型 · 耗时 286 ms · 测试模型：${model}（${matched ? "当前模型在可用列表中" : "当前模型不在返回列表中，请确认模型名或权限"}）`
          : `GET /v1/models · ${catalogue.length} 个可用模型 · 耗时 286 ms · 测试模型：${model}（${matched ? "当前模型在可用列表中" : "当前模型不在返回列表中，请确认模型名或令牌权限"}）`
      );
      return {
        ok: true,
        latencyMs: 286,
        modelCount: catalogue.length,
        matchedModel: matched,
        message: matched
          ? isBailian
            ? `连接成功，百炼鉴权有效；当前模型「${model}」可用（浏览器预览模拟）。`
            : `连接成功，共 ${catalogue.length} 个模型，当前模型可用。`
          : `连接成功，但列表中没有「${model}」，如为手工填写请确认模型名与权限。`,
      };
    },

    async list_models({ input }) {
      const provider = input.provider === "bailian" ? "bailian" : input.provider === "newapi" ? "newapi" : settings.provider;
      const isBailian = provider === "bailian";
      const base = (input.baseUrl || (isBailian ? settings.bailianBaseUrl : settings.baseUrl) || "").trim();
      const savedFlag = isBailian ? settings.hasApiKeyBailian : settings.hasApiKeyNewapi;
      const key = (input.apiKey || "").trim() || (savedFlag ? "saved" : "");
      if (!base || !key) {
        const message = isBailian ? "请先填写百炼服务地址与 API Key。" : "请先填写 New API 地址与 API Key。";
        emitLog("error", "models", isBailian ? "加载百炼模型列表失败" : "拉取模型列表失败", message);
        throw message;
      }
      await delay(620);
      if (isBailian) {
        emitLog("info", "models", `百炼图像模型列表已加载 · ${BAILIAN_MODELS.length} 个模型`, `百炼内置与在线图像模型 · 示例：${BAILIAN_MODELS.slice(0, 6).join("、")}`);
        return BAILIAN_MODELS;
      }
      emitLog("info", "models", `模型列表已拉取 · ${MODELS.length} 个可用模型`, `GET /v1/models · 示例：${MODELS.slice(0, 6).join("、")}`);
      return MODELS;
    },

    async pick_images() {
      await delay(120);
      return [img("yao-before.webp")];
    },

    async pick_output_dir() {
      return "F:\\Pictures\\CosRelight\\漫展返图";
    },

    async import_images({ paths }) {
      await delay(280);
      const imported = [];
      for (const raw of paths || []) {
        counter += 1;
        const before = /docs\/demo\/(.+)$/.exec(String(raw))?.[1];
        const beforeUrl = before ? img(before) : img("yao-before.webp");
        const labels = {
          "yao-before.webp": "瑶_法杖竖幅_新导入.webp",
          "exusiai-before.webp": "能天使_漫展场照_新导入.webp",
          "dusk-before.webp": "夕_场馆场照_新导入.webp",
          "rosmontis-before.webp": "迷迭香_棚拍_新导入.webp",
        };
        const id = `demo-new-${Date.now()}-${counter}`;
        const item = {
          id,
          name: labels[before] || `漫展原片_${String(counter).padStart(2, "0")}.webp`,
          sourcePath: "D:\\漫展返图\\新导入.webp",
          storedPath: "",
          width: 1620,
          height: 2700,
          createdAt: nowText().slice(0, 16),
          status: "pending",
          error: null,
          presetId: "natural",
          customPrompt: "",
          aspect: "original",
          cropFocus: "center",
          highpVariant: "cg",
          zoomSubject: false,
          outputCount: 2,
          promptUsed: null,
          outputPath: null,
          outputWidth: null,
          outputHeight: null,
          editedAt: null,
          durationMs: null,
          modelUsed: null,
          protocolUsed: null,
          candidates: [],
          selectedCandidate: 0,
          versions: [],
          _before: beforeUrl,
          _after: before === "exusiai-before.webp" ? img("exusiai-after.webp") : before === "dusk-before.webp" ? img("dusk-after.webp") : before === "rosmontis-before.webp" ? img("rosmontis-after.webp") : img("yao-after.webp"),
        };
        library.push(item);
        imported.push(toUi(item));
      }
      return { imported, failed: [] };
    },

    async update_photo_options({ ids, options }) {
      const wanted = new Set(ids || []);
      for (const item of library) {
        if (wanted.has(item.id)) {
          item.presetId = options.presetId;
          item.customPrompt = options.customPrompt;
          item.aspect = options.aspect;
          item.cropFocus = options.cropFocus;
          item.highpVariant = options.highpVariant === "unlimited" ? "unlimited" : "cg";
          item.zoomSubject = !!options.zoomSubject;
          item.outputCount = Math.min(6, Math.max(1, Number(options.outputCount) || 2));
        }
      }
    },

    async clear_logs() {
      return null;
    },

    async remove_photo({ id }) {
      library = library.filter((item) => item.id !== id);
    },

    async clear_library() {
      cancelled = true;
      library = [];
    },

    async get_photo_preview({ id }) {
      await delay(140);
      const item = library.find((p) => p.id === id);
      if (!item) throw "照片不在队列中，可能已被移除。";
      return {
        before: item._before,
        after: item.outputPath ? item._after : null,
      };
    },

    async begin_batch() {
      cancelled = false;
    },

    async cancel_batch() {
      cancelled = true;
    },

    async retouch_photo({ req }) {
      const item = library.find((p) => p.id === req.photoId);
      if (!item) throw "照片不在队列中，可能已被移除。";
      const preset = PRESETS.find((p) => p.id === req.presetId) || PRESETS[0];
      const pv = req.highpVariant === "unlimited" ? "unlimited" : "cg";
      const isHighp = preset.id === "highp";
      const isBailian = settings.provider === "bailian";
      const activeModel = isBailian ? settings.bailianModel : settings.model;
      const outputCount = Math.min(6, Math.max(1, Math.round(Number(req.outputCount) || 2)));
      const zoomOn = !!req.zoomSubject;
      const variantNote = isHighp ? ` · 高P方向：${HIGHP_LABEL[pv]}` : "";
      const zoomNote = zoomOn ? " · 拉近人物" : "";
      const aspectLabel = !req.aspect || req.aspect === "original" ? "原幅" : req.aspect;
      const protoLabel = (p) => (p === "chat" ? "Chat 兼容" : p === "bailian" ? "百炼多模态生成" : "Images API");
      const platformLabel = isBailian ? "阿里云百炼" : "New API";

      emitLog(
        "info",
        "start",
        `开始精修 · ${preset.name}${variantNote}${zoomNote} · ${outputCount} 张候选`,
        `送修 ${aspectLabel}${zoomOn ? " · 主体拉近（裁至 85%）" : ""} · 导出 ${String(settings.exportFormat).toUpperCase()}/${settings.exportSize === "native" ? "模型原尺寸" : settings.exportSize} · 平台 ${platformLabel} · 模型 ${activeModel} · 协议 ${isBailian ? "百炼多模态生成" : settings.protocol === "auto" ? "自动推荐" : protoLabel(settings.protocol)}`,
        item
      );
      emitLog(
        "info",
        "prompt",
        `提示词已编译 · ${isBailian ? 680 : isHighp ? 3650 : 2100} 字符（浏览器演示为模拟数值）`,
        `方案：${preset.name}${variantNote}${zoomNote} · 规则：${isHighp ? (pv === "unlimited" ? "高P · 无底线美颜契约" : "高P · CG 电影感契约（严格身份保真）") : "保真契约"} · 平台：${platformLabel} · 补充要求：${(req.customPrompt || "").trim().length} 字符\n[browser preview mock] ${preset.name}${variantNote}${zoomNote}`,
        item
      );

      const modelLower = String(activeModel || "").toLowerCase();
      const preferredChat = !isBailian && (settings.protocol === "chat" || (settings.protocol === "auto" && (modelLower.includes("gemini") || modelLower.includes("banana"))));
      const fallbackChat = !isBailian && !preferredChat && modelLower.includes("fallback");
      let actualProtocol = isBailian ? "bailian" : preferredChat ? "chat" : "images";
      const uploadSize = req.aspect === "4:5" || req.aspect === "3:4" || req.aspect === "9:16" ? "1024x1536" : req.aspect === "16:9" ? "1536x1024" : "1024x1024";

      if (outputCount > 1) {
        emitLog(
          "info",
          "candidate",
          `开始生成候选成片 1/${outputCount}`,
          isBailian
            ? `阿里云百炼 · model=${activeModel} · 本次请求 n=${outputCount} · size=${uploadSize.replace("x", "*")}`
            : `New API · 逐张候选请求 · model=${activeModel}`,
          item
        );
      }
      const sendRequestLog = (protocol, retryNote = "") => {
        if (protocol === "bailian") {
          emitLog(
            "info",
            "request",
            "百炼请求已发送：POST /api/v1/services/aigc/multimodal-generation/generation",
            `application/json · model=${activeModel} · n=${outputCount} · size=${uploadSize.replace("x", "*")} · image=data URL · prompt_extend=false · watermark=false · 等待模型响应…`,
            item
          );
        } else if (protocol === "chat") {
          emitLog("info", "request", `Chat ${retryNote}请求已发送：POST /v1/chat/completions`, `application/json · model=${activeModel} · modalities=["image","text"] · messages=[text + image_url(data URL)] · 等待模型响应…`, item);
        } else {
          emitLog("info", "request", `Images ${retryNote}请求已发送：POST /v1/images/edits`, `multipart/form-data · model=${activeModel} · size=${uploadSize} · image=image/jpeg · 等待模型响应…`, item);
        }
      };
      sendRequestLog(actualProtocol);

      if (/fail/i.test(String(activeModel))) {
        await delay(600);
        const message = isBailian
          ? "百炼修图请求失败。请求被拒绝，可能是模型不支持当前参数（HTTP 400）: model not found"
          : "修图请求失败。Images 协议 — 请求被拒绝，可能是模型不支持当前参数或协议（HTTP 400）: model not found";
        emitLog("error", "error", `精修失败 · ${item.name}`, message, item);
        throw message;
      }
      if (fallbackChat) {
        emitLog("warn", "fallback", "Images 协议不可用，自动回退到 Chat 兼容 协议", "原因：HTTP 404: endpoint is not supported for this model", item);
        actualProtocol = "chat";
        sendRequestLog("chat", "回退重试");
      }

      const duration = (1500 + Math.floor(Math.random() * 700)) * (outputCount > 1 ? 1.5 : 1);
      const waitMs = Math.round(duration);
      const started = Date.now();
      while (Date.now() - started < waitMs) {
        await delay(80);
        if (cancelled) {
          emitLog("warn", "cancel", `已停止 · ${item.name}`, "在途请求已中止，本张照片恢复为待修状态，未生成成片。", item);
          throw CANCEL_MARKER;
        }
      }
      const returnedCount = outputCount;
      emitLog(
        "success",
        "response",
        isBailian
          ? `百炼响应成功 · 已获取 ${returnedCount} 张候选成片（browser preview mock）`
          : `${protoLabel(actualProtocol)} 响应成功 · 已获取${returnedCount > 1 ? ` ${returnedCount} 张候选图片` : "图片"}（browser preview mock）`,
        `HTTP 200 · 图片 ${returnedCount} 张 · 耗时 ${waitMs} ms · protocol=${actualProtocol}`,
        item
      );
      emitLog("info", "result", `模型返回 ${returnedCount} 张候选图片已接收，开始整理成片`, `实际协议：${protoLabel(actualProtocol)} · 目标画幅 ${aspectLabel} · 导出 ${String(settings.exportFormat).toUpperCase()}`, item);

      const baseDims = outputDims(req.aspect) || { width: 1024, height: 1536 };
      const dims = zoomOn ? { width: Math.max(1, Math.round(baseDims.width * 0.85)), height: Math.max(1, Math.round(baseDims.height * 0.85)) } : baseDims;
      const stem = item.name.replace(/\.[^.]+$/, "");
      const stampStr = stamp();
      const candidates = Array.from({ length: returnedCount }, (_, i) => {
        const suffix = returnedCount > 1 ? `_${i + 1}` : "";
        return {
          outputPath: `${settings.outputDir}\\${stem}_CosRelight_${preset.slug}_${stampStr}${suffix}.jpg`,
          width: dims.width,
          height: dims.height,
          durationMs: waitMs,
          thumb: item._after,
        };
      });
      Object.assign(item, {
        status: "done",
        error: null,
        presetId: preset.id,
        customPrompt: req.customPrompt || "",
        aspect: req.aspect || "original",
        cropFocus: req.cropFocus || "center",
        highpVariant: pv,
        zoomSubject: zoomOn,
        outputCount,
        promptUsed: `[browser preview mock] ${preset.name}${variantNote}${zoomNote}`,
        outputPath: candidates[0].outputPath,
        outputWidth: dims.width,
        outputHeight: dims.height,
        editedAt: nowText(),
        durationMs: waitMs,
        modelUsed: activeModel,
        protocolUsed: actualProtocol,
        candidates,
        selectedCandidate: 0,
      });
      item.versions = item.versions || [];
      candidates.forEach((candidate, index) => {
        item.versions.push({
          outputPath: candidate.outputPath,
          editedAt: item.editedAt,
          presetId: preset.id,
          aspect: item.aspect,
          width: dims.width,
          height: dims.height,
          durationMs: waitMs,
          model: activeModel,
          protocol: actualProtocol,
          prompt: item.promptUsed,
        });
        const message = returnedCount > 1 ? `成片候选 ${index + 1}/${returnedCount} 已保存：${candidate.outputPath.split("\\").pop()}` : `成片已保存：${candidate.outputPath.split("\\").pop()}`;
        emitLog("success", "save", message, `成片 ${dims.width}×${dims.height} · ${String(settings.exportFormat).toUpperCase()} · 候选 ${index + 1}/${returnedCount} · 已写入成片目录（浏览器演示模式）`, item);
      });
      emitLog("success", "done", `精修完成 · 总耗时 ${(waitMs / 1000).toFixed(1)}s`, `方案：${preset.name}${variantNote}${zoomNote} · 平台：${platformLabel} · 模型：${activeModel} · 实际协议：${protoLabel(actualProtocol)} · 候选 ${returnedCount} 张（已选 1/${returnedCount}） · 当前成片 ${dims.width}×${dims.height} · 历史版本：${item.versions.length}`, item);
      return toUi(item, true);
    },

    async select_candidate({ id, index }) {
      const item = library.find((p) => p.id === id);
      if (!item) throw "照片不在队列中，可能已被移除。";
      const candidate = (item.candidates || [])[index];
      if (!candidate) throw "候选成片不存在，请重新精修。";
      item.selectedCandidate = index;
      item.outputPath = candidate.outputPath;
      item.outputWidth = candidate.width;
      item.outputHeight = candidate.height;
      item.durationMs = candidate.durationMs;
      await delay(120);
      return toUi(item, true);
    },

    async open_output_dir() {
      await delay(80);
      return null;
    },

    async open_file_location() {
      await delay(80);
      return null;
    },
  };

  api.invoke = async (cmd, args = {}) => {
    const handler = handlers[cmd];
    if (!handler) throw `Mock 未实现命令: ${cmd}`;
    return handler(args);
  };
  window.__cosrelightMock = api;
})();
