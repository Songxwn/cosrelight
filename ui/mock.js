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
      en: "Editorial High-P",
      tagline: "重设场光 · 妆造强化 · 正片交付",
      description:
        "用电影感主光与轮廓光重设人物和场光，强化妆面、发丝与材质层次，做出能当正片的高完成度成片，同时守住本人神态。",
      accent: "#ff7eb6",
      icon: "sparkles",
      tags: ["正片", "重打光", "高完成度"],
      goals: ["设计柔和主光、轮廓光与明暗层次", "强化眼妆、唇妆与发丝高光", "统一角色色板，拉开人物与背景"],
      protects: ["头向、眼距、眼睑与唇缝", "角色标记、服装剪裁与纹样", "手部透视、道具与接触阴影"],
      avoids: ["统一圆亮眼、缩鼻、尖下巴", "过度 HDR、油腻高光与假脸"],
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

  const settings = {
    baseUrl: "https://newapi.example.com",
    model: "gpt-image-1",
    protocol: "auto",
    outputDir: "F:\\Pictures\\CosRelight",
    exportFormat: "jpg",
    exportSize: "native",
    inputEdge: 1536,
    jpegQuality: 93,
    requestTimeoutSecs: 300,
    hasApiKey: true,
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
      return {
        version: "0.1.0",
        settings: { ...settings },
        presets: PRESETS,
        library: library.map((item) => toUi(item)),
      };
    },

    async save_settings({ input }) {
      for (const key of [
        "baseUrl",
        "model",
        "protocol",
        "outputDir",
        "exportFormat",
        "exportSize",
        "inputEdge",
        "jpegQuality",
        "requestTimeoutSecs",
      ]) {
        if (input[key] !== undefined && input[key] !== null && input[key] !== "") {
          settings[key] = input[key];
        }
      }
      if (input.clearApiKey) settings.hasApiKey = false;
      else if (input.apiKey && input.apiKey.trim()) settings.hasApiKey = true;
      settings.apiRoot = apiRoot(settings.baseUrl);
      await delay(180);
      return { ...settings };
    },

    async test_connection({ input }) {
      const base = (input.baseUrl || settings.baseUrl || "").trim();
      const key = (input.apiKey || "").trim() || (settings.hasApiKey && !input.clearApiKey ? "saved" : "");
      if (!base) throw "请先填写 New API 地址，例如 https://your-newapi.example.com";
      if (!key) throw "请先填写 API Key（sk-...）";
      if (/fail|invalid/i.test(base)) throw "无法连接 New API 服务器，请检查 Base URL、网络或代理设置。";
      if (/bad|invalid/i.test(key)) throw "API Key 无效或已过期（HTTP 401）: Invalid token";
      await delay(720);
      const model = (input.model || settings.model || "").trim();
      const matched = MODELS.includes(model);
      return {
        ok: true,
        latencyMs: 286,
        modelCount: MODELS.length,
        matchedModel: matched,
        message: matched
          ? `连接成功，共 ${MODELS.length} 个模型，当前模型可用。`
          : `连接成功，共 ${MODELS.length} 个模型；列表中没有「${model}」，如为手工填写请确认模型名或令牌权限。`,
      };
    },

    async list_models({ input }) {
      const base = (input.baseUrl || settings.baseUrl || "").trim();
      const key = (input.apiKey || "").trim() || (settings.hasApiKey ? "saved" : "");
      if (!base || !key) throw "请先填写 New API 地址与 API Key。";
      await delay(620);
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
          promptUsed: null,
          outputPath: null,
          outputWidth: null,
          outputHeight: null,
          editedAt: null,
          durationMs: null,
          modelUsed: null,
          protocolUsed: null,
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
        }
      }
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
      if (/fail/i.test(settings.model)) {
        await delay(600);
        throw "修图请求失败。Images 协议 — 请求被拒绝，可能是模型不支持当前参数或协议（HTTP 400）: model not found";
      }
      const duration = 1500 + Math.floor(Math.random() * 700);
      const started = Date.now();
      while (Date.now() - started < duration) {
        await delay(80);
        if (cancelled) throw CANCEL_MARKER;
      }
      const dims = outputDims(req.aspect) || { width: 1024, height: 1536 };
      const preset = PRESETS.find((p) => p.id === req.presetId) || PRESETS[0];
      const stem = item.name.replace(/\.[^.]+$/, "");
      const modelLower = String(settings.model || "").toLowerCase();
      const protocol = settings.protocol === "chat" || ((modelLower.includes("gemini") || modelLower.includes("banana")) && settings.protocol === "auto") ? "chat" : "images";
      Object.assign(item, {
        status: "done",
        error: null,
        presetId: preset.id,
        customPrompt: req.customPrompt || "",
        aspect: req.aspect || "original",
        cropFocus: req.cropFocus || "center",
        promptUsed: `[browser preview mock] ${preset.name}`,
        outputPath: `${settings.outputDir}\\${stem}_CosRelight_${preset.slug}_${stamp()}.jpg`,
        outputWidth: dims.width,
        outputHeight: dims.height,
        editedAt: nowText(),
        durationMs: duration,
        modelUsed: settings.model,
        protocolUsed: protocol,
      });
      item.versions = item.versions || [];
      item.versions.push({
        outputPath: item.outputPath,
        editedAt: item.editedAt,
        presetId: preset.id,
        aspect: item.aspect,
        width: dims.width,
        height: dims.height,
        durationMs: duration,
        model: settings.model,
        protocol,
        prompt: item.promptUsed,
      });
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

  window.__cosrelightMock = {
    isMock: true,
    async invoke(cmd, args = {}) {
      const handler = handlers[cmd];
      if (!handler) throw `Mock 未实现命令: ${cmd}`;
      return handler(args);
    },
  };
})();
