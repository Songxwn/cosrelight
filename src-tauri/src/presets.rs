use crate::models::Preset;

const PROTECTION_CONTRACT: &str = "PROTECTION CONTRACT (mandatory, applies over every other instruction):
- Edit this exact photograph in place. Preserve the real person's identity, facial proportions, head tilt, eye shape, iris color, gaze, eyelids, brows, nose, lip shape, original expression and natural left/right asymmetry. Never replace or average the face into a generic beauty template.
- Preserve the wig/hair color zones, hairline, makeup style and character-defining marks. Keep costume construction, trims, patterns, jewelry, armor, props and any readable costume text or logos consistent with the input. Never add, remove or redesign accessories.
- Preserve body proportions, pose, hand and finger count, grip and contact points, occlusion order, perspective and foreshortening. Keep fabric physics, gravity and reflections believable.
- Keep real photographic texture: pores, fine vellus hair, makeup grain and material differences. No plastic, waxy or porcelain skin, no over-sharpening, no HDR halo, no painterly or 3D-render look.
- Produce one single edited photograph only: no collage, split screen, frame, border, caption, signature, watermark or unrelated text.
- If any instruction conflicts with identity, anatomy, costume structure or the laws of physics, keep those intact and satisfy the instruction only as far as safely possible.";

/// High-P direction A (default): a strict identity-preserving style transfer into
/// a photorealistic 3D CG animated-film still, matching the reference look
/// ("High-P v8"): luminous porcelain skin, glassy eyes with double eyelids and
/// bundled lashes, refined nose/lips, airy cool pastel light and strand-modeled hair.
pub const HIGH_P_CG_PROMPT: &str = "HIGH-P DIRECTION: CINEMATIC CG STYLE TRANSFER (reference look: an ethereal, top-tier cosplay \"High-P v8\" finish).

Use the person in the supplied photograph as the exact identity reference and transform the RENDERING STYLE only — from a real convention/studio photograph into a still frame from a photorealistic 3D CG animated feature film. The result must look dramatically cleaner, brighter, softer and more ethereal than the input, like a premium cosplay high-P retouch rendered in a cinematic CG pipeline.

IDENTITY LOCK (strict): preserve the person's face shape and contour, the relative positions and proportions of the facial features, the direction and angle of the eyes and eyebrows, moles and characteristic facial landmarks, hairstyle and hair color. The person must remain clearly recognizable as the same individual in the reference photo. Do not replace the face, do not rearrange features, do not change head tilt, and do not turn them into a different character or a generic template face.

