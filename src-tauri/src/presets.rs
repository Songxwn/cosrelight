use crate::models::Preset;

const PROTECTION_CONTRACT: &str = "PROTECTION CONTRACT (mandatory, applies over every other instruction):
- Edit this exact photograph in place. Preserve the real person's identity, facial proportions, head tilt, eye shape, iris color, gaze, eyelids, brows, nose, lip shape, original expression and natural left/right asymmetry. Never replace or average the face into a generic beauty template.
- Preserve the wig/hair color zones, hairline, makeup style and character-defining marks. Keep costume construction, trims, patterns, jewelry, armor, props and any readable costume text or logos consistent with the input. Never add, remove or redesign accessories.
- Preserve body proportions, pose, hand and finger count, grip and contact points, occlusion order, perspective and foreshortening. Keep fabric physics, gravity and reflections believable.
- Keep real photographic texture: pores, fine vellus hair, makeup grain and material differences. No plastic, waxy or porcelain skin, no over-sharpening, no HDR halo, no painterly or 3D-render look.
- Produce one single edited photograph only: no collage, split screen, frame, border, caption, signature, watermark or unrelated text.
- If any instruction conflicts with identity, anatomy, costume structure or the laws of physics, keep those intact and satisfy the instruction only as far as safely possible.";

fn clean_custom(raw: &str) -> String {
    let trimmed = raw.trim();
    let mut out = String::with_capacity(trimmed.len().min(1400));
    for ch in trimmed.chars().take(1000) {
        out.push(ch);
    }
    out
}

/// Compile a preset, the photographer's extra direction and the global
/// protection rules into one prompt for the external image model.
pub fn build_prompt(preset: &Preset, custom_prompt: &str, aspect: &str) -> String {
    let mut prompt = String::new();
    prompt.push_str(&format!(
        "You are an elite cosplay portrait retoucher working on one real photograph (Image 1). Apply the \"{}\" look below with restrained, credible craft.\n\n",
        preset.name
    ));
    prompt.push_str(preset.prompt.trim());
    prompt.push_str("\n\n");

    if aspect == "original" || aspect.trim().is_empty() {
        prompt.push_str(
            "FRAMING: Keep the complete original framing, camera angle, subject scale and all four edges. Do not crop, expand, reposition or reframe the subject.\n\n",
        );
    } else {
        prompt.push_str(&format!(
            "FRAMING: The supplied image has already been cropped to a {aspect} frame. Keep this exact {aspect} framing, camera angle, subject scale and all four edges. Output a single {aspect} image. Do not extend the canvas or reposition the subject.\n\n",
        ));
    }

    let extra = clean_custom(custom_prompt);
    if !extra.is_empty() {
        prompt.push_str("PHOTOGRAPHER'S ADDITIONAL DIRECTION (highest priority after the protection contract):\n");
        prompt.push_str(&extra);
        prompt.push_str("\n\n");
    }

    prompt.push_str(PROTECTION_CONTRACT);
    prompt
}

pub fn preset_by_id(id: &str) -> Option<Preset> {
    all().into_iter().find(|p| p.id == id)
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
            en: "Editorial High-P".into(),
            tagline: "重设场光 · 妆造强化 · 正片交付".into(),
            description: "用电影感主光与轮廓光重设人物和场光，强化妆面、发丝与材质层次，做出能当正片的高完成度成片，同时守住本人神态。".into(),
            accent: "#ff7eb6".into(),
            icon: "sparkles".into(),
            tags: vec!["正片".into(), "重打光".into(), "高完成度".into()],
            goals: vec![
                "设计柔和主光、轮廓光与明暗层次".into(),
                "强化眼妆、唇妆与发丝高光".into(),
                "统一角色色板，拉开人物与背景".into(),
            ],
            protects: vec![
                "头向、眼距、眼睑与唇缝".into(),
                "角色标记、服装剪裁与纹样".into(),
                "手部透视、道具与接触阴影".into(),
            ],
            avoids: vec![
                "统一圆亮眼、缩鼻、尖下巴".into(),
                "过度 HDR、油腻高光与假脸".into(),
            ],
            prompt: "Produce a polished HIGH-END EDITORIAL cosplay retouch of this photograph: the finish of a premium live-action character poster, while the person remains clearly recognizable as the same individual in the same pose.\n\nLIGHT DESIGN: Re-light the subject with a soft directional key across the face and upper body, plus a gentle rim light that separates hair, shoulders and props from the background. Lift the face out of uneven venue shadow, keep dimensional falloff under the fringe and jaw, and match face, neck and hands. Let venue hotspots, LED panels and passers-by recede into deeper, calmer bokeh with a harmonious cool or warm grade that fits the character's palette. Keep believable contact shadows and floor reflections.\n\nMAKEUP & HAIR: Elevate the existing makeup rather than inventing a new face: defined lash line and eye contour, richer iris depth with a fine natural catchlight, refined blush and contour transitions, soft gradient lip with a restrained sheen. Make wig fibres, highlights and colour zones look expensive and touchable, with selected luminous strands in the key light.\n\nCOSTUME & ATMOSPHERE: Bring out fabric weave, lace, leather, metal and gem reflections with crisp micro-contrast and controlled highlights. Add subtle cinematic atmosphere (gentle haze behind the subject, soft specular accents) without covering the face or costume. Keep colours rich but tasteful. Do not change the facial geometry, eye size, mouth width, body proportions, pose, costume cut or props. No plastic skin, no anime mask, no extra ornaments or effects.".into(),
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
    fn every_preset_has_identity_and_anatomy_protection() {
        let presets = all();
        assert_eq!(presets.len(), 4);
        for preset in presets {
            let prompt = build_prompt(&preset, "  提亮脸部，保留眼型  ", "4:5");
            assert!(prompt.contains("PROTECTION CONTRACT"));
            assert!(prompt.contains("Preserve the real person's identity"));
            assert!(prompt.contains("hand and finger count"));
            assert!(prompt.contains("single 4:5 image"));
            assert!(prompt.contains("提亮脸部，保留眼型"));
            assert!(prompt.to_lowercase().contains("watermark"));
        }
    }

    #[test]
    fn custom_prompt_is_trimmed_and_bounded() {
        let preset = preset_by_id("natural").unwrap();
        let long = "光".repeat(2000);
        let prompt = build_prompt(&preset, &long, "original");
        assert!(prompt.contains("complete original framing"));
        let extra = prompt
            .split("PHOTOGRAPHER'S ADDITIONAL DIRECTION (highest priority after the protection contract):\n")
            .nth(1)
            .unwrap();
        let extra = extra.split("\n\nPROTECTION CONTRACT").next().unwrap();
        assert_eq!(extra.chars().count(), 1000);
    }

    #[test]
    fn unknown_preset_falls_back() {
        assert!(preset_by_id("does-not-exist").is_none());
        assert_eq!(preset_by_id("highp").unwrap().slug, "highp");
    }
}
