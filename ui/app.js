/* ==========================================================================
   CosRelight 漫修 — frontend controller (vanilla JS, no build step)
   ========================================================================== */
(() => {
  "use strict";

  const CANCELLED_MARKER = "__COSRELIGHT_CANCELLED__";
  const MAX_PROMPT = 800;
  const ASPECTS = [
    { id: "original", label: "原幅" },
    { id: "4:5", label: "4:5" },
    { id: "3:4", label: "3:4" },
    { id: "1:1", label: "1:1" },
    { id: "16:9", label: "16:9" },
    { id: "9:16", label: "9:16" },
  ];
  const FOCUS_OPTIONS = [
    { id: "center", label: "居中" },
    { id: "top", label: "偏上" },
    { id: "bottom", label: "偏下" },
  ];
  const QUICK_PROMPTS = [
    { label: "提亮脸部", text: "把脸和颈部从暗处自然提亮，肤色与双手统一，保留原有妆感与真实肤质。" },
    { label: "压暗灯牌", text: "压暗背景里抢眼的灯牌与顶灯反光，让脸成为第一视觉焦点。" },
    { label: "去掉路人", text: "移除背景中的路人与杂物，保持场馆透视和现场氛围自然。" },
    { label: "保留道具", text: "完整保留法杖、武器、发饰等道具的轮廓、纹样与握持关系。" },
    { label: "清理飞丝", text: "只清理破坏轮廓的零散飞丝，保留假发蓬松度与自然碎发。" },
  ];
  const EXPORT_SIZES = [
    { id: "native", label: "模型原尺寸（推荐）" },
    { id: "original", label: "匹配原图像素" },
    { id: "2k", label: "2K 长边 · 2048" },
    { id: "3k", label: "3K 长边 · 3072" },
  ];
  const DEFAULT_MODELS = [
    "gpt-image-1",
    "gemini-2.5-flash-image",
    "qwen-image-edit",
    "flux-kontext-pro",
    "doubao-seededit-3.0-i2i",
    "seedream-4.0",
  ];
  const BAILIAN_DEFAULT_BASE_URL = "https://dashscope.aliyuncs.com";
  const BAILIAN_DEFAULT_MODEL = "qwen-image-3.0-pro";
  const BAILIAN_MODELS = [
    "qwen-image-3.0-pro",
    "qwen-image-3.0",
    "qwen-image-2.1-pro",
    "qwen-image-2.1-turbo",
    "qwen-image-2.0-pro",
    "qwen-image-2.0",
  ];
  const NEWAPI_DEFAULT_MODEL = "gpt-image-1";
  const PROTOCOL_HELP = {
    auto: "自动推荐：gpt-image / qwen / seedream / flux 等走 Images API；gemini / nano-banana 等走 Chat 兼容；仅在端点或协议不匹配时回退一次。",
    images: "Images API：POST /v1/images/edits，以 multipart 上传原片、提示词和尺寸；兼容 b64_json 与图片 URL 两种返回。适合 gpt-image-1、Qwen-Image-Edit、SeedEdit、Flux Kontext 等。",
    chat: "Chat 兼容：POST /v1/chat/completions，将图片以 data URL 放入 messages，并从 message.images 或 content 中取回生成的图片。适合 Gemini 图像模型与 New API 兼容中转。",
  };
  const HIGHP_MODES = {
    cg: {
      label: "CG 电影感",
      title: "CG 电影感 · 通透高P",
      en: "Cinematic CG Transfer",
      description:
        "以原片人物的脸为身份依据，只把表现方式改成写实三维 CG 动画电影剧照：整体提亮去灰、通透冷调柔光、瓷白发光肌；眼睛在原有基础上略微放大并加清晰双眼皮与成束睫毛，鼻梁略挺、嘴唇轮廓更清晰并带水光渐变；PBR 皮肤带次表面散射与细腻毛孔，头发分束建模并带高光与透光边缘；85mm 人像镜头、柔和侧前主光 + 轮廓光、浅景深。严格保留脸型轮廓、五官相对位置与比例、眼眉走向、痣与特征点、发型发色，以及原有姿态、表情、视线、服装与背景。",
      goals: ["提亮去灰：瓷白通透肌、冷调柔光、干净高光", "眼略大 + 清晰双眼皮与成束睫毛；鼻梁略挺、唇形更清晰", "PBR 皮肤次表面散射、分束发光发丝、85mm 浅景深 CG 质感"],
      protects: ["脸型轮廓、五官相对位置与比例、眼眉走向、痣与特征点", "发型发色与身份辨识度", "原有姿态、表情、视线方向、服装与背景不变"],
      avoids: ["换脸、改变五官相对位置或身份辨识度", "改变姿态、服装、背景；塑料感或文字水印"],
    },
    unlimited: {
      label: "无底线美颜",
      title: "无底线美颜 · 放开脸型与身材",
      en: "Unlimited Beauty",
      description:
        "摄影师明确授权的放开模式：不再保留原始脸型与身材比例，按二次元审美极致重塑小 V 脸、大眼双眼皮、挺鼻、饱满水光唇、瓷白无瑕肌、天鹅颈、细腰与修长双腿；同时守住角色发型发色、服装与道具识别度，保证手部结构与成片质量不崩坏。",
      goals: ["脸型与五官极致重塑：大眼、小脸、挺鼻、饱满水光唇", "身材比例重塑：天鹅颈、窄肩、细腰、修长美腿、理想头身比", "瓷白无瑕肌、精致妆面、发丝与服装质感拉满"],
      protects: ["角色识别：发色、瞳色、妆容母题、服装轮廓与道具", "手部结构与握持关系（五指自然、不断肢）", "单张成片完整性（不崩坏、不加文字水印）"],
      avoids: ["五官扭曲、多指断肢、道具融化", "画面脏乱、拼贴、文字水印"],
    },
  };

  const ICONS = {
    sparkles:
      '<path d="M12 3.5l1.7 4.6 4.6 1.7-4.6 1.7L12 16.1l-1.7-4.6-4.6-1.7 4.6-1.7L12 3.5z"/><path d="M18.8 15.2l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8.8-2z"/>',
    feather:
      '<path d="M20.2 3.8c-3.5-.4-8.2 1.1-11.1 4-2.3 2.3-3.2 5.4-2.6 8.2L3 19.5 4.5 21l3.5-3.5c2.8.6 5.9-.3 8.2-2.6 2.9-2.9 4.4-7.6 4-11.1z"/><path d="M16 8l-7.5 7.5"/><path d="M9.5 14.5h4.5"/>',
    users:
      '<circle cx="9" cy="8" r="3.2"/><path d="M2.8 20c.4-3.2 2.8-5.2 6.2-5.2s5.8 2 6.2 5.2"/><circle cx="17" cy="9" r="2.4"/><path d="M16.2 14.8c2.8-.2 4.7 1.4 5.1 4.2"/>',
    moon:
      '<path d="M20.2 14.2A8.3 8.3 0 019.8 3.8a6.9 6.9 0 1010.4 10.4z"/><path d="M17 4.2l.5 1.3 1.3.5-1.3.5L17 7.8l-.5-1.3-1.3-.5 1.3-.5.5-1.3z"/>',
    check: '<path d="M4.5 12.5l5 5 10-11"/>',
    x: '<path d="M6 6l12 12M18 6L6 18"/>',
    alert:
      '<path d="M12 3.8L2.8 19.5h18.4L12 3.8z"/><path d="M12 9.5v4.6"/><circle cx="12" cy="16.8" r=".7" fill="currentColor" stroke="none"/>',
    info:
      '<circle cx="12" cy="12" r="9"/><path d="M12 11v5"/><circle cx="12" cy="7.8" r=".8" fill="currentColor" stroke="none"/>',
    shield:
      '<path d="M12 3l7 2.8v5.7c0 4.4-2.8 7.9-7 9.5-4.2-1.6-7-5.1-7-9.5V5.8L12 3z"/><path d="M8.8 12l2.2 2.2 4.3-4.5"/>',
    target:
      '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3.2"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/>',
    ban: '<circle cx="12" cy="12" r="9"/><path d="M5.8 5.8l12.4 12.4"/>',
    folder:
      '<path d="M3.5 7.5A2 2 0 015.5 5.5h4l2 2.2h7a2 2 0 012 2v8.3a2 2 0 01-2 2h-13a2 2 0 01-2-2V7.5z"/>',
    folderOpen:
      '<path d="M3.5 8V6.5a2 2 0 012-2h4l2 2.2h6.5a2 2 0 012 2V10"/><path d="M4.2 10.5h16.3a1 1 0 01.95 1.3l-1.8 6.6a2 2 0 01-1.93 1.45H5.6a2 2 0 01-2-2V10.5z"/>',
    settings:
      '<circle cx="12" cy="12" r="3.1"/><path d="M19.4 15a1.7 1.7 0 00.34 1.87l.06.06a2 2 0 11-2.83 2.83l-.06-.06a1.7 1.7 0 00-1.87-.34 1.7 1.7 0 00-1.03 1.56V21a2 2 0 11-4 0v-.09A1.7 1.7 0 009 19.36a1.7 1.7 0 00-1.87.34l-.06.06a2 2 0 11-2.83-2.83l.06-.06A1.7 1.7 0 004.64 15a1.7 1.7 0 00-1.56-1.03H3a2 2 0 110-4h.09A1.7 1.7 0 004.64 9a1.7 1.7 0 00-.34-1.87l-.06-.06a2 2 0 112.83-2.83l.06.06A1.7 1.7 0 009 4.64a1.7 1.7 0 001.03-1.56V3a2 2 0 114 0v.09A1.7 1.7 0 0015 4.64a1.7 1.7 0 001.87-.34l.06-.06a2 2 0 112.83 2.83l-.06.06A1.7 1.7 0 0019.36 9c.25.6.82 1.01 1.47 1.03H21a2 2 0 110 4h-.09a1.7 1.7 0 00-1.51.97z"/>',
    cloudCheck:
      '<path d="M7 18.5h9.6a4.2 4.2 0 00.8-8.32A6 6 0 005.9 9.9 4.4 4.4 0 007 18.5z"/><path d="M9.2 13.8l2 2 3.6-3.9"/>',
    cloudOff:
      '<path d="M6.5 18.5h10.2a4.1 4.1 0 001.2-8M5.6 10.2A4.4 4.4 0 007 18.5"/><path d="M3 3l18 18"/><path d="M9.5 5.3A6 6 0 0118.6 9"/>',
    layers:
      '<path d="M12 3.5l9 4.7-9 4.7-9-4.7 9-4.7z"/><path d="M3 12.2l9 4.7 9-4.7"/><path d="M3 16.2l9 4.7 9-4.7"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    trash:
      '<path d="M4.5 7h15M9.5 7V4.5h5V7M6.5 7l.8 12.5h9.4L17.5 7"/><path d="M10 11v5M14 11v5"/>',
    fileText:
      '<path d="M6 3.5h8l4 4V20.5H6V3.5z"/><path d="M14 3.5v4h4"/><path d="M9 12h6M9 15.5h6"/>',
    image:
      '<rect x="3.5" y="4.5" width="17" height="15" rx="3"/><circle cx="8.8" cy="9.6" r="1.5"/><path d="M4.5 17l4.6-4.4 3.4 3.2 2.7-2.5 4.3 4"/>',
    imagePlus:
      '<rect x="3" y="6" width="15" height="13" rx="3"/><circle cx="7.6" cy="10.2" r="1.4"/><path d="M3.8 16.6l4.1-3.9 3 2.8 2.4-2.2 3.9 3.6"/><path d="M19.5 2.8v5M17 5.3h5"/>',
    zap: '<path d="M13.2 2.8L4.8 13.5h6.3l-.9 7.7 8.9-11h-6.6l.7-7.4z"/>',
    stop: '<rect x="6" y="6" width="12" height="12" rx="2" fill="currentColor" stroke="none"/>',
    clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5.3l3.3 2"/>',
    wand:
      '<path d="M4.5 19.5l10.2-10.2"/><path d="M13.2 5.2l5.6 5.6"/><path d="M18.5 3.2l.6 1.7 1.7.6-1.7.6-.6 1.7-.6-1.7-1.7-.6 1.7-.6.6-1.7z"/><path d="M6.5 4.5l.4 1.2 1.2.4-1.2.4-.4 1.2-.4-1.2-1.2-.4 1.2-.4.4-1.2z"/>',
    chevrons: '<path d="M8.5 8l-4 4 4 4M15.5 8l4 4-4 4"/>',
    chevronRight: '<path d="M9 5l7 7-7 7"/>',
    chevronDown: '<path d="M5 9l7 7 7-7"/>',
    compare:
      '<rect x="3.5" y="5" width="17" height="14" rx="3"/><path d="M12 5v14"/><path d="M6.8 9.5l-2 2.5 2 2.5M17.2 9.5l2 2.5-2 2.5"/>',
    eye: '<path d="M2.5 12S6 5.05 12 5.05 21.5 12 21.5 12 18 18.95 12 18.95 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="3"/>',
    eyeOff:
      '<path d="M3 3l18 18"/><path d="M10.6 5.3A9.6 9.6 0 0112 5.05c6 0 9.5 6.95 9.5 6.95a17.7 17.7 0 01-2.8 3.8M6.4 7.2A17.5 17.5 0 002.5 12s3.5 6.95 9.5 6.95c1.1 0 2.2-.2 3.2-.55"/><path d="M9.9 9.9a3 3 0 004.2 4.2"/>',
    key: '<circle cx="8" cy="15.5" r="4"/><path d="M11 12.6l8.5-8.5M16.2 7.4l2.4 2.4M13.8 9.8l2 2"/>',
    refresh:
      '<path d="M20 11a8 8 0 00-14.5-4.5L4 8"/><path d="M4 4v4h4"/><path d="M4 13a8 8 0 0014.5 4.5L20 16"/><path d="M20 20v-4h-4"/>',
    grid:
      '<rect x="3.5" y="3.5" width="7" height="7" rx="2"/><rect x="13.5" y="3.5" width="7" height="7" rx="2"/><rect x="3.5" y="13.5" width="7" height="7" rx="2"/><rect x="13.5" y="13.5" width="7" height="7" rx="2"/>',
    bookOpen:
      '<path d="M12 6.2C10 4.6 7.4 4.2 4 4.5v14c3.4-.3 6 .1 8 1.7 2-1.6 4.6-2 8-1.7v-14c-3.4-.3-6 .1-8 1.7z"/><path d="M12 6.2v14"/>',
    lock: '<rect x="5" y="10.5" width="14" height="10" rx="2.5"/><path d="M8.5 10.5V8a3.5 3.5 0 017 0v2.5"/>',
    palette:
      '<path d="M12 3.2a8.8 8.8 0 000 17.6c1.2 0 2-.8 2-1.8 0-.9-.5-1.4-.5-2.1 0-1.1.8-1.8 2-1.8h2.2c1.8 0 3.1-1.4 3.1-3.4 0-4.6-3.8-8.5-8.8-8.5z"/><circle cx="7.8" cy="11.2" r="1"/><circle cx="10.3" cy="7.6" r="1"/><circle cx="14.4" cy="7.6" r="1"/><circle cx="16.8" cy="10.8" r="1"/>',
    star: '<path d="M12 3.2l2.6 5.6 6.1.7-4.5 4.2 1.2 6-5.4-3-5.4 3 1.2-6-4.5-4.2 6.1-.7L12 3.2z"/>',
    lightbulb: '<path d="M9 18h6M10 21h4"/><path d="M8.2 14.8a6.2 6.2 0 116.6.1c-.8.6-1.3 1.2-1.3 2.1h-4c0-.9-.5-1.5-1.3-2.2z"/>',
    crop: '<path d="M6.5 2.5v15h15"/><path d="M2.5 6.5h15v15"/>',
    download: '<path d="M12 3.5v11M7.5 10.5L12 15l4.5-4.5"/><path d="M4 19.5h16"/>',
    terminal: '<path d="M3.5 5.5h17v13h-17z" rx="2"/><path d="M7 10l3 2.5L7 15M12.5 15H17"/>',
    copy: '<rect x="8.5" y="8.5" width="11" height="11" rx="2"/><path d="M15.5 8.5v-2a2 2 0 00-2-2h-7a2 2 0 00-2 2v7a2 2 0 002 2h2"/>',
    external:
      '<path d="M14 4h6v6"/><path d="M20 4l-9 9"/><path d="M19 14v4a2 2 0 01-2 2H6a2 2 0 01-2-2V7a2 2 0 012-2h4"/>',
    qr: '<rect x="3.5" y="3.5" width="7" height="7" rx="1.3"/><rect x="13.5" y="3.5" width="7" height="7" rx="1.3"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.3"/><rect x="13.5" y="13.5" width="3" height="3" rx=".6"/><rect x="17.5" y="17.5" width="3" height="3" rx=".6"/><path d="M13.5 18.2h1.6M18.2 13.5v1.6"/>',
  };

  const LOGO_STAR =
    '<svg viewBox="0 0 48 48" aria-hidden="true"><path d="M22.2 8.5C23.4 17.2 26.3 20.2 34.9 21.5C26.3 22.8 23.4 25.8 22.2 34.5C21 25.8 18.1 22.8 9.5 21.5C18.1 20.2 21 17.2 22.2 8.5Z" fill="#fff" stroke="none"/><path d="M37.5 9.5C38.1 13.4 39.4 14.7 43.2 15.3C39.4 15.9 38.1 17.2 37.5 21.1C36.9 17.2 35.6 15.9 31.8 15.3C35.6 14.7 36.9 13.4 37.5 9.5Z" fill="#a9fff4" stroke="none"/></svg>';

  const tauriCore = window.__TAURI__ && window.__TAURI__.core;
  const IS_MOCK = !(tauriCore && typeof tauriCore.invoke === "function") && !!(window.__cosrelightMock && window.__cosrelightMock.invoke);
  const invoke = tauriCore && typeof tauriCore.invoke === "function" ? tauriCore.invoke.bind(tauriCore) : window.__cosrelightMock.invoke;

  function icon(name, cls = "") {
    return `<svg class="${cls}" viewBox="0 0 24 24" aria-hidden="true">${ICONS[name] || ICONS.sparkles}</svg>`;
  }

  function esc(value) {
    return String(value == null ? "" : value).replace(/[&<>"']/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[ch]));
  }

  function $(selector, root = document) {
    return root.querySelector(selector);
  }

  function $$(selector, root = document) {
    return Array.from(root.querySelectorAll(selector));
  }

  function clamp(value, min, max) {
    return Math.min(max, Math.max(min, value));
  }

  function truncate(text, max) {
    const chars = Array.from(String(text == null ? "" : text));
    return chars.length > max ? `${chars.slice(0, max).join("")}…` : chars.join("");
  }

  function normalizeError(error) {
    if (error == null) return "未知错误";
    if (typeof error === "string") return error;
    if (error.message) return String(error.message);
    try {
      return JSON.stringify(error);
    } catch (_) {
      return String(error);
    }
  }

  function normUrlBase(raw) {
    let base = String(raw || "").trim().replace(/\/+$/, "");
    if (!base) return "";
    if (!/^https?:\/\//i.test(base)) {
      const host = base.split("/")[0].split(":")[0].replace(/^\[|\]$/g, "");
      const local =
        host === "localhost" || host === "127.0.0.1" || host === "0.0.0.0" || host === "::1" || host.startsWith("192.168.") || host.startsWith("10.") || /^172\.(1[6-9]|2\d|3[01])\./.test(host);
      base = `${local ? "http://" : "https://"}${base}`;
    }
    let changed = true;
    while (changed) {
      changed = false;
      for (const suffix of ["/images/edits", "/images/generations", "/chat/completions", "/models"]) {
        const lower = base.toLowerCase();
        if (lower.endsWith(suffix)) {
          const cut = base.slice(0, base.length - suffix.length).replace(/\/+$/, "");
          if (/\/v1$/i.test(cut)) {
            base = cut;
            changed = true;
            break;
          }
        }
      }
    }
    return base.replace(/\/+$/, "");
  }

  function previewApiRoot(raw) {
    const base = normUrlBase(raw);
    if (!base) return "";
    return /\/v1$/i.test(base) ? base : `${base}/v1`;
  }

  function normBailianBase(raw) {
    let base = normUrlBase(String(raw || "").trim());
    if (!base) return "";
    let changed = true;
    while (changed) {
      changed = false;
      const lower = base.toLowerCase();
      for (const suffix of [
        "/api/v1/services/aigc/multimodal-generation/generation",
        "/services/aigc/multimodal-generation/generation",
        "/compatible-mode/v1",
        "/api/v1",
      ]) {
        if (lower.endsWith(suffix)) {
          base = base.slice(0, base.length - suffix.length).replace(/\/+$/, "");
          changed = true;
          break;
        }
      }
    }
    return base.replace(/\/+$/, "");
  }

  function previewBailianEndpoint(raw) {
    const base = normBailianBase(raw);
    if (!base) return "";
    return `${base}/api/v1/services/aigc/multimodal-generation/generation`;
  }

  function storageGet(key) {
    try {
      return window.localStorage.getItem(key);
    } catch (_) {
      return null;
    }
  }

  function storageSet(key, value) {
    try {
      window.localStorage.setItem(key, value);
    } catch (_) {
      /* storage can be disabled; the session still works */
    }
  }

  function readStoredModels() {
    try {
      const value = JSON.parse(storageGet("cosrelight.models") || "[]");
      return Array.isArray(value) ? value.filter((x) => typeof x === "string") : [];
    } catch (_) {
      return [];
    }
  }

  const initialSync = storageGet("cosrelight.syncAll");

  const state = {
    version: "0.4.0",
    platform: "windows",
    settings: null,
    presets: [],
    photos: [],
    activeId: null,
    nav: "studio",
    previewCache: new Map(),
    previewLoading: new Map(),
    previewSeq: new Map(),
    compareMode: "before",
    split: 50,
    syncAll: initialSync !== "0",
    draftOptions: { presetId: "natural", customPrompt: "", aspect: "original", cropFocus: "center", highpVariant: "cg", zoomSubject: false, outputCount: 2 },
    fetchedModels: readStoredModels(),
    bailianModels: [],
    batch: idleBatch(),
    importBusy: false,
    referenceBusy: false,
    configQr: null,
    configQrLoading: false,
    configQrError: null,
    configQrBusy: false,
    guideRendered: false,
    planOpen: false,
    logs: [],
    logFilter: "all",
    logDrawerOpen: false,
    unreadLogs: 0,
    hudSession: null,
    update: {
      checking: false,
      checked: false,
      info: null,
      installing: false,
      progress: null,
      error: null,
      installedResult: null,
    },
  };

  let modalKind = null;
  let settingsClearKey = false;
  let settingsDirty = false;
  let settingsSaving = false;
  let settingsProvider = "newapi";
  let settingsProviderDrafts = {};
  let pendingOptionSaves = new Map();
  let optionSaveTimer = null;

  const MAX_OUTPUT_COUNT = 6;
  const DEFAULT_OUTPUT_COUNT = 2;

  function clampOutputCount(value) {
    const n = Number(value);
    if (!Number.isFinite(n)) return DEFAULT_OUTPUT_COUNT;
    return Math.min(MAX_OUTPUT_COUNT, Math.max(1, Math.round(n)));
  }

  function activeProvider(settings = state.settings) {
    return settings && settings.provider === "bailian" ? "bailian" : "newapi";
  }

  function providerShortName(provider = activeProvider()) {
    return provider === "bailian" ? "百炼" : "New API";
  }

  function providerFullName(provider = activeProvider()) {
    return provider === "bailian" ? "阿里云百炼" : "New API";
  }

  function isAndroid() {
    return state.platform === "android";
  }

  function keyStorageLabel() {
    return isAndroid() ? "应用私有配置" : "Windows 凭据管理器";
  }

  function idleBatch() {
    return {
      running: false,
      cancelRequested: false,
      total: 0,
      done: 0,
      index: 0,
      succeeded: 0,
      failed: 0,
      currentId: null,
      currentName: "",
      startedAt: 0,
      photoStartedAt: 0,
      timer: null,
    };
  }

  /* ------------------------------------------------------------------ */
  /* Small selectors & helpers                                           */
  /* ------------------------------------------------------------------ */

  function getPhoto(id) {
    return state.photos.find((p) => p.id === id) || null;
  }

  function getActivePhoto() {
    return state.activeId ? getPhoto(state.activeId) : null;
  }

  function getPreset(id) {
    return state.presets.find((p) => p.id === id) || state.presets[0] || { id: "natural", name: "自然精修", slug: "natural", en: "", accent: "#6fe3c1", icon: "feather", tagline: "", description: "", goals: [], protects: [], avoids: [] };
  }

  function pickOptions(photo) {
    return {
      presetId: photo.presetId || "natural",
      customPrompt: photo.customPrompt || "",
      aspect: photo.aspect || "original",
      cropFocus: photo.cropFocus || "center",
      highpVariant: photo.highpVariant === "unlimited" ? "unlimited" : "cg",
      zoomSubject: !!photo.zoomSubject,
      outputCount: clampOutputCount(photo.outputCount),
    };
  }

  function highpMode(variant) {
    return HIGHP_MODES[variant === "unlimited" ? "unlimited" : "cg"];
  }

  function currentOptions() {
    const p = getActivePhoto();
    return p ? pickOptions(p) : { ...state.draftOptions };
  }

  function copyReferenceFields(target, source) {
    target.referencePath = (source && source.referencePath) || null;
    target.referenceName = (source && source.referenceName) || "";
    target.referenceWidth = Number(source && source.referenceWidth) || 0;
    target.referenceHeight = Number(source && source.referenceHeight) || 0;
    target.referenceThumb = (source && source.referenceThumb) || null;
  }

  function mergeReferenceUpdates(updatedPhotos) {
    for (const updated of updatedPhotos || []) {
      const photo = updated && getPhoto(updated.id);
      if (!photo) continue;
      copyReferenceFields(photo, updated);
    }
  }

  function referenceInfo(photo) {
    if (!photo || !photo.referencePath) return null;
    return {
      path: photo.referencePath,
      name: photo.referenceName || "参考图",
      width: Number(photo.referenceWidth) || 0,
      height: Number(photo.referenceHeight) || 0,
      thumb: photo.referenceThumb || null,
    };
  }

  function isConfigured() {
    const s = state.settings;
    if (!s || !s.hasApiKey) return false;
    if (activeProvider(s) === "bailian") return !!(s.bailianBaseUrl && s.bailianModel);
    return !!(s.baseUrl && s.model);
  }

  function isLocked() {
    return state.batch.running;
  }

  function sizeLabel(id) {
    const found = EXPORT_SIZES.find((s) => s.id === id);
    return found ? found.label : "模型原尺寸（推荐）";
  }

  function exportSummary() {
    const s = state.settings || {};
    const format = String(s.exportFormat || "jpg").toUpperCase();
    const size = sizeLabel(s.exportSize || "native").replace("（推荐）", "");
    const quality = s.exportFormat === "png" ? "无损" : `JPG 质量 ${s.jpegQuality || 93}`;
    return `${format} · ${size} · ${quality}`;
  }

  function formatDuration(ms) {
    if (!ms && ms !== 0) return "";
    return `${(ms / 1000).toFixed(1)}s`;
  }

  /* ------------------------------------------------------------------ */
  /* Toasts & modal plumbing                                             */
  /* ------------------------------------------------------------------ */

  function toast(message, type = "info", title = "") {
    const root = $("#toastRoot");
    if (!root) return;
    const icons = { success: "check", error: "alert", warning: "alert", info: "info" };
    const titles = { success: "完成", error: "出错了", warning: "注意", info: "提示" };
    const el = document.createElement("div");
    el.className = `toast ${type}`;
    el.setAttribute("role", type === "error" ? "alert" : "status");
    el.innerHTML = `<span class="toast-icon">${icon(icons[type] || "info")}</span><div class="toast-content"><strong>${esc(title || titles[type] || "提示")}</strong><p>${esc(message)}</p></div>`;
    root.appendChild(el);
    while (root.children.length > 3) root.removeChild(root.firstElementChild);
    const remove = () => {
      el.classList.add("leaving");
      window.setTimeout(() => el.remove(), 220);
    };
    el.addEventListener("click", remove);
    window.setTimeout(remove, type === "error" ? 6500 : 3600);
  }

  let modalHistorySuppressed = 0;

  // Modal history sentinel: Android's system Back gesture/button (which maps
  // to WebView history back) closes the open dialog/confirm instead of leaving
  // the app. Closing via buttons pops the sentinel so Back still exits normally
  // once no dialog is open.
  function pushModalHistory() {
    try {
      history.pushState({ cosModal: true }, "");
    } catch (_) {
      /* history API unavailable: modal buttons/nav still work */
    }
  }

  function dismissModalHistory() {
    try {
      if (history.state && history.state.cosModal) {
        modalHistorySuppressed += 1;
        history.back();
      }
    } catch (_) {
      /* ignore */
    }
  }

  function updateRailSettingsState() {
    const btn = $("#railSettingsBtn");
    if (btn) btn.classList.toggle("active", modalKind === "settings");
  }

  function handleAppPopState() {
    if (modalHistorySuppressed > 0) {
      modalHistorySuppressed -= 1;
      return;
    }
    if (modalKind === "settings") {
      // Back should always leave the dialog, never trap the user. Valid changes
      // are saved; invalid drafts are discarded with a toast.
      void handleSaveSettings({ forceClose: true, fromHistory: true });
    } else if (modalKind) {
      closeModal({ fromHistory: true });
    }
  }

  function closeModal({ fromHistory = false } = {}) {
    const root = $("#modalRoot");
    if (root) root.innerHTML = "";
    if (!fromHistory) dismissModalHistory();
    if (modalKind === "configqr") {
      // The QR SVG data URL embeds API keys in plain text; drop it as soon as
      // the dialog closes so it does not linger in memory or the DOM.
      state.configQr = null;
      state.configQrLoading = false;
      state.configQrError = null;
    }
    modalKind = null;
    settingsClearKey = false;
    settingsDirty = false;
    settingsSaving = false;
    updateRailSettingsState();
  }

  function openConfirm({ title, message, sub = "", confirmText = "确认", cancelText = "取消", danger = false, onConfirm }) {
    const root = $("#modalRoot");
    if (!root) return;
    root.innerHTML = `<div class="modal-backdrop" id="confirmBackdrop">
      <div class="modal small" role="alertdialog" aria-modal="true" aria-labelledby="confirmTitle">
        <div class="modal-head">
          <div><span class="eyebrow">PLEASE CONFIRM</span><h2 id="confirmTitle">${esc(title)}</h2></div>
          <button class="modal-close" id="confirmCloseBtn" type="button" title="关闭">${icon("x")}</button>
        </div>
        <div class="confirm-body">
          <p>${esc(message)}</p>
          ${sub ? `<p class="confirm-sub">${esc(sub)}</p>` : ""}
        </div>
        <div class="confirm-foot">
          <button class="btn btn-ghost" id="confirmCancelBtn" type="button">${esc(cancelText)}</button>
          <button class="btn ${danger ? "btn-danger-solid" : "btn-primary"}" id="confirmOkBtn" type="button">${esc(confirmText)}</button>
        </div>
      </div>
    </div>`;
    modalKind = "confirm";
    pushModalHistory();
    const backdrop = $("#confirmBackdrop");
    const close = () => {
      if (modalKind === "confirm") closeModal();
    };
    $("#confirmCloseBtn").addEventListener("click", close);
    $("#confirmCancelBtn").addEventListener("click", close);
    backdrop.addEventListener("click", (e) => {
      if (e.target === backdrop) close();
    });
    $("#confirmOkBtn").addEventListener("click", async () => {
      closeModal();
      if (typeof onConfirm === "function") await onConfirm();
    });
    window.setTimeout(() => $("#confirmCancelBtn")?.focus(), 30);
  }

  /* ------------------------------------------------------------------ */
  /* Navigation                                                          */
  /* ------------------------------------------------------------------ */

  function setNav(nav) {
    if (!["studio", "gallery", "guide"].includes(nav)) return;
    // Tapping the bottom navigation while a dialog is open leaves the dialog
    // and goes to the requested page (saving valid settings, discarding an
    // invalid draft instead of trapping the user behind validation errors).
    if (modalKind) {
      if (modalKind === "settings" && settingsDirty) {
        void handleSaveSettings({ forceClose: true });
      } else {
        closeModal();
      }
    }
    state.nav = nav;
    $$(".rail-item[data-nav]").forEach((btn) => btn.classList.toggle("active", btn.dataset.nav === nav));
    $$(".view").forEach((view) => view.classList.toggle("active", view.id === `view-${nav}`));
    if (nav === "studio") {
      refreshStudio();
      window.requestAnimationFrame(fitCompareFrame);
    } else if (nav === "gallery") {
      renderGallery();
    } else if (nav === "guide") {
      if (!state.guideRendered) renderGuide();
    }
  }

  /* ------------------------------------------------------------------ */
  /* Topbar + rail                                                       */
  /* ------------------------------------------------------------------ */

  function renderTopbar() {
    if (!state.settings) return;
    const configured = isConfigured();
    const providerName = providerShortName(activeProvider(state.settings));
    const pill = $("#gatewayPill");
    pill.className = `gateway-pill ${configured ? "online" : "offline"}`;
    // Privacy: the main UI never shows the configured gateway address.
    pill.innerHTML = `${icon(configured ? "cloudCheck" : "cloudOff")}<span>${configured ? `${providerName} 已配置` : `${providerName} 未配置`}</span><span class="pill-dot"></span>`;
    pill.title = configured ? `${providerName} 已配置，点击查看或修改连接设置` : `点击配置${providerFullName(activeProvider(state.settings))}地址、API Key 与模型`;

    const outputBtn = $("#outputBtn");
    outputBtn.hidden = isAndroid();
    outputBtn.innerHTML = `${icon("folder")}<span>成片目录</span>`;
    outputBtn.title = `打开成片目录：${state.settings.outputDir || ""}`;

    const settingsBtn = $("#settingsBtn");
    settingsBtn.innerHTML = `${icon("settings")}<span>设置</span>`;

    const count = $("#sessionCount");
    if (count) count.textContent = `${state.photos.length} 张`;
    const version = $("#railVersion");
    if (version) version.textContent = `v${state.version || "0.4.0"}`;
    updateNavBadges();
    updateLogButton();
    updateTopbarButton();
  }

  function updateNavBadges() {
    const badge = $("#railGalleryBadge");
    if (!badge) return;
    const done = state.photos.filter((p) => p.outputPath).length;
    badge.hidden = done === 0;
    badge.textContent = done > 99 ? "99+" : String(done);
  }

  /* ------------------------------------------------------------------ */
  /* Interaction log drawer                                              */
  /* ------------------------------------------------------------------ */

  const LOG_STAGE_LABELS = {
    start: "开始",
    prompt: "提示词",
    request: "请求",
    candidate: "候选",
    fallback: "回退",
    retry: "重试",
    response: "响应",
    result: "整理",
    save: "保存",
    done: "完成",
    error: "失败",
    cancel: "已停止",
    test: "连接测试",
    models: "模型列表",
  };

  function redactLogText(raw) {
    return String(raw == null ? "" : raw)
      .replace(/https?:\/\/[^\s"'<>）】，。；]+/gi, "[地址已隐藏]")
      .replace(/\bsk-[A-Za-z0-9_-]{6,}/g, "[Key已隐藏]");
  }

  function shortLogTime(ts) {
    const match = /(\d{2}:\d{2}:\d{2})/.exec(String(ts || ""));
    return match ? match[1] : String(ts || "");
  }

  function updateLogButton() {
    const btn = $("#logsBtn");
    if (!btn) return;
    btn.className = `top-btn log-btn${state.logDrawerOpen ? " active" : ""}${state.batch.running ? " live" : ""}`;
    const badge = state.unreadLogs > 0 ? `<em class="log-unread">${state.unreadLogs > 99 ? "99+" : state.unreadLogs}</em>` : state.batch.running ? `<em class="log-live-dot"></em>` : "";
    btn.innerHTML = `${icon("terminal")}<span>日志</span>${badge}`;
    btn.title = state.logDrawerOpen ? "收起模型交互日志 (Ctrl+L)" : "查看模型交互日志 (Ctrl+L)";
    btn.setAttribute("aria-expanded", state.logDrawerOpen ? "true" : "false");
  }

  function renderLogList(scrollBottom = false) {
    const list = $("#logList");
    if (!list) return;
    const atBottom = list.scrollHeight - list.scrollTop - list.clientHeight < 90;
    const logs = state.logs || [];
    const entries = state.logFilter === "current" ? (state.activeId ? logs.filter((e) => e.photoId === state.activeId) : []) : logs;
    const count = $("#logCount");
    if (count) count.textContent = `${entries.length} 条${state.logFilter === "current" ? " · 当前照片" : ""}`;
    $$(".log-filter").forEach((btn) => btn.classList.toggle("active", btn.dataset.logFilter === state.logFilter));
    if (!entries.length) {
      list.innerHTML = `<div class="log-empty">${icon("terminal")}<strong>${state.logFilter === "current" ? "当前照片还没有交互日志" : "暂无交互日志"}</strong><span>${
        state.logFilter === "current" ? "选中一张照片并开始精修后，这里会显示它的提示词、请求、回退、重试与保存过程。" : "完成连接测试或开始精修后，这里会实时显示与大模型的交互过程。日志不会记录 API 地址与密钥。"
      }</span></div>`;
      return;
    }
    list.innerHTML = entries
      .map((entry) => {
        const level = ["success", "warn", "error", "info"].includes(entry.level) ? entry.level : "info";
        const stageLabel = LOG_STAGE_LABELS[entry.stage] || entry.stage || "过程";
        const message = redactLogText(entry.message || "");
        const detail = redactLogText(entry.detail || "");
        const longCls = detail.length > 110 ? "clamp" : "";
        return `<div class="log-entry lvl-${level}">
          <div class="log-meta">
            <span class="log-time" title="${esc(entry.ts || "")}">${esc(shortLogTime(entry.ts))}</span>
            <span class="log-badge">${esc(stageLabel)}</span>
            ${entry.photoName ? `<span class="log-photo" title="${esc(entry.photoName)}">${esc(truncate(entry.photoName, 24))}</span>` : `<span class="log-photo log-photo-none">全局</span>`}
          </div>
          <div class="log-msg">${esc(message)}</div>
          ${detail ? `<div class="log-detail ${longCls}"${longCls ? ' title="点击展开 / 收起"' : ""}>${esc(detail)}</div>` : ""}
        </div>`;
      })
      .join("");
    $$(".log-detail.clamp", list).forEach((el) => {
      el.addEventListener("click", () => el.classList.toggle("expanded"));
    });
    if (scrollBottom || atBottom) list.scrollTop = list.scrollHeight;
  }

  function updateLogFilterButtons() {
    $$(".log-filter").forEach((btn) => btn.classList.toggle("active", btn.dataset.logFilter === state.logFilter));
  }

  function openLogDrawer(open) {
    state.logDrawerOpen = !!open;
    const drawer = $("#logDrawer");
    if (drawer) {
      drawer.classList.toggle("open", state.logDrawerOpen);
      drawer.setAttribute("aria-hidden", state.logDrawerOpen ? "false" : "true");
    }
    if (state.logDrawerOpen) {
      state.unreadLogs = 0;
      updateLogFilterButtons();
      renderLogList(true);
    }
    updateLogButton();
  }

  function toggleLogDrawer() {
    openLogDrawer(!state.logDrawerOpen);
  }

  function pushLogEntry(entry) {
    if (!entry || !entry.message) return;
    if (entry.id && state.logs.some((e) => e.id === entry.id)) return;
    state.logs.push(entry);
    if (state.logs.length > 400) {
      const removed = state.logs.length - 400;
      state.logs.splice(0, removed);
      if (state.hudSession) state.hudSession.startIndex = Math.max(0, state.hudSession.startIndex - removed);
    }
    if (!state.logDrawerOpen) state.unreadLogs = Math.min(99, state.unreadLogs + 1);
    updateLogButton();
    if (state.logDrawerOpen) renderLogList(false);
    // Main-screen live HUD: append the event that belongs to the running photo.
    if (state.hudSession && entry.photoId === state.hudSession.photoId && document.getElementById("hudLogList")) {
      state.hudSession.count = (state.hudSession.count || 0) + 1;
      appendHudLine(entry, true);
    }
  }

  function logsToText() {
    return (state.logs || [])
      .map((entry) => {
        const stage = LOG_STAGE_LABELS[entry.stage] || entry.stage || "过程";
        const photo = entry.photoName ? ` [${entry.photoName}]` : "";
        const detail = redactLogText(entry.detail || "");
        return `[${entry.ts || ""}] [${stage}]${photo} ${redactLogText(entry.message || "")}${detail ? `\n    ${detail.replace(/\n/g, "\n    ")}` : ""}`;
      })
      .join("\n");
  }

  async function copyLogs() {
    if (!state.logs.length) {
      toast("暂无日志可复制。", "info");
      return;
    }
    const text = logsToText();
    let ok = false;
    try {
      if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {
        await navigator.clipboard.writeText(text);
        ok = true;
      }
    } catch (_) {
      ok = false;
    }
    if (!ok) {
      try {
        const area = document.createElement("textarea");
        area.value = text;
        area.style.position = "fixed";
        area.style.opacity = "0";
        document.body.appendChild(area);
        area.select();
        ok = document.execCommand("copy");
        area.remove();
      } catch (_) {
        ok = false;
      }
    }
    toast(ok ? `已复制 ${state.logs.length} 条交互日志（不含地址与密钥）。` : "复制失败，请手动选择日志文本复制。", ok ? "success" : "warning");
  }

  async function clearLogPanel() {
    try {
      await invoke("clear_logs");
    } catch (error) {
      console.warn("CosRelight: clear_logs failed", error);
    }
    state.logs = [];
    state.unreadLogs = 0;
    renderLogList(true);
    updateLogButton();
    toast("交互日志已清空。", "info");
  }

  function bindLogDrawer() {
    $("#logCloseBtn")?.addEventListener("click", () => openLogDrawer(false));
    $("#logClearBtn")?.addEventListener("click", clearLogPanel);
    $("#logCopyBtn")?.addEventListener("click", copyLogs);
    $$(".log-filter").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.logFilter = btn.dataset.logFilter === "current" ? "current" : "all";
        renderLogList(true);
      });
    });
  }

  function refreshStudio() {
    renderStudioToolbar();
    renderViewer();
    renderCandidates();
    renderQueue();
    renderInspector();
  }

  function renderAll() {
    renderTopbar();
    updateNavBadges();
    if (state.nav === "studio") refreshStudio();
    else if (state.nav === "gallery") renderGallery();
    else if (state.nav === "guide" && !state.guideRendered) renderGuide();
  }

  /* ------------------------------------------------------------------ */
  /* Stage toolbar                                                       */
  /* ------------------------------------------------------------------ */

  function statusChip(p) {
    if (p.status === "processing") return `<span class="status-chip processing"><span class="chip-spinner"></span>精修中</span>`;
    if (p.status === "done") return `<span class="status-chip done">${icon("check")}已完成</span>`;
    if (p.status === "failed") return `<span class="status-chip failed">${icon("alert")}未完成</span>`;
    return `<span class="status-chip pending">待精修</span>`;
  }

  function renderStudioToolbar() {
    const toolbar = $("#stageToolbar");
    if (!toolbar) return;
    const p = getActivePhoto();
    const preset = p ? getPreset(p.presetId) : null;
    const processing = !!p && p.status === "processing";
    const canCompare = !!p && !!p.outputPath && !processing;
    const mode = canCompare ? state.compareMode : "before";

    const meta = p
      ? `<span>${p.width || "?"} × ${p.height || "?"}</span><i></i><span>${esc(preset.name)}</span>${p.zoomSubject ? `<i></i><span>拉近人物</span>` : ""}${p.referencePath ? `<i></i><span>参考图</span>` : ""}${Array.isArray(p.candidates) && p.candidates.length > 1 ? `<i></i><span>候选 ${Math.min(Number(p.selectedCandidate) || 0, p.candidates.length - 1) + 1}/${p.candidates.length}</span>` : ""}${p.outputWidth ? `<i></i><span>成片 ${p.outputWidth} × ${p.outputHeight}</span>` : ""}${p.durationMs ? `<i></i><span>${formatDuration(p.durationMs)}</span>` : ""}${p.modelUsed ? `<i></i><span>${esc(p.modelUsed)}</span>` : ""}`
      : `<span>支持 JPG / PNG / WebP / TIFF 与相机 RAW（CR2 / CR3 / NEF / ARW / RAF / DNG 等） · 可多选或直接拖入</span>`;

    toolbar.innerHTML = `
      <div class="stage-title">
        <span class="eyebrow">${icon("sparkles")} RETOUCH STUDIO</span>
        <div class="stage-name-row">
          <h1 title="${esc(p ? p.name : "")}">${p ? esc(p.name) : "等待导入原片"}</h1>
          ${p ? statusChip(p) : ""}
        </div>
        <div class="stage-meta">${meta}</div>
      </div>
      <div class="stage-actions">
        ${
          p
            ? `<div class="segmented compare-seg" role="group" aria-label="对比模式">
                <button type="button" data-compare="before" class="${mode === "before" ? "active" : ""}" ${canCompare ? "" : "disabled"}>原图</button>
                <button type="button" data-compare="split" class="${mode === "split" ? "active" : ""}" ${canCompare ? "" : "disabled"}>对比</button>
                <button type="button" data-compare="after" class="${mode === "after" ? "active" : ""}" ${canCompare ? "" : "disabled"}>成片</button>
              </div>`
            : ""
        }
        ${p && p.outputPath && !isAndroid() ? `<button type="button" class="icon-btn" id="revealOutputBtn" title="在资源管理器中显示成片">${icon("folderOpen")}</button>` : ""}
      </div>`;

    $$("[data-compare]", toolbar).forEach((btn) => {
      btn.addEventListener("click", () => {
        if (!canCompare) return;
        const next = btn.dataset.compare;
        state.compareMode = next;
        state.split = next === "before" ? 0 : next === "after" ? 100 : 50;
        renderStudioToolbar();
        renderViewer();
      });
    });
    $("#revealOutputBtn", toolbar)?.addEventListener("click", () => {
      if (p && p.outputPath) openLocation(p.outputPath);
    });
  }

  async function openLocation(path) {
    try {
      await invoke("open_file_location", { path });
    } catch (error) {
      toast(normalizeError(error), "error");
    }
  }

  async function openOutputDir() {
    try {
      await invoke("open_output_dir");
    } catch (error) {
      toast(normalizeError(error), "error");
    }
  }

  /* ------------------------------------------------------------------ */
  /* Viewer                                                              */
  /* ------------------------------------------------------------------ */

  function emptyStateHtml() {
    return `<div class="empty-state">
      <div class="hero-art" aria-hidden="true">
        <span class="hero-ring r0"></span>
        <span class="hero-ring r1"></span>
        <span class="hero-ring r2"></span>
        <div class="hero-core">${LOGO_STAR}</div>
        <span class="hero-tag t1">${icon("feather")} 自然精修</span>
        <span class="hero-tag t2">${icon("sparkles")} 高P 成片</span>
        <span class="hero-tag t3">${icon("users")} 漫展净场</span>
        <span class="hero-tag t4">${icon("moon")} 氛围写真</span>
      </div>
      <div class="empty-eyebrow">STEP 01 · 导入漫展原片</div>
      <h2>把漫展场照，<br /><em>交给光与细节。</em></h2>
      <p>批量导入原片，选一套方案，CosRelight 会把「提亮脸、守住神态、净场、成片交付」串成一条自动流水线。原片不被修改，成片自动另存。</p>
      <div class="empty-actions">
        <button class="btn btn-primary btn-lg" id="emptyImportBtn" type="button" data-import-trigger ${state.importBusy ? "disabled" : ""}>${icon("plus")} 选择原片</button>
        <button class="btn btn-ghost btn-lg" id="emptyGuideBtn" type="button">${icon("bookOpen")} 看看怎么用</button>
      </div>
      <div class="empty-feats">
        <span>${icon("shield")} 保留本人神态与结构</span>
        <span>${icon("palette")} 四套精修方案</span>
        <span>${icon("cloudCheck")} New API / 百炼直连</span>
        <span>${icon("layers")} 批量队列 + 对照验收</span>
      </div>
    </div>`;
  }

  function bindEmptyState() {
    $("#emptyImportBtn")?.addEventListener("click", handleImport);
    $("#emptyGuideBtn")?.addEventListener("click", () => setNav("guide"));
  }

  /* ------------------------------------------------------------------ */
  /* Live processing HUD (main-screen logs)                              */
  /* ------------------------------------------------------------------ */

  const HUD_STEPS = [
    { code: "PROMPT", label: "提示词编译" },
    { code: "REQUEST", label: "模型请求" },
    { code: "RENDER", label: "整理成片" },
    { code: "DELIVER", label: "保存完成" },
  ];

  const HUD_STAGE_STEP = {
    start: 0,
    prompt: 0,
    request: 1,
    candidate: 1,
    retry: 1,
    fallback: 1,
    response: 2,
    result: 2,
    save: 3,
    done: 3,
  };

  const HUD_STAGE_PHASE = {
    start: "初始化精修管线，装载方案与保护规则…",
    prompt: "提示词与契约已编译，正在建立模型请求…",
    request: "请求已发送，等待图像大模型生成…",
    candidate: "正在生成候选成片，逐张拉取结果…",
    retry: "参数被网关拒绝，正在自动去参重试…",
    fallback: "协议不匹配，正在切换备用链路…",
    response: "图片已接收，正在整理成片…",
    result: "正在裁切、缩放与编码成片…",
    save: "成片已写入目录，正在刷新预览…",
    done: "精修完成",
    error: "交互失败，请查看错误详情",
    cancel: "任务已中止",
  };

  const HUD_PARTICLES = Array.from({ length: 18 }, (_, i) => ({
    x: (i * 37 + 11) % 100,
    delay: -(((i * 7) % 19) * 0.55).toFixed(2),
    dur: (5 + (i % 5) * 1.35).toFixed(2),
    size: 2 + ((i * 3) % 4),
    drift: (((i % 3) - 1) * 34).toFixed(0),
    opacity: (0.25 + ((i * 13) % 50) / 100).toFixed(2),
  }));

  function hudLevel(level) {
    return ["success", "warn", "error", "info"].includes(level) ? level : "info";
  }

  function hudLineInner(entry) {
    const stageLabel = LOG_STAGE_LABELS[entry.stage] || entry.stage || "过程";
    const message = redactLogText(entry.message || "");
    const detail = redactLogText(entry.detail || "");
    return `<span class="hud-t">${esc(shortLogTime(entry.ts))}</span><span class="hud-b">${esc(stageLabel)}</span><span class="hud-x"><b>${esc(message)}</b>${detail ? `<em title="${esc(detail)}">${esc(detail)}</em>` : ""}</span>`;
  }

  function updateHudCount() {
    const el = $("#hudLogCount");
    if (el) el.textContent = `${(state.hudSession && state.hudSession.count) || 0} LINES`;
  }

  function updateHudStage(stage) {
    const hud = $(".processing-hud");
    if (!hud) return;
    const idx = HUD_STAGE_STEP[stage];
    if (idx !== undefined) {
      const allDone = stage === "done";
      $$(".hud-step", hud).forEach((el, i) => {
        el.classList.toggle("done", i < idx || (allDone && i <= idx));
        el.classList.toggle("active", !allDone && i === idx);
        el.classList.toggle("complete", allDone && i === idx);
      });
    }
    const phase = $("#hudPhase");
    if (phase && HUD_STAGE_PHASE[stage]) phase.textContent = HUD_STAGE_PHASE[stage];
    hud.dataset.stage = stage || "start";
    hud.classList.toggle("hud-danger", stage === "error" || stage === "cancel");
  }

  function appendHudLine(entry, animate = true) {
    const list = $("#hudLogList");
    if (!list) return;
    const placeholder = list.querySelector(".hud-placeholder");
    if (placeholder) placeholder.remove();
    $$(".hud-line.latest", list).forEach((el) => el.classList.remove("latest"));
    const line = document.createElement("div");
    line.className = `hud-line lvl-${hudLevel(entry.level)} latest${animate ? " hud-in" : ""}`;
    line.innerHTML = hudLineInner(entry);
    list.appendChild(line);
    while (list.children.length > 9) list.removeChild(list.firstElementChild);
    list.scrollTop = list.scrollHeight;
    updateHudStage(entry.stage || "start");
    updateHudCount();
  }

  function hydrateHud() {
    const list = $("#hudLogList");
    if (!list) return;
    const session = state.hudSession;
    const entries = session ? state.logs.slice(session.startIndex).filter((entry) => entry.photoId === session.photoId) : [];
    if (session) session.count = entries.length;
    if (!entries.length) {
      list.innerHTML = `<div class="hud-placeholder"><span class="hud-typing"><i></i><i></i><i></i></span><span>正在建立模型交互通道，等待后端日志流…</span></div>`;
      updateHudStage("start");
    } else {
      list.innerHTML = entries
        .slice(-9)
        .map((entry) => `<div class="hud-line lvl-${hudLevel(entry.level)}${entry === entries[entries.length - 1] ? " latest" : ""}">${hudLineInner(entry)}</div>`)
        .join("");
      updateHudStage(entries[entries.length - 1].stage || "start");
      list.scrollTop = list.scrollHeight;
    }
    updateHudCount();
  }

  function renderViewer() {
    const viewer = $("#viewer");
    if (!viewer) return;
    const p = getActivePhoto();
    if (!p) {
      viewer.classList.remove("is-processing");
      state.hudSession = null;
      viewer.innerHTML = emptyStateHtml();
      bindEmptyState();
      return;
    }

    const preview = state.previewCache.get(p.id);
    const processing = p.status === "processing";
    viewer.classList.toggle("is-processing", processing);
    if (!preview || !preview.before) {
      viewer.innerHTML = `<div class="viewer-canvas"><div class="viewer-loading"><div class="spinner"></div><span>正在准备预览…</span></div></div>`;
      return;
    }

    const hasAfter = !!preview.after && !!p.outputPath;
    let mode = state.compareMode;
    if (processing || !hasAfter) mode = "before";
    if (mode === "after" && !preview.after) mode = "before";
    const candidates = Array.isArray(p.candidates) ? p.candidates : [];
    const selectedIdx = candidates.length ? Math.min(Math.max(Number(p.selectedCandidate) || 0, 0), candidates.length - 1) : 0;
    const candidateNote = candidates.length > 1 ? ` · 候选 ${selectedIdx + 1}/${candidates.length}` : "";

    let canvas = "";
    if (mode === "split") {
      const tag = `${p.aspect && p.aspect !== "original" ? "原图 · 同裁剪" : "原图"}${p.zoomSubject ? " · 拉近构图" : ""}`;
      canvas = `<div class="viewer-canvas">
        <div class="compare-frame" id="compareFrame" style="--split:${clamp(state.split, 0, 100)}%">
          <img class="compare-layer after" id="compareAfterImg" src="${preview.after}" alt="成片" draggable="false" />
          <img class="compare-layer before" src="${preview.before}" alt="原图" draggable="false" />
          <div class="compare-handle"><span class="handle-knob">${icon("chevrons")}</span></div>
          <span class="compare-tag left" id="compareTagLeft">${tag}</span>
          <span class="compare-tag right" id="compareTagRight">成片${candidateNote}</span>
        </div>
      </div>
      <div class="viewer-compare-hint">拖动中线对比 · 双击复位</div>`;
    } else {
      const isAfter = mode === "after";
      const src = isAfter ? preview.after : preview.before;
      let badge;
      if (processing) badge = `${icon("wand")} 正在精修 · ${esc(getPreset(p.presetId).name)}${p.zoomSubject ? " · 拉近人物" : ""}${p.referencePath ? " · 参考图" : ""}`;
      else if (isAfter) badge = `${icon("sparkles")} 成片${candidateNote}${p.outputWidth ? ` · ${p.outputWidth}×${p.outputHeight}` : ""}`;
      else badge = `${icon("image")} 原图${p.aspect && p.aspect !== "original" ? " · 同裁剪" : ""}${p.zoomSubject ? " · 拉近构图" : ""}${p.referencePath ? " · 带参考图" : ""}${hasAfter ? "" : " · 未精修"}`;
      canvas = `<div class="viewer-canvas">
        <div class="single-frame">
          <img src="${src}" alt="${isAfter ? "成片" : "原图"}" draggable="false" />
          <span class="frame-badge ${isAfter ? "after" : ""}">${badge}</span>
        </div>
      </div>`;
    }

    let overlays = "";
    if (processing) {
      const preset = getPreset(p.presetId);
      const isHighp = preset.id === "highp";
      const variantLabel = isHighp ? ` · ${highpMode(p.highpVariant).label}` : "";
      const elapsed = Math.max(0, (Date.now() - (state.batch.photoStartedAt || Date.now())) / 1000).toFixed(1);
      if (!state.hudSession || state.hudSession.photoId !== p.id) {
        state.hudSession = { photoId: p.id, startIndex: state.logs.length, count: 0 };
      }
      const particles = HUD_PARTICLES.map((x) => `<i style="--x:${x.x}%;--d:${x.delay}s;--t:${x.dur}s;--s:${x.size}px;--drift:${x.drift}px;--o:${x.opacity}"></i>`).join("");
      const steps = HUD_STEPS.map(
        (step, i) => `<div class="hud-step" data-hud-step="${i}"><span class="hud-step-node"><i></i></span><span class="hud-step-copy"><em>${step.code}</em><b>${step.label}</b></span></div>`
      ).join("");
      const batchChip = state.batch.running && state.batch.total > 1 ? `<span class="hud-chip hud-chip-batch">SEQ ${String(state.batch.index || 1).padStart(2, "0")} / ${String(state.batch.total).padStart(2, "0")}</span>` : "";
      overlays += `<div class="processing-hud" data-stage="start">
        <div class="hud-fx" aria-hidden="true">
          <span class="hud-grid"></span>
          <span class="hud-beam"></span>
          <span class="hud-scanline"></span>
          <span class="hud-corner tl"></span><span class="hud-corner tr"></span><span class="hud-corner bl"></span><span class="hud-corner br"></span>
          <span class="hud-particles">${particles}</span>
        </div>
        <div class="hud-head">
          <div class="hud-title">
            <span class="hud-orb"><i></i></span>
            <div>
              <span class="hud-kicker">NEURAL RETOUCH ENGINE <em>· LIVE</em></span>
              <strong>AI 精修进行中<span class="hud-dots"><i>.</i><i>.</i><i>.</i></span></strong>
            </div>
          </div>
          <div class="hud-metrics">
            ${batchChip}
            <span class="hud-chip hud-chip-name" title="${esc(p.name)}">${esc(truncate(p.name, 20))}</span>
            <span class="hud-chip hud-chip-accent">${esc(preset.name)}${esc(variantLabel)}${p.zoomSubject ? " · 拉近人物" : ""}${p.referencePath ? " · 参考图" : ""}</span>
            <span class="hud-chip hud-chip-timer">T+ <b id="procElapsed">${elapsed}s</b></span>
          </div>
        </div>
        <div class="hud-steps">${steps}</div>
        <div class="hud-console">
          <div class="hud-console-bar">
            <div class="hud-console-label">
              <span class="hud-rec"></span>
              <span class="hud-console-title">LIVE MODEL TRACE</span>
              <em>模型交互实时日志</em>
              <span class="hud-eq" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></span>
            </div>
            <div class="hud-console-actions">
              <button class="hud-mini-btn" id="viewerLogBtn" type="button" title="在右侧打开完整日志">${icon("terminal")} 展开日志</button>
              <button class="hud-mini-btn hud-mini-stop" id="viewerStopBtn" type="button" data-stop-batch ${state.batch.cancelRequested ? "disabled" : ""}>${icon("stop")} ${state.batch.cancelRequested ? "正在停止…" : "停止"}</button>
            </div>
          </div>
          <div class="hud-console-body" id="hudLogList"></div>
          <div class="hud-console-foot">
            <span class="hud-progress"><i></i></span>
            <span class="hud-phase" id="hudPhase">${HUD_STAGE_PHASE.start}</span>
            <span class="hud-cursor" aria-hidden="true"></span>
            <span class="hud-line-count" id="hudLogCount">0 LINES</span>
          </div>
        </div>
      </div>`;
    } else if (p.status === "failed" && p.error) {
      overlays += `<div class="viewer-error">
        <div class="ve-icon">${icon("alert")}</div>
        <div><strong>本次精修未完成</strong><p>${esc(p.error)}</p></div>
        <button class="btn btn-small btn-ghost" id="retryBtn" type="button" ${state.batch.running ? "disabled" : ""}>${icon("refresh")} 重试</button>
      </div>`;
    }

    viewer.innerHTML = canvas + overlays;
    $("#viewerStopBtn", viewer)?.addEventListener("click", requestStopBatch);
    $("#viewerLogBtn", viewer)?.addEventListener("click", () => openLogDrawer(true));
    $("#retryBtn", viewer)?.addEventListener("click", () => {
      if (!state.batch.running) runBatch(true);
    });
    if (processing) hydrateHud();
    if (mode === "split") bindCompare();
  }

  /* Candidate output strip (multiple generated candidates per retouch run) */
  function renderCandidates() {
    const bar = $("#candidateBar");
    if (!bar) return;
    const p = getActivePhoto();
    const candidates = p && Array.isArray(p.candidates) ? p.candidates : [];
    if (!p || candidates.length <= 1) {
      bar.hidden = true;
      bar.innerHTML = "";
      return;
    }
    const selected = Math.min(Math.max(Number(p.selectedCandidate) || 0, 0), candidates.length - 1);
    const locked = state.batch.running || state.importBusy || p.status === "processing";
    bar.hidden = false;
    bar.innerHTML = `<div class="candidate-head">
        <span class="candidate-title">${icon("layers")} 候选成片 <em>${candidates.length} 张 · 点选切换</em></span>
        <span class="candidate-hint">当前显示候选 ${selected + 1}/${candidates.length}；选中的候选会同步到作品库与成片路径</span>
      </div>
      <div class="candidate-list" role="listbox" aria-label="候选成片">
        ${candidates
          .map((c, i) => {
            const active = i === selected;
            const dims = c.width && c.height ? `${c.width}×${c.height}` : "已生成";
            return `<button type="button" class="candidate-card ${active ? "active" : ""}" data-candidate-index="${i}" role="option" aria-selected="${active ? "true" : "false"}" ${locked ? "disabled" : ""} title="切换到候选 ${i + 1}（${dims}）">
              <span class="candidate-thumb">
                ${c.thumb ? `<img src="${c.thumb}" alt="候选 ${i + 1}" draggable="false" />` : `<span class="candidate-placeholder">${icon("image")}</span>`}
                <i class="candidate-num">${i + 1}</i>
                ${active ? `<span class="candidate-check">${icon("check")}</span>` : ""}
              </span>
              <span class="candidate-meta"><strong>候选 ${i + 1}</strong><small>${dims}</small></span>
            </button>`;
          })
          .join("")}
      </div>`;
    $$("[data-candidate-index]", bar).forEach((btn) => {
      btn.addEventListener("click", () => chooseCandidate(Number(btn.dataset.candidateIndex)));
    });
  }

  async function chooseCandidate(index) {
    const p = getActivePhoto();
    if (!p || state.batch.running || state.importBusy || p.status === "processing") return;
    const candidates = Array.isArray(p.candidates) ? p.candidates : [];
    if (!Number.isInteger(index) || index < 0 || index >= candidates.length) return;
    if ((Number(p.selectedCandidate) || 0) === index) return;
    try {
      const updated = await invoke("select_candidate", { id: p.id, index });
      const at = state.photos.findIndex((item) => item.id === updated.id);
      if (at >= 0) state.photos[at] = updated;
      cacheFromUpdated(updated);
      state.compareMode = "after";
      renderTopbar();
      refreshStudio();
      window.requestAnimationFrame(fitCompareFrame);
      toast(`已切换到候选成片 ${index + 1}/${candidates.length}。`, "success", "候选已切换");
    } catch (error) {
      toast(normalizeError(error), "error", "切换候选失败");
    }
  }

  function bindCompare() {
    const frame = $("#compareFrame");
    if (!frame) return;
    const leftTag = $("#compareTagLeft");
    const rightTag = $("#compareTagRight");
    const applySplit = (value) => {
      const split = clamp(value, 0, 100);
      state.split = split;
      frame.style.setProperty("--split", `${split}%`);
      leftTag?.classList.toggle("hide", split < 14);
      rightTag?.classList.toggle("hide", split > 86);
    };
    applySplit(state.split);

    let dragging = false;
    const updateFromEvent = (event) => {
      const rect = frame.getBoundingClientRect();
      if (rect.width <= 0) return;
      applySplit(((event.clientX - rect.left) / rect.width) * 100);
    };
    frame.addEventListener("pointerdown", (event) => {
      if (event.button !== undefined && event.button !== 0) return;
      dragging = true;
      try {
        frame.setPointerCapture(event.pointerId);
      } catch (_) {
        /* ignore */
      }
      updateFromEvent(event);
      event.preventDefault();
    });
    frame.addEventListener("pointermove", (event) => {
      if (dragging) updateFromEvent(event);
    });
    const endDrag = (event) => {
      if (!dragging) return;
      dragging = false;
      try {
        frame.releasePointerCapture(event.pointerId);
      } catch (_) {
        /* ignore */
      }
    };
    frame.addEventListener("pointerup", endDrag);
    frame.addEventListener("pointercancel", endDrag);
    frame.addEventListener("dblclick", () => applySplit(50));

    const afterImg = $("#compareAfterImg", frame);
    const fit = () => fitCompareFrame();
    if (afterImg) {
      if (afterImg.complete && afterImg.naturalWidth > 0) window.requestAnimationFrame(fit);
      else afterImg.addEventListener("load", fit, { once: true });
    }
    window.requestAnimationFrame(fit);
  }

  function fitCompareFrame() {
    const frame = $("#compareFrame");
    if (!frame) return;
    const canvas = frame.parentElement;
    if (!canvas) return;
    const availW = canvas.clientWidth - 44;
    const availH = canvas.clientHeight - 44;
    if (availW < 80 || availH < 80) return;
    const img = $("#compareAfterImg", frame);
    const ar = img && img.naturalWidth > 0 && img.naturalHeight > 0 ? img.naturalWidth / img.naturalHeight : 2 / 3;
    let width = availW;
    let height = width / ar;
    if (height > availH) {
      height = availH;
      width = height * ar;
    }
    frame.style.width = `${Math.max(1, Math.floor(width))}px`;
    frame.style.height = `${Math.max(1, Math.floor(height))}px`;
  }

  /* ------------------------------------------------------------------ */
  /* Preview loading                                                     */
  /* ------------------------------------------------------------------ */

  function setPreviewCache(id, preview) {
    state.previewSeq.set(id, (state.previewSeq.get(id) || 0) + 1);
    state.previewCache.set(id, preview);
  }

  function ensurePreview(id, force = false) {
    if (!force && state.previewCache.has(id)) return Promise.resolve(state.previewCache.get(id));
    if (!force && state.previewLoading.has(id)) return state.previewLoading.get(id);
    const seq = (state.previewSeq.get(id) || 0) + 1;
    state.previewSeq.set(id, seq);
    const promise = invoke("get_photo_preview", { id })
      .then((preview) => {
        if (!preview || !preview.before) return null;
        if ((state.previewSeq.get(id) || 0) === seq) {
          state.previewCache.set(id, preview);
          if (state.activeId === id && state.nav === "studio") {
            renderStudioToolbar();
            renderViewer();
            renderCandidates();
            renderQueue();
            renderInspector();
          }
        }
        return preview;
      })
      .catch((error) => {
        toast(`加载预览失败：${normalizeError(error)}`, "error");
        return null;
      })
      .finally(() => {
        state.previewLoading.delete(id);
      });
    state.previewLoading.set(id, promise);
    return promise;
  }

  async function selectPhoto(id) {
    const p = getPhoto(id);
    if (!p) return;
    state.activeId = id;
    if (p.status === "processing") {
      state.compareMode = "before";
      state.split = 0;
    } else if (p.outputPath) {
      state.compareMode = "split";
      state.split = 50;
    } else {
      state.compareMode = "before";
      state.split = 0;
    }
    refreshStudio();
    await ensurePreview(id);
  }

  function stepPhoto(direction) {
    if (!state.photos.length) return;
    const index = state.photos.findIndex((p) => p.id === state.activeId);
    const next = (index + direction + state.photos.length) % state.photos.length;
    selectPhoto(state.photos[next].id);
  }

  /* ------------------------------------------------------------------ */
  /* Queue                                                               */
  /* ------------------------------------------------------------------ */

  function filmStatusIcon(p) {
    if (p.status === "done") return icon("check");
    if (p.status === "failed") return icon("alert");
    if (p.status === "processing") return icon("refresh");
    return "";
  }

  function renderQueue() {
    const panel = $("#queuePanel");
    if (!panel) return;
    const p = getActivePhoto();
    const running = state.batch.running;
    const total = state.batch.total || 0;
    const done = state.batch.done || 0;
    const percent = total > 0 ? Math.round((done / total) * 100) : 0;
    const currentIndex = Math.min(total, done + (running && state.batch.currentId ? 1 : 0));

    const cards = state.photos
      .map((photo, index) => {
        const thumb = photo.status === "done" && photo.afterThumb ? photo.afterThumb : photo.beforeThumb || photo.afterThumb || "";
        const active = photo.id === state.activeId ? "active" : "";
        return `<div class="film-card ${active} ${photo.status}" data-photo-id="${photo.id}" role="button" tabindex="0" aria-label="${esc(photo.name)}" title="${esc(photo.name)}">
          <div class="film-thumb">
            ${thumb ? `<img src="${thumb}" alt="" draggable="false" />` : ""}
            <span class="film-index">${String(index + 1).padStart(2, "0")}</span>
            <span class="film-status">${filmStatusIcon(photo)}</span>
            <button class="film-remove" type="button" data-remove-id="${photo.id}" title="从队列移除（不删除成片）" ${running ? "disabled" : ""}>${icon("x")}</button>
          </div>
          <div class="film-name">${esc(photo.name)}</div>
        </div>`;
      })
      .join("");

    panel.innerHTML = `<div class="queue-head">
        <div class="queue-title">
          ${icon("layers")}
          <strong>修图队列</strong>
          <span class="count-badge">${state.photos.length}</span>
          ${running ? `<span class="queue-progress-text">正在处理 ${currentIndex}/${total}${state.batch.currentName ? ` · ${esc(state.batch.currentName)}` : ""}${state.batch.cancelRequested ? " · 正在停止" : ""}</span>` : ""}
        </div>
        <div class="queue-actions">
          ${running ? `<div class="queue-progress" title="批量进度"><i style="width:${percent}%"></i></div>` : ""}
          <button class="btn btn-small btn-soft" id="queueImportBtn" type="button" data-import-trigger ${running || state.importBusy ? "disabled" : ""}>${state.importBusy ? `<span class="chip-spinner"></span> 导入中…` : `${icon("plus")} 导入原片`}</button>
          <button class="btn btn-small btn-text" id="queueClearBtn" type="button" ${state.photos.length && !running && !state.importBusy ? "" : "disabled"}>${icon("trash")} 清空</button>
        </div>
      </div>
      <div class="filmstrip" id="filmstrip">
        ${cards}
        <button class="add-card" id="addCardBtn" type="button" title="导入更多照片" data-import-trigger ${running || state.importBusy ? "disabled" : ""}>${icon("plus")}<span>${state.importBusy ? "导入中" : "导入"}</span></button>
        ${state.photos.length === 0 ? `<div class="queue-empty-hint">还没有照片。点击「导入原片」，或把图片直接拖进窗口。</div>` : ""}
      </div>`;

    $$(".film-card", panel).forEach((card) => {
      const id = card.dataset.photoId;
      card.addEventListener("click", (event) => {
        if (event.target.closest("[data-remove-id]")) return;
        if (id !== state.activeId) selectPhoto(id);
      });
      card.addEventListener("keydown", (event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          if (id !== state.activeId) selectPhoto(id);
        }
      });
    });
    $$("[data-remove-id]", panel).forEach((btn) => {
      btn.addEventListener("click", (event) => {
        event.stopPropagation();
        removePhoto(btn.dataset.removeId);
      });
    });
    $("#queueImportBtn", panel)?.addEventListener("click", handleImport);
    $("#addCardBtn", panel)?.addEventListener("click", handleImport);
    $("#queueClearBtn", panel)?.addEventListener("click", confirmClearLibrary);

    const strip = $("#filmstrip", panel);
    const activeCard = strip?.querySelector(".film-card.active");
    if (strip && activeCard) {
      const left = activeCard.offsetLeft - strip.offsetLeft;
      if (left < strip.scrollLeft || left + activeCard.offsetWidth > strip.scrollLeft + strip.clientWidth) {
        strip.scrollLeft = Math.max(0, left - 24);
      }
    }
  }

  /* ------------------------------------------------------------------ */
  /* Option persistence                                                  */
  /* ------------------------------------------------------------------ */

  function optionTargetIds() {
    if (!state.photos.length || !state.activeId) return [];
    return state.syncAll ? state.photos.map((p) => p.id) : [state.activeId];
  }

  function touchOptionSave(ids, delay = 440) {
    let touched = false;
    for (const id of ids) {
      const p = getPhoto(id);
      if (p) {
        pendingOptionSaves.set(id, pickOptions(p));
        touched = true;
      }
    }
    if (!touched) return;
    if (optionSaveTimer) window.clearTimeout(optionSaveTimer);
    optionSaveTimer = window.setTimeout(() => {
      optionSaveTimer = null;
      flushOptionSaves();
    }, delay);
  }

  async function flushOptionSaves() {
    if (optionSaveTimer) {
      window.clearTimeout(optionSaveTimer);
      optionSaveTimer = null;
    }
    if (!pendingOptionSaves.size) return;
    const groups = new Map();
    for (const [id, options] of pendingOptionSaves) {
      const key = JSON.stringify(options);
      if (!groups.has(key)) groups.set(key, { ids: [], options });
      groups.get(key).ids.push(id);
    }
    pendingOptionSaves = new Map();
    for (const group of groups.values()) {
      try {
        await invoke("update_photo_options", { ids: group.ids, options: group.options });
      } catch (error) {
        console.warn("CosRelight: option save failed", error);
      }
    }
  }

  function applyOptionPatch(patch, { rerender = true, delay = 180 } = {}) {
    if (!state.photos.length || !state.activeId) {
      Object.assign(state.draftOptions, patch);
      if (rerender) renderInspector();
      return;
    }
    const ids = optionTargetIds();
    for (const photo of state.photos) {
      if (ids.includes(photo.id)) Object.assign(photo, patch);
    }
    touchOptionSave(ids, delay);
    if (rerender) renderInspector();
  }

  function typeCustomPrompt(value) {
    let next = String(value);
    if (next.length > MAX_PROMPT) next = next.slice(0, MAX_PROMPT);
    if (!state.photos.length || !state.activeId) {
      state.draftOptions.customPrompt = next;
      return next;
    }
    const ids = optionTargetIds();
    for (const photo of state.photos) {
      if (ids.includes(photo.id)) photo.customPrompt = next;
    }
    touchOptionSave(ids, 520);
    return next;
  }

  function addQuickPrompt(index) {
    const quick = QUICK_PROMPTS[index];
    if (!quick) return;
    const current = currentOptions().customPrompt || "";
    if (current.includes(quick.text)) return;
    let next = current.trim() ? `${current.trim()}\n${quick.text}` : quick.text;
    if (next.length > MAX_PROMPT) next = next.slice(0, MAX_PROMPT);
    typeCustomPrompt(next);
    const area = $("#customPrompt");
    if (area) area.value = next;
    const counter = $("#promptCount");
    if (counter) counter.textContent = `${next.length}/${MAX_PROMPT}`;
  }

  /* ------------------------------------------------------------------ */
  /* Inspector                                                           */
  /* ------------------------------------------------------------------ */

  function presetCardHtml(pr, active, locked) {
    const small = pr.tagline.split(" · ").slice(0, 2).join(" · ");
    return `<button class="preset-card ${active ? "active" : ""}" type="button" data-preset-id="${esc(pr.id)}" style="--pa:${esc(pr.accent)}" ${locked ? "disabled" : ""} title="${esc(pr.tagline)}">
      <span class="preset-glyph">${icon(pr.icon)}</span>
      <span class="preset-text"><strong>${esc(pr.name)}</strong><small>${esc(small)}</small></span>
      ${active ? `<span class="preset-tick">${icon("check")}</span>` : ""}
    </button>`;
  }

  function renderInspector() {
    const inspector = $("#inspector");
    if (!inspector) return;
    const p = getActivePhoto();
    const opt = currentOptions();
    const preset = getPreset(opt.presetId);
    const isHighp = opt.presetId === "highp";
    const variant = opt.highpVariant === "unlimited" ? "unlimited" : "cg";
    const modeInfo = isHighp ? highpMode(variant) : null;
    const detail = isHighp
      ? { title: modeInfo.title, en: modeInfo.en, description: modeInfo.description, goals: modeInfo.goals, protects: modeInfo.protects, avoids: modeInfo.avoids }
      : { title: preset.name, en: preset.en || "", description: preset.description || "", goals: preset.goals || [], protects: preset.protects || [], avoids: preset.avoids || [] };
    const locked = isLocked();
    const configured = isConfigured();
    const photos = state.photos;
    const promptLen = (opt.customPrompt || "").length;
    const aspects = ASPECTS.map((a) => `<button class="pill ${opt.aspect === a.id ? "active" : ""}" type="button" data-aspect="${a.id}" ${locked ? "disabled" : ""}>${a.label}</button>`).join("");
    const focusBtns = FOCUS_OPTIONS.map((f) => `<button type="button" data-focus="${f.id}" class="${opt.cropFocus === f.id ? "active" : ""}" ${locked ? "disabled" : ""}>${f.label}</button>`).join("");
    const syncChecked = state.syncAll ? "checked" : "";
    const zoomOn = !!opt.zoomSubject;
    const outputCount = clampOutputCount(opt.outputCount);
    const ref = referenceInfo(p);
    const refLocked = locked || !p;
    const aspectHint = opt.aspect === "original" ? "保留原片构图" : "先裁切，再送修 · 同裁剪对比";
    const logoProvider = providerFullName(activeProvider(state.settings));

    let actionHtml = "";
    if (locked) {
      const percent = state.batch.total > 0 ? Math.round((state.batch.done / state.batch.total) * 100) : 0;
      actionHtml = `<button class="btn btn-stop btn-block" id="stopBatchBtn" type="button" data-stop-batch ${state.batch.cancelRequested ? "disabled" : ""}>${icon("stop")} ${state.batch.cancelRequested ? "正在停止…" : `停止精修（${state.batch.done}/${state.batch.total}）`}</button>
        <div class="queue-progress" style="width:100%"><i style="width:${percent}%"></i></div>
        <div class="action-note">${icon("info")} 当前请求会被安全中止，已完成的成片不受影响。</div>`;
    } else {
      const runLabel = photos.length === 0 ? "导入照片后开始" : photos.length === 1 ? (p && p.outputPath ? "再次精修当前照片" : "开始精修当前照片") : `批量精修全部 · ${photos.length} 张`;
      actionHtml = `<button class="btn btn-primary btn-block btn-run" id="runBatchBtn" type="button" ${photos.length ? "" : "disabled"} title="按每张照片各自的方案开始精修">${icon(photos.length > 1 ? "zap" : "sparkles")} ${runLabel}</button>
        ${photos.length > 1 ? `<button class="btn btn-ghost btn-block btn-run-current" id="runCurrentBtn" type="button">${icon("image")} 仅修当前照片${p ? ` · ${esc(truncate(p.name, 16))}` : ""}</button>` : ""}
        <div class="action-note">${icon("shield")} 自动保存至成片目录，原片与工作副本互不影响。</div>`;
    }

    inspector.innerHTML = `
      <section>
        <div class="sec-head">
          <div><span class="eyebrow">RECIPE</span><h2>修图方案</h2></div>
          <label class="sync-toggle" title="开启后，切换方案、画幅或补充要求会同步到队列里的全部照片；关闭后只改当前照片。">
            <input type="checkbox" id="syncAllToggle" ${syncChecked} ${locked ? "disabled" : ""} />
            <span class="switch"></span><span>同步全部</span>
          </label>
        </div>
        <div class="preset-grid">${state.presets.map((pr) => presetCardHtml(pr, pr.id === opt.presetId, locked)).join("")}</div>
        <div class="preset-detail ${isHighp ? "has-mode" : ""}" style="--pa:${esc(preset.accent)}">
          ${
            isHighp
              ? `<div class="mode-bar">
                  <span class="mode-label">${icon("sparkles")} 高P 方向</span>
                  <div class="segmented mini mode-seg" role="group" aria-label="高P 方向">
                    ${Object.entries(HIGHP_MODES)
                      .map(([id, m]) => `<button type="button" data-highp-variant="${id}" class="${variant === id ? "active" : ""}" ${locked ? "disabled" : ""} title="${esc(m.title)}">${esc(m.label)}</button>`)
                      .join("")}
                  </div>
                </div>`
              : ""
          }
          <div class="pd-top">
            <span class="pd-glyph">${icon(preset.icon)}</span>
            <div><strong>${esc(detail.title)}<em>${esc(detail.en)}</em></strong><p title="${esc(detail.description)}">${esc(detail.description)}</p></div>
          </div>
          <details class="plan-card" ${state.planOpen ? "open" : ""}>
            <summary>
              <span class="plan-sum">${icon("fileText")} 修前方案卡</span>
              <span class="plan-meta">${detail.goals.length} 目标 · ${detail.protects.length} 保护 · ${detail.avoids.length} 避免</span>
              <span class="plan-caret">${icon("chevronDown")}</span>
            </summary>
            <div class="plan-body">
              <div class="plan-row goal"><span class="plan-label">${icon("target")} 本轮目标</span><ul>${detail.goals.map((t) => `<li>${esc(t)}</li>`).join("")}</ul></div>
              <div class="plan-row protect"><span class="plan-label">${icon("shield")} 必须守住</span><ul>${detail.protects.map((t) => `<li>${esc(t)}</li>`).join("")}</ul></div>
              <div class="plan-row avoid"><span class="plan-label">${icon("ban")} 明确避免</span><ul>${detail.avoids.map((t) => `<li>${esc(t)}</li>`).join("")}</ul></div>
            </div>
          </details>
        </div>
      </section>

      <section class="inspector-section">
        <div class="sec-head">
          <div><span class="eyebrow">FRAMING</span><h2>成片设置</h2></div>
          <button class="link-btn" id="openExportSettings" type="button">导出偏好 ${icon("chevronRight")}</button>
        </div>
        <div class="field-label"><span>画幅比例</span><span class="hint">${aspectHint}</span></div>
        <div class="pill-row">${aspects}</div>
        ${
          opt.aspect !== "original" || zoomOn
            ? `<div class="focus-row"><span>裁切重心${zoomOn && opt.aspect === "original" ? "<em> · 拉近时生效</em>" : ""}</span><div class="segmented mini">${focusBtns}</div></div>`
            : ""
        }
        <div class="subject-zoom-row ${zoomOn ? "on" : ""}">
          <div class="sz-copy">
            <strong>${icon("crop")} 拉近人物 · 放大主体</strong>
            <small>${zoomOn ? "已开启：先按裁切重心裁到约 85%，人物放大约 18%，再按画幅送修" : "默认关闭；开启后四周裁掉约 15%，人物更近更大，仍保持同裁剪对比"}</small>
          </div>
          <label class="sync-toggle sz-switch" title="开启后先裁近人物再送修">
            <input type="checkbox" id="zoomSubjectToggle" ${zoomOn ? "checked" : ""} ${locked ? "disabled" : ""} />
            <span class="switch"></span><span>${zoomOn ? "已开启" : "关闭"}</span>
          </label>
        </div>
        <div class="focus-row output-count-row">
          <span>输出张数 <em>默认 2 张</em></span>
          <div class="segmented mini output-count-seg" role="group" aria-label="输出张数">
            ${Array.from({ length: MAX_OUTPUT_COUNT }, (_, i) => i + 1)
              .map((n) => `<button type="button" data-output-count="${n}" class="${outputCount === n ? "active" : ""}" ${locked ? "disabled" : ""}>${n}</button>`)
              .join("")}
          </div>
        </div>
        <p class="count-hint">${icon("info")} 每张候选都会单独请求模型并计费；完成后在画面下方点选最满意的一张。</p>
        <div class="export-summary">
          <span>${icon("fileText")} ${esc(exportSummary())}</span>
          <button class="link-btn" id="openExportSettings2" type="button">修改</button>
        </div>
      </section>

      <section class="inspector-section reference-section">
        <div class="sec-head">
          <div><span class="eyebrow">REFERENCE</span><h2>参考图 <em>可选 · 风格参考</em></h2></div>
          ${ref ? `<button class="link-btn danger-link" type="button" data-reference-action="remove" ${refLocked ? "disabled" : ""}>${icon("trash")} 移除</button>` : ""}
        </div>
        ${
          ref
            ? `<div class="reference-card">
                <button class="reference-thumb" type="button" data-reference-action="replace" title="点击更换参考图" ${refLocked ? "disabled" : ""}>
                  ${ref.thumb ? `<img src="${ref.thumb}" alt="参考图预览" draggable="false" />` : `<span class="reference-thumb-empty">${icon("image")}</span>`}
                  <span class="reference-badge">${icon("palette")} 参考图</span>
                </button>
                <div class="reference-info">
                  <strong title="${esc(ref.name)}">${esc(ref.name)}</strong>
                  <small>${ref.width && ref.height ? `${ref.width}×${ref.height} · ` : ""}已附加，将与原片一起发送给模型</small>
                  <div class="reference-actions">
                    <button class="btn btn-small btn-soft" type="button" data-reference-action="replace" ${refLocked ? "disabled" : ""}>${icon("refresh")} 更换</button>
                    <button class="btn btn-small btn-text" type="button" data-reference-action="remove" ${refLocked ? "disabled" : ""}>${icon("x")} 移除</button>
                  </div>
                </div>
              </div>
              <p class="count-hint">${icon("info")} 只参考它的色调、白平衡、光影、肤感、妆面与成片氛围；人物身份、五官、发型、服装、姿态与背景仍以原片为准，不会照搬参考图里的人。</p>`
            : `<button class="reference-empty" id="addReferenceBtn" type="button" ${refLocked ? "disabled" : ""}>
                <span class="reference-empty-icon">${icon("imagePlus")}</span>
                <span class="reference-empty-copy">
                  <strong>${p ? "添加参考图" : "导入原片后可添加参考图"}</strong>
                  <small>${p ? "选一张喜欢的成片或色调图，让模型参考它的风格与质感" : "参考图仅作风格参考，不会改动原片"}</small>
                </span>
                <span class="reference-empty-plus">${icon("plus")}</span>
              </button>`
        }
        ${ref && state.syncAll && state.photos.length > 1 ? `<p class="count-hint reference-sync-hint">${icon("layers")} 「同步全部」已开启：更换或移除参考图会同步到队列中的 ${state.photos.length} 张照片。</p>` : ""}
      </section>

      <section class="inspector-section">
        <div class="field-label"><span>补充要求 <em>可选 · 仅本次画面对模型说</em></span><span class="hint" id="promptCount">${promptLen}/${MAX_PROMPT}</span></div>
        <textarea id="customPrompt" class="prompt-area" maxlength="${MAX_PROMPT}" rows="3" spellcheck="false" placeholder="例如：把脸从暗处提亮，保留眼型和握杖的手；压暗身后的灯牌，不要新增道具…" ${locked ? "disabled" : ""}>${esc(opt.customPrompt || "")}</textarea>
        <div class="chip-row">
          ${QUICK_PROMPTS.map((q, i) => `<button class="prompt-chip" type="button" data-quick-index="${i}" ${locked ? "disabled" : ""}>${esc(q.label)}</button>`).join("")}
        </div>
      </section>

      <div class="action-block">
        ${
          !configured && !locked
            ? `<div class="config-warning">${icon("alert")}<p>还没有配置${logoProvider}，精修前需要先填写服务地址、密钥与模型。</p><button class="link-btn" id="configWarningBtn" type="button">去配置</button></div>`
            : ""
        }
        ${actionHtml}
      </div>`;

    bindInspector();
  }

  function bindInspector() {
    const inspector = $("#inspector");
    if (!inspector) return;

    $(".plan-card", inspector)?.addEventListener("toggle", (event) => {
      state.planOpen = !!event.currentTarget.open;
    });

    $$(".preset-card", inspector).forEach((btn) => {
      btn.addEventListener("click", () => {
        if (isLocked()) return;
        const id = btn.dataset.presetId;
        if (id && id !== currentOptions().presetId) applyOptionPatch({ presetId: id });
      });
    });

    $$("[data-highp-variant]", inspector).forEach((btn) => {
      btn.addEventListener("click", () => {
        if (isLocked()) return;
        const next = btn.dataset.highpVariant === "unlimited" ? "unlimited" : "cg";
        if (next !== currentOptions().highpVariant) applyOptionPatch({ highpVariant: next });
      });
    });

    $("#syncAllToggle", inspector)?.addEventListener("change", async (event) => {
      if (isLocked()) {
        event.target.checked = state.syncAll;
        return;
      }
      state.syncAll = !!event.target.checked;
      storageSet("cosrelight.syncAll", state.syncAll ? "1" : "0");
      const active = state.activeId ? getActivePhoto() : null;
      if (state.syncAll && active) {
        const opt = pickOptions(active);
        for (const photo of state.photos) {
          if (photo.id !== active.id) {
            Object.assign(photo, { presetId: opt.presetId, customPrompt: opt.customPrompt, aspect: opt.aspect, cropFocus: opt.cropFocus, highpVariant: opt.highpVariant, zoomSubject: opt.zoomSubject, outputCount: opt.outputCount });
            copyReferenceFields(photo, active);
          }
        }
        touchOptionSave(state.photos.map((p) => p.id), 160);
        try {
          const updated = await invoke("copy_reference", { ids: state.photos.map((p) => p.id), fromId: active.id });
          mergeReferenceUpdates(updated);
        } catch (error) {
          toast(normalizeError(error), "warning", "参考图同步失败");
        }
      }
      renderInspector();
    });

    $$("[data-reference-action]", inspector).forEach((btn) => {
      btn.addEventListener("click", () => {
        if (isLocked()) return;
        if (btn.dataset.referenceAction === "remove") removeReferenceImage();
        else chooseReferenceImage();
      });
    });
    $("#addReferenceBtn", inspector)?.addEventListener("click", () => {
      if (!isLocked()) chooseReferenceImage();
    });

    $("#zoomSubjectToggle", inspector)?.addEventListener("change", (event) => {
      if (isLocked()) {
        event.target.checked = !!currentOptions().zoomSubject;
        return;
      }
      const zoomSubject = !!event.target.checked;
      if (zoomSubject !== !!currentOptions().zoomSubject) applyOptionPatch({ zoomSubject });
    });

    $$("[data-output-count]", inspector).forEach((btn) => {
      btn.addEventListener("click", () => {
        if (isLocked()) return;
        const outputCount = clampOutputCount(Number(btn.dataset.outputCount));
        if (outputCount !== clampOutputCount(currentOptions().outputCount)) applyOptionPatch({ outputCount });
      });
    });

    $$("[data-aspect]", inspector).forEach((btn) => {
      btn.addEventListener("click", () => {
        if (isLocked()) return;
        const aspect = btn.dataset.aspect;
        if (aspect && aspect !== currentOptions().aspect) applyOptionPatch({ aspect });
      });
    });

    $$("[data-focus]", inspector).forEach((btn) => {
      btn.addEventListener("click", () => {
        if (isLocked()) return;
        const cropFocus = btn.dataset.focus;
        if (cropFocus && cropFocus !== currentOptions().cropFocus) applyOptionPatch({ cropFocus });
      });
    });

    $$("[data-quick-index]", inspector).forEach((btn) => {
      btn.addEventListener("click", () => {
        if (!isLocked()) addQuickPrompt(Number(btn.dataset.quickIndex));
      });
    });

    const area = $("#customPrompt", inspector);
    if (area) {
      area.addEventListener("input", () => {
        const value = typeCustomPrompt(area.value);
        if (area.value !== value) area.value = value;
        const counter = $("#promptCount", inspector);
        if (counter) counter.textContent = `${value.length}/${MAX_PROMPT}`;
      });
    }

    const openExport = () => openSettings("export");
    $("#openExportSettings", inspector)?.addEventListener("click", openExport);
    $("#openExportSettings2", inspector)?.addEventListener("click", openExport);
    $("#configWarningBtn", inspector)?.addEventListener("click", () => openSettings("connection"));
    $("#runBatchBtn", inspector)?.addEventListener("click", () => runBatch(false));
    $("#runCurrentBtn", inspector)?.addEventListener("click", () => runBatch(true));
    $("#stopBatchBtn", inspector)?.addEventListener("click", requestStopBatch);
  }

  /* ------------------------------------------------------------------ */
  /* Import / remove / clear                                             */
  /* ------------------------------------------------------------------ */

  function setImportBusy(busy) {
    state.importBusy = busy;
    renderQueue();
    if (!state.photos.length) renderViewer();
  }

  async function chooseReferenceImage() {
    if (state.batch.running || state.importBusy || state.referenceBusy) return;
    const active = getActivePhoto();
    if (!active) return;
    state.referenceBusy = true;
    try {
      let path = null;
      try {
        path = await invoke("pick_reference_image");
      } catch (error) {
        toast(normalizeError(error), "error", "无法选择参考图");
        return;
      }
      if (!path) return;
      const ids = optionTargetIds();
      if (!ids.length) return;
      const updated = await invoke("set_photo_reference", { ids, sourcePath: path });
      mergeReferenceUpdates(updated);
      renderTopbar();
      refreshStudio();
      const name = (updated[0] && updated[0].referenceName) || "参考图";
      const scope = ids.length > 1 ? `已同步到 ${ids.length} 张照片` : "已应用到当前照片";
      toast(`参考图「${name}」已附加，${scope}；开始精修时会与原片一起发送给模型。`, "success", "参考图已就绪");
    } catch (error) {
      toast(normalizeError(error), "error", "参考图添加失败");
    } finally {
      state.referenceBusy = false;
    }
  }

  async function removeReferenceImage() {
    if (state.batch.running || state.importBusy || state.referenceBusy) return;
    const active = getActivePhoto();
    if (!active || !active.referencePath) return;
    state.referenceBusy = true;
    try {
      const ids = optionTargetIds();
      const updated = await invoke("clear_photo_reference", { ids });
      mergeReferenceUpdates(updated);
      renderTopbar();
      refreshStudio();
      const scope = ids.length > 1 ? `已从 ${ids.length} 张照片移除` : "已从当前照片移除";
      toast(`参考图${scope}，之后的精修只使用原片。`, "info", "参考图已移除");
    } catch (error) {
      toast(normalizeError(error), "error", "移除参考图失败");
    } finally {
      state.referenceBusy = false;
    }
  }

  async function handleImport() {
    if (state.batch.running) {
      toast("批量精修进行中，请先等待完成或停止。", "warning");
      return;
    }
    if (state.importBusy) return;
    let paths = [];
    try {
      paths = await invoke("pick_images");
    } catch (error) {
      toast(normalizeError(error), "error");
      return;
    }
    if (!paths || !paths.length) return;
    await importPaths(paths);
  }

  async function importPaths(paths) {
    if (!paths || !paths.length || state.importBusy) return;
    const previousActive = getActivePhoto();
    const inherit = previousActive ? pickOptions(previousActive) : { ...state.draftOptions };
    setImportBusy(true);
    try {
      const result = await invoke("import_images", { paths });
      const imported = (result && result.imported) || [];
      const failed = (result && result.failed) || [];
      if (failed.length) {
        const first = failed[0];
        const suffix = failed.length > 1 ? ` 等 ${failed.length} 张` : "";
        toast(`${first.name}${suffix}：${first.error}`, "error", "部分原片未导入");
      }
      if (!imported.length) return;

      for (const photo of imported) {
        photo.presetId = inherit.presetId;
        photo.customPrompt = inherit.customPrompt || "";
        photo.aspect = inherit.aspect;
        photo.cropFocus = inherit.cropFocus;
        photo.highpVariant = inherit.highpVariant === "unlimited" ? "unlimited" : "cg";
        photo.zoomSubject = !!inherit.zoomSubject;
        photo.outputCount = clampOutputCount(inherit.outputCount);
        copyReferenceFields(photo, previousActive);
        photo.candidates = Array.isArray(photo.candidates) ? photo.candidates : [];
        photo.selectedCandidate = 0;
        photo.status = photo.status || "pending";
        photo.error = photo.error || null;
      }
      state.photos.push(...imported);
      touchOptionSave(imported.map((p) => p.id), 180);
      if (previousActive && previousActive.id) {
        try {
          const updatedRefs = await invoke("copy_reference", {
            ids: imported.map((p) => p.id),
            fromId: previousActive.id,
          });
          mergeReferenceUpdates(updatedRefs);
        } catch (error) {
          console.warn("CosRelight: reference inherit failed", error);
        }
      }

      const first = imported[0];
      state.activeId = first.id;
      state.compareMode = "before";
      state.split = 0;
      renderTopbar();
      updateNavBadges();
      refreshStudio();
      toast(`已导入 ${imported.length} 张原片${failed.length ? `，${failed.length} 张失败` : ""}`, "success", "原片已进入队列");
      await ensurePreview(first.id);
    } catch (error) {
      toast(normalizeError(error), "error", "导入失败");
    } finally {
      setImportBusy(false);
    }
  }

  async function removePhoto(id) {
    if (state.batch.running || !id) return;
    const index = state.photos.findIndex((p) => p.id === id);
    if (index < 0) return;
    const wasActive = state.activeId === id;
    try {
      await invoke("remove_photo", { id });
    } catch (error) {
      toast(normalizeError(error), "error");
      return;
    }
    state.photos = state.photos.filter((p) => p.id !== id);
    state.previewCache.delete(id);
    state.previewSeq.delete(id);
    state.previewLoading.delete(id);
    for (const key of Array.from(pendingOptionSaves.keys())) {
      if (key === id) pendingOptionSaves.delete(key);
    }
    renderTopbar();
    if (wasActive) {
      const next = state.photos[Math.min(index, state.photos.length - 1)];
      state.activeId = next ? next.id : null;
      if (next) {
        await selectPhoto(next.id);
      } else {
        state.compareMode = "before";
        state.split = 0;
        refreshStudio();
      }
    } else {
      refreshStudio();
    }
    toast("已从队列移除，成片文件与原始文件不受影响。", "info");
  }

  function confirmClearLibrary() {
    if (state.batch.running || !state.photos.length) return;
    openConfirm({
      title: "清空当前队列？",
      message: `将移除队列中的 ${state.photos.length} 张照片及其工作副本、预览与提示词记录。`,
      sub: "成片目录里已经导出的成片不会被删除，队列操作无法撤销。",
      confirmText: "清空队列",
      danger: true,
      onConfirm: async () => {
        try {
          await flushOptionSaves();
          state.batch.cancelRequested = true;
          await invoke("clear_library");
          state.photos = [];
          state.activeId = null;
          state.previewCache.clear();
          state.previewSeq.clear();
          state.previewLoading.clear();
          pendingOptionSaves = new Map();
          state.compareMode = "before";
          state.split = 0;
          renderAll();
          toast("队列已清空，成片目录中的文件保持不变。", "info");
        } catch (error) {
          toast(normalizeError(error), "error", "清空失败");
        }
      },
    });
  }

  /* ------------------------------------------------------------------ */
  /* Retouch run                                                         */
  /* ------------------------------------------------------------------ */

  function startPhotoTimer() {
    stopPhotoTimer();
    const tick = () => {
      const el = document.getElementById("procElapsed");
      if (el) el.textContent = `${Math.max(0, (Date.now() - state.batch.photoStartedAt) / 1000).toFixed(1)}s`;
    };
    tick();
    state.batch.timer = window.setInterval(tick, 200);
  }

  function stopPhotoTimer() {
    if (state.batch.timer) {
      window.clearInterval(state.batch.timer);
      state.batch.timer = null;
    }
  }

  function requestStopBatch() {
    if (!state.batch.running || state.batch.cancelRequested) return;
    state.batch.cancelRequested = true;
    invoke("cancel_batch").catch((error) => console.warn("cancel_batch failed", error));
    $$("[data-stop-batch]").forEach((btn) => {
      btn.disabled = true;
      if (btn.id === "viewerStopBtn") btn.innerHTML = `${icon("stop")} 正在停止…`;
      else btn.innerHTML = `${icon("stop")} 正在停止（${state.batch.done}/${state.batch.total}）`;
    });
  }

  function cacheFromUpdated(updated) {
    const existing = state.previewCache.get(updated.id) || {};
    const before = updated.beforePreview || existing.before || updated.beforeThumb || null;
    const after = updated.afterPreview || existing.after || updated.afterThumb || null;
    if (before) setPreviewCache(updated.id, { before, after });
  }

  async function runBatch(onlyCurrent = false) {
    if (state.batch.running) return;
    if (state.importBusy) {
      toast("原片还在导入，请稍候再开始。", "info");
      return;
    }
    if (!state.photos.length) {
      await handleImport();
      return;
    }
    if (!isConfigured()) {
      toast(`请先配置${providerFullName()}服务地址、API Key 与模型。`, "warning");
      openSettings("connection");
      return;
    }

    const targets = onlyCurrent ? [state.activeId].filter(Boolean) : state.photos.map((p) => p.id);
    if (!targets.length) return;

    // The processing HUD now lives on the main screen; close the side drawer so
    // nothing covers the controls or the viewer.
    if (state.logDrawerOpen) openLogDrawer(false);

    try {
      await flushOptionSaves();
      await invoke("begin_batch");
    } catch (error) {
      toast(normalizeError(error), "error");
      return;
    }

    state.batch = { ...idleBatch(), running: true, total: targets.length, startedAt: Date.now() };
    const failedIds = [];
    let stopped = false;
    let configError = null;
    let lastUpdated = null;

    for (let i = 0; i < targets.length; i++) {
      const p = getPhoto(targets[i]);
      if (!p) {
        state.batch.done += 1;
        continue;
      }
      if (state.batch.cancelRequested) {
        stopped = true;
        break;
      }

      state.activeId = p.id;
      state.batch.index = i + 1;
      state.batch.currentId = p.id;
      state.batch.currentName = p.name;
      state.batch.photoStartedAt = Date.now();
      Object.assign(p, {
        presetId: p.presetId || "natural",
        customPrompt: p.customPrompt || "",
        aspect: p.aspect || "original",
        cropFocus: p.cropFocus || "center",
        highpVariant: p.highpVariant === "unlimited" ? "unlimited" : "cg",
        zoomSubject: !!p.zoomSubject,
        outputCount: clampOutputCount(p.outputCount),
        status: "processing",
        error: null,
      });
      state.compareMode = "before";
      state.split = 0;
      // Everything logged from this index onward belongs to the live HUD for
      // this photo; a mid-run re-render rebuilds the console from this slice.
      state.hudSession = { photoId: p.id, startIndex: state.logs.length, count: 0 };
      refreshStudio();
      startPhotoTimer();

      try {
        await ensurePreview(p.id);
      } catch (_) {
        /* a missing preview must not block the request; the backend still has the original */
      }

      let updated = null;
      let errorMsg = null;
      try {
        updated = await invoke("retouch_photo", {
          req: {
            photoId: p.id,
            presetId: p.presetId,
            customPrompt: p.customPrompt,
            aspect: p.aspect,
            cropFocus: p.cropFocus,
            highpVariant: p.highpVariant === "unlimited" ? "unlimited" : "cg",
            zoomSubject: !!p.zoomSubject,
            outputCount: clampOutputCount(p.outputCount),
          },
        });
      } catch (error) {
        errorMsg = normalizeError(error);
      }
      stopPhotoTimer();
      state.batch.done = i + 1;

      if (updated) {
        const idx = state.photos.findIndex((item) => item.id === updated.id);
        if (idx >= 0) state.photos[idx] = updated;
        cacheFromUpdated(updated);
        lastUpdated = updated;
        state.batch.succeeded += 1;
        state.activeId = updated.id;
        state.compareMode = "split";
        state.split = 50;
      } else if (errorMsg === CANCELLED_MARKER) {
        const current = getPhoto(p.id);
        if (current) {
          current.status = "pending";
          current.error = null;
        }
        stopped = true;
      } else if (/^请先在设置|^未知的修图方案|^这张照片正在处理中/.test(errorMsg || "")) {
        const current = getPhoto(p.id);
        if (current) {
          current.status = current.outputPath ? "done" : "pending";
          current.error = null;
        }
        if (!/^这张照片正在处理中/.test(errorMsg || "")) {
          configError = errorMsg;
          stopped = true;
        } else {
          state.batch.failed += 1;
          failedIds.push(p.id);
        }
      } else {
        const current = getPhoto(p.id);
        if (current) {
          current.status = "failed";
          current.error = errorMsg || "未知错误";
        }
        state.batch.failed += 1;
        failedIds.push(p.id);
      }

      state.hudSession = null;
      renderTopbar();
      refreshStudio();

      if (stopped || state.batch.cancelRequested) {
        stopped = true;
        break;
      }
    }

    stopPhotoTimer();
    state.hudSession = null;
    const { succeeded, failed, total, done, cancelRequested } = state.batch;
    const wasCancelled = cancelRequested || stopped;
    state.batch = idleBatch();

    if (failedIds.length && !cancelRequested && !configError) {
      await selectPhoto(failedIds[0]);
    } else {
      renderTopbar();
      updateNavBadges();
      refreshStudio();
    }

    if (configError) {
      toast(configError, "warning", "需要完成设置");
      openSettings("connection");
      return;
    }
    if (cancelRequested) {
      toast(`已停止批量精修，已完成 ${succeeded} 张，成片不受影响。`, "info", "批量已停止");
    } else if (failed) {
      toast(`成功 ${succeeded} 张，失败 ${failed} 张。点击失败的缩略图可查看原因并重试。`, "warning", "部分照片未完成");
    } else if (targets.length > 1) {
      toast(`共完成 ${succeeded} 张照片，候选成片已自动保存到成片目录。`, "success", "批量精修完成");
    } else {
      const used = lastUpdated && lastUpdated.durationMs ? `用时 ${formatDuration(lastUpdated.durationMs)}，` : "";
      const candCount = lastUpdated && Array.isArray(lastUpdated.candidates) ? lastUpdated.candidates.length : 1;
      const zoomNote = lastUpdated && lastUpdated.zoomSubject ? "已拉近人物；" : "";
      const refNote = lastUpdated && lastUpdated.referencePath ? "已按参考图风格送修；" : "";
      if (candCount > 1) {
        toast(`${used}${zoomNote}${refNote}已生成 ${candCount} 张候选成片，默认选中候选 1，可在画面下方点选切换。`, "success", "精修完成");
      } else {
        toast(`${used}${zoomNote}${refNote}成片已保存至成片目录，可在画面中拖动中线对比。`, "success", "精修完成");
      }
    }
  }

  /* ------------------------------------------------------------------ */
  /* GitHub update checker & one-click self-update                       */
  /* ------------------------------------------------------------------ */

  function updateSizeLabel(bytes) {
    const n = Number(bytes) || 0;
    if (!n) return "";
    if (n >= 1048576) return `${(n / 1048576).toFixed(1)} MB`;
    return `${Math.max(1, Math.round(n / 1024))} KB`;
  }

  function formatReleaseDate(raw) {
    const text = String(raw || "");
    return text.length >= 10 ? text.slice(0, 10) : text;
  }

  function updateTopbarButton() {
    const btn = $("#updateBtn");
    if (!btn) return;
    const info = state.update.info;
    const checking = state.update.checking;
    const hasNew = !!(info && info.hasUpdate && !state.update.installedResult);
    btn.classList.toggle("has-update", hasNew);
    btn.classList.toggle("checking", checking);
    btn.innerHTML = `${icon(hasNew ? "download" : "refresh", checking ? "spin" : "")}<span>${checking ? "检查中…" : hasNew ? `新版本 v${esc(info.latestVersion)}` : "检查更新"}</span><i class="update-dot"></i>`;
    btn.title = checking
      ? "正在检查 GitHub 更新…"
      : hasNew
        ? `发现新版本 v${info.latestVersion}，点击立即更新`
        : state.update.error
          ? `检查更新失败：${state.update.error}（点击重试）`
          : "检查 GitHub 更新";
    btn.disabled = state.update.installing;
  }

  function handleUpdateProgress(payload) {
    if (!payload || typeof payload !== "object") return;
    if (payload.stage === "error") {
      state.update.installing = false;
      state.update.error = payload.message || "更新失败";
    }
    state.update.progress = payload;
    if (modalKind === "update") renderUpdateModal();
  }

  function setupUpdateListener() {
    const events = window.__TAURI__ && window.__TAURI__.event;
    if (events && typeof events.listen === "function") {
      events.listen("cosrelight-update", (event) => handleUpdateProgress(event && event.payload)).catch(() => {});
    } else if (window.__cosrelightMock) {
      window.__cosrelightMock.onUpdate = (payload) => handleUpdateProgress(payload);
    }
  }

  async function checkForUpdates(manual = false) {
    if (state.update.checking || state.update.installing) return;
    state.update.checking = true;
    state.update.error = null;
    updateTopbarButton();
    try {
      const info = await invoke("check_github_update");
      state.update.info = info || null;
      state.update.checked = true;
      if (info && info.hasUpdate) {
        state.update.installedResult = null;
        if (manual && modalKind === "settings") {
          const row = $("#settingsUpdateState");
          if (row) row.textContent = `发现新版本 v${info.latestVersion}，保存或关闭设置后点击顶部「新版本」即可一键更新。`;
          toast(`发现新版本 v${info.latestVersion}，保存或关闭设置后点击顶部「新版本」即可一键更新。`, "success", "发现新版本");
        } else if (manual) {
          openUpdateModal();
        } else {
          toast(`发现新版本 v${info.latestVersion}，点击顶部「新版本」即可一键下载并更新。`, "success", "发现新版本");
        }
      } else if (manual) {
        if (modalKind === "update") closeModal();
        if (modalKind === "settings") {
          const row = $("#settingsUpdateState");
          if (row) row.textContent = `当前已是最新版本 v${state.version}。`;
        }
        toast(`当前已是最新版本 v${state.version}。`, "info", "已是最新");
      }
    } catch (error) {
      state.update.error = normalizeError(error);
      state.update.checked = true;
      if (manual) {
        if (modalKind === "settings") {
          const row = $("#settingsUpdateState");
          if (row) row.textContent = `检查更新失败：${state.update.error}`;
        }
        toast(state.update.error, "warning", "检查更新失败");
      }
    } finally {
      state.update.checking = false;
      updateTopbarButton();
      if (modalKind === "update") renderUpdateModal();
    }
  }

  function openUpdateModal() {
    const info = state.update.info;
    if (!info || !info.hasUpdate) {
      void checkForUpdates(true);
      return;
    }
    if (modalKind && modalKind !== "update") closeModal();
    if (modalKind === "update") {
      renderUpdateModal();
      return;
    }
    modalKind = "update";
    pushModalHistory();
    renderUpdateModal();
  }

  function renderUpdateModal() {
    const root = $("#modalRoot");
    const info = state.update.info;
    if (!root || !info) return;
    const progress = state.update.progress;
    const installing = state.update.installing;
    const result = state.update.installedResult;
    const error = state.update.error;
    const percent = clamp(Number(progress && progress.percent) || 0, 0, 100);
    const notes = truncate(String(info.releaseNotes || "").trim(), 1600);
    const isAndroidPlatform = isAndroid() || info.platform === "android";
    const hasAsset = !!info.assetName;
    const canAuto = !!info.canAutoInstall && hasAsset;
    const installLabel = installing
      ? "正在更新…"
      : result && result.status === "installer_opened"
        ? "重新打开安装器"
        : canAuto
          ? "立即下载并更新"
          : "前往发布页下载";
    const hint = isAndroidPlatform
      ? "将下载 GitHub Release 官方 APK 并打开系统安装器。首次安装可能需要允许 CosRelight「安装未知应用」；请覆盖安装、不要卸载旧版，以保留设置、队列与作品库。"
      : "将下载 GitHub Release 官方安装包，校验 SHA-256 后静默安装并自动重启；设置、队列与 API 凭据都会保留。";
    const progressHtml = progress
      ? `<div class="update-progress ${progress.stage === "error" ? "error" : ""}">
          <div class="update-progress-head"><span>${esc(progress.message || "正在准备更新…")}</span>${percent > 0 ? `<b>${Math.round(percent)}%</b>` : ""}</div>
          <div class="update-progress-track"><i style="width:${percent}%"></i></div>
        </div>`
      : "";

    root.innerHTML = `<div class="modal-backdrop" id="updateBackdrop">
      <div class="modal small update-modal" role="dialog" aria-modal="true" aria-labelledby="updateTitle">
        <div class="modal-head">
          <div>
            <span class="eyebrow">GITHUB RELEASE · AUTO UPDATE</span>
            <h2 id="updateTitle">发现新版本 <em>v${esc(info.latestVersion)}</em></h2>
            <p>当前版本 v${esc(info.currentVersion)}${info.publishedAt ? ` · 发布于 ${esc(formatReleaseDate(info.publishedAt))}` : ""}</p>
          </div>
          <button class="modal-close" id="updateCloseBtn" type="button" title="关闭" ${installing ? "disabled" : ""}>${icon("x")}</button>
        </div>
        <div class="modal-body update-body">
          <div class="update-hero">
            <span class="update-hero-icon">${icon("download")}</span>
            <div class="update-hero-copy">
              <strong>${esc(info.releaseName || `CosRelight 漫修 v${info.latestVersion}`)}</strong>
              <small>${isAndroidPlatform ? "Android ARM64 APK · 覆盖安装保留数据" : "Windows x64 安装包 · 校验后静默安装并重启"}</small>
            </div>
          </div>
          <div class="update-meta-row">
            ${hasAsset ? `<span class="update-chip">${icon("fileText")} ${esc(info.assetName)}</span>` : `<span class="update-chip">${icon("alert")} 未找到当前平台安装包</span>`}
            ${info.assetSize ? `<span class="update-chip">${esc(updateSizeLabel(info.assetSize))}</span>` : ""}
            ${info.sha256 ? `<span class="update-chip ok" title="SHA-256: ${esc(info.sha256)}">${icon("shield")} SHA-256 已公布</span>` : ""}
          </div>
          ${notes ? `<div class="update-notes-wrap"><span class="update-notes-title">更新内容</span><div class="update-notes">${esc(notes)}</div></div>` : ""}
          ${progressHtml}
          ${error ? `<p class="update-error">${icon("alert")} ${esc(error)}</p>` : ""}
          ${result && result.message ? `<p class="update-result">${icon("check")} ${esc(result.message)}</p>` : ""}
          <p class="update-hint">${icon("shield")} ${esc(hint)}</p>
          <div class="update-links">
            <button class="link-btn" id="updatePageBtn" type="button">${icon("external")} 在浏览器打开发布页</button>
            <button class="link-btn" id="updateRecheckBtn" type="button" ${installing ? "disabled" : ""}>${icon("refresh")} 重新检查</button>
          </div>
        </div>
        <div class="modal-foot">
          <button class="btn btn-ghost" id="updateLaterBtn" type="button" ${installing ? "disabled" : ""}>${result && result.status === "installer_opened" ? "关闭" : "稍后"}</button>
          <button class="btn btn-primary" id="updateInstallBtn" type="button" ${installing ? "disabled" : ""}>${icon(installing ? "refresh" : canAuto ? "download" : "external", installing ? "spin" : "")} ${esc(installLabel)}</button>
        </div>
      </div>
    </div>`;

    const close = () => {
      if (installing) return;
      if (modalKind === "update") closeModal();
    };
    $("#updateCloseBtn", root)?.addEventListener("click", close);
    $("#updateLaterBtn", root)?.addEventListener("click", close);
    $("#updateBackdrop", root)?.addEventListener("click", (event) => {
      if (event.target === $("#updateBackdrop", root)) close();
    });
    $("#updatePageBtn", root)?.addEventListener("click", openUpdatePage);
    $("#updateRecheckBtn", root)?.addEventListener("click", () => checkForUpdates(true));
    $("#updateInstallBtn", root)?.addEventListener("click", () => {
      if (canAuto) installUpdate();
      else openUpdatePage();
    });
  }

  async function openUpdatePage() {
    const info = state.update.info;
    try {
      await invoke("open_update_page", { version: (info && info.latestVersion) || "" });
    } catch (error) {
      toast(normalizeError(error), "error", "无法打开发布页");
    }
  }

  async function installUpdate() {
    const info = state.update.info;
    if (!info || !info.hasUpdate || !info.canAutoInstall || state.update.installing) return;
    state.update.installing = true;
    state.update.error = null;
    state.update.installedResult = null;
    state.update.progress = { stage: "starting", percent: 1, message: "正在连接 GitHub 获取更新包…" };
    renderUpdateModal();
    updateTopbarButton();
    try {
      const result = await invoke("download_and_install_update", { version: info.latestVersion });
      state.update.installing = false;
      state.update.installedResult = result || null;
      state.update.progress = {
        stage: result && result.status === "restarting" ? "restarting" : "installer_opened",
        percent: 100,
        message: (result && result.message) || "更新已准备完成。",
      };
      if (modalKind === "update") renderUpdateModal();
      updateTopbarButton();
      if (result && result.status === "restarting") {
        toast(result.message || "正在退出并自动安装更新，完成后会自动重新启动。", "success", "即将自动更新");
      } else {
        toast((result && result.message) || "已打开系统安装器，请按提示完成安装。", "success", "更新包已就绪");
      }
    } catch (error) {
      state.update.installing = false;
      state.update.error = normalizeError(error);
      state.update.progress = { stage: "error", percent: 0, message: state.update.error };
      if (modalKind === "update") renderUpdateModal();
      updateTopbarButton();
      toast(state.update.error, "error", "更新失败");
    }
  }

  /* ------------------------------------------------------------------ */
  /* Config QR: desktop generate / Android scan & import                 */
  /* ------------------------------------------------------------------ */

  function openConfigQrModal() {
    if (state.configQrBusy) return;
    if (modalKind) closeModal();
    modalKind = "configqr";
    pushModalHistory();
    loadConfigQr();
  }

  function loadConfigQr() {
    state.configQr = null;
    state.configQrError = null;
    state.configQrLoading = true;
    renderConfigQrModal();
    state.configQrBusy = true;
    invoke("generate_config_qr")
      .then((result) => {
        if (modalKind !== "configqr") return;
        state.configQr = result || null;
        state.configQrLoading = false;
        renderConfigQrModal();
      })
      .catch((error) => {
        if (modalKind !== "configqr") return;
        state.configQrError = normalizeError(error);
        state.configQrLoading = false;
        renderConfigQrModal();
        toast(state.configQrError, "error", "生成二维码失败");
      })
      .finally(() => {
        state.configQrBusy = false;
      });
  }

  function renderConfigQrModal() {
    const root = $("#modalRoot");
    if (!root || modalKind !== "configqr") return;
    const qr = state.configQr;
    const loading = state.configQrLoading;
    const error = state.configQrError;
    let body = "";
    if (loading) {
      body = `<div class="qr-loading"><div class="spinner"></div><span>正在生成包含当前配置的二维码…</span></div>`;
    } else if (error) {
      body = `<div class="qr-error">${icon("alert")}<p>${esc(error)}</p></div>`;
    } else if (qr && qr.dataUrl) {
      body = `<div class="qr-wrap">
          <div class="qr-paper"><img class="qr-image" src="${qr.dataUrl}" alt="CosRelight 配置二维码" draggable="false" /></div>
          <div class="qr-meta">
            <span class="update-chip">${icon("qr")} ${esc(qr.summary || "配置二维码")}</span>
            <span class="update-chip">${Number(qr.payloadBytes) || 0} 字节</span>
          </div>
        </div>
        <div class="qr-warning">${icon("alert")}<div><strong>二维码包含 API Key 明文，请谨慎处理</strong><p>仅在自己信任的手机上扫描；不要截图、投屏、发到群里或公开分享。只包含连接与导出偏好（平台、地址、模型、协议、两个平台已保存的 Key、画质与超时），不包含照片、队列或成片目录。扫描导入后请关闭本窗口。</p></div></div>
        <p class="qr-hint">${icon("info")} 在 Android 手机打开 CosRelight → 设置 → 手机扫码导入配置 → 扫描二维码。手机端不会用二维码里的空密钥覆盖已有密钥。</p>`;
    }
    root.innerHTML = `<div class="modal-backdrop" id="qrBackdrop">
      <div class="modal small qr-modal" role="dialog" aria-modal="true" aria-labelledby="qrTitle">
        <div class="modal-head">
          <div>
            <span class="eyebrow">CONFIG TRANSFER · QR</span>
            <h2 id="qrTitle">手机扫码导入配置</h2>
            <p>手动生成 · 仅在两台设备间近距离传递连接设置与 API Key</p>
          </div>
          <button class="modal-close" id="qrCloseBtn" type="button" title="关闭">${icon("x")}</button>
        </div>
        <div class="modal-body qr-body">${body}</div>
        <div class="modal-foot">
          <button class="link-btn" id="qrRetryBtn" type="button" ${loading ? "disabled" : ""}>${icon("refresh")} 重新生成</button>
          <button class="btn btn-primary" id="qrDoneBtn" type="button">${icon("check")} 关闭</button>
        </div>
      </div>
    </div>`;
    const close = () => {
      if (modalKind === "configqr") closeModal();
    };
    $("#qrCloseBtn", root)?.addEventListener("click", close);
    $("#qrDoneBtn", root)?.addEventListener("click", close);
    $("#qrBackdrop", root)?.addEventListener("click", (event) => {
      if (event.target === $("#qrBackdrop", root)) close();
    });
    $("#qrRetryBtn", root)?.addEventListener("click", () => {
      if (!state.configQrBusy) loadConfigQr();
    });
  }

  async function scanConfigQr() {
    if (state.configQrBusy) return;
    if (!isAndroid()) {
      toast("扫码导入配置仅在 Android 手机 App 中可用；桌面端请在设置中生成二维码。", "info");
      return;
    }
    state.configQrBusy = true;
    try {
      let permission = "";
      try {
        const checked = await invoke("plugin:barcode-scanner|check_permissions");
        permission = (checked && checked.camera) || "";
      } catch (error) {
        console.warn("CosRelight: barcode permission check failed", error);
      }
      if (permission !== "granted") {
        try {
          const requested = await invoke("plugin:barcode-scanner|request_permissions", { permissions: ["camera"] });
          permission = (requested && requested.camera) || "";
        } catch (error) {
          toast(normalizeError(error), "error", "无法请求相机权限");
          return;
        }
      }
      if (permission !== "granted") {
        toast("需要相机权限才能扫描配置二维码。请到系统设置中允许 CosRelight 使用相机后重试。", "warning", "未获得相机权限");
        return;
      }
      const wasSettings = modalKind === "settings";
      if (modalKind) closeModal();
      toast("请将桌面端设置里的配置二维码对准摄像头。", "info", "正在打开相机扫码…");
      const reopenTransfer = () => {
        if (wasSettings && !modalKind) openSettings("transfer");
      };
      let scanned = null;
      try {
        scanned = await invoke("plugin:barcode-scanner|scan", { windowed: false, formats: ["QR_CODE"], cameraDirection: "back" });
      } catch (error) {
        const message = normalizeError(error);
        if (/cancel/i.test(message)) {
          toast("已取消扫码。", "info");
        } else if (/permission|相机/i.test(message)) {
          toast("无法使用相机：请在系统设置中允许 CosRelight 使用相机后重试。", "warning", "扫码失败");
        } else {
          toast(`扫码失败：${message}`, "error", "扫码失败");
        }
        reopenTransfer();
        return;
      }
      const content = scanned && scanned.content ? String(scanned.content) : "";
      if (!content) {
        toast("没有读到二维码内容，请靠近二维码后重试。", "warning", "扫码失败");
        reopenTransfer();
        return;
      }
      let updated = null;
      try {
        updated = await invoke("import_config_from_qr", { payload: content });
      } catch (error) {
        toast(normalizeError(error), "error", "导入配置失败");
        reopenTransfer();
        return;
      }
      state.settings = updated;
      state.fetchedModels = [];
      renderAll();
      const configured = [];
      if (updated.hasApiKeyNewapi) configured.push("New API");
      if (updated.hasApiKeyBailian) configured.push("百炼");
      toast(`配置已导入：当前平台 ${providerFullName(activeProvider(updated))}${configured.length ? `，已保存 ${configured.join(" / ")} 的 API Key` : ""}。请点「测试连接」确认可用。`, "success", "配置已导入");
      openSettings("connection");
    } catch (error) {
      toast(normalizeError(error), "error", "导入配置失败");
    } finally {
      state.configQrBusy = false;
    }
  }

  /* ------------------------------------------------------------------ */
  /* Settings modal                                                      */
  /* ------------------------------------------------------------------ */

  function quickModelList(models) {
    if (!models || !models.length) return DEFAULT_MODELS;
    const imageLike = models.filter((m) => /image|seed|flux|qwen|gemini|dall|banana|kolors|wanx|doubao|jimeng|recraft|ideogram|edit/i.test(m));
    return (imageLike.length ? imageLike : models).slice(0, 6);
  }

  function protocolOptionHtml(value, name, desc, rec, current) {
    return `<label class="protocol-option">
      <input type="radio" name="setProtocol" value="${value}" ${current === value ? "checked" : ""} />
      <span class="protocol-card"><strong>${name}${rec ? `<span class="rec">${rec}</span>` : ""}</strong><small>${desc}</small></span>
    </label>`;
  }

  function providerDefaults(provider) {
    if (provider === "bailian") {
      return { baseUrl: BAILIAN_DEFAULT_BASE_URL, model: BAILIAN_DEFAULT_MODEL, protocol: "auto" };
    }
    return { baseUrl: "", model: NEWAPI_DEFAULT_MODEL, protocol: "auto" };
  }

  function savedProviderFields(provider, settings = state.settings) {
    const s = settings || {};
    if (provider === "bailian") {
      const d = providerDefaults("bailian");
      return { baseUrl: s.bailianBaseUrl || d.baseUrl, model: s.bailianModel || d.model, protocol: "auto", hasKey: !!s.hasApiKeyBailian };
    }
    const d = providerDefaults("newapi");
    return { baseUrl: s.baseUrl || d.baseUrl, model: s.model || d.model, protocol: s.protocol || "auto", hasKey: !!s.hasApiKeyNewapi };
  }

  function settingsHasSavedKey(provider = settingsProvider) {
    return savedProviderFields(provider).hasKey;
  }

  function providerModels(provider) {
    return provider === "bailian" ? state.bailianModels || [] : state.fetchedModels || [];
  }

  function quickModelsForProvider(provider, models) {
    if (provider === "bailian") {
      const list = Array.isArray(models) && models.length ? models : BAILIAN_MODELS;
      return list.slice(0, 8);
    }
    return quickModelList(models);
  }

  function modelChipsHtml(provider, models) {
    return quickModelsForProvider(provider, models)
      .map((m) => `<button type="button" class="model-chip" data-model="${esc(m)}">${esc(m)}</button>`)
      .join("");
  }

  function modelDatalistHtml(models) {
    return (models || []).map((m) => `<option value="${esc(m)}"></option>`).join("");
  }

  function previewConnectionAddress(raw, provider = settingsProvider) {
    return provider === "bailian" ? previewBailianEndpoint(raw) : previewApiRoot(raw);
  }

  function refreshModelSuggestions() {
    const root = $("#modalRoot");
    const datalist = $("#modelDatalist", root);
    const quickBox = $("#modelQuick", root);
    const models = providerModels(settingsProvider);
    if (datalist) datalist.innerHTML = modelDatalistHtml(models);
    if (quickBox) {
      quickBox.innerHTML = modelChipsHtml(settingsProvider, models);
      $$(".model-chip", quickBox).forEach((chip) => {
        chip.addEventListener("click", () => {
          const field = $("#setModel", root);
          if (field) {
            field.value = chip.dataset.model || "";
            field.focus();
            markSettingsDirty();
          }
        });
      });
    }
  }

  function openSettings(section = "connection") {
    if (state.batch.running) {
      toast("批量精修进行中，请等待完成或停止后再修改设置。", "warning");
      return;
    }
    if (!state.settings) return;
    if (modalKind) closeModal();
    settingsClearKey = false;
    settingsDirty = false;
    settingsSaving = false;
    settingsProvider = activeProvider(state.settings);
    settingsProviderDrafts = {};
    const s = state.settings;
    const isBailian = settingsProvider === "bailian";
    const fields = savedProviderFields(settingsProvider, s);
    const protocol = isBailian ? "auto" : fields.protocol || "auto";
    const edgeOptions = [1024, 1536, 2048].includes(Number(s.inputEdge)) ? [1024, 1536, 2048] : [1024, 1536, 2048, Number(s.inputEdge)];
    const outputDirField = isAndroid()
      ? `<input id="setOutputDir" class="input" type="text" spellcheck="false" autocomplete="off" value="${esc(s.outputDir || "")}" readonly />
         <p class="field-hint">Android 版成片保存在应用专属目录（Android/data/com.songxwn.cosrelight/files/Pictures/CosRelight），可在「作品库」查看，或连接电脑后取出。</p>`
      : `<div class="input-row">
           <input id="setOutputDir" class="input" type="text" spellcheck="false" autocomplete="off" value="${esc(s.outputDir || "")}" />
           <button class="btn btn-soft" id="pickOutputDirBtn" type="button">${icon("folder")} 选择目录</button>
         </div>`;

    const modalRoot = $("#modalRoot");
    modalRoot.innerHTML = `<div class="modal-backdrop" id="settingsBackdrop">
      <div class="modal" role="dialog" aria-modal="true" aria-labelledby="settingsTitle">
        <div class="modal-head">
          <div>
            <span class="eyebrow">PREFERENCES</span>
            <h2 id="settingsTitle">接入与导出设置</h2>
            <p>支持 New API / One API 与阿里云百炼。所有配置只保存在本机，关闭窗口时自动保存修改。</p>
          </div>
          <button class="modal-close" id="settingsCloseBtn" type="button" title="关闭">${icon("x")}</button>
        </div>
        <div class="modal-body" id="settingsBody">
          <div id="settingsError"></div>

          <section class="settings-section" id="settings-connection">
            <div class="ss-head"><span class="ss-num">01</span><h3 id="connSectionTitle">连接设置</h3><p id="connSectionSub"></p></div>
            <div class="form-grid">
              <div class="field span-2">
                <label>修图平台 <small>选择图像模型的来源</small></label>
                <div class="segmented provider-seg" id="providerSeg" role="group" aria-label="修图平台">
                  <button type="button" data-provider="newapi" class="${isBailian ? "" : "active"}">New API / One API</button>
                  <button type="button" data-provider="bailian" class="${isBailian ? "active" : ""}">阿里云百炼</button>
                </div>
                <p class="field-hint" id="providerHint"></p>
              </div>
              <div class="field span-2">
                <label for="setBaseUrl" id="baseUrlLabel">Base URL <small id="baseUrlHint"></small></label>
                <input id="setBaseUrl" class="input" type="text" spellcheck="false" autocomplete="off" placeholder="https://your-newapi.example.com" value="${esc(fields.baseUrl || "")}" />
                <p class="field-hint" id="apiRootPreview"></p>
              </div>
              <div class="field span-2">
                <label for="setApiKey">API Key <small id="keyStateHint" class="key-state missing">● 未保存 · 必填</small></label>
                <div class="input-wrap">
                  <input id="setApiKey" class="input" type="password" spellcheck="false" autocomplete="off" placeholder="sk-..." />
                  <button class="input-icon-btn" id="toggleKeyBtn" type="button" title="显示 / 隐藏 Key">${icon("eye")}</button>
                </div>
                <p class="field-hint" id="keyHelpText"></p>
                <p class="field-hint" style="margin-top:-2px" id="clearKeyRow"><button type="button" class="link-btn" id="clearKeyBtn" hidden>清除已保存的 Key</button></p>
              </div>
              <div class="field span-2">
                <label for="setModel">修图模型 <small><button type="button" class="link-btn" id="fetchModelsBtn">${icon("refresh")} <span id="fetchModelsLabel">拉取令牌下的模型</span></button></small></label>
                <input id="setModel" class="input" type="text" list="modelDatalist" spellcheck="false" autocomplete="off" placeholder="gpt-image-1" value="${esc(fields.model || "")}" />
                <datalist id="modelDatalist"></datalist>
                <div class="model-quick" id="modelQuick"></div>
                <p class="field-hint" id="modelHint"></p>
              </div>
              <div class="field span-2" id="protocolField">
                <label>接口协议 <small>New API 的 Images 与 Chat 两条图像链路</small></label>
                <div class="protocol-grid">
                  ${protocolOptionHtml("auto", "自动推荐", "按模型名选择，失败时回退一次", "推荐", protocol)}
                  ${protocolOptionHtml("images", "Images API", "/v1/images/edits · multipart", "", protocol)}
                  ${protocolOptionHtml("chat", "Chat 兼容", "/v1/chat/completions", "", protocol)}
                </div>
                <p class="protocol-help" id="protocolHelp">${PROTOCOL_HELP[protocol] || PROTOCOL_HELP.auto}</p>
              </div>
              <div class="field span-2" id="bailianInfo" hidden>
                <div class="data-note">${icon("sparkles")}<span>百炼使用 DashScope 原生多模态生成接口（<span class="guide-code">/api/v1/services/aigc/multimodal-generation/generation</span>），一次请求可直接生成多张候选图。推荐 <strong>qwen-image-3.0-pro</strong>、<strong>qwen-image-2.0-pro</strong> 等支持图像编辑与多图输出的模型；API Key 需来自同一地域的百炼业务空间。</span></div>
              </div>
            </div>
            <div class="form-actions-row">
              <button class="btn btn-soft" id="testConnBtn" type="button">${icon("zap")} 测试连接</button>
              <span class="field-hint" id="testHint"></span>
            </div>
            <div id="testResult"></div>
          </section>

          <section class="settings-section" id="settings-export">
            <div class="ss-head"><span class="ss-num">02</span><h3>成片与导出</h3><p>成片始终另存，不覆盖原片。</p></div>
            <div class="form-grid">
              <div class="field span-2">
                <label for="setOutputDir">成片保存目录</label>
                ${outputDirField}
              </div>
              <div class="field">
                <label>导出格式</label>
                <div class="segmented" id="formatSeg" style="height:40px;padding:4px;width:100%">
                  <button type="button" data-format="jpg" class="${s.exportFormat === "png" ? "" : "active"}" style="flex:1;height:30px">JPG</button>
                  <button type="button" data-format="png" class="${s.exportFormat === "png" ? "active" : ""}" style="flex:1;height:30px">PNG</button>
                </div>
                <p class="field-hint">JPG 适合直接返图；PNG 无损、文件更大。</p>
              </div>
              <div class="field">
                <label for="setExportSize">成片尺寸</label>
                <div class="select-wrap">
                  <select id="setExportSize" class="select">
                    ${EXPORT_SIZES.map((o) => `<option value="${o.id}" ${s.exportSize === o.id ? "selected" : ""}>${o.label}</option>`).join("")}
                  </select>
                </div>
                <p class="field-hint">模型原尺寸最稳妥；放大不会凭空增加细节。</p>
              </div>
              <div class="field">
                <label for="setJpegQuality">JPG 质量 <small>仅 JPG 生效</small></label>
                <div class="range-row">
                  <input id="setJpegQuality" type="range" min="80" max="100" step="1" value="${Number(s.jpegQuality) || 93}" ${s.exportFormat === "png" ? "disabled" : ""} />
                  <span class="range-value" id="jpegQualityVal">${Number(s.jpegQuality) || 93}</span>
                </div>
              </div>
              <div class="field">
                <label for="setInputEdge">发送给模型的长边 <small>越大越慢，可能更贵</small></label>
                <div class="select-wrap">
                  <select id="setInputEdge" class="select">
                    ${edgeOptions.map((v) => `<option value="${v}" ${Number(s.inputEdge) === v ? "selected" : ""}>${v === 1024 ? "1024 px · 更快更省" : v === 1536 ? "1536 px · 推荐" : v === 2048 ? "2048 px · 更精细" : `${v} px`}</option>`).join("")}
                  </select>
                </div>
                <p class="field-hint">原片（含 RAW 显影结果）会先处理方向并按此长边等比压缩后上传；百炼要求图片不超过 10 MB，超出时会自动再压缩。</p>
              </div>
            </div>
          </section>

          <section class="settings-section" id="settings-advanced">
            <div class="ss-head"><span class="ss-num">03</span><h3>高级与隐私</h3><p>网络较慢或使用重模型时，调高超时；多候选成片、拉近人物与参考图在「成片设置 / 参考图」里选择。</p></div>
            <div class="form-grid">
              <div class="field">
                <label for="setTimeout">单张请求超时（秒） <small>30 – 900</small></label>
                <input id="setTimeout" class="input" type="number" min="30" max="900" step="10" value="${Number(s.requestTimeoutSecs) || 300}" />
              </div>
              <div class="field">
                <span class="field-label-static">本地数据</span>
                <div class="data-note">${icon("shield")}<span>队列、提示词、参考图与工作副本只保存在本机应用数据目录；照片仅发送到你配置的平台服务（New API 或阿里云百炼）。</span></div>
              </div>
            </div>
            <div class="settings-update-row">
              <div class="settings-update-copy">
                <strong>CosRelight 漫修 <em>v${esc(state.version)}</em></strong>
                <small id="settingsUpdateState">${state.update.info && state.update.info.hasUpdate ? `发现新版本 v${esc(state.update.info.latestVersion)}，点击顶部「新版本」即可一键更新。` : state.update.checked ? "已是最新版本；也可随时从 GitHub Release 重新检查。" : "从 GitHub Release 检查新版本并一键下载安装。"}</small>
              </div>
              <button class="btn btn-small btn-soft" id="settingsCheckUpdateBtn" type="button" ${state.update.checking || state.update.installing ? "disabled" : ""}>${icon("refresh")} 检查更新</button>
            </div>
          </section>

          <section class="settings-section" id="settings-transfer">
            <div class="ss-head"><span class="ss-num">04</span><h3>手机扫码导入配置</h3><p>${isAndroid() ? "扫描桌面端手动生成的配置二维码，一次导入连接、模型、密钥与导出偏好。" : "手动生成配置二维码，用 Android 手机 App 扫码导入；不需要手动抄写地址与 Key。"}</p></div>
            ${
              isAndroid()
                ? `<div class="settings-update-row">
                    <div class="settings-update-copy">
                      <strong>${icon("qr")} 扫描桌面端二维码</strong>
                      <small>桌面端打开「设置 → 手机扫码导入配置 → 生成配置二维码」。首次扫码会请求相机权限；只导入连接与导出偏好，不会改动手机里的照片、队列与成片目录。</small>
                    </div>
                    <button class="btn btn-small btn-soft" id="scanConfigQrBtn" type="button">${icon("qr")} 扫描二维码导入</button>
                  </div>`
                : `<div class="settings-update-row">
                    <div class="settings-update-copy">
                      <strong>${icon("qr")} 生成配置二维码</strong>
                      <small>二维码包含当前已保存的平台、地址、模型、协议、导出偏好与两个平台的 API Key 明文；仅在需要时手动生成，用完立即关闭。</small>
                    </div>
                    <button class="btn btn-small btn-soft" id="showConfigQrBtn" type="button">${icon("qr")} 生成配置二维码</button>
                  </div>
                  <div class="qr-warning compact">${icon("alert")}<div><strong>请勿截图或分享二维码</strong><p>拿到二维码的人可以使用你的 API Key 产生费用。只在自己信任的手机上扫描；不要投屏、发到群里或保存到相册。</p></div></div>`
            }
          </section>
        </div>
        <div class="modal-foot">
          <span class="foot-note" id="settingsFootNote"></span>
          <div class="foot-actions">
            <button class="btn btn-text" id="discardSettingsBtn" type="button" hidden>放弃更改</button>
            <button class="btn btn-ghost" id="settingsCancelBtn" type="button" title="有修改时会先自动保存">关闭</button>
            <button class="btn btn-primary" id="settingsSaveBtn" type="button">${icon("check")} 保存设置</button>
          </div>
        </div>
      </div>
    </div>`;
    modalKind = "settings";
    pushModalHistory();
    updateRailSettingsState();
    bindSettingsModal();
    applyProviderUi(false);
    updateSettingsDirtyUi();

    window.requestAnimationFrame(() => {
      const body = $("#settingsBody");
      const target = document.getElementById(`settings-${section}`);
      if (body && target) {
        const bodyRect = body.getBoundingClientRect();
        const targetRect = target.getBoundingClientRect();
        body.scrollTop = Math.max(0, body.scrollTop + targetRect.top - bodyRect.top - 8);
      }
    });
  }

  function applyProviderUi(resetTest = true) {
    const root = $("#modalRoot");
    const provider = settingsProvider;
    const isBailian = provider === "bailian";
    $$("[data-provider]", root).forEach((btn) => btn.classList.toggle("active", btn.dataset.provider === provider));
    const title = $("#connSectionTitle", root);
    const sub = $("#connSectionSub", root);
    if (title) title.textContent = isBailian ? "阿里云百炼连接" : "New API 连接";
    if (sub) sub.textContent = isBailian
      ? "填写百炼服务地址即可，程序会自动补全 /api/v1/services/aigc/multimodal-generation/generation。"
      : "Base URL 填到域名即可，程序会自动补全 /v1。";
    const providerHint = $("#providerHint", root);
    if (providerHint) {
      providerHint.textContent = isBailian
        ? "阿里云百炼（Model Studio）：使用百炼 API Key 调用千问图像模型，支持一次生成多张候选成片；默认模型 qwen-image-3.0-pro。"
        : "New API / One API / 任意 OpenAI 兼容图像网关：可使用 Images 或 Chat 协议，模型名由你的网关与令牌决定。";
    }
    const baseLabel = $("#baseUrlLabel", root);
    const baseHint = $("#baseUrlHint", root);
    const baseInput = $("#setBaseUrl", root);
    if (baseLabel) baseLabel.firstChild.textContent = isBailian ? "服务地址 " : "Base URL ";
    if (baseHint) baseHint.textContent = isBailian ? "百炼地域地址或业务空间专属域名" : "New API / One API 地址";
    if (baseInput) {
      baseInput.placeholder = isBailian
        ? "https://dashscope.aliyuncs.com 或 https://{WorkspaceId}.cn-beijing.maas.aliyuncs.com"
        : "https://your-newapi.example.com";
    }
    const preview = $("#apiRootPreview", root);
    if (preview) {
      const address = previewConnectionAddress(baseInput ? baseInput.value : "", provider);
      preview.textContent = `实际${isBailian ? "调用" : "请求"}地址：${address || "尚未填写"}`;
    }
    const keyHelp = $("#keyHelpText", root);
    if (keyHelp) keyHelp.dataset.store = keyStorageLabel();
    const protocolField = $("#protocolField", root);
    if (protocolField) protocolField.hidden = isBailian;
    const bailianInfo = $("#bailianInfo", root);
    if (bailianInfo) bailianInfo.hidden = !isBailian;
    const fetchLabel = $("#fetchModelsLabel", root);
    if (fetchLabel) fetchLabel.textContent = isBailian ? "加载百炼图像模型" : "拉取令牌下的模型";
    const testHint = $("#testHint", root);
    if (testHint) {
      testHint.textContent = isBailian
        ? "测试只读取百炼模型列表或兼容模式 /models 验证鉴权，不会生成图片或消耗生图额度。"
        : "测试只读取 /v1/models，不会消耗生图额度。";
    }
    const modelInput = $("#setModel", root);
    if (modelInput) modelInput.placeholder = isBailian ? BAILIAN_DEFAULT_MODEL : NEWAPI_DEFAULT_MODEL;
    const modelHint = $("#modelHint", root);
    if (modelHint) {
      const models = providerModels(provider);
      modelHint.textContent = isBailian
        ? "内置 qwen-image 3.0 / 2.1 / 2.0 系列快捷项；点「加载百炼图像模型」可合并在线图像模型，也可直接输入模型名。"
        : models.length
          ? `已从令牌拉取 ${models.length} 个模型；点「拉取令牌下的模型」可重新获取，也可直接输入。`
          : "点「拉取」可读取当前令牌可用的模型；以上为常见图像模型快捷项。";
    }
    refreshModelSuggestions();
    updateSettingsKeyUi();
    if (resetTest) {
      const result = $("#testResult", root);
      if (result) result.innerHTML = "";
    }
  }

  function updateSettingsKeyUi() {
    const root = $("#modalRoot");
    const keyInput = $("#setApiKey", root);
    const hint = $("#keyStateHint", root);
    const help = $("#keyHelpText", root);
    const clearBtn = $("#clearKeyBtn", root);
    if (!keyInput || !hint) return;
    const provider = settingsProvider;
    const saved = settingsHasSavedKey(provider);
    const storeLabel = keyStorageLabel();
    const typed = !!keyInput.value.trim();
    if (settingsClearKey && typed) {
      hint.textContent = "● 将替换为新 Key";
      hint.className = "key-state pending";
      if (help) help.textContent = `保存后会先清除${saved ? "旧 Key" : "当前 Key"}，再写入这里输入的新 Key（保存在${storeLabel}）。`;
      keyInput.placeholder = "输入新 Key 后将替换旧 Key";
    } else if (settingsClearKey) {
      hint.textContent = "● 保存后将清除已保存的 Key";
      hint.className = "key-state missing";
      if (help) {
        help.textContent = saved
          ? `关闭或保存后会清除${storeLabel}中的旧 Key；也可直接输入新 Key 替换。`
          : `当前平台没有已保存的 Key；可直接输入新 Key。`;
      }
      keyInput.placeholder = "保存后将清除旧 Key，可在此输入新 Key";
    } else if (typed) {
      hint.textContent = saved ? "● 将替换为新 Key" : "● 将保存新 Key";
      hint.className = "key-state pending";
      if (help) help.textContent = `保存后写入${storeLabel}${saved ? "，并替换旧 Key" : ""}。`;
      keyInput.placeholder = "sk-...";
    } else if (saved) {
      hint.textContent = "● 已保存 · 留空保持不变";
      hint.className = "key-state saved";
      if (help) help.textContent = `已保存在${storeLabel}；出于安全不回显，留空不会覆盖。`;
      keyInput.placeholder = "已安全保存，留空不修改";
    } else {
      hint.textContent = "● 未保存 · 必填";
      hint.className = "key-state missing";
      if (help) help.textContent = `尚未保存${provider === "bailian" ? "百炼 " : ""}API Key；填写后会保存到${storeLabel}。`;
      keyInput.placeholder = "sk-...";
    }
    if (clearBtn) {
      clearBtn.hidden = !saved && !settingsClearKey;
      clearBtn.textContent = settingsClearKey ? "取消清除" : "清除已保存的 Key";
    }
  }

  function updateSettingsDirtyUi() {
    const note = $("#settingsFootNote");
    if (note) {
      note.classList.toggle("dirty", settingsDirty);
      const cleanText = isAndroid()
        ? `${icon("lock")} API Key 仅保存在应用私有配置，不写入日志 · 关闭时自动保存修改`
        : `${icon("lock")} API Key 存入 Windows 凭据管理器，不写入项目文件 · 关闭时自动保存修改`;
      note.innerHTML = settingsDirty
        ? `${icon("info")} 有未保存的更改 · 关闭窗口时会自动保存`
        : cleanText;
    }
    const discard = $("#discardSettingsBtn");
    if (discard) discard.hidden = !settingsDirty;
    const saveBtn = $("#settingsSaveBtn");
    if (saveBtn) saveBtn.classList.toggle("dirty-pulse", settingsDirty);
  }

  function markSettingsDirty() {
    if (settingsDirty) return;
    settingsDirty = true;
    updateSettingsDirtyUi();
  }

  async function requestCloseSettings() {
    if (modalKind !== "settings" || settingsSaving) return;
    if (!settingsDirty) {
      closeModal();
      return;
    }
    // Saving on close means a configured provider is never lost just because
    // the window was dismissed with X, Esc, backdrop or the "关闭" button.
    await handleSaveSettings();
  }

  function switchSettingsProvider(nextProvider) {
    const next = nextProvider === "bailian" ? "bailian" : "newapi";
    if (next === settingsProvider) return;
    const root = $("#modalRoot");
    settingsProviderDrafts[settingsProvider] = {
      baseUrl: ($("#setBaseUrl", root)?.value || "").trim(),
      model: ($("#setModel", root)?.value || "").trim(),
      protocol: document.querySelector('input[name="setProtocol"]:checked')?.value || "auto",
      apiKey: $("#setApiKey", root)?.value || "",
      clearKey: settingsClearKey,
    };
    const saved = savedProviderFields(next);
    const draft = settingsProviderDrafts[next];
    settingsProvider = next;
    settingsClearKey = draft ? !!draft.clearKey : false;
    const baseInput = $("#setBaseUrl", root);
    const modelInput = $("#setModel", root);
    const keyInput = $("#setApiKey", root);
    if (baseInput) baseInput.value = draft ? draft.baseUrl : saved.baseUrl;
    if (modelInput) modelInput.value = draft ? draft.model : saved.model;
    if (keyInput) {
      keyInput.value = draft ? draft.apiKey || "" : "";
      keyInput.type = "password";
    }
    const toggle = $("#toggleKeyBtn", root);
    if (toggle) toggle.innerHTML = icon("eye");
    const protocol = (draft ? draft.protocol : saved.protocol) || "auto";
    $$('input[name="setProtocol"]', root).forEach((radio) => {
      radio.checked = radio.value === protocol;
    });
    const protocolHelp = $("#protocolHelp", root);
    if (protocolHelp) protocolHelp.textContent = PROTOCOL_HELP[protocol] || PROTOCOL_HELP.auto;
    applyProviderUi(true);
    markSettingsDirty();
  }

  function bindSettingsModal() {
    const root = $("#modalRoot");
    const backdrop = $("#settingsBackdrop", root);
    const dialog = $("#settingsBackdrop .modal", root);
    const baseInput = $("#setBaseUrl", root);
    const apiKeyInput = $("#setApiKey", root);
    const protocolHelp = $("#protocolHelp", root);

    $("#settingsCloseBtn", root)?.addEventListener("click", requestCloseSettings);
    $("#settingsCancelBtn", root)?.addEventListener("click", requestCloseSettings);
    $("#discardSettingsBtn", root)?.addEventListener("click", () => {
      closeModal();
      toast("已放弃未保存的更改。", "info");
    });
    backdrop?.addEventListener("click", (event) => {
      if (event.target === backdrop) requestCloseSettings();
    });

    // Any typing/toggling inside the dialog marks the form as dirty.
    dialog?.addEventListener("input", markSettingsDirty);
    dialog?.addEventListener("change", markSettingsDirty);

    // Enter inside an input/select saves (IME composition is ignored).
    dialog?.addEventListener("keydown", (event) => {
      if (event.key !== "Enter" || event.isComposing) return;
      const tag = event.target && event.target.tagName;
      if (tag === "INPUT" || tag === "SELECT") {
        event.preventDefault();
        handleSaveSettings();
      }
    });

    $$("[data-provider]", root).forEach((btn) => {
      btn.addEventListener("click", () => switchSettingsProvider(btn.dataset.provider));
    });

    baseInput?.addEventListener("input", () => {
      const preview = $("#apiRootPreview", root);
      if (preview) {
        const address = previewConnectionAddress(baseInput.value, settingsProvider);
        preview.textContent = `实际${settingsProvider === "bailian" ? "调用" : "请求"}地址：${address || "尚未填写"}`;
      }
    });

    apiKeyInput?.addEventListener("input", updateSettingsKeyUi);

    $("#toggleKeyBtn", root)?.addEventListener("click", (event) => {
      if (!apiKeyInput) return;
      const show = apiKeyInput.type === "password";
      apiKeyInput.type = show ? "text" : "password";
      event.currentTarget.innerHTML = icon(show ? "eyeOff" : "eye");
    });

    $("#clearKeyBtn", root)?.addEventListener("click", () => {
      settingsClearKey = !settingsClearKey;
      updateSettingsKeyUi();
      markSettingsDirty();
    });

    $$('input[name="setProtocol"]', root).forEach((radio) => {
      radio.addEventListener("change", () => {
        if (protocolHelp) protocolHelp.textContent = PROTOCOL_HELP[radio.value] || PROTOCOL_HELP.auto;
      });
    });

    $("#fetchModelsBtn", root)?.addEventListener("click", handleFetchModels);
    $("#testConnBtn", root)?.addEventListener("click", handleTestConnection);
    $("#settingsCheckUpdateBtn", root)?.addEventListener("click", () => {
      const btn = $("#settingsCheckUpdateBtn", root);
      if (btn) btn.disabled = true;
      void checkForUpdates(true).finally(() => {
        const current = $("#settingsCheckUpdateBtn", root);
        if (current) current.disabled = state.update.checking || state.update.installing;
      });
    });
    $("#showConfigQrBtn", root)?.addEventListener("click", openConfigQrModal);
    $("#scanConfigQrBtn", root)?.addEventListener("click", () => {
      void scanConfigQr();
    });

    $("#pickOutputDirBtn", root)?.addEventListener("click", async () => {
      try {
        const dir = await invoke("pick_output_dir");
        if (dir) {
          const input = $("#setOutputDir", root);
          if (input) input.value = dir;
          markSettingsDirty();
        }
      } catch (error) {
        toast(normalizeError(error), "error");
      }
    });

    $$("#formatSeg button", root).forEach((btn) => {
      btn.addEventListener("click", () => {
        $$("#formatSeg button", root).forEach((b) => b.classList.toggle("active", b === btn));
        const jpg = btn.dataset.format !== "png";
        const quality = $("#setJpegQuality", root);
        if (quality) quality.disabled = !jpg;
        markSettingsDirty();
      });
    });

    $("#setJpegQuality", root)?.addEventListener("input", (event) => {
      const val = $("#jpegQualityVal", root);
      if (val) val.textContent = event.target.value;
    });

    $("#settingsSaveBtn", root)?.addEventListener("click", handleSaveSettings);
  }

  function readSettingsForm() {
    const protocol = document.querySelector('input[name="setProtocol"]:checked')?.value || "auto";
    const format = document.querySelector("#formatSeg button.active")?.dataset.format || "jpg";
    return {
      provider: settingsProvider,
      baseUrl: ($("#setBaseUrl")?.value || "").trim(),
      apiKey: ($("#setApiKey")?.value || "").trim(),
      model: ($("#setModel")?.value || "").trim(),
      protocol,
      outputDir: ($("#setOutputDir")?.value || "").trim(),
      exportFormat: format,
      exportSize: $("#setExportSize")?.value || "native",
      inputEdge: Number($("#setInputEdge")?.value) || 1536,
      jpegQuality: Number($("#setJpegQuality")?.value) || 93,
      requestTimeoutSecs: Number($("#setTimeout")?.value) || 300,
      clearApiKey: settingsClearKey,
    };
  }

  function connectionBaseError(input) {
    const isBailian = input.provider === "bailian";
    if (!input.baseUrl) {
      return isBailian
        ? "请填写阿里云百炼服务地址，例如 https://dashscope.aliyuncs.com 或业务空间专属域名。"
        : "请填写 New API Base URL，例如 https://your-newapi.example.com。";
    }
    const address = previewConnectionAddress(input.baseUrl, input.provider);
    if (!address || !/^https?:\/\/[^/\s]+/i.test(address)) {
      return "服务地址不是有效地址，请检查是否漏写域名。";
    }
    return "";
  }

  function connectionKeyMissing(input) {
    return !settingsHasSavedKey(input.provider) && !input.clearApiKey && !input.apiKey;
  }

  function showSettingsError(message, focusId) {
    const holder = $("#settingsError");
    if (holder) holder.innerHTML = `<div class="form-error">${esc(message)}</div>`;
    if (focusId) {
      const el = document.getElementById(focusId);
      if (el) {
        el.focus();
        el.scrollIntoView({ block: "center", behavior: "smooth" });
      }
    }
  }

  function setButtonLoading(button, loading, loadingHtml) {
    if (!button) return;
    if (loading) {
      if (!button.dataset.originalHtml) button.dataset.originalHtml = button.innerHTML;
      button.disabled = true;
      button.innerHTML = `<span class="chip-spinner"></span> ${esc(loadingHtml || "处理中…")}`;
    } else {
      button.disabled = false;
      if (button.dataset.originalHtml) {
        button.innerHTML = button.dataset.originalHtml;
        delete button.dataset.originalHtml;
      }
    }
  }

  function renderTestResult(result) {
    const holder = $("#testResult");
    if (!holder) return;
    let cls = "ok";
    let ic = "check";
    if (!result.ok) {
      cls = "err";
      ic = "alert";
    } else if (!result.matchedModel) {
      cls = "warn";
      ic = "info";
    }
    const extra = result.ok ? ` · ${result.latencyMs} ms · ${result.modelCount} 个模型` : "";
    holder.innerHTML = `<div class="test-result ${cls}">${icon(ic)}<span>${esc(result.message || "")}${extra}</span></div>`;
  }

  async function handleTestConnection() {
    const btn = $("#testConnBtn");
    const holder = $("#testResult");
    if (holder) holder.innerHTML = "";
    setButtonLoading(btn, true, "连接测试中…");
    try {
      const input = readSettingsForm();
      const baseError = connectionBaseError(input);
      if (baseError) throw baseError;
      if (connectionKeyMissing(input)) throw input.provider === "bailian" ? "请先填写百炼 API Key。" : "请先填写 API Key。";
      const result = await invoke("test_connection", { input });
      renderTestResult(result);
    } catch (error) {
      renderTestResult({ ok: false, message: normalizeError(error) });
    } finally {
      setButtonLoading(btn, false);
    }
  }

  async function handleFetchModels() {
    const btn = $("#fetchModelsBtn");
    setButtonLoading(btn, true, "拉取中…");
    try {
      const input = readSettingsForm();
      const baseError = connectionBaseError(input);
      if (baseError) throw baseError;
      if (connectionKeyMissing(input)) throw input.provider === "bailian" ? "请先填写百炼 API Key。" : "请先填写 API Key。";
      const isBailian = input.provider === "bailian";
      const models = await invoke("list_models", { input });
      const list = Array.isArray(models) ? models : [];
      if (isBailian) {
        state.bailianModels = list;
      } else {
        state.fetchedModels = list;
        storageSet("cosrelight.models", JSON.stringify(list));
      }
      refreshModelSuggestions();
      const hint = $("#modelHint");
      if (hint) {
        hint.textContent = isBailian
          ? list.length
            ? `已加载 ${list.length} 个百炼图像模型；点击推荐项或直接输入筛选。`
            : "百炼没有返回图像模型；可直接使用上方内置的 qwen-image 快捷项。"
          : list.length
            ? `已从令牌拉取 ${list.length} 个模型；点击推荐项或直接输入筛选。`
            : "令牌下没有返回可用模型，请检查 New API 令牌的模型权限。";
      }
      if (list.length) {
        toast(`已获取 ${list.length} 个${isBailian ? "百炼图像" : "可用"}模型`, "success", "模型列表已更新");
        renderTestResult({ ok: true, latencyMs: 0, modelCount: list.length, matchedModel: true, message: `已获取 ${list.length} 个模型，可从推荐项中选择。` });
      } else {
        renderTestResult({ ok: true, latencyMs: 0, modelCount: 0, matchedModel: false, message: isBailian ? "已加载内置百炼图像模型，可直接选择。" : "连接成功，但令牌下没有返回可用模型，请检查模型权限。" });
      }
    } catch (error) {
      renderTestResult({ ok: false, message: normalizeError(error) });
    } finally {
      setButtonLoading(btn, false);
    }
  }

  async function handleSaveSettings({ forceClose = false, fromHistory = false } = {}) {
    if (settingsSaving) return;
    const input = readSettingsForm();
    const abandonAndClose = (reason) => {
      closeModal({ fromHistory });
      toast(reason || "设置的修改尚未通过校验，已放弃本次未保存的更改。", "info", "已返回");
    };
    const baseError = connectionBaseError(input);
    if (baseError) {
      if (forceClose) return abandonAndClose(`已放弃未保存的更改：${baseError}`);
      showSettingsError(baseError, "setBaseUrl");
      return;
    }
    const isBailian = input.provider === "bailian";
    if (!input.model) {
      const message = isBailian ? "请填写或选择百炼模型名，例如 qwen-image-3.0-pro。" : "请填写或选择修图模型名，例如 gpt-image-1。";
      if (forceClose) return abandonAndClose(`已放弃未保存的更改：${message}`);
      showSettingsError(message, "setModel");
      return;
    }
    if (!input.outputDir) {
      if (forceClose) return abandonAndClose("已放弃未保存的更改：未填写成片保存目录。");
      showSettingsError("请选择成片保存目录。", "setOutputDir");
      return;
    }
    // Clearing the saved key on its own is allowed. A typed key replaces it.
    if (connectionKeyMissing(input)) {
      const message = isBailian ? `请填写百炼 API Key（sk-...），它会被保存到${keyStorageLabel()}。` : `请填写 API Key（sk-...），它会被保存到${keyStorageLabel()}。`;
      if (forceClose) return abandonAndClose(`已放弃未保存的更改：${message}`);
      showSettingsError(message, "setApiKey");
      return;
    }
    settingsSaving = true;
    const btn = $("#settingsSaveBtn");
    setButtonLoading(btn, true, "正在保存…");
    try {
      const updated = await invoke("save_settings", { input });
      const keyWasCleared = !!input.clearApiKey && !input.apiKey;
      state.settings = updated;
      settingsDirty = false;
      settingsSaving = false;
      closeModal();
      renderAll();
      if (state.nav === "studio") window.requestAnimationFrame(fitCompareFrame);
      if (keyWasCleared) {
        toast("设置已保存；已清除保存的 API Key。", "info", "API Key 已清除");
      } else {
        toast("设置已保存到本机，重启应用后仍然有效。", "success", "设置已更新");
      }
    } catch (error) {
      settingsSaving = false;
      setButtonLoading(btn, false);
      const message = normalizeError(error);
      if (forceClose) {
        abandonAndClose(`已放弃未保存的更改：${message}`);
      } else {
        showSettingsError(message);
      }
    }
  }

  /* ------------------------------------------------------------------ */
  /* Gallery                                                             */
  /* ------------------------------------------------------------------ */

  function renderGallery() {
    const el = $("#view-gallery");
    if (!el) return;
    const done = state.photos.filter((p) => p.outputPath);
    const cards = done
      .map((p) => {
        const preset = getPreset(p.presetId);
        const after = p.afterThumb || p.afterPreview || p.beforeThumb || "";
        const before = p.beforeThumb || p.beforePreview || "";
        return `<article class="gallery-card" data-gallery-id="${p.id}" title="回到修图台查看对比">
          <div class="gallery-thumb">
            ${after ? `<img class="g-after" src="${after}" alt="成片" draggable="false" />` : ""}
            ${before ? `<img class="g-before" src="${before}" alt="原图" draggable="false" />` : ""}
            <span class="g-badge">${esc(preset.name)}</span>
            <span class="g-hover-hint">悬停看原图</span>
          </div>
          <div class="gallery-info">
            <strong title="${esc(p.name)}">${esc(p.name)}</strong>
            <span>${esc(p.editedAt || p.createdAt || "")}${p.outputWidth ? ` · ${p.outputWidth}×${p.outputHeight}` : ""}${p.modelUsed ? ` · ${esc(p.modelUsed)}` : ""}${p.referencePath ? " · 参考图" : ""}${p.versions && p.versions.length > 1 ? ` · 第 ${p.versions.length} 版` : ""}</span>
          </div>
          <div class="gallery-foot">
            <button class="link-btn" type="button" data-open-photo="${p.id}">${icon("compare")} 回到修图台对比</button>
            <button class="icon-btn small" type="button" data-reveal-path="${esc(p.outputPath)}" title="在资源管理器中显示成片">${icon("folderOpen")}</button>
          </div>
        </article>`;
      })
      .join("");

    el.innerHTML = `<div class="page-head">
        <div>
          <span class="eyebrow">GALLERY</span>
          <h1>作品库 <span>${done.length} 张成片</span></h1>
          <p>成片自动保存在成片目录，这里保留每次精修的版本记录。点击卡片回到修图台，或用「对比」查看同裁剪的原图与成片。</p>
        </div>
        <div class="page-actions">
          ${isAndroid() ? "" : `<button class="btn btn-soft" id="galleryFolderBtn" type="button">${icon("folder")} 打开成片目录</button>`}
          <button class="btn btn-primary" id="galleryImportBtn" type="button">${icon("plus")} 导入新原片</button>
        </div>
      </div>
      ${
        done.length
          ? `<div class="gallery-grid">${cards}</div>`
          : `<div class="empty-page">
              <div class="ep-icon">${icon("sparkles")}</div>
              <h2>还没有成片</h2>
              <p>回到修图台导入原片，选择一套方案，让第一张成片出现在这里。每张成片都会自动保存到你设置的成片目录。</p>
              <button class="btn btn-primary" id="galleryEmptyImportBtn" type="button">${icon("plus")} 去导入第一批原片</button>
            </div>`
      }`;

    const goStudio = (id) => {
      state.nav = "studio";
      $$(".rail-item[data-nav]").forEach((btn) => btn.classList.toggle("active", btn.dataset.nav === "studio"));
      $$(".view").forEach((view) => view.classList.toggle("active", view.id === "view-studio"));
      if (id) selectPhoto(id);
      else refreshStudio();
    };

    $$(".gallery-card", el).forEach((card) => {
      card.addEventListener("click", (event) => {
        if (event.target.closest("button")) return;
        goStudio(card.dataset.galleryId);
      });
    });
    $$("[data-open-photo]", el).forEach((btn) => {
      btn.addEventListener("click", (event) => {
        event.stopPropagation();
        goStudio(btn.dataset.openPhoto);
      });
    });
    $$("[data-reveal-path]", el).forEach((btn) => {
      btn.addEventListener("click", (event) => {
        event.stopPropagation();
        openLocation(btn.dataset.revealPath);
      });
    });
    $("#galleryFolderBtn", el)?.addEventListener("click", openOutputDir);
    $("#galleryImportBtn", el)?.addEventListener("click", async () => {
      await handleImport();
    });
    $("#galleryEmptyImportBtn", el)?.addEventListener("click", async () => {
      await handleImport();
    });
  }

  /* ------------------------------------------------------------------ */
  /* Guide                                                               */
  /* ------------------------------------------------------------------ */

  function renderGuide() {
    const el = $("#view-guide");
    if (!el || !state.presets.length) return;
    const presetRows = state.presets
      .map(
        (pr) => `<div class="guide-preset" style="--gp:${esc(pr.accent)}">
          <span class="gp-icon">${icon(pr.icon)}</span>
          <div><strong>${esc(pr.name)}<em>${esc(pr.en || "")}</em></strong><p>${esc(pr.description || "")}</p></div>
        </div>`
      )
      .join("");

    const rules = [
      ["shield", "身份与神态", "眼型、瞳色、视线、唇形与本人特征优先，禁止替换成模板脸。"],
      ["users", "手与接触", "手指数量、握点、遮挡顺序、脚部接地与投影不被重画。"],
      ["palette", "妆发与角色标记", "美瞳、发色分区、发际线、角色纹样与配饰保持原样。"],
      ["star", "服装与道具", "剪裁、纹饰、材质反光、可读文字与道具结构与原片一致。"],
      ["crop", "画幅与构图", "先按选定比例裁切再送修；重心可选居中 / 偏上 / 偏下，开启「拉近人物」时再按重心裁到约 85% 以放大主体，并用同裁剪对比。"],
      ["lightbulb", "真实质感", "保留毛孔、妆粉、发丝与材质差异，拒绝塑料磨皮、过锐与 HDR 光晕。"],
    ]
      .map(([ic, title, text]) => `<div class="guide-rule"><strong>${icon(ic)}${title}</strong><p>${text}</p></div>`)
      .join("");

    el.innerHTML = `<div class="guide-page">
      <section class="guide-hero">
        <div>
          <span class="eyebrow">FIELD GUIDE · 使用指南</span>
          <h1>像修图师一样审片，<br /><em>像流水线一样交付。</em></h1>
          <p>CosRelight 把 natural-shaping 的「先定目标与保护点，再精修，再对照验收」做成了修图工作流：方案卡替你先想清楚要改什么、守住什么；高P 提供「CG 电影感」与「无底线美颜」两种方向；可开启「拉近人物 · 放大主体」并一次生成多张候选成片；还能附加一张风格参考图，只参考其色调、光影与成片质感，不换人不换装；右上角「日志」实时展示与大模型的每一步交互。应用会自动检查 GitHub Release 并可一键下载安装更新；桌面端「设置 → 手机扫码导入配置」可手动生成配置二维码，Android 手机 App 扫码即可导入平台、地址、模型、协议与 API Key。Rust 后端负责相机 RAW 显影、原片方向、裁切、上传、导出与历史记录，支持 Windows 与 Android ARM64。</p>
        </div>
        <div class="guide-stats">
          <div class="guide-stat"><strong>4</strong><span>套精修方案</span></div>
          <div class="guide-stat"><strong>2</strong><span>种高P方向</span></div>
          <div class="guide-stat"><strong>2</strong><span>个接入平台</span></div>
        </div>
      </section>

      <section class="guide-steps">
        <div class="guide-step"><span class="n">STEP 01</span><h3>导入与审片</h3><p>多选或拖入 JPG / PNG / WebP / TIFF 或相机 RAW（CR2 / CR3 / NEF / ARW / RAF / ORF / RW2 / DNG 等）。RAW 会先在本地显影为 sRGB 预览，再统一按方向摆正、生成缩略图与工作副本。点选缩略图，逐张确认识别特征与画面问题。</p></div>
        <div class="guide-step"><span class="n">STEP 02</span><h3>选方案，定构图与张数</h3><p>四套方案自带目标、保护点与避免项；高P 可切换 CG 电影感 / 无底线美颜。在「成片设置」点击「拉近人物 · 放大主体」可先裁近人物再送修；输出张数可选 1–6 张，默认 2 张候选。在「参考图」区可添加一张风格参考图（支持 JPG / PNG / WebP / TIFF / RAW），只参考它的色调、光影、妆感与成片质感，人物身份、服装、姿态与背景仍以原片为准。「同步全部」可把同一套选项与参考图铺到整条队列。</p></div>
        <div class="guide-step"><span class="n">STEP 03</span><h3>AI 精修 + 实时日志</h3><p>通过 New API 或阿里云百炼调用外部图像模型：New API 支持 Images 与 Chat 双协议自动回退；百炼使用千问图像多模态生成接口，一次可返回多张候选。附加参考图时会以图 1（原片）+ 图 2（风格参考）两张图一起发送，并在提示词中明确要求只迁移风格、不照搬参考图人物。右上角「日志」实时显示提示词、参考图、候选、请求、重试、回退、响应耗时与保存结果；可随时停止。</p></div>
        <div class="guide-step"><span class="n">STEP 04</span><h3>点选候选，对照交付</h3><p>默认生成 2 张候选成片，在画面下方的候选条点选最满意的一张，再拖动中线对比同裁剪的原图与成片；重点看眼型、嘴角、手指与道具连接。选中的候选会同步到作品库与成片路径，并保留版本记录。</p></div>
      </section>

      <section class="guide-card guide-highp-card">
        <h2>高P 的两种方向</h2>
        <div class="guide-cols two">
          <div class="guide-rule highp-cg"><strong>${icon("sparkles")} CG 电影感（默认）</strong><p>以原片人物的脸为身份依据，只把表现方式改成写实三维 CG 动画电影剧照：整体提亮去灰、通透冷调柔光、瓷白发光肌；眼睛略微放大并加清晰双眼皮与成束睫毛，鼻梁略挺、唇形更清晰并带水光渐变；PBR 皮肤带次表面散射与细腻毛孔，发丝分束建模并带高光与透光边缘；85mm 镜头、柔和侧前主光 + 轮廓光、浅景深。严格保留脸型轮廓、五官相对位置与比例、眼眉走向、痣与特征点、发型发色，以及姿态、表情、视线、服装与背景。</p></div>
          <div class="guide-rule highp-unlimited"><strong>${icon("wand")} 无底线美颜</strong><p>摄影师明确授权的放开模式：不再保留原始脸型与身材比例，按二次元审美极致重塑小 V 脸、大眼双眼皮、挺鼻、饱满水光唇、瓷白无瑕肌、天鹅颈、细腰与修长美腿；同时守住角色发型发色、服装与道具识别度，保证手部结构与成片质量不崩坏。</p></div>
        </div>
      </section>

      <section class="guide-grid">
        <div class="guide-card">
          <h2>四套方案怎么选</h2>
          <div class="guide-preset-list">${presetRows}</div>
        </div>
        <div class="guide-card">
          <h2>接入 New API 或阿里云百炼：三步</h2>
          <ol class="guide-list">
            <li><span class="li-num">1</span><span><strong>New API：</strong>在控制台创建令牌并确认拥有图像模型权限；<strong>阿里云百炼：</strong>在百炼控制台获取同一地域、同一业务空间的 API Key（北京与新加坡的 Key 和地址不可混用）。</span></li>
            <li><span class="li-num">2</span><span>打开右上角「设置」，先选择平台：New API 填写 Base URL（例如 <span class="guide-code">https://你的-New-API-域名</span>）；百炼填写 <span class="guide-code">https://dashscope.aliyuncs.com</span> 或业务空间专属域名 <span class="guide-code">https://{WorkspaceId}.cn-beijing.maas.aliyuncs.com</span>。填写 API Key 后先点「测试连接」，主界面只显示平台已配置 / 未配置，不显示地址。</span></li>
            <li><span class="li-num">3</span><span>New API 点「拉取令牌下的模型」选择模型，协议保持「自动推荐」；百炼点「加载百炼图像模型」或直接从 qwen-image-3.0-pro / qwen-image-2.0-pro 等快捷项选择。点「保存设置」、按回车或直接关闭设置窗口都会自动保存。已保存的 API Key 不会回显，留空表示保持不变。</span></li>
          </ol>
          <div class="guide-protocol">
            <div class="protocol-line"><b>百炼 · 多模态生成</b><span><span class="guide-code">POST /api/v1/services/aigc/multimodal-generation/generation</span>：data URL 上传 JPG（≤10 MB），有参考图时在 content 中依次放入图 1 原片、图 2 参考图与中文提示词；提示词为精简中文版，<span class="guide-code">parameters.n</span> 一次请求最多 6 张候选；返回的临时图片 URL 会立即下载保存。</span></div>
            <div class="protocol-line"><b>Images API</b><span><span class="guide-code">POST /v1/images/edits</span>：multipart 上传 JPG、提示词与尺寸；带参考图时以 <span class="guide-code">image[]</span> 同时上传原片与参考图（网关不支持时自动尝试 <span class="guide-code">image + image[]</span>，再不行回退 Chat）；兼容 <span class="guide-code">data[0].b64_json</span> 与 <span class="guide-code">data[0].url</span> 返回；多候选时逐张候选请求。</span></div>
            <div class="protocol-line"><b>Chat 兼容</b><span><span class="guide-code">POST /v1/chat/completions</span>：图片以 data URL 放进 messages；有参考图时发送两个 <span class="guide-code">image_url</span>（原片在前、参考图在后）；解析 <span class="guide-code">message.images</span>、content 数组与 Markdown 图片。</span></div>
            <div class="protocol-line"><b>自动回退</b><span>只在 404 / 405 / 400 / 422 等端点或协议不匹配时切换另一协议；401 / 403 / 429 / 5xx 不会重复发起可能计费的请求。</span></div>
          </div>
        </div>
      </section>

      <section class="guide-card">
        <h2>三套保真方案的保护契约（自然 / 漫展净场 / 氛围写真）</h2>
        <p class="guide-lead">以下保护契约默认应用于自然精修、漫展净场与氛围感写真；选择高P 时，由上方对应的 CG 电影感契约或无底线美颜授权接管。</p>
        <div class="guide-cols">${rules}</div>
      </section>

      <section class="guide-grid">
        <div class="guide-card">
          <h2>隐私、日志与边界</h2>
          <p>队列、提示词、工作副本、预览与模型交互日志保存在本机应用数据目录；Windows 版把 API Key 存入 Windows 凭据管理器，Android 版保存在应用私有配置（每个平台各存一份 Key）。主界面只显示「New API / 百炼 已配置 / 未配置」，不展示你的服务地址；日志和错误提示中的 URL 与密钥会自动隐藏。</p>
          <p>右上角「日志」实时显示每次测试连接与精修的提示词摘要、候选进度、请求端点路径、协议、重试、回退、响应耗时与保存结果，可按「当前照片」筛选、复制或清空，并写入本机 <span class="guide-code">interaction.log.jsonl</span>。</p>
          <p>只有开始精修时，照片才会发送到你在设置中配置的平台服务（New API 网关或阿里云百炼），上传前已按设置压缩为长边不超过设定值的 JPG。附加的参考图会先规范为长边不超过 2048 的 JPEG 保存在应用数据目录，并在精修时作为第二张图与原片一起发送；它在提示词中被严格限定为风格参考，不参与换脸、换装或构图，但不同模型对多图指令的遵循程度不同，交付前请放大复核人物、服装与道具是否仍来自原片。费用由你的令牌、百炼账号或上游渠道按成功生成的图片张数结算；拉近人物、参考图与每增加一张候选都会增加耗时和相应费用。</p>
          <p>「检查更新」只访问公开的 GitHub Release 接口，不会发送你的 API Key 或照片；Windows 更新包会校验 GitHub 公布的 SHA-256 后静默安装并重启，Android 会下载官方 APK 并打开系统安装器（需要允许「安装未知应用」）。桌面端手动生成的配置二维码包含 API Key 明文，只用于自己信任的手机近距离扫描，用完请立即关闭，不要截图或分享；扫码导入的配置会写入手机的应用私有存储，不会上传到任何服务器。</p>
        </div>
        <div class="guide-card">
          <h2>方法论来源与快捷操作</h2>
          <p>方案卡与保护清单参考了开源项目 <span class="guide-code">natural-shaping</span>（GitHub：<span class="guide-code">yeliannaa/natural-shaping</span>）的 Cosplay 修图流程与「保留本人神态」原则，并针对自动化批量场景重新编排。</p>
          <ol class="guide-list">
            <li><span class="li-num">⌘</span><span><span class="guide-code">Ctrl + O</span> 导入原片；<span class="guide-code">←</span> / <span class="guide-code">→</span> 切换队列中的照片。</span></li>
            <li><span class="li-num">↵</span><span><span class="guide-code">Ctrl + Enter</span> 开始批量精修；<span class="guide-code">Ctrl + L</span> 打开 / 收起交互日志；<span class="guide-code">Ctrl + ,</span> 设置；<span class="guide-code">Esc</span> 关闭弹窗或日志。</span></li>
            <li><span class="li-num">✦</span><span>第一次使用新模型时，先用 1–2 张照片试跑并放大复核，再处理整场漫展的返图。</span></li>
          </ol>
        </div>
      </section>
    </div>`;
    state.guideRendered = true;
  }

  /* ------------------------------------------------------------------ */
  /* Global events & init                                                */
  /* ------------------------------------------------------------------ */

  function setupDragDrop() {
    if (IS_MOCK) return;
    const webview = window.__TAURI__ && window.__TAURI__.webview;
    try {
      const current = webview && typeof webview.getCurrentWebview === "function" ? webview.getCurrentWebview() : null;
      if (!current || typeof current.onDragDropEvent !== "function") return;
      current.onDragDropEvent((event) => {
        const payload = (event && event.payload) || {};
        const overlay = $("#dropOverlay");
        if (payload.type === "enter" || payload.type === "over") {
          overlay?.classList.add("show");
          return;
        }
        overlay?.classList.remove("show");
        if (payload.type === "drop") {
          const paths = Array.isArray(payload.paths) ? payload.paths : [];
          if (paths.length && !state.batch.running) importPaths(paths);
        }
      });
    } catch (error) {
      console.warn("CosRelight: drag & drop unavailable", error);
    }
  }

  async function setupLogStream() {
    if (IS_MOCK) {
      if (window.__cosrelightMock) window.__cosrelightMock.onLog = pushLogEntry;
      return;
    }
    const events = window.__TAURI__ && window.__TAURI__.event;
    if (events && typeof events.listen === "function") {
      try {
        await events.listen("cosrelight-log", (event) => {
          if (event && event.payload) pushLogEntry(event.payload);
        });
      } catch (error) {
        console.warn("CosRelight: log stream unavailable", error);
      }
    }
  }

  function bindStatic() {
    $$(".rail-item[data-nav]").forEach((btn) => {
      btn.addEventListener("click", () => setNav(btn.dataset.nav));
    });
    $("#railSettingsBtn")?.addEventListener("click", () => {
      // On phones this button is the bottom-nav "设置" tab: tapping it while
      // settings are open closes the dialog and returns to the previous page.
      if (modalKind === "settings") {
        if (settingsDirty) {
          void handleSaveSettings({ forceClose: true });
        } else {
          closeModal();
        }
        return;
      }
      if (modalKind) closeModal();
      openSettings("connection");
    });
    $("#settingsBtn")?.addEventListener("click", () => openSettings("connection"));
    $("#gatewayPill")?.addEventListener("click", () => openSettings("connection"));
    $("#updateBtn")?.addEventListener("click", () => {
      if (state.update.info && state.update.info.hasUpdate && !state.update.error) {
        openUpdateModal();
      } else {
        void checkForUpdates(true);
      }
    });
    $("#logsBtn")?.addEventListener("click", toggleLogDrawer);
    $("#outputBtn")?.addEventListener("click", openOutputDir);
    bindLogDrawer();

    let resizeRaf = 0;
    window.addEventListener("resize", () => {
      window.cancelAnimationFrame(resizeRaf);
      resizeRaf = window.requestAnimationFrame(fitCompareFrame);
    });

    window.addEventListener("popstate", handleAppPopState);

    window.addEventListener("dragover", (event) => event.preventDefault());
    window.addEventListener("drop", (event) => event.preventDefault());

    document.addEventListener("keydown", (event) => {
      const mod = event.ctrlKey || event.metaKey;
      const key = String(event.key || "").toLowerCase();
      const active = document.activeElement;
      const tag = active ? active.tagName : "";
      const typing = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";

      if (event.key === "Escape") {
        if (modalKind === "settings") {
          event.preventDefault();
          requestCloseSettings();
        } else if (modalKind === "update" && state.update.installing) {
          event.preventDefault();
        } else if (modalKind) {
          closeModal();
          event.preventDefault();
        } else if (state.logDrawerOpen) {
          openLogDrawer(false);
          event.preventDefault();
        }
        return;
      }
      if (mod && key === "l") {
        event.preventDefault();
        toggleLogDrawer();
        return;
      }
      if (mod && key === "o") {
        event.preventDefault();
        if (!modalKind && !state.batch.running) handleImport();
        return;
      }
      if (mod && event.key === ",") {
        event.preventDefault();
        if (!modalKind) openSettings("connection");
        return;
      }
      if (mod && event.key === "Enter" && !typing && !modalKind) {
        event.preventDefault();
        if (state.nav !== "studio") setNav("studio");
        if (!state.batch.running) runBatch(false);
        return;
      }
      if (!typing && !modalKind && state.nav === "studio" && (event.key === "ArrowLeft" || event.key === "ArrowRight")) {
        event.preventDefault();
        stepPhoto(event.key === "ArrowLeft" ? -1 : 1);
      }
    });
  }

  function hideBoot() {
    const boot = $("#boot");
    if (boot) boot.classList.add("hidden");
  }

  function showFatal(error) {
    const boot = $("#boot");
    if (!boot) return;
    boot.classList.remove("hidden");
    boot.classList.add("fatal");
    const sub = $("#bootSub");
    if (sub) sub.textContent = `启动失败：${normalizeError(error)}\n请关闭应用后重试；如果问题持续存在，请检查应用数据目录的读写权限。`;
  }

  async function init() {
    bindStatic();
    if (!invoke) {
      showFatal("未能连接到 CosRelight 后端（Tauri 运行时不可用）。");
      return;
    }
    try {
      const data = await invoke("get_bootstrap");
      state.version = (data && data.version) || "0.4.0";
      state.platform = (data && data.platform) || "windows";
      document.body.classList.toggle("platform-android", state.platform === "android");
      state.settings = (data && data.settings) || null;
      state.presets = (data && Array.isArray(data.presets) && data.presets) || [];
      state.photos = ((data && Array.isArray(data.library) && data.library) || []).map((p) => ({
        ...p,
        presetId: p.presetId || "natural",
        customPrompt: p.customPrompt || "",
        aspect: p.aspect || "original",
        cropFocus: p.cropFocus || "center",
        highpVariant: p.highpVariant === "unlimited" ? "unlimited" : "cg",
        zoomSubject: !!p.zoomSubject,
        outputCount: clampOutputCount(p.outputCount),
        referencePath: p.referencePath || null,
        referenceName: p.referenceName || "",
        referenceWidth: Number(p.referenceWidth) || 0,
        referenceHeight: Number(p.referenceHeight) || 0,
        referenceThumb: p.referenceThumb || null,
        candidates: Array.isArray(p.candidates) ? p.candidates : [],
        selectedCandidate: Math.max(0, Number(p.selectedCandidate) || 0),
        status: p.status || "pending",
        error: p.error || null,
      }));
      state.logs = (data && Array.isArray(data.logs) ? data.logs : []).filter((entry) => entry && typeof entry.message === "string");
      state.unreadLogs = 0;
      state.guideRendered = false;
      await setupLogStream();
      setupUpdateListener();

      renderTopbar();
      updateNavBadges();
      renderQueue();
      renderInspector();
      if (state.logDrawerOpen) renderLogList(true);

      if (state.photos.length) {
        await selectPhoto(state.photos[0].id);
      } else {
        renderAll();
      }
      hideBoot();
      setupDragDrop();
      // Auto-check GitHub releases after startup (non-blocking, silent on failure).
      window.setTimeout(() => {
        if (!state.update.checked && !state.update.checking && !state.update.installing && !state.batch.running) {
          void checkForUpdates(false);
        }
      }, 1800);
    } catch (error) {
      showFatal(error);
    }
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init);
  else init();
})();