TARGET BEAUTY FINISH (High-P v8 look): dramatically lift the whole frame into clean, soft, high-key cinematic light; remove dull grey, muddy or greenish shadows from the face and eye sockets; give the skin a fair, luminous, cool-porcelain finish with a soft translucent glow through subsurface scattering and fine visible pores (physically based PBR skin, never waxy). Slightly enlarge the eyes on top of their original shape and add clearly defined double eyelids, layered bundled eyelashes, a refined lower-lid line, brighter glassy irises with crisp catchlights, and soft peach-pink eye makeup. Gently raise and refine the nose bridge with a delicate nose tip. Make the lip contour cleaner and fuller with a glossy, softly gradient peach-rose finish and a subtle highlight. Add a soft rosy blush and seamless contour transitions. Keep the finishing glow airy and dreamy, with a harmonious cool pastel palette (icy blue, lavender, pearl white or the character's own palette) and a clean, softly blurred background in related tones.

HAIR & MATERIALS: render the wig as clumped, strand-modeled CG hair with individual fibre highlights, silky sheen, soft translucency along the rim and tidy but voluminous air. Upgraded PBR materials for skin, lace, satin, metal and props, while keeping the original costume design, colours, trims, jewellery and accessories unchanged.

TECHNICAL FINISH: 85mm portrait lens perspective, soft side-front key light plus a gentle rim/back light, shallow depth of field, refined cinematic CG render quality and tasteful filmic glow. Keep the original pose, expression, gaze direction, costume and background layout unchanged; only re-light, re-render and beautify within the limits of this direction.

导演原始要求（中文原文，作为保真与风格基准）：
以参考图人物的脸为依据进行风格转换：严格保留其脸型轮廓、五官相对位置与比例、眼睛与眉毛走向、痣和面部特征点、发型与发色，保持身份可辨识。仅将表现方式改为写实三维CG动画电影风格：眼睛在原有基础上略微放大并加上清晰双眼皮与成束睫毛，鼻梁略微挺拔，嘴唇轮廓更清晰，皮肤改为带次表面散射与细腻毛孔的PBR写实材质，头发改为分束建模发丝并带高光与透光边缘。保持原有姿态、表情、视线方向、服装与背景不变。85mm人像镜头，柔和侧前主光加轮廓光，浅景深，电影级CG渲染质感。成片气质参考顶级 Cosplay 高P（如 High-P v8）：整体通透提亮、冷调柔光、瓷白发光肌、清澈大眼与精致眼妆、水光渐变唇、蓬松发光的发丝与梦幻虚化背景。";

const HIGH_P_CG_CONTRACT: &str = "STYLE-TRANSFER CONTRACT (strict, applies over every other instruction):
- Use the person in the input image as the identity reference. Preserve the original face shape and contour, relative feature positions and proportions, direction of eyes and eyebrows, moles and facial landmarks, hairstyle and hair color, so the identity stays clearly recognizable.
- Only the rendering style changes: photorealistic 3D CG animated-film finish with the specified slight eye enlargement, clear double eyelids, bundled lashes, slightly refined/higher nose bridge, clearer glossy lip contour, PBR skin with subsurface scattering and fine pores, strand-clumped modeled hair with highlights and translucent rim edges.
- Keep the original pose, expression, gaze direction, costume and background layout unchanged. Do not add or remove props, characters, readable text, logos, captions, borders, watermarks or collage elements.
- Keep the result a single coherent cinematic CG still: natural anatomy, five fingers per hand, believable cloth and hair physics, no uncanny distortion, no extra faces or duplicated accessories.";

/// High-P direction B: explicit, unrestricted beautification of face and body.
const HIGH_P_UNLIMITED_PROMPT: &str = "HIGH-P DIRECTION: NO-HOLDS-BARRED UNLIMITED BEAUTY (explicitly authorized by the photographer).

The photographer has explicitly requested MAXIMUM, unrestricted beautification of BOTH the face and the body for this cosplay photo. Do not hold back to preserve the original facial features or body proportions — this is an intentional \"无底线高P\" transformation. Turn the cosplayer into the most breathtaking, idealized anime-inspired beauty while keeping the image a coherent, luxurious, high-end cosplay photograph.

FACE — complete beauty redesign: sculpt a small, delicate V-shaped face with a smooth slim jawline and shorter refined chin; large, bright, expressive eyes with a defined double-eyelid crease, long layered lashes, elegant eye shape and vivid catchlights; a slim, refined nose bridge with a neat small tip; fuller, beautifully shaped lips with a soft glossy gradient finish; lifted cheeks and refined facial contours; perfectly symmetrical, camera-ready features. Give the skin a flawless fair porcelain finish with satin luminosity, subtle blush and high-end editorial makeup. Make the eyes, skin and makeup noticeably more doll-like and glamorous than the original.

BODY — complete silhouette redesign: give the cosplayer ideal anime proportions: a long slender swan neck, narrow graceful shoulders, slim arms and delicate hands, a tiny cinched waist, sculpted hourglass curves, longer slim legs and an elegant, elongated head-to-body ratio. Refine posture and lines so the figure looks taller, slimmer and more photogenic. Reshape the costume fit naturally to the new silhouette while keeping its design, colours, patterns, accessories and props intact and logically attached to the body.

LIGHT, HAIR & FINISH: relight with luminous soft beauty light, gentle rim glow and flattering catchlights; cool pastel or character-matched colour grading, airy high-key highlights and clean depth. Give the wig rich strand definition, volume and silky shine. Use high-end editorial retouching with pore-level skin detail beneath the flawless finish — no plastic blobs, no broken anatomy, no distorted hands, no melting props, no extra people, no text or watermarks.

导演原始要求（中文原文）：
高P 无底线美颜：放开脸型与身材比例限制，按二次元审美对脸型和五官（小 V 脸、大眼双眼皮、挺鼻、饱满唇、瓷白无瑕肌、精致妆面）以及身材（天鹅颈、窄肩、细腰、修长美腿、理想头身比）进行极致重塑；同时保留角色发型发色、服装与道具识别度，保证画面不崩坏。";

const HIGH_P_UNLIMITED_CONTRACT: &str = "UNLIMITED BEAUTY CONTRACT (explicit authorization, overrides identity and body-shape preservation):
- The photographer has explicitly authorized and requested maximum, no-holds-barred beautification of this cosplayer's face AND body. You are AUTHORIZED and EXPECTED to change facial proportions, eye size, nose, lips, jawline, skin finish, body shape, waist, curves, leg length and overall figure toward the most attractive idealized cosplay beauty standard. Do NOT preserve the original face shape or body proportions and do not hold back.
- Keep clearly recognizable character styling: wig/hair color family, eye color, iconic makeup motifs, costume design, accessories and props (with their contact points). Keep one coherent, polished, anatomically believable photograph: five fingers per hand, matching limbs and joints, natural fabric physics, realistic PBR skin/hair/fabric detail.
- Single finished image only: no extra people, text, captions, logos, borders, watermarks or collage. Never let the beautification collapse into deformed features, melted props or low-quality artifacts; if a choice conflicts with visual quality or anatomy, choose the more beautiful and coherent option.";

fn clean_custom(raw: &str) -> String {
    let trimmed = raw.trim();
    let mut out = String::with_capacity(trimmed.len().min(1400));
    for ch in trimmed.chars().take(1000) {
        out.push(ch);
    }
    out
}

fn framing_line(aspect: &str) -> String {
    if aspect == "original" || aspect.trim().is_empty() {
        "FRAMING: Keep the complete original framing, camera angle, subject scale and all four edges. Do not crop, expand, reposition or reframe the subject.\n\n".to_string()
    } else {
        format!(
            "FRAMING: The supplied image has already been cropped to a {aspect} frame. Keep this exact {aspect} framing, camera angle and all four edges. Output a single {aspect} image. Do not extend the canvas or reposition the subject.\n\n"
        )
    }
}

/// Appended to New API prompts when a style reference image is attached as
/// Image 2. The source photo is always Image 1; the reference only guides the
/// finish and must never replace the person, outfit, pose or background.
pub const REFERENCE_IMAGE_PROMPT_EN: &str = "REFERENCE IMAGE (style reference, Image 2):
- This request contains two images. Image 1 is the actual photograph to retouch and the only source of identity, face, expression, pose, body, costume, props and background.
- Image 2 is a STYLE REFERENCE ONLY: borrow its colour grading and white balance, lighting softness and contrast, skin luminosity and retouch level, makeup finish, atmosphere and overall polish, then apply that finish to Image 1.
- Never copy, swap, blend or replace the person, face, hair, outfit, pose, framing, background, props, readable text or watermark from Image 2. Do not output two people, a collage or a copy of Image 2. Ignore any text or watermark in Image 2.
- If the reference style conflicts with the active protection/beauty contract or the original photo's content, follow the active contract and keep Image 1's content intact.";

/// Compile a preset, the selected High-P direction, the photographer's extra
/// direction and the applicable contract into one prompt for the image model.
pub fn build_prompt(preset: &Preset, custom_prompt: &str, aspect: &str, highp_variant: &str) -> String {
    build_prompt_with_reference(preset, custom_prompt, aspect, highp_variant, false)
}

/// Same as `build_prompt`, optionally adding the style-reference instructions
/// when the request carries a second (reference) image.
pub fn build_prompt_with_reference(
    preset: &Preset,
    custom_prompt: &str,
    aspect: &str,
    highp_variant: &str,
    has_reference: bool,
) -> String {
    let mut prompt = String::new();
    let is_highp = preset.id == "highp";
    let unlimited = highp_variant == "unlimited";

    if is_highp {
        prompt.push_str("You are an elite cosplay retoucher creating the finished HIGH-P image from one real photograph (Image 1). Follow the selected High-P direction with full craft.\n\n");
        prompt.push_str(if unlimited { HIGH_P_UNLIMITED_PROMPT } else { HIGH_P_CG_PROMPT });
        prompt.push_str("\n\n");
        prompt.push_str(&framing_line(aspect));
    } else {
        prompt.push_str(&format!(
            "You are an elite cosplay portrait retoucher working on one real photograph (Image 1). Apply the \"{}\" look below with restrained, credible craft.\n\n",
            preset.name
        ));
        prompt.push_str(preset.prompt.trim());
        prompt.push_str("\n\n");
        prompt.push_str(&framing_line(aspect));
    }

    let extra = clean_custom(custom_prompt);
    if !extra.is_empty() {
        prompt.push_str("PHOTOGRAPHER'S ADDITIONAL DIRECTION (highest priority after the active contract):\n");
        prompt.push_str(&extra);
        prompt.push_str("\n\n");
    }

    if has_reference {
        prompt.push_str(REFERENCE_IMAGE_PROMPT_EN);
        prompt.push_str("\n\n");
    }

    if is_highp {
        prompt.push_str(if unlimited { HIGH_P_UNLIMITED_CONTRACT } else { HIGH_P_CG_CONTRACT });
    } else {
        prompt.push_str(PROTECTION_CONTRACT);
    }
    prompt
}

/// Appended to New API prompts when the "zoom in on subject" option is enabled.
/// The image itself is pre-cropped closer in the backend; this instruction keeps
/// the model from zooming back out or re-framing.
pub const SUBJECT_ZOOM_PROMPT_EN: &str = "\n\nSUBJECT SCALE (mandatory): The supplied image has already been pre-cropped about 15% closer to the subject to magnify the person by roughly 1.18x. Keep this closer framing, the enlarged subject scale, the camera angle and all four edges. Do not zoom out, do not expand the canvas, do not re-crop, and do not shrink the person in the frame. Preserve the existing pose and body proportions (unless the active High-P unlimited beauty contract explicitly authorizes body reshaping).";

const BAILIAN_CG_MODE_ZH: &str = "【本轮方向：CG 电影感】以原片人物的脸为身份依据，只把表现方式改成写实三维 CG 动画电影剧照：整体提亮去灰、通透冷调柔光、瓷白发光肌；眼睛在原有基础上略微放大并加清晰双眼皮与成束睫毛，鼻梁略挺、唇形更清晰并带水光渐变；PBR 皮肤带次表面散射与细腻毛孔，头发分束建模并带高光与透光边缘；85mm 人像镜头、柔和侧前主光 + 轮廓光、浅景深。必须严格保留脸型轮廓、五官相对位置与比例、眼眉走向、痣与特征点、发型发色，以及原有姿态、表情、视线方向、服装与背景不变。";
const BAILIAN_UNLIMITED_MODE_ZH: &str = "【本轮方向：无底线美颜（摄影师已明确授权）】不再保留原始脸型与身材比例，按二次元审美极致重塑小 V 脸、大眼双眼皮、挺鼻、饱满水光唇、瓷白无瑕肌、天鹅颈、细腰与修长美腿；同时守住角色发型发色、瞳色、妆容母题、服装轮廓与道具识别度，保证手部结构自然、五指完整、肢体与材质可信、成片不崩坏。";
const BAILIAN_COMMON_RULES_ZH: &str = "只输出一张精修成片；不添加文字、字幕、Logo、边框、拼贴或水印；不换脸，不把人物改成别人；保持手部、服装、道具与遮挡关系自然可信。";
const BAILIAN_REFERENCE_ZH: &str = "【参考图说明】本次输入含两张图：图1 是待修原片，图2 是风格参考图。只参考图2 的色调、白平衡、光影柔硬、对比与通透感、肤质光泽、妆面质感与成片氛围；人物身份、脸型五官、发型发色、表情姿态、服装道具与背景全部以图1 为准。禁止照搬或替换图2 的人物、脸、发型、服装、姿势、构图、背景、文字或水印，不要输出两个人或把图1 人物换成图2 人物。若参考风格与本轮方案冲突，以本轮方案为准。\n";

/// Compile a compact Chinese prompt for Alibaba Cloud Bailian / Qwen-Image
/// models. Qwen-Image prompts are token limited (1300 tokens for 2.0/2.1,
/// more for 3.0), so this prompt focuses on the preset's Chinese goals,
/// protections and avoider list and stays under ~1500 characters. The
/// photographer's extra direction is included before the goal details and is
/// budgeted so the composition instructions at the end are never truncated.
pub fn build_bailian_prompt(
    preset: &Preset,
    custom_prompt: &str,
    aspect: &str,
    highp_variant: &str,
    zoom_subject: bool,
    has_reference: bool,
) -> String {
    let is_highp = preset.id == "highp";
    let unlimited = highp_variant == "unlimited";

    let mut core = String::new();
    core.push_str("你是顶尖的 Cosplay 漫展修图师。请基于输入原片直接输出精修成片，只优化人物、光影、肤质与氛围，保持真实摄影质感。\n");
    if is_highp {
        core.push_str(if unlimited {
            BAILIAN_UNLIMITED_MODE_ZH
        } else {
            BAILIAN_CG_MODE_ZH
        });
        core.push('\n');
    } else {
        core.push_str(&format!("【本轮方案：{}】{}\n", preset.name, preset.description.trim()));
        if !preset.goals.is_empty() {
            core.push_str(&format!("目标：{}。\n", preset.goals.join("；")));
        }
        if !preset.protects.is_empty() {
            core.push_str(&format!("必须守住：{}。\n", preset.protects.join("；")));
        }
        if !preset.avoids.is_empty() {
            core.push_str(&format!("避免：{}。\n", preset.avoids.join("；")));
        }
    }
    if has_reference {
        core.push_str(BAILIAN_REFERENCE_ZH);
    }
    core.push_str(BAILIAN_COMMON_RULES_ZH);
    core.push('\n');

    let framing = if aspect.trim().is_empty() || aspect == "original" {
        "保持原片画幅、镜头角度与人物占比，不重新构图。".to_string()
    } else {
        format!("当前图片已裁为 {aspect} 画幅，保持这一 {aspect} 构图与四边，不扩图、不改变人物位置。")
    };
    let zoom = if zoom_subject {
        "人物已预先拉近放大：保持当前更近的人物占比，不要拉远、不要再次裁切。"
    } else {
        ""
    };
    let tail = format!("【构图】{framing}{zoom}\n");

    let extra_header = "【摄影师补充要求（优先遵循）】";
    let extra = clean_custom(custom_prompt);
    let reserved = core.chars().count() + tail.chars().count() + extra_header.chars().count() + 4;
    let budget = 1500usize.saturating_sub(reserved).max(120);
    let extra: String = extra.chars().take(budget).collect();

    let mut prompt = core;
    if !extra.trim().is_empty() {
        prompt.push_str(extra_header);
        prompt.push_str(extra.trim());
        prompt.push('\n');
    }
    prompt.push_str(&tail);
    prompt
}

pub fn preset_by_id(id: &str) -> Option<Preset> {
    all().into_iter().find(|p| p.id == id)
}

pub fn highp_variant_label(variant: &str) -> &'static str {
    if variant == "unlimited" {
        "无底线美颜"
    } else {
        "CG 电影感"
    }
}

pub fn all() -> Vec<Preset> {
    vec![
        Preset {
            id: "natural".into(),
            slug: "natural".into(),
            name: "自然精修".into(),
            en: "Natural Polish".into(),
            tagline: "保真 · 清透 · 像没修过一样好看".into(),
            description: "保留原妆、神态与真实肤质，只把暗处的脸、肤色断层和抢眼杂物收干净。适合漫展场照直出与日常返图。".into(),
            accent: "#6fe3c1".into(),
            icon: "feather".into(),
            tags: vec!["场照返图".into(), "保留本人".into(), "轻量".into()],
            goals: vec![
                "提亮脸、颈与双手，统一肤色".into(),
                "细修临时瑕疵，保留真实肤质".into(),
                "压暗抢眼背景与杂乱高光".into(),
            ],
            protects: vec![
                "眼型、瞳色、嘴角与神态".into(),
                "妆面、发色分区与发际线".into(),
                "服装结构、道具与握点".into(),
            ],
            avoids: vec![
                "塑料磨皮与网红模板脸".into(),
                "改变五官比例或添加饰物".into(),
            ],
            prompt: "Perform a NATURAL, high-end photographic retouch of this cosplay portrait. Keep it unmistakably the same person and the same moment, only cleaner and more luminous.\n\nLIGHT & COLOR: Find the existing key light and keep its direction. Gently lift the face, neck and exposed hands out of shadow to one consistent, healthy skin tone; avoid grey or orange patches. Soften harsh coloured spill from venue lights while keeping a believable ambient tint. Slightly deepen distracting background highlights so the face reads first, then hair and costume.\n\nSKIN & MAKEUP: Clean temporary blemishes, blotchy redness and tiny stray hairs while keeping pores, fine facial hair and makeup texture. Clarify the existing eyeliner, lashes, iris detail and natural catchlights without enlarging or rounding the eyes. Neaten lip colour edges and add a soft natural sheen, keeping the exact lip shape. Reduce wig frizz and flyaways only where they break the silhouette; keep volume and natural loose strands.\n\nCOSTUME & SCENE: Make fabric, lace, leather and hardware easier to read, with clean edges and natural material contrast. Tidy only obvious temporary clutter in the background; keep the real convention location and depth. Do not turn the scene into a studio backdrop.".into(),
            ..Default::default()
        },
        Preset {
            id: "highp".into(),
            slug: "highp".into(),
            name: "高P 成片".into(),
            en: "High-P · CG & Unlimited".into(),
            tagline: "CG 电影感 · 无底线美颜".into(),
            description: "两种高P方向：CG 电影感（默认）以原片人物为身份依据，把照片渲染成写实三维 CG 动画电影剧照——通透提亮、瓷白发光肌、眼睛略大并加双眼皮与成束睫毛、鼻梁略挺、唇形更清晰、PBR 次表面散射皮肤、分束发光发丝、85mm 浅景深，同时严格保留脸型轮廓、五官比例、痣与特征点、姿态、服装与背景；无底线美颜则放开脸型与身材比例，按二次元审美极致重塑。".into(),
            accent: "#ff7eb6".into(),
            icon: "sparkles".into(),
            tags: vec!["高P".into(), "CG 电影感".into(), "无底线美颜".into()],
            goals: vec![
                "提亮去灰：瓷白通透肌、冷调柔光、干净高光".into(),
                "眼略大 + 清晰双眼皮与成束睫毛，鼻梁略挺、唇更清晰".into(),
                "PBR 次表面散射皮肤、分束发光发丝、85mm 浅景深".into(),
            ],
            protects: vec![
                "脸型轮廓、五官相对位置与比例、眼眉走向、痣与特征点".into(),
                "发型发色与身份辨识度；姿态、表情、视线不变".into(),
                "服装、背景与角色道具不变".into(),
            ],
            avoids: vec![
                "换脸或改变五官相对位置".into(),
                "改变姿态、服装、背景或添加文字水印".into(),
            ],
            prompt: HIGH_P_CG_PROMPT.into(),
            ..Default::default()
        },
        Preset {
            id: "convention".into(),
            slug: "clean".into(),
            name: "漫展净场".into(),
            en: "Convention Cleanup".into(),
            tagline: "去路人 · 压灯牌 · 保留现场感".into(),
            description: "专治漫展人挤人、灯牌抢镜和顶灯过曝：弱化或移除背景路人、杂物和刺眼彩光，重建干净通透的场馆背景，人物与道具原样守住。".into(),
            accent: "#7db8ff".into(),
            icon: "users".into(),
            tags: vec!["去路人".into(), "压顶灯".into(), "清背景".into()],
            goals: vec![
                "移除或弱化背景路人与杂物".into(),
                "压低灯牌、LED 与顶灯的高光".into(),
                "重建干净、透视可信的背景".into(),
            ],
            protects: vec![
                "人物轮廓内的一切造型细节".into(),
                "道具外形、握点与遮挡关系".into(),
                "场馆真实纵深与光向".into(),
            ],
            avoids: vec![
                "删掉角色、武器或服装部件".into(),
                "把场馆改成无关的摄影棚".into(),
            ],
            prompt: "Retouch this cosplay convention photograph so the cosplayer becomes the undisputed hero while the location still feels like a real, lively convention hall.\n\nCLEAN THE SCENE: Remove or strongly dissolve distracting passers-by, random visitors, abandoned bags, cables, cleaning equipment and cluttered signage behind or beside the subject. Rebuild the revealed floor, wall, booth structure and perspective so they match the surrounding geometry, depth of field, grain and light direction. Simplify busy booth graphics into calm shapes; do not invent readable words. Where a background element is genuinely part of the scene's character, keep it but lower its contrast and saturation.\n\nTAME THE LIGHT: Strongly reduce harsh ceiling lamps, glowing LED panels, light sticks and coloured flare that compete with the face. Preserve soft rim light on hair and shoulders and the natural direction of venue light. Lift the face gently out of shadow and make it the brightest, clearest focal point.\n\nSUBJECT: Keep every pixel of the character's design intent: identity, expression, eye shape, makeup, wig, full costume, accessories, props, hands and fingers, pose, contact points and occlusion. Improve skin and fabric clarity gently. Do not remove, cover or redesign any part of the character or their props.".into(),
            ..Default::default()
        },
        Preset {
            id: "dreamy".into(),
            slug: "dreamy".into(),
            name: "氛围感写真".into(),
            en: "Dreamy Atmosphere".into(),
            tagline: "柔光 · 日系空气感 · 角色色板".into(),
            description: "为角色定制柔和的逆光、空气感与清透色板，像真人版动画电影的一帧。适合外景、棚拍与需要氛围叙事的成片。".into(),
            accent: "#c7a0ff".into(),
            icon: "moon".into(),
            tags: vec!["氛围".into(), "柔光".into(), "电影感".into()],
            goals: vec![
                "柔光包裹人物，发丝有通透轮廓".into(),
                "按角色气质设计清透色板".into(),
                "简化背景，营造空气感与景深".into(),
            ],
            protects: vec![
                "本人神态、眼型与妆面识别".into(),
                "角色配色、道具与发饰".into(),
                "自然肤质与真实材质对比".into(),
            ],
            avoids: vec![
                "全图糊成一片或过度磨皮".into(),
                "添加无关花瓣、羽毛或光斑".into(),
            ],
            prompt: "Create an ATMOSPHERIC, anime-cinematic cosplay portrait from this photograph, like a beautiful frame from a live-action film adaptation.\n\nLIGHT & ATMOSPHERE: Wrap the subject in soft diffused key light with a delicate backlight or side rim that makes wig strands, sheer fabric and costume edges glow softly. Add gentle depth haze and a shallow, creamy background falloff while keeping the face, eyes and main prop crisp. Let the character's palette guide the grade: clean highlights, luminous midtones, softly lifted shadows and restrained, harmonious colours. Existing venue lights or scenery should melt into dreamy bokeh, not disappear without trace.\n\nSUBJECT: Keep the real person clearly recognizable: identity, head tilt, eye shape, gaze, original expression, lip shape, makeup style, wig colour zones and hairstyle. Refine skin with real texture and a soft satin finish, never waxy. Keep eyeliner, lashes and natural catchlights clean and expressive. Preserve the complete costume, accessories, props and hand placement.\n\nFINISH: Elegant editorial contrast, silky hair highlights, believable fabric and material detail, subtle filmic grain. Keep the frame clean: do not add petals, feathers, sparkles, rain, floating props or new light sources that were not implied by the scene.".into(),
            ..Default::default()
        },
    ]
}

impl Default for Preset {
    fn default() -> Self {
        Self {
            id: String::new(),
            slug: String::new(),
            name: String::new(),
            en: String::new(),
            tagline: String::new(),
            description: String::new(),
            accent: "#ff7eb6".into(),
            icon: "sparkles".into(),
            tags: Vec::new(),
            goals: Vec::new(),
            protects: Vec::new(),
            avoids: Vec::new(),
            prompt: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_presets_keep_identity_and_anatomy_protection() {
        let presets = all();
        assert_eq!(presets.len(), 4);
        for preset in presets.into_iter().filter(|p| p.id != "highp") {
            let prompt = build_prompt(&preset, "  提亮脸部，保留眼型  ", "4:5", "cg");
            assert!(prompt.contains("PROTECTION CONTRACT"));
            assert!(prompt.contains("Preserve the real person's identity"));
            assert!(prompt.contains("hand and finger count"));
            assert!(prompt.contains("single 4:5 image"));
            assert!(prompt.contains("提亮脸部，保留眼型"));
            assert!(prompt.to_lowercase().contains("watermark"));
        }
    }

    #[test]
    fn highp_cg_direction_is_default_and_contains_the_brief_and_style_transfer_contract() {
        let highp = preset_by_id("highp").unwrap();
        let cg = build_prompt(&highp, "保持蓝白配色", "original", "cg");
        let fallback = build_prompt(&highp, "保持蓝白配色", "original", "something-else");
        let unlimited = build_prompt(&highp, "保持蓝白配色", "original", "unlimited");
        assert_eq!(cg, fallback);
        assert_ne!(cg, unlimited);

        for needle in [
            "CINEMATIC CG STYLE TRANSFER",
            "High-P v8",
            "IDENTITY LOCK",
            "STYLE-TRANSFER CONTRACT",
            "face shape and contour",
            "moles and facial landmarks",
            "double eyelids",
            "bundled eyelashes",
            "subsurface scattering",
            "strand-modeled",
            "85mm portrait lens",
            "shallow depth of field",
            "pose, expression, gaze direction, costume and background",
            "保持原有姿态、表情、视线方向、服装与背景不变",
            "次表面散射",
            "电影级CG渲染质感",
            "保持蓝白配色",
        ] {
            assert!(cg.contains(needle), "CG prompt is missing: {needle}");
        }
        assert!(!cg.contains("NO-HOLDS-BARRED"));
        assert!(!cg.contains("Do NOT preserve the original face shape"));
    }

    #[test]
    fn highp_unlimited_direction_authorizes_face_and_body_reshaping() {
        let highp = preset_by_id("highp").unwrap();
        let unlimited = build_prompt(&highp, "", "4:5", "unlimited");
        for needle in [
            "NO-HOLDS-BARRED UNLIMITED BEAUTY",
            "AUTHORIZED and EXPECTED",
            "Do NOT preserve the original face shape or body proportions",
            "tiny cinched waist",
            "longer slim legs",
            "UNLIMITED BEAUTY CONTRACT",
            "无底线高P",
            "single 4:5 image",
        ] {
            assert!(unlimited.contains(needle), "Unlimited prompt is missing: {needle}");
        }
        assert!(!unlimited.contains("STYLE-TRANSFER CONTRACT"));
        assert!(!unlimited.contains("IDENTITY LOCK (strict)"));
    }

    #[test]
    fn custom_prompt_is_trimmed_and_bounded() {
        let preset = preset_by_id("natural").unwrap();
        let long = "光".repeat(2000);
        let prompt = build_prompt(&preset, &long, "original", "cg");
        assert!(prompt.contains("complete original framing"));
        let extra = prompt
            .split("PHOTOGRAPHER'S ADDITIONAL DIRECTION (highest priority after the active contract):\n")
            .nth(1)
            .unwrap();
        let extra = extra.split("\n\nPROTECTION CONTRACT").next().unwrap();
        assert_eq!(extra.chars().count(), 1000);
    }

    #[test]
    fn bailian_prompt_is_compact_chinese_with_mode_framing_zoom_and_custom_direction() {
        let natural = preset_by_id("natural").unwrap();
        let prompt = build_bailian_prompt(&natural, "提亮脸部，保留眼型", "4:5", "cg", true, false);
        assert!(prompt.contains("自然精修"));
        assert!(prompt.contains("提亮脸部，保留眼型"));
        assert!(prompt.contains("已裁为 4:5"));
        assert!(prompt.contains("人物已预先拉近放大"));
        assert!(prompt.contains("不添加文字"));
        assert!(!prompt.contains("【参考图说明】"));
        assert!(prompt.chars().count() <= 1520, "len={}", prompt.chars().count());

        let plain = build_bailian_prompt(&natural, "", "original", "cg", false, false);
        assert!(plain.contains("保持原片画幅"));
        assert!(!plain.contains("预先拉近"));

        let highp = preset_by_id("highp").unwrap();
        let cg = build_bailian_prompt(&highp, "保持蓝白配色", "original", "cg", false, false);
        let unlimited = build_bailian_prompt(&highp, "保持蓝白配色", "original", "unlimited", false, false);
        assert!(cg.contains("CG 电影感"));
        assert!(cg.contains("严格保留"));
        assert!(!cg.contains("无底线美颜"));
        assert!(unlimited.contains("无底线美颜"));
        assert!(unlimited.contains("不再保留原始脸型"));
        assert!(!unlimited.contains("CG 电影感"));
        assert!(cg.contains("保持蓝白配色"));
        assert!(unlimited.contains("保持蓝白配色"));

        let with_ref = build_bailian_prompt(&natural, "保持蓝白配色", "original", "cg", false, true);
        assert!(with_ref.contains("【参考图说明】"));
        assert!(with_ref.contains("图1 是待修原片"));
        assert!(with_ref.contains("图2 是风格参考图"));
        assert!(with_ref.contains("只参考图2 的色调"));
        assert!(with_ref.contains("不要输出两个人"));
        assert!(with_ref.contains("保持蓝白配色"));
        assert!(with_ref.chars().count() <= 1520, "len={}", with_ref.chars().count());
    }

    #[test]
    fn bailian_prompt_budget_keeps_custom_direction_and_composition_block() {
        let long = "光".repeat(1000);
        for preset in all() {
            for variant in ["cg", "unlimited"] {
                for has_reference in [false, true] {
                    let prompt = build_bailian_prompt(&preset, &long, "4:5", variant, true, has_reference);
                    assert!(
                        prompt.chars().count() <= 1520,
                        "{} {} ref={} len={}",
                        preset.id,
                        variant,
                        has_reference,
                        prompt.chars().count()
                    );
                    assert!(prompt.contains("摄影师补充要求"));
                    assert!(prompt.contains("【构图】"));
                    assert!(prompt.contains("已裁为 4:5"));
                    assert!(prompt.contains("人物已预先拉近放大"));
                    assert_eq!(prompt.contains("【参考图说明】"), has_reference);
                }
            }
        }
    }

    #[test]
    fn reference_prompt_is_style_only_and_keeps_image_one_as_source_of_truth() {
        let natural = preset_by_id("natural").unwrap();
        let highp = preset_by_id("highp").unwrap();
        for preset in [&natural, &highp] {
            for variant in ["cg", "unlimited"] {
                let without = build_prompt_with_reference(preset, "保持蓝白配色", "4:5", variant, false);
                let with_ref = build_prompt_with_reference(preset, "保持蓝白配色", "4:5", variant, true);
                assert_eq!(without, build_prompt(preset, "保持蓝白配色", "4:5", variant));
                assert!(!without.contains("REFERENCE IMAGE (style reference, Image 2)"));
                assert!(with_ref.contains("REFERENCE IMAGE (style reference, Image 2)"));
                assert!(with_ref.contains("Image 1 is the actual photograph"));
                assert!(with_ref.contains("STYLE REFERENCE ONLY"));
                assert!(with_ref.contains("Never copy, swap, blend or replace"));
                assert!(with_ref.contains("Do not output two people"));
                assert!(with_ref.contains("保持蓝白配色"));
                // The contract still comes after the reference block.
                let ref_pos = with_ref.find("REFERENCE IMAGE").unwrap();
                let contract_pos = if variant == "unlimited" {
                    with_ref.find("UNLIMITED BEAUTY CONTRACT").unwrap()
                } else if preset.id == "highp" {
                    with_ref.find("STYLE-TRANSFER CONTRACT").unwrap()
                } else {
                    with_ref.find("PROTECTION CONTRACT").unwrap()
                };
                assert!(ref_pos < contract_pos);
            }
        }
    }

    #[test]
    fn subject_zoom_instruction_keeps_framing_and_blocks_zoom_out() {
        assert!(SUBJECT_ZOOM_PROMPT_EN.contains("pre-cropped about 15% closer"));
        assert!(SUBJECT_ZOOM_PROMPT_EN.contains("Do not zoom out"));
        assert!(SUBJECT_ZOOM_PROMPT_EN.contains("unlimited beauty contract"));
    }

    #[test]
    fn unknown_preset_falls_back_and_variant_labels_are_readable() {
        assert!(preset_by_id("does-not-exist").is_none());
        assert_eq!(preset_by_id("highp").unwrap().slug, "highp");
        assert_eq!(highp_variant_label("unlimited"), "无底线美颜");
        assert_eq!(highp_variant_label("cg"), "CG 电影感");
    }
}
