// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use crate::assets::{
    AssetBundle, ColorXform, GameManifest, Matrix2D, PlacedChild, Rect as SwfRect, ShapeDef,
    ShapePart, SpriteDef, TextDef,
};
use crate::block3d::{Block3DRenderer, Box3D, RollAxis};
use crate::lang::{build_localized_textures, load_system_font_bytes};
use crate::settings::{Language, RenderScale, TextureQuality};
use macroquad::prelude::*;
use std::cell::Cell;
use std::collections::HashMap;

const MASK_VERTEX_SHADER: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

const MASK_FRAGMENT_SHADER: &str = r#"#version 100
#ifdef GL_ES
precision mediump float;
#endif
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
uniform sampler2D MaskTex;
void main() {
    vec4 src = texture2D(Texture, uv) * color;
    vec4 msk = texture2D(MaskTex, uv);
    gl_FragColor = vec4(src.rgb, src.a * msk.a);
}
"#;

const ADDITIVE_FRAGMENT_SHADER: &str = r#"#version 100
#ifdef GL_ES
precision mediump float;
#endif
varying vec2 uv;
varying vec4 color;
void main() {
    gl_FragColor = color;
}
"#;

/// GPU directional Gaussian blur shader for authentic Flash `PlaceObject3` BlurFilters
/// (BLOXORZ title neon shimmer, Victory title, Stage Card blur, and sliding menu motion blur).
/// Uses a smooth 13-tap 1D Gaussian when blurring along a single axis (zero banding/echo)
/// and a 7x7 Gaussian when both X and Y blur are active simultaneously.
const BLUR_TEX_FRAGMENT_SHADER: &str = r#"#version 100
#ifdef GL_ES
precision highp float;
#endif
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
uniform vec2 TexSize;
uniform vec2 BlurRadius;
uniform float LumaAlpha;

vec4 sampleAt(vec2 p) {
    if (p.x < 0.0 || p.x > 1.0 || p.y < 0.0 || p.y > 1.0) {
        return vec4(0.0);
    }
    return texture2D(Texture, p);
}

vec4 finishColor(vec4 acc, float wsum) {
    if (LumaAlpha > 0.5) {
        vec3 rgb = acc.rgb / wsum;
        float a = clamp(max(rgb.r, max(rgb.g, rgb.b)), 0.0, 1.0);
        vec3 outRgb = (a > 0.001) ? (rgb / a) : vec3(0.0);
        return vec4(outRgb, a) * color;
    } else {
        float a = acc.a / wsum;
        vec3 outRgb = (a > 0.002) ? (acc.rgb / acc.a) : vec3(0.0);
        return vec4(outRgb, a) * color;
    }
}

void main() {
    if (BlurRadius.x < 0.05 && BlurRadius.y < 0.05) {
        vec4 s = sampleAt(uv);
        gl_FragColor = finishColor(vec4(s.rgb * s.a, s.a), 1.0);
        return;
    }
    vec2 invSize = 1.0 / max(TexSize, vec2(1.0));
    vec4 acc = vec4(0.0);
    float wsum = 0.0;

    if (BlurRadius.y < 0.05) {
        // 13-tap silky 1D horizontal Gaussian
        float stepX = (BlurRadius.x * 0.145) * invSize.x;
        for (int ix = -6; ix <= 6; ix++) {
            float fx = float(ix);
            float w = exp(-0.085 * fx * fx);
            vec4 s = sampleAt(uv + vec2(fx * stepX, 0.0));
            acc += vec4(s.rgb * s.a, s.a) * w;
            wsum += w;
        }
    } else if (BlurRadius.x < 0.05) {
        // 13-tap silky 1D vertical Gaussian
        float stepY = (BlurRadius.y * 0.145) * invSize.y;
        for (int iy = -6; iy <= 6; iy++) {
            float fy = float(iy);
            float w = exp(-0.085 * fy * fy);
            vec4 s = sampleAt(uv + vec2(0.0, fy * stepY));
            acc += vec4(s.rgb * s.a, s.a) * w;
            wsum += w;
        }
    } else {
        // 7x7 smooth 2D Gaussian
        vec2 stepUv = (BlurRadius * 0.28) * invSize;
        for (int iy = -3; iy <= 3; iy++) {
            float fy = float(iy);
            float wy = exp(-0.22 * fy * fy);
            for (int ix = -3; ix <= 3; ix++) {
                float fx = float(ix);
                float w = wy * exp(-0.22 * fx * fx);
                vec4 s = sampleAt(uv + vec2(fx * stepUv.x, fy * stepUv.y));
                acc += vec4(s.rgb * s.a, s.a) * w;
                wsum += w;
            }
        }
    }
    gl_FragColor = finishColor(acc, wsum);
}
"#;

const HD_TEX_VERTEX_SHADER: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

/// GPU Hermite-refined + alpha-safe Contrast-Adaptive Sharpening (CAS) upscale shader.
/// Brings out crisp detail in 2007 Flash stone/metal/UI bitmaps at 2x/4x HD without ringing or halos.
const HD_TEX_FRAGMENT_SHADER: &str = r#"#version 100
#ifdef GL_ES
precision highp float;
#endif
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
uniform vec2 TexSize;
uniform float Sharpness;

void main() {
    vec2 inv = 1.0 / max(TexSize, vec2(1.0));
    // Gentle Hermite sub-texel refinement to reduce bilinear muddiness while staying smooth
    vec2 texel = uv * TexSize - 0.5;
    vec2 f = fract(texel);
    vec2 sf = mix(f, f * f * (3.0 - 2.0 * f), 0.40);
    vec2 suv = clamp((floor(texel) + sf + 0.5) * inv, inv * 0.5, 1.0 - inv * 0.5);

    vec4 c = texture2D(Texture, suv);
    vec4 n = texture2D(Texture, clamp(suv + vec2(0.0, -inv.y), inv * 0.5, 1.0 - inv * 0.5));
    vec4 s = texture2D(Texture, clamp(suv + vec2(0.0,  inv.y), inv * 0.5, 1.0 - inv * 0.5));
    vec4 e = texture2D(Texture, clamp(suv + vec2( inv.x, 0.0), inv * 0.5, 1.0 - inv * 0.5));
    vec4 w = texture2D(Texture, clamp(suv + vec2(-inv.x, 0.0), inv * 0.5, 1.0 - inv * 0.5));

    // Contrast-Adaptive Sharpening (CAS): stronger on subtle detail, clamped near high-contrast edges
    vec3 mn = min(c.rgb, min(min(n.rgb, s.rgb), min(e.rgb, w.rgb)));
    vec3 mx = max(c.rgb, max(max(n.rgb, s.rgb), max(e.rgb, w.rgb)));
    vec3 amp = clamp(min(mn, 1.0 - mx) / max(mx, vec3(0.001)), 0.0, 1.0);
    vec3 weight = sqrt(amp) * (-0.17 * Sharpness);

    // Fade sharpening to 0 near transparent sprite borders so alpha edges stay halo-free
    float edgeAlpha = min(min(n.a, s.a), min(e.a, w.a));
    vec3 sharpened = (c.rgb + (n.rgb + s.rgb + e.rgb + w.rgb) * weight) / (1.0 + 4.0 * weight);
    vec3 finalRgb = mix(c.rgb, clamp(sharpened, 0.0, 1.0), edgeAlpha);

    gl_FragColor = vec4(finalRgb, c.a) * color;
}
"#;

/// Seamless mirrored atmospheric extension shader for 16:9 / 16:10 / 21:9 widescreen monitors.
/// Extends Bloxorz's sunset sky & menu glow naturally beyond the 550x300 stage with zero stretching.
const WIDESCREEN_BG_FRAGMENT_SHADER: &str = r#"#version 100
#ifdef GL_ES
precision highp float;
#endif
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
uniform vec4 StageRect;
uniform vec4 Tint;
uniform float FlipX;

vec2 mirrorUv(vec2 p) {
    vec2 m = 1.0 - abs(mod(abs(p), 2.0) - 1.0);
    return clamp(m, vec2(0.004), vec2(0.996));
}

void main() {
    vec2 su = (uv - StageRect.xy) / max(StageRect.zw, vec2(0.0001));
    vec2 outVec = max(max(-su, su - 1.0), vec2(0.0));
    float outDist = length(outVec);

    if (FlipX > 0.5) {
        su.x = 1.0 - su.x;
    }

    vec2 baseUv = mirrorUv(su);
    vec3 col;
    if (outDist > 0.0001) {
        // Gentle atmospheric blur & subtle vignette in the extended widescreen margins
        float blur = clamp(outDist * 0.028, 0.003, 0.018);
        vec3 c0 = texture2D(Texture, baseUv).rgb;
        vec3 c1 = texture2D(Texture, mirrorUv(su + vec2( blur,  0.0))).rgb;
        vec3 c2 = texture2D(Texture, mirrorUv(su + vec2(-blur,  0.0))).rgb;
        vec3 c3 = texture2D(Texture, mirrorUv(su + vec2( 0.0,  blur))).rgb;
        vec3 c4 = texture2D(Texture, mirrorUv(su + vec2( 0.0, -blur))).rgb;
        col = (c0 * 2.0 + c1 + c2 + c3 + c4) / 6.0;
        float vig = 1.0 - clamp(outDist * 0.22, 0.0, 0.28);
        col *= vig;
    } else {
        col = texture2D(Texture, baseUv).rgb;
    }

    gl_FragColor = vec4(col * Tint.rgb, Tint.a);
}
"#;

/// Overrides for specific named child sprites / texts during recursive sprite drawing.
pub struct DrawContext<'a> {
    /// Override frame (1-based) for a named child sprite (e.g. "digit1" -> 5, "selecta" -> 12, "flasher" -> 4)
    pub named_frames: HashMap<String, u16>,
    /// Optional next frame (1-based) for a named child sprite for high-FPS interpolation
    pub named_next_frames: HashMap<String, u16>,
    /// Override X position for a named child sprite (e.g. Sprite 317 "digit2" kerning)
    pub named_x_override: HashMap<String, f32>,
    /// Override dynamic text string for a named EditText (e.g. "typey")
    pub named_texts: HashMap<String, String>,
    /// Current animation tick for child sprites that play automatically (like looping waves/glows)
    pub anim_tick: u32,
    #[allow(dead_code)]
    pub mouse_stage: (f32, f32),
    /// Whether primary mouse button is held down
    pub mouse_down: bool,
    /// Interactive buttons encountered during draw: (button_id, world_hit_rect_in_stage)
    pub hit_buttons: &'a mut Vec<(u16, SwfRect)>,
    /// Currently hovered button id (topmost)
    pub hovered_button: Option<u16>,
    /// Optional stage-space axis-aligned clip rectangle (for Flash clip_depth rectangular masks like digits)
    pub clip_rect: Option<SwfRect>,
    /// Sub-frame interpolation alpha in [0.0, 1.0) for high-FPS smoothness
    pub interp: f32,
    /// When enabled, renders the main-menu tumbling block (Sprite 117) with real-time 3D rotation
    pub smooth_3d_block: bool,
    /// Dedicated tick counter for Sprite 117 (main-menu block entrance + idle tumble)
    pub menu_block_tick: Option<u32>,
    /// Inherited Flash PlaceObject3 BlurFilter radii `(blur_x, blur_y)` in stage pixels
    pub active_blur: (f32, f32),
    /// Optional foreground transform for Sprite 182 (Main Menu centering & sleek scaling,
    /// leaving full-screen sky Sprite 32 and fade Shape 169 untouched).
    pub menu_fg_mat: Option<Matrix2D>,
}

impl<'a> DrawContext<'a> {
    pub fn new(
        anim_tick: u32,
        interp: f32,
        mouse_stage: (f32, f32),
        mouse_down: bool,
        hit_buttons: &'a mut Vec<(u16, SwfRect)>,
        hovered_button: Option<u16>,
    ) -> Self {
        Self {
            named_frames: HashMap::new(),
            named_next_frames: HashMap::new(),
            named_x_override: HashMap::new(),
            named_texts: HashMap::new(),
            anim_tick,
            mouse_stage,
            mouse_down,
            hit_buttons,
            hovered_button,
            clip_rect: None,
            interp,
            smooth_3d_block: false,
            menu_block_tick: None,
            active_blur: (0.0, 0.0),
            menu_fg_mat: None,
        }
    }
}

pub struct Renderer {
    pub textures: HashMap<u16, Texture2D>,
    pub localized_textures: HashMap<u16, Texture2D>,
    pub current_language: Language,
    pub render_scale: RenderScale,
    pub texture_quality: TextureQuality,
    pub widescreen: bool,
    backdrop: Cell<Option<(u16, ColorXform, bool)>>,
    font_bytes: Option<Vec<u8>>,
    base_images: HashMap<u16, image::RgbaImage>,
    pub ui_font: Option<Font>,
    pub block3d: Option<Block3DRenderer>,
    pub stage_rt: RenderTarget,
    pub shadow_rt: RenderTarget,
    pub mask_rt: RenderTarget,
    pub clip_src_rt: RenderTarget,
    pub clip_mask_rt: RenderTarget,
    pub mask_material: Option<Material>,
    pub additive_material: Option<Material>,
    pub blur_tex_material: Option<Material>,
    pub hd_tex_material: Option<Material>,
    pub widescreen_bg_material: Option<Material>,
    pub stage_width: f32,
    pub stage_height: f32,
}

fn make_render_targets(
    sw: u32,
    sh: u32,
    scale: RenderScale,
    filter: FilterMode,
) -> (RenderTarget, RenderTarget, RenderTarget, RenderTarget, RenderTarget) {
    let f = scale.factor();
    let w = sw * f;
    let h = sh * f;
    let mk = || {
        let rt = render_target(w, h);
        rt.texture.set_filter(filter);
        rt
    };
    (mk(), mk(), mk(), mk(), mk())
}

fn is_gradient_bg(bitmap_id: u16) -> bool {
    matches!(bitmap_id, 30 | 320 | 50020 | 50169)
}

impl Renderer {
    pub async fn new(
        bundle: &AssetBundle,
        initial_lang: Language,
        initial_scale: RenderScale,
        initial_quality: TextureQuality,
        initial_widescreen: bool,
    ) -> Self {
        let manifest = &bundle.manifest;
        let tex_filter = if initial_quality == TextureQuality::Pixel {
            FilterMode::Nearest
        } else {
            FilterMode::Linear
        };
        let mut textures = HashMap::with_capacity(manifest.bitmaps.len());
        for (&id, bd) in &manifest.bitmaps {
            if let Some(bytes) = bundle.files.get(&bd.file) {
                let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
                tex.set_filter(if is_gradient_bg(id) {
                    FilterMode::Linear
                } else {
                    tex_filter
                });
                textures.insert(id, tex);
            }
        }

        let font_bytes = load_system_font_bytes();
        let ui_font = font_bytes
            .as_deref()
            .and_then(|b| load_ttf_font_from_bytes(b).ok());
        // Original orange HUD bitmaps (Passcode/Moves label + Menu button) used as backgrounds
        let mut base_images = HashMap::new();
        for id in [319u16, 322, 324] {
            if let Some(bd) = manifest.bitmaps.get(&id) {
                if let Some(bytes) = bundle.files.get(&bd.file) {
                    if let Ok(img) = image::load_from_memory(bytes) {
                        base_images.insert(id, img.to_rgba8());
                    }
                }
            }
        }
        let localized_textures =
            build_localized_textures(initial_lang, font_bytes.as_deref(), &base_images);

        let sw = manifest.stage_width.round() as u32;
        let sh = manifest.stage_height.round() as u32;
        let (stage_rt, shadow_rt, mask_rt, clip_src_rt, clip_mask_rt) =
            make_render_targets(sw, sh, initial_scale, tex_filter);

        let alpha_blend = Some(miniquad::BlendState::new(
            miniquad::Equation::Add,
            miniquad::BlendFactor::Value(miniquad::BlendValue::SourceAlpha),
            miniquad::BlendFactor::OneMinusValue(miniquad::BlendValue::SourceAlpha),
        ));

        let mask_material = load_material(
            ShaderSource::Glsl {
                vertex: MASK_VERTEX_SHADER,
                fragment: MASK_FRAGMENT_SHADER,
            },
            MaterialParams {
                textures: vec!["MaskTex".to_string()],
                pipeline_params: PipelineParams {
                    color_blend: alpha_blend,
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .map_err(|e| eprintln!("Warning: mask shader unavailable ({e}); using fallback."))
        .ok();

        let additive_blend = Some(miniquad::BlendState::new(
            miniquad::Equation::Add,
            miniquad::BlendFactor::Value(miniquad::BlendValue::SourceAlpha),
            miniquad::BlendFactor::One,
        ));
        let additive_material = load_material(
            ShaderSource::Glsl {
                vertex: MASK_VERTEX_SHADER,
                fragment: ADDITIVE_FRAGMENT_SHADER,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: additive_blend,
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .map_err(|e| eprintln!("Warning: additive shader unavailable ({e}); using fallback."))
        .ok();

        let blur_tex_material = load_material(
            ShaderSource::Glsl {
                vertex: HD_TEX_VERTEX_SHADER,
                fragment: BLUR_TEX_FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("TexSize", UniformType::Float2),
                    UniformDesc::new("BlurRadius", UniformType::Float2),
                    UniformDesc::new("LumaAlpha", UniformType::Float1),
                ],
                pipeline_params: PipelineParams {
                    color_blend: alpha_blend,
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .map_err(|e| eprintln!("Warning: blur shader unavailable ({e}); using fallback."))
        .ok();

        let hd_tex_material = load_material(
            ShaderSource::Glsl {
                vertex: HD_TEX_VERTEX_SHADER,
                fragment: HD_TEX_FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("TexSize", UniformType::Float2),
                    UniformDesc::new("Sharpness", UniformType::Float1),
                ],
                pipeline_params: PipelineParams {
                    color_blend: alpha_blend,
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .map_err(|e| eprintln!("Warning: HD shader unavailable ({e}); using fallback."))
        .ok();

        let widescreen_bg_material = load_material(
            ShaderSource::Glsl {
                vertex: HD_TEX_VERTEX_SHADER,
                fragment: WIDESCREEN_BG_FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("StageRect", UniformType::Float4),
                    UniformDesc::new("Tint", UniformType::Float4),
                    UniformDesc::new("FlipX", UniformType::Float1),
                ],
                pipeline_params: PipelineParams {
                    color_blend: alpha_blend,
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .map_err(|e| eprintln!("Warning: widescreen shader unavailable ({e}); using fallback."))
        .ok();

        let block3d = Block3DRenderer::from_bundle(bundle);

        Self {
            textures,
            localized_textures,
            current_language: initial_lang,
            render_scale: initial_scale,
            texture_quality: initial_quality,
            widescreen: initial_widescreen,
            backdrop: Cell::new(None),
            font_bytes,
            base_images,
            ui_font,
            block3d,
            stage_rt,
            shadow_rt,
            mask_rt,
            clip_src_rt,
            clip_mask_rt,
            mask_material,
            additive_material,
            blur_tex_material,
            hd_tex_material,
            widescreen_bg_material,
            stage_width: manifest.stage_width,
            stage_height: manifest.stage_height,
        }
    }

    pub fn apply_visual_settings(
        &mut self,
        scale: RenderScale,
        quality: TextureQuality,
        widescreen: bool,
    ) {
        self.widescreen = widescreen;
        let tex_filter = if quality == TextureQuality::Pixel {
            FilterMode::Nearest
        } else {
            FilterMode::Linear
        };
        if quality != self.texture_quality {
            self.texture_quality = quality;
            for (&id, tex) in &self.textures {
                tex.set_filter(if is_gradient_bg(id) {
                    FilterMode::Linear
                } else {
                    tex_filter
                });
            }
            self.stage_rt.texture.set_filter(tex_filter);
        }
        if scale != self.render_scale {
            self.render_scale = scale;
            let sw = self.stage_width.round() as u32;
            let sh = self.stage_height.round() as u32;
            let (s, shd, msk, cs, cm) = make_render_targets(sw, sh, scale, tex_filter);
            self.stage_rt = s;
            self.shadow_rt = shd;
            self.mask_rt = msk;
            self.clip_src_rt = cs;
            self.clip_mask_rt = cm;
        }
    }

    /// Draws a Bloxorz-themed glowing selection frame (warm ember wash, fiery outer halo,
    /// crisp amber border, golden left accent strip, and optional animated `▸` chevron)
    /// in stage coordinates.
    pub fn draw_selection_box(
        &self,
        left: f32,
        top: f32,
        w: f32,
        h: f32,
        anim_tick: u32,
        pressed: bool,
        show_chevron: bool,
    ) {
        let pulse = (anim_tick as f32 * 0.14).sin() * 0.5 + 0.5;

        // 1. Additive warm ember glow wash + fiery outer halo:
        //    warms the dark backdrop and supercharges the orange text halo while keeping
        //    the white text 100% pure incandescent white (zero dimming!).
        let fill_a = if pressed {
            88u8
        } else {
            (46.0 + pulse * 18.0).round() as u8
        };
        let halo_a = if pressed {
            150u8
        } else {
            (85.0 + pulse * 45.0).round() as u8
        };
        if let Some(mat) = &self.additive_material {
            gl_use_material(mat);
        }
        draw_rectangle(left, top, w, h, Color::from_rgba(255, 102, 18, fill_a));
        draw_rectangle_lines(
            left - 1.0,
            top - 1.0,
            w + 2.0,
            h + 2.0,
            1.8,
            Color::from_rgba(255, 86, 18, halo_a),
        );
        gl_use_default_material();

        // 2. Crisp bright amber-orange inner frame
        let border_a = if pressed {
            255u8
        } else {
            (210.0 + pulse * 45.0).round() as u8
        };
        draw_rectangle_lines(
            left,
            top,
            w,
            h,
            1.0,
            Color::from_rgba(255, 170, 70, border_a),
        );

        // 3. Incandescent golden-orange left accent strip
        draw_rectangle(
            left + 0.5,
            top + 0.5,
            2.2,
            (h - 1.0).max(1.0),
            Color::from_rgba(255, 210, 110, if pressed { 255 } else { 240 }),
        );

        // 4. Glowing `▸` pointer to the left of vertical menu items
        if show_chevron && left >= 10.0 {
            let bob = if pressed { 1.0 } else { pulse * 0.9 };
            let cx = left - 5.8 + bob;
            let cy = top + h * 0.5;
            // Soft fiery glow behind chevron
            let glow_col = Color::from_rgba(255, 92, 20, (135.0 + pulse * 55.0).round() as u8);
            draw_triangle(
                vec2(cx - 3.0, cy - 4.1),
                vec2(cx - 3.0, cy + 4.1),
                vec2(cx + 3.4, cy),
                glow_col,
            );
            // Crisp warm-white incandescent core
            let core_col = Color::from_rgba(255, 240, 205, 255);
            draw_triangle(
                vec2(cx - 2.1, cy - 3.0),
                vec2(cx - 2.1, cy + 3.0),
                vec2(cx + 2.3, cy),
                core_col,
            );
        }
    }

    /// Draws a native-looking Bloxorz menu button (black plate, white text, orange glow)
    /// in stage coordinates. Used for the "Continue" and "Settings" buttons on the main menu.
    pub fn draw_glow_button(
        &self,
        left: f32,
        top: f32,
        w: f32,
        h: f32,
        text: &str,
        hover: bool,
        anim_tick: u32,
        pressed: bool,
    ) {
        draw_rectangle(left, top, w, h, Color::new(0.0, 0.0, 0.0, 1.0));
        let f = self.render_scale.factor().max(2) as f32;
        let size: u16 = (10.6 * f).round().clamp(18.0, 56.0) as u16;
        let mut scale = 1.0f32 / f;
        let font = self.ui_font.as_ref();
        let tw = measure_text(text, font, size, scale).width;
        let max_w = w - 8.0;
        if tw > max_w && tw > 1.0 {
            scale *= (max_w / tw).max(0.6);
        }
        let tx = left + 3.5;
        let ty = top + h * 0.5 + 3.7;
        let glow_a = if hover { 1.0 } else { 0.8 };
        let glow = Color::new(1.0, 0.34, 0.09, glow_a);
        let draw_at = |dx: f32, dy: f32, col: Color| {
            draw_text_ex(
                text,
                tx + dx,
                ty + dy,
                TextParams {
                    font,
                    font_size: size,
                    font_scale: scale,
                    color: col,
                    ..Default::default()
                },
            );
        };
        let outer = Color::new(1.0, 0.34, 0.09, glow_a * 0.32);
        for (dx, dy) in [(-1.4, 0.0), (1.4, 0.0), (0.0, -1.4), (0.0, 1.4)] {
            draw_at(dx, dy, outer);
        }
        for (dx, dy) in [
            (-0.75, 0.0),
            (0.75, 0.0),
            (0.0, -0.75),
            (0.0, 0.75),
            (-0.55, -0.55),
            (0.55, 0.55),
            (-0.55, 0.55),
            (0.55, -0.55),
        ] {
            draw_at(dx, dy, glow);
        }
        draw_at(0.0, 0.0, WHITE);
        if hover {
            self.draw_selection_box(
                left - 3.0,
                top + 1.0,
                w + 6.0,
                (h - 2.0).max(12.0),
                anim_tick,
                pressed,
                true,
            );
        }
    }

    /// Draws a compact, minimalist top-corner GitHub link matching Bloxorz's aesthetic.
    pub fn draw_github_badge(&self, left: f32, top: f32, w: f32, h: f32, label: &str, hover: bool) {
        // Minimalist: no heavy box at rest; subtle translucent highlight + underline on hover
        if hover {
            draw_rectangle(left, top, w, h, Color::from_rgba(24, 12, 6, 145));
            draw_line(
                left + 2.0,
                top + h - 0.5,
                left + w - 2.0,
                top + h - 0.5,
                0.8,
                Color::from_rgba(255, 145, 55, 220),
            );
        }

        // Small, crisp vector GitHub emblem
        let cx = left + 7.5;
        let cy = top + h * 0.5;
        let r = 4.6f32;
        let icon_col = if hover {
            Color::from_rgba(255, 225, 175, 255)
        } else {
            Color::from_rgba(255, 165, 95, 215)
        };
        draw_circle(cx, cy, r, icon_col);
        let head_col = Color::from_rgba(18, 10, 6, 255);
        draw_circle(cx, cy + 0.45, 2.45, head_col);
        draw_triangle(
            vec2(cx - 2.35, cy - 0.6),
            vec2(cx - 1.9, cy - 2.9),
            vec2(cx - 0.45, cy - 1.6),
            head_col,
        );
        draw_triangle(
            vec2(cx + 2.35, cy - 0.6),
            vec2(cx + 1.9, cy - 2.9),
            vec2(cx + 0.45, cy - 1.6),
            head_col,
        );
        draw_rectangle(cx - 1.35, cy + 2.0, 2.7, 2.7, head_col);

        // Compact, razor-sharp minimalist label
        let f = self.render_scale.factor().max(2) as f32;
        let size: u16 = (8.4 * f).round().clamp(16.0, 48.0) as u16;
        let mut scale = 1.0f32 / f;
        let font = self.ui_font.as_ref();
        let tw = measure_text(label, font, size, scale).width;
        let max_w = w - 18.0;
        if tw > max_w && tw > 1.0 {
            scale *= (max_w / tw).max(0.6);
        }
        let tx = left + 15.0;
        let ty = top + h * 0.5 + 2.8;
        let glow = Color::new(0.0, 0.0, 0.0, if hover { 0.65 } else { 0.55 });
        // Tiny dark drop-shadow for crisp readability over bright orange clouds
        draw_text_ex(
            label,
            tx + 0.6,
            ty + 0.6,
            TextParams {
                font,
                font_size: size,
                font_scale: scale,
                color: glow,
                ..Default::default()
            },
        );
        if hover {
            let warm = Color::new(1.0, 0.45, 0.12, 0.55);
            for (dx, dy) in [(-0.5, 0.0), (0.5, 0.0), (0.0, -0.5), (0.0, 0.5)] {
                draw_text_ex(
                    label,
                    tx + dx,
                    ty + dy,
                    TextParams {
                        font,
                        font_size: size,
                        font_scale: scale,
                        color: warm,
                        ..Default::default()
                    },
                );
            }
        }
        draw_text_ex(
            label,
            tx,
            ty,
            TextParams {
                font,
                font_size: size,
                font_scale: scale,
                color: if hover {
                    WHITE
                } else {
                    Color::from_rgba(245, 232, 220, 215)
                },
                ..Default::default()
            },
        );
    }

    /// Draws the animated 4x HD "Ported by Oficina-do-Berg" intro splash screen (replaces
    /// the original SWF's unmasked white metallic rectangle in Sprite 25).
    pub fn draw_intro_splash(&self, frame_f: f32, ported_by: &str) {
        let smoothstep = |x: f32| -> f32 {
            let t = x.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let fade_in = smoothstep((frame_f - 4.0) / 24.0);
        let fade_out = smoothstep((134.0 - frame_f) / 22.0);
        let alpha = fade_in * fade_out;
        if alpha <= 0.002 {
            return;
        }

        let cx = self.stage_width * 0.5;
        let cy = self.stage_height * 0.5;

        // Subtle warm atmospheric radial halo (pure black at borders -> seamless on 16:9 & 21:9)
        let pulse = 0.92 + 0.08 * ((frame_f * 0.08).sin());
        for &(r, a) in &[
            (165.0f32, 0.035f32),
            (128.0, 0.055),
            (92.0, 0.075),
            (58.0, 0.095),
        ] {
            draw_circle(cx, cy - 4.0, r, Color::new(0.95, 0.30, 0.05, a * alpha * pulse));
        }

        let font = self.ui_font.as_ref();
        let f = self.render_scale.factor().max(2) as f32;
        let inv_f = 1.0 / f;

        let draw_centered = |text: &str, y: f32, logical_px: f32, col: Color, glow_strength: f32| {
            let size = (logical_px * f).round().clamp(16.0, 140.0) as u16;
            let tw = measure_text(text, font, size, inv_f).width;
            let tx = cx - tw * 0.5;
            if glow_strength > 0.01 {
                let outer = Color::new(1.0, 0.34, 0.08, 0.28 * glow_strength * alpha);
                let inner = Color::new(1.0, 0.42, 0.10, 0.65 * glow_strength * alpha);
                for &(dx, dy) in &[(-2.2, 0.0), (2.2, 0.0), (0.0, -2.2), (0.0, 2.2)] {
                    draw_text_ex(
                        text,
                        tx + dx,
                        y + dy,
                        TextParams {
                            font,
                            font_size: size,
                            font_scale: inv_f,
                            color: outer,
                            ..Default::default()
                        },
                    );
                }
                for &(dx, dy) in &[
                    (-1.1, 0.0),
                    (1.1, 0.0),
                    (0.0, -1.1),
                    (0.0, 1.1),
                    (-0.8, -0.8),
                    (0.8, 0.8),
                    (-0.8, 0.8),
                    (0.8, -0.8),
                ] {
                    draw_text_ex(
                        text,
                        tx + dx,
                        y + dy,
                        TextParams {
                            font,
                            font_size: size,
                            font_scale: inv_f,
                            color: inner,
                            ..Default::default()
                        },
                    );
                }
            }
            draw_text_ex(
                text,
                tx,
                y,
                TextParams {
                    font,
                    font_size: size,
                    font_scale: inv_f,
                    color: col,
                    ..Default::default()
                },
            );
        };

        // 1. Localized "PORTADO POR" / "PORTED BY" eyebrow
        draw_centered(
            ported_by,
            106.0,
            11.0,
            Color::new(1.0, 0.68, 0.36, 0.92 * alpha),
            0.35,
        );

        // 2. Hero glowing title: "Oficina-do-Berg"
        draw_centered(
            "Oficina-do-Berg",
            148.0,
            34.0,
            Color::new(1.0, 1.0, 1.0, alpha),
            1.0,
        );

        // 3. Animated glowing horizontal accent bar expanding smoothly from center
        let line_prog = smoothstep((frame_f - 10.0) / 30.0);
        let half_w = 136.0 * line_prog;
        if half_w > 1.0 {
            let ly = 163.0;
            draw_rectangle(
                cx - half_w,
                ly - 2.0,
                half_w * 2.0,
                4.0,
                Color::new(1.0, 0.36, 0.08, 0.30 * alpha),
            );
            draw_rectangle(
                cx - half_w,
                ly - 0.8,
                half_w * 2.0,
                1.6,
                Color::new(1.0, 0.62, 0.24, 0.90 * alpha),
            );
            draw_rectangle(
                cx - half_w * 0.45,
                ly - 0.5,
                half_w * 0.90,
                1.0,
                Color::new(1.0, 0.96, 0.88, 0.95 * alpha),
            );
        }

        // 4. GitHub Octocat emblem + URL centered below the divider
        let url_text = "github.com/Oficina-do-Berg";
        let url_size = (12.5 * f).round().clamp(16.0, 72.0) as u16;
        let url_w = measure_text(url_text, font, url_size, inv_f).width;
        let icon_gap = 18.0;
        let total_w = icon_gap + url_w;
        let start_x = cx - total_w * 0.5;
        let icx = start_x + 6.5;
        let icy = 185.0;
        let icon_col = Color::new(1.0, 0.62, 0.28, 0.95 * alpha);
        let head_col = Color::new(0.04, 0.02, 0.02, alpha);
        draw_circle(icx, icy, 6.2, icon_col);
        draw_circle(icx, icy + 0.6, 3.3, head_col);
        draw_triangle(
            vec2(icx - 3.2, icy - 0.8),
            vec2(icx - 2.6, icy - 3.9),
            vec2(icx - 0.6, icy - 2.2),
            head_col,
        );
        draw_triangle(
            vec2(icx + 3.2, icy - 0.8),
            vec2(icx + 2.6, icy - 3.9),
            vec2(icx + 0.6, icy - 2.2),
            head_col,
        );
        draw_rectangle(icx - 1.8, icy + 2.8, 3.6, 3.6, head_col);

        draw_text_ex(
            url_text,
            start_x + icon_gap,
            189.0,
            TextParams {
                font,
                font_size: url_size,
                font_scale: inv_f,
                color: Color::new(0.95, 0.92, 0.90, 0.92 * alpha),
                ..Default::default()
            },
        );

        // 5. Respectful original-game attribution near bottom
        draw_centered(
            "Bloxorz  ·  Original game by Damien Clarke (DX Interactive, 2007)",
            268.0,
            9.2,
            Color::new(0.65, 0.58, 0.54, 0.72 * alpha),
            0.0,
        );
    }

    /// Draws the secret author signature toast triggered by entering passcode `002374` (B-E-R-G).
    pub fn draw_easter_egg_toast(&self, ticks_left: u32, total_ticks: u32, interp: f32) {
        let smoothstep = |x: f32| -> f32 {
            let t = x.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let elapsed = (total_ticks.saturating_sub(ticks_left)) as f32 + interp;
        let rem = (ticks_left as f32 - interp).max(0.0);
        let fade_in = smoothstep(elapsed / 12.0);
        let fade_out = smoothstep(rem / 24.0);
        let alpha = fade_in * fade_out;
        if alpha <= 0.005 {
            return;
        }

        let font = self.ui_font.as_ref();
        let f = self.render_scale.factor().max(2) as f32;
        let inv_f = 1.0 / f;

        let msg = "Oficina-do-Berg  ·  Bloxorz PC Port v1.2  ·  GPLv3";
        let size = (8.6 * f).round().clamp(14.0, 64.0) as u16;
        let tw = measure_text(msg, font, size, inv_f).width;

        let icon_gap = 14.0;
        let pad_x = 12.0;
        let pill_w = pad_x * 2.0 + icon_gap + tw;
        let pill_h = 21.0;
        let cx = self.stage_width * 0.5;
        let x = cx - pill_w * 0.5;
        let y = 268.0 + (1.0 - fade_in) * 6.0;

        // Soft warm outer halo + obsidian backdrop + hairline orange border
        draw_rectangle(
            x - 2.0,
            y - 2.0,
            pill_w + 4.0,
            pill_h + 4.0,
            Color::new(1.0, 0.42, 0.08, 0.16 * alpha),
        );
        draw_rectangle(
            x,
            y,
            pill_w,
            pill_h,
            Color::new(0.055, 0.042, 0.036, 0.94 * alpha),
        );
        draw_rectangle_lines(
            x,
            y,
            pill_w,
            pill_h,
            1.2,
            Color::new(1.0, 0.58, 0.24, 0.80 * alpha),
        );

        // Mini GitHub Octocat emblem
        let icx = x + pad_x + 4.5;
        let icy = y + pill_h * 0.5;
        let icon_col = Color::new(1.0, 0.64, 0.28, 0.96 * alpha);
        let head_col = Color::new(0.055, 0.042, 0.036, alpha);
        draw_circle(icx, icy, 4.6, icon_col);
        draw_circle(icx, icy + 0.5, 2.5, head_col);
        draw_triangle(
            vec2(icx - 2.4, icy - 0.6),
            vec2(icx - 2.0, icy - 3.0),
            vec2(icx - 0.5, icy - 1.6),
            head_col,
        );
        draw_triangle(
            vec2(icx + 2.4, icy - 0.6),
            vec2(icx + 2.0, icy - 3.0),
            vec2(icx + 0.5, icy - 1.6),
            head_col,
        );
        draw_rectangle(icx - 1.4, icy + 2.1, 2.8, 2.8, head_col);

        // Crisp 4x HD signature text
        draw_text_ex(
            msg,
            x + pad_x + icon_gap,
            y + pill_h * 0.5 + 3.0,
            TextParams {
                font,
                font_size: size,
                font_scale: inv_f,
                color: Color::new(1.0, 0.96, 0.92, alpha),
                ..Default::default()
            },
        );
    }

    /// Draws a sleek 4x HD slide-down achievement toast at top-center (auto-suppressed when
    /// RecompLauncher sends `{"t":"quiet"}` so the launcher's own toast is never duplicated).
    pub fn draw_achievement_toast(
        &self,
        toast: &crate::achievements::ActiveToast,
        lang: Language,
        interp: f32,
    ) {
        let smoothstep = |x: f32| -> f32 {
            let t = x.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let elapsed = (toast.total_ticks.saturating_sub(toast.ticks_left)) as f32 + interp;
        let rem = (toast.ticks_left as f32 - interp).max(0.0);
        let fade_in = smoothstep(elapsed / 12.0);
        let fade_out = smoothstep(rem / 20.0);
        let alpha = fade_in * fade_out;
        if alpha <= 0.005 {
            return;
        }

        let font = self.ui_font.as_ref();
        let f = self.render_scale.factor().max(2) as f32;
        let inv_f = 1.0 / f;

        let eyebrow_lbl = match lang {
            Language::Pt => "CONQUISTA DESBLOQUEADA",
            Language::Es => "LOGRO DESBLOQUEADO",
            _ => "ACHIEVEMENT UNLOCKED",
        };
        let eyebrow = format!("{}  ·  +{} PTS", eyebrow_lbl, toast.def.points);
        let title = toast.def.localized_title(lang);
        let desc = toast.def.localized_desc(lang);

        let sz_eye = (6.2 * f).round().clamp(12.0, 48.0) as u16;
        let sz_title = (9.4 * f).round().clamp(16.0, 64.0) as u16;
        let sz_desc = (6.8 * f).round().clamp(12.0, 48.0) as u16;

        let w_eye = measure_text(&eyebrow, font, sz_eye, inv_f).width;
        let w_title = measure_text(title, font, sz_title, inv_f).width;
        let w_desc = measure_text(desc, font, sz_desc, inv_f).width;
        let text_w = w_eye.max(w_title).max(w_desc);

        let icon_area = 28.0;
        let pad_r = 12.0;
        let card_w = (icon_area + text_w + pad_r).clamp(160.0, 320.0);
        let card_h = 34.0;
        let x = self.stage_width * 0.5 - card_w * 0.5;
        let y = 7.0 - (1.0 - fade_in) * 14.0;

        // Soft warm elevation glow + obsidian body + golden-amber rim
        draw_rectangle(
            x - 2.0,
            y - 2.0,
            card_w + 4.0,
            card_h + 4.0,
            Color::new(1.0, 0.56, 0.14, 0.16 * alpha),
        );
        draw_rectangle(
            x,
            y,
            card_w,
            card_h,
            Color::new(0.06, 0.048, 0.04, 0.95 * alpha),
        );
        draw_rectangle_lines(
            x,
            y,
            card_w,
            card_h,
            1.1,
            Color::new(1.0, 0.68, 0.24, 0.84 * alpha),
        );
        // Left golden accent stripe
        draw_rectangle(
            x,
            y,
            2.6,
            card_h,
            Color::new(1.0, 0.72, 0.22, alpha),
        );

        // Golden star medal emblem
        let icx = x + 15.0;
        let icy = y + card_h * 0.5;
        draw_circle(icx, icy, 8.2, Color::new(1.0, 0.62, 0.16, 0.22 * alpha));
        draw_circle(icx, icy, 6.2, Color::new(1.0, 0.72, 0.22, 0.95 * alpha));
        draw_circle(icx, icy, 4.4, Color::new(0.08, 0.055, 0.04, alpha));
        // Inner 4-point diamond star
        let sr = 3.2;
        draw_triangle(
            vec2(icx, icy - sr),
            vec2(icx - sr * 0.65, icy),
            vec2(icx + sr * 0.65, icy),
            Color::new(1.0, 0.84, 0.36, alpha),
        );
        draw_triangle(
            vec2(icx, icy + sr),
            vec2(icx - sr * 0.65, icy),
            vec2(icx + sr * 0.65, icy),
            Color::new(1.0, 0.84, 0.36, alpha),
        );

        let tx = x + icon_area;
        draw_text_ex(
            &eyebrow,
            tx,
            y + 9.5,
            TextParams {
                font,
                font_size: sz_eye,
                font_scale: inv_f,
                color: Color::new(1.0, 0.74, 0.32, 0.95 * alpha),
                ..Default::default()
            },
        );
        draw_text_ex(
            title,
            tx,
            y + 20.5,
            TextParams {
                font,
                font_size: sz_title,
                font_scale: inv_f,
                color: Color::new(1.0, 0.98, 0.95, alpha),
                ..Default::default()
            },
        );
        draw_text_ex(
            desc,
            tx,
            y + 29.5,
            TextParams {
                font,
                font_size: sz_desc,
                font_scale: inv_f,
                color: Color::new(0.76, 0.72, 0.68, 0.92 * alpha),
                ..Default::default()
            },
        );
    }

    pub fn set_language(&mut self, lang: Language) {
        if self.current_language == lang {
            return;
        }
        self.current_language = lang;
        self.localized_textures =
            build_localized_textures(lang, self.font_bytes.as_deref(), &self.base_images);
    }

    pub fn stage_camera(&self, target: RenderTarget) -> Camera2D {
        Camera2D {
            zoom: vec2(2.0 / self.stage_width, 2.0 / self.stage_height),
            target: vec2(self.stage_width * 0.5, self.stage_height * 0.5),
            render_target: Some(target),
            ..Default::default()
        }
    }

    pub fn begin_stage(&self) {
        self.backdrop.set(None);
        set_camera(&self.stage_camera(self.stage_rt.clone()));
        if self.widescreen {
            clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        } else {
            clear_background(BLACK);
        }
    }

    pub fn begin_shadow_pass(&self) {
        set_camera(&self.stage_camera(self.shadow_rt.clone()));
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    }

    pub fn begin_mask_pass(&self) {
        set_camera(&self.stage_camera(self.mask_rt.clone()));
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    }

    pub fn resume_stage(&self) {
        set_camera(&self.stage_camera(self.stage_rt.clone()));
    }

    pub fn composite_masked_shadows(&self) {
        if let Some(mat) = &self.mask_material {
            mat.set_texture("MaskTex", self.mask_rt.texture.clone());
            gl_use_material(mat);
        }
        draw_texture_ex(
            &self.shadow_rt.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(self.stage_width, self.stage_height)),
                ..Default::default()
            },
        );
        gl_use_default_material();
    }

    pub fn present_stage_to_screen(&self) -> (f32, f32, f32, f32) {
        set_default_camera();
        clear_background(BLACK);
        let win_w = screen_width();
        let win_h = screen_height();
        let scale = (win_w / self.stage_width).min(win_h / self.stage_height);
        let draw_w = self.stage_width * scale;
        let draw_h = self.stage_height * scale;
        let ox = (win_w - draw_w) * 0.5;
        let oy = (win_h - draw_h) * 0.5;

        // Natural seamless widescreen sky/glow extension (16:9, 16:10, 21:9, 11:6) with zero stretching!
        if self.widescreen {
            if let Some((bid, cx, flip_x)) = self.backdrop.get() {
                if let Some(bg_tex) = self.textures.get(&bid) {
                    let tint = cx.apply_rgba([255, 255, 255, 255]);
                    if let Some(mat) = &self.widescreen_bg_material {
                        mat.set_uniform(
                            "StageRect",
                            (ox / win_w, oy / win_h, draw_w / win_w, draw_h / win_h),
                        );
                        mat.set_uniform("Tint", (tint[0], tint[1], tint[2], tint[3]));
                        mat.set_uniform("FlipX", if flip_x { 1.0f32 } else { 0.0f32 });
                        gl_use_material(mat);
                        draw_texture_ex(
                            bg_tex,
                            0.0,
                            0.0,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(win_w, win_h)),
                                ..Default::default()
                            },
                        );
                        gl_use_default_material();
                    } else {
                        draw_texture_ex(
                            bg_tex,
                            0.0,
                            0.0,
                            Color::new(tint[0], tint[1], tint[2], tint[3]),
                            DrawTextureParams {
                                dest_size: Some(vec2(win_w, win_h)),
                                flip_x,
                                ..Default::default()
                            },
                        );
                    }
                }
            }
        }

        draw_texture_ex(
            &self.stage_rt.texture,
            ox,
            oy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(draw_w, draw_h)),
                ..Default::default()
            },
        );
        (ox, oy, draw_w, draw_h)
    }

    pub fn screen_to_stage(&self, mx: f32, my: f32) -> (f32, f32) {
        let win_w = screen_width();
        let win_h = screen_height();
        let scale = (win_w / self.stage_width).min(win_h / self.stage_height);
        let draw_w = self.stage_width * scale;
        let draw_h = self.stage_height * scale;
        let ox = (win_w - draw_w) * 0.5;
        let oy = (win_h - draw_h) * 0.5;
        ((mx - ox) / scale, (my - oy) / scale)
    }

    pub fn draw_shape(&self, shape: &ShapeDef, mat: &Matrix2D, cx: &ColorXform) {
        self.draw_shape_clipped(shape, mat, cx, None, (0.0, 0.0));
    }

    pub fn draw_shape_clipped(
        &self,
        shape: &ShapeDef,
        mat: &Matrix2D,
        cx: &ColorXform,
        clip_rect: Option<SwfRect>,
        blur: (f32, f32),
    ) {
        for part in &shape.parts {
            match part {
                ShapePart::BitmapFill {
                    bitmap_id,
                    bounds,
                    matrix: fill_mat,
                    ..
                } => {
                    if *bitmap_id == 30 || *bitmap_id == 320 {
                        let flip_x = (mat.a * fill_mat.a) < 0.0;
                        self.backdrop.set(Some((*bitmap_id, *cx, flip_x)));
                        // In Widescreen mode, Bmp 320 (gameplay sunset sky) is drawn full-screen in
                        // present_stage_to_screen, avoiding the SWF's baked 1px top border hairline.
                        if self.widescreen && *bitmap_id == 320 {
                            continue;
                        }
                    }
                    let Some(orig_tex) = self.textures.get(bitmap_id) else {
                        continue;
                    };
                    let tw = orig_tex.width();
                    let th = orig_tex.height();
                    if tw <= 0.0 || th <= 0.0 {
                        continue;
                    }
                    let is_localized = self.localized_textures.contains_key(bitmap_id);
                    let tex = self.localized_textures.get(bitmap_id).unwrap_or(orig_tex);
                    let inv_fill = fill_mat.invert().unwrap_or_default();
                    let tint_f = cx.apply_rgba([255, 255, 255, 255]);
                    let col: [u8; 4] = [
                        (tint_f[0] * 255.0).round() as u8,
                        (tint_f[1] * 255.0).round() as u8,
                        (tint_f[2] * 255.0).round() as u8,
                        (tint_f[3] * 255.0).round() as u8,
                    ];

                    let is_glow_title = matches!(*bitmap_id, 28 | 33 | 35 | 37 | 39 | 41);
                    let is_black_backed_glow = is_glow_title
                        || matches!(
                            *bitmap_id,
                            118 | 122 | 127 | 131 | 139 | 149 | 170 | 177 | 188 | 192 | 205 | 245 | 309
                        );
                    let has_blur = blur.0 > 0.08 || blur.1 > 0.08;
                    let use_blur_shader = (has_blur || is_glow_title) && clip_rect.is_none();

                    let mut vertices = Vec::with_capacity(4);
                    if let Some(cr) = clip_rect {
                        if mat.b.abs() < 1e-4 && mat.c.abs() < 1e-4 {
                            let wr = transform_rect_world(bounds, mat);
                            let x0 = wr.x_min.max(cr.x_min);
                            let x1 = wr.x_max.min(cr.x_max);
                            let y0 = wr.y_min.max(cr.y_min);
                            let y1 = wr.y_max.min(cr.y_max);
                            if x1 <= x0 || y1 <= y0 {
                                continue;
                            }
                            let inv_world = mat.invert().unwrap_or_default();
                            for (wx, wy) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
                                let (lx, ly) = inv_world.transform_point(wx, wy);
                                let (bx, by) = inv_fill.transform_point(lx, ly);
                                let u = (bx / tw).clamp(0.0, 1.0);
                                let v = (by / th).clamp(0.0, 1.0);
                                vertices.push(Vertex {
                                    position: vec3(wx, wy, 0.0),
                                    uv: vec2(u, v),
                                    color: col,
                                    normal: vec4(0.0, 0.0, 1.0, 0.0),
                                });
                            }
                        }
                    }

                    if vertices.is_empty() {
                        let pad_x = if use_blur_shader { blur.0.clamp(0.0, 28.0) * 0.95 } else { 0.0 };
                        let pad_y = if use_blur_shader { blur.1.clamp(0.0, 28.0) * 0.95 } else { 0.0 };
                        let corners = [
                            (bounds.x_min - pad_x, bounds.y_min - pad_y),
                            (bounds.x_max + pad_x, bounds.y_min - pad_y),
                            (bounds.x_max + pad_x, bounds.y_max + pad_y),
                            (bounds.x_min - pad_x, bounds.y_max + pad_y),
                        ];
                        for (lx, ly) in corners {
                            let (wx, wy) = mat.transform_point(lx, ly);
                            let (bx, by) = inv_fill.transform_point(lx, ly);
                            let (u, v) = if use_blur_shader {
                                (bx / tw, by / th)
                            } else {
                                ((bx / tw).clamp(0.0, 1.0), (by / th).clamp(0.0, 1.0))
                            };
                            vertices.push(Vertex {
                                position: vec3(wx, wy, 0.0),
                                uv: vec2(u, v),
                                color: col,
                                normal: vec4(0.0, 0.0, 1.0, 0.0),
                            });
                        }
                    }

                    let use_hd_shader = !use_blur_shader
                        && self.texture_quality == TextureQuality::Hd
                        && !is_gradient_bg(*bitmap_id)
                        && !is_localized;
                    let mut used_custom_mat = false;
                    if use_blur_shader {
                        if let Some(mat) = &self.blur_tex_material {
                            mat.set_uniform("TexSize", (tw, th));
                            mat.set_uniform(
                                "BlurRadius",
                                (blur.0.clamp(0.0, 28.0), blur.1.clamp(0.0, 28.0)),
                            );
                            mat.set_uniform(
                                "LumaAlpha",
                                if is_black_backed_glow { 1.0f32 } else { 0.0f32 },
                            );
                            gl_use_material(mat);
                            used_custom_mat = true;
                        }
                    } else if use_hd_shader {
                        if let Some(mat) = &self.hd_tex_material {
                            mat.set_uniform("TexSize", (tw, th));
                            mat.set_uniform("Sharpness", 1.0f32);
                            gl_use_material(mat);
                            used_custom_mat = true;
                        }
                    }
                    let mesh = Mesh {
                        vertices,
                        indices: vec![0, 1, 2, 0, 2, 3],
                        texture: Some(tex.clone()),
                    };
                    draw_mesh(&mesh);
                    if used_custom_mat {
                        gl_use_default_material();
                    }
                }
                ShapePart::SolidPoly { color, vertices } => {
                    if vertices.len() < 3 {
                        continue;
                    }
                    let cf = cx.apply_rgba(*color);
                    let col: [u8; 4] = [
                        (cf[0] * 255.0).round() as u8,
                        (cf[1] * 255.0).round() as u8,
                        (cf[2] * 255.0).round() as u8,
                        (cf[3] * 255.0).round() as u8,
                    ];
                    let mut verts = Vec::with_capacity(vertices.len());
                    for &[lx, ly] in vertices {
                        let (wx, wy) = mat.transform_point(lx, ly);
                        verts.push(Vertex {
                            position: vec3(wx, wy, 0.0),
                            uv: vec2(0.0, 0.0),
                            color: col,
                            normal: vec4(0.0, 0.0, 1.0, 0.0),
                        });
                    }
                    let mut indices = Vec::with_capacity((vertices.len() - 2) * 3);
                    for i in 1..(vertices.len() - 1) {
                        indices.push(0);
                        indices.push(i as u16);
                        indices.push((i + 1) as u16);
                    }
                    let mesh = Mesh {
                        vertices: verts,
                        indices,
                        texture: None,
                    };
                    draw_mesh(&mesh);
                }
                ShapePart::StrokeLine {
                    color,
                    width,
                    points,
                } => {
                    if points.len() >= 2 {
                        let cf = cx.apply_rgba(*color);
                        let c = Color::new(cf[0], cf[1], cf[2], cf[3]);
                        let (x0, y0) = mat.transform_point(points[0][0], points[0][1]);
                        let (x1, y1) = mat.transform_point(points[1][0], points[1][1]);
                        draw_line(x0, y0, x1, y1, *width, c);
                    }
                }
            }
        }
    }

    pub fn draw_text(&self, text_def: &TextDef, override_str: Option<&str>, mat: &Matrix2D, cx: &ColorXform) {
        let content = override_str.unwrap_or(&text_def.text);
        if content.is_empty() {
            return;
        }
        // Strip basic HTML tags if present in SWF EditText
        let clean = strip_html(content);
        let cf = cx.apply_rgba(text_def.color);
        let col = Color::new(cf[0], cf[1], cf[2], cf[3]);
        let (wx, wy) = mat.transform_point(text_def.bounds.x_min + 2.0, text_def.bounds.y_min + text_def.font_size + 2.0);
        if let Some(font) = &self.ui_font {
            let f = self.render_scale.factor().max(2) as f32;
            draw_text_ex(
                &clean,
                wx,
                wy,
                TextParams {
                    font: Some(font),
                    font_size: (text_def.font_size * 1.2 * f).round().clamp(16.0, 72.0) as u16,
                    font_scale: 1.0 / f,
                    color: col,
                    ..Default::default()
                },
            );
        } else {
            draw_text(&clean, wx, wy, text_def.font_size * 1.45, col);
        }
    }

    pub fn draw_char(
        &self,
        manifest: &GameManifest,
        char_id: u16,
        frame_1based: u16,
        mat: &Matrix2D,
        cx: &ColorXform,
        ctx: &mut DrawContext,
    ) {
        if let Some(shape) = manifest.shapes.get(&char_id) {
            self.draw_shape_clipped(shape, mat, cx, ctx.clip_rect, ctx.active_blur);
            return;
        }
        if let Some(text_def) = manifest.texts.get(&char_id) {
            self.draw_text(text_def, None, mat, cx);
            return;
        }
        if let Some(btn) = manifest.buttons.get(&char_id) {
            // Compute world hit rect
            let hb = transform_rect_world(&btn.hit_bounds, mat);
            ctx.hit_buttons.push((char_id, hb));
            let is_hovered = ctx.hovered_button == Some(char_id);
            let entries = if is_hovered && ctx.mouse_down && !btn.down.is_empty() {
                &btn.down
            } else if is_hovered && !btn.over.is_empty() {
                &btn.over
            } else {
                &btn.up
            };
            for entry in entries {
                let cm = mat.mul(&entry.matrix);
                let cc = cx.mul(&entry.cxform);
                let sub_frame = self.auto_subframe(manifest, entry.char_id, ctx.anim_tick);
                self.draw_char(manifest, entry.char_id, sub_frame, &cm, &cc, ctx);
            }
            return;
        }
        if let Some(sprite) = manifest.sprites.get(&char_id) {
            self.draw_sprite_frame(manifest, sprite, frame_1based, mat, cx, ctx);
        }
    }

    fn auto_subframe(&self, manifest: &GameManifest, char_id: u16, anim_tick: u32) -> u16 {
        let Some(sp) = manifest.sprites.get(&char_id) else {
            return 1;
        };
        if sp.num_frames <= 1 {
            return 1;
        }
        // Special looping sprites in Bloxorz:
        // Sprite 117 (main menu tumbling block): plays entrance 1..50, then loops 51..59 ("loopa").
        // Frame 60 is empty (Flash gotoAndPlay("loopa")), so never emit frame 60!
        if char_id == 117 {
            if anim_tick < 50 {
                return (anim_tick as u16) + 1;
            } else {
                return 51 + ((anim_tick - 50) % 9) as u16;
            }
        }
        // Sprite 181 (victory stats) & Sprite 1162 (pause menu stats): frame 2 has static display
        // (Sprite 1162 has a blank frame 3, so letting it loop caused the pause stats box to flicker!)
        if matches!(char_id, 181 | 1162) {
            return 2;
        }
        // Sprite 316 (stage title fade): plays once 1..75
        if char_id == 316 {
            return (anim_tick as u16 + 1).min(sp.num_frames);
        }
        // Digit sprites 147 / 315 / 332: stay on frame 1 unless overridden
        if matches!(char_id, 147 | 315 | 332 | 254 | 694 | 4 | 6 | 307 | 308 | 1149) {
            return 1;
        }
        // General decorative looping sprites (like 32, 44, 173, 312 clouds/ambient)
        ((anim_tick % (sp.num_frames as u32)) as u16) + 1
    }

    pub fn draw_sprite_frame(
        &self,
        manifest: &GameManifest,
        sprite: &SpriteDef,
        frame_1based: u16,
        mat: &Matrix2D,
        cx: &ColorXform,
        ctx: &mut DrawContext,
    ) {
        self.draw_sprite_frame_interp(manifest, sprite, frame_1based, frame_1based, mat, cx, ctx);
    }

    pub fn draw_sprite_frame_interp(
        &self,
        manifest: &GameManifest,
        sprite: &SpriteDef,
        frame_1based: u16,
        next_frame_1based: u16,
        mat: &Matrix2D,
        cx: &ColorXform,
        ctx: &mut DrawContext,
    ) {
        if sprite.frames.is_empty() {
            return;
        }
        let idx = (frame_1based.saturating_sub(1) as usize).min(sprite.frames.len() - 1);
        let next_idx = (next_frame_1based.saturating_sub(1) as usize).min(sprite.frames.len() - 1);
        let do_interp = ctx.interp > 0.001 && next_idx != idx;
        let frame = &sprite.frames[idx];
        let next_frame = &sprite.frames[next_idx];
        let children = &frame.children;
        let mut i = 0usize;
        while i < children.len() {
            let ch = &children[i];
            let mut local_mat = ch.matrix;
            let mut local_cx = ch.cxform;
            let mut local_blur = (ch.blur_x, ch.blur_y);
            if do_interp {
                if let Some(nch) = next_frame
                    .children
                    .iter()
                    .find(|c| c.depth == ch.depth && c.char_id == ch.char_id)
                {
                    local_mat = local_mat.lerp(&nch.matrix, ctx.interp);
                    local_cx = local_cx.lerp(&nch.cxform, ctx.interp);
                    local_blur = (
                        ch.blur_x + (nch.blur_x - ch.blur_x) * ctx.interp,
                        ch.blur_y + (nch.blur_y - ch.blur_y) * ctx.interp,
                    );
                } else if (sprite.id == 305
                    || (sprite.id == 182 && matches!(ch.char_id, 29 | 34 | 36 | 38 | 40 | 42)))
                    && ch.clip_depth.is_none()
                    && ch.name.is_none()
                    && manifest.shapes.contains_key(&ch.char_id)
                {
                    // Smooth crossfade for hinged doors (Sprite 305) and BLOXORZ title entrance (Sprite 182)
                    // (never crossfade solid rotating sprites like Sprite 117, which would ghost!)
                    if let Some(nch) = next_frame
                        .children
                        .iter()
                        .find(|c| c.depth == ch.depth && c.clip_depth.is_none() && manifest.shapes.contains_key(&c.char_id))
                    {
                        let base_mat = if sprite.id == 182 && !matches!(ch.char_id, 32 | 169) {
                            ctx.menu_fg_mat.map(|fg| mat.mul(&fg)).unwrap_or(*mat)
                        } else {
                            *mat
                        };
                        let prev_blur = ctx.active_blur;
                        ctx.active_blur = (prev_blur.0.max(ch.blur_x), prev_blur.1.max(ch.blur_y));
                        let cm0 = base_mat.mul(&local_mat);
                        let mut cc0 = cx.mul(&local_cx);
                        cc0.am *= 1.0 - ctx.interp;
                        self.draw_placed_child_resolved(manifest, ch, &cm0, &cc0, ctx);

                        ctx.active_blur = (prev_blur.0.max(nch.blur_x), prev_blur.1.max(nch.blur_y));
                        let cm1 = base_mat.mul(&nch.matrix);
                        let mut cc1 = cx.mul(&nch.cxform);
                        cc1.am *= ctx.interp;
                        self.draw_placed_child_resolved(manifest, nch, &cm1, &cc1, ctx);
                        ctx.active_blur = prev_blur;
                        i += 1;
                        continue;
                    }
                }
            }
            if let Some(name) = &ch.name {
                if let Some(&nx) = ctx.named_x_override.get(name) {
                    local_mat.tx = nx;
                }
            }
            let base_mat = if sprite.id == 182 && !matches!(ch.char_id, 32 | 169) {
                ctx.menu_fg_mat.map(|fg| mat.mul(&fg)).unwrap_or(*mat)
            } else {
                *mat
            };
            let cm = base_mat.mul(&local_mat);
            let cc = cx.mul(&local_cx);
            let prev_blur = ctx.active_blur;
            ctx.active_blur = (prev_blur.0.max(local_blur.0), prev_blur.1.max(local_blur.1));

            // Handle Flash clip_depth masks!
            if let Some(cd) = ch.clip_depth {
                // Gather subsequent children whose depth <= cd
                let mut end = i + 1;
                while end < children.len() && children[end].depth <= cd {
                    end += 1;
                }
                if end > i + 1 {
                    if let Some(mask_shape) = manifest.shapes.get(&ch.char_id) {
                        if ch.char_id == 141 && cm.b.abs() < 1e-4 && cm.c.abs() < 1e-4 {
                            // Fast exact rectangular clip (used by digit strips 147, 315, 332)
                            let prev_clip = ctx.clip_rect;
                            let wr = transform_rect_world(&mask_shape.bounds, &cm);
                            ctx.clip_rect = Some(match prev_clip {
                                Some(p) => SwfRect {
                                    x_min: p.x_min.max(wr.x_min),
                                    x_max: p.x_max.min(wr.x_max),
                                    y_min: p.y_min.max(wr.y_min),
                                    y_max: p.y_max.min(wr.y_max),
                                },
                                None => wr,
                            });
                            for sub in &children[i + 1..end] {
                                self.draw_placed_child_interp(
                                    manifest,
                                    sub,
                                    if do_interp { Some(next_frame) } else { None },
                                    sprite.id == 305,
                                    mat,
                                    cx,
                                    ctx,
                                );
                            }
                            ctx.clip_rect = prev_clip;
                        } else {
                            // Arbitrary polygon clip mask (e.g. Shape 281 door clip, Shape 810 end-hole drop clip)
                            set_camera(&self.stage_camera(self.clip_mask_rt.clone()));
                            clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
                            self.draw_shape(mask_shape, &cm, &ColorXform::identity());

                            set_camera(&self.stage_camera(self.clip_src_rt.clone()));
                            clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
                            for sub in &children[i + 1..end] {
                                self.draw_placed_child_interp(
                                    manifest,
                                    sub,
                                    if do_interp { Some(next_frame) } else { None },
                                    sprite.id == 305,
                                    mat,
                                    cx,
                                    ctx,
                                );
                            }

                            self.resume_stage();
                            if let Some(mat) = &self.mask_material {
                                mat.set_texture("MaskTex", self.clip_mask_rt.texture.clone());
                                gl_use_material(mat);
                            }
                            draw_texture_ex(
                                &self.clip_src_rt.texture,
                                0.0,
                                0.0,
                                WHITE,
                                DrawTextureParams {
                                    dest_size: Some(vec2(self.stage_width, self.stage_height)),
                                    ..Default::default()
                                },
                            );
                            gl_use_default_material();
                        }
                    }
                }
                ctx.active_blur = prev_blur;
                i = end;
                continue;
            }

            self.draw_placed_child_resolved(manifest, ch, &cm, &cc, ctx);
            ctx.active_blur = prev_blur;
            i += 1;
        }
    }

    fn draw_placed_child_interp(
        &self,
        manifest: &GameManifest,
        ch: &PlacedChild,
        next_frame: Option<&crate::assets::SpriteFrame>,
        allow_shape_crossfade: bool,
        parent_mat: &Matrix2D,
        parent_cx: &ColorXform,
        ctx: &mut DrawContext,
    ) {
        let mut local_mat = ch.matrix;
        let mut local_cx = ch.cxform;
        let mut local_blur = (ch.blur_x, ch.blur_y);
        if let Some(nf) = next_frame {
            if let Some(nch) = nf
                .children
                .iter()
                .find(|c| c.depth == ch.depth && c.char_id == ch.char_id)
            {
                local_mat = local_mat.lerp(&nch.matrix, ctx.interp);
                local_cx = local_cx.lerp(&nch.cxform, ctx.interp);
                local_blur = (
                    ch.blur_x + (nch.blur_x - ch.blur_x) * ctx.interp,
                    ch.blur_y + (nch.blur_y - ch.blur_y) * ctx.interp,
                );
            } else if allow_shape_crossfade
                && ch.clip_depth.is_none()
                && ch.name.is_none()
                && manifest.shapes.contains_key(&ch.char_id)
            {
                if let Some(nch) = nf
                    .children
                    .iter()
                    .find(|c| c.depth == ch.depth && c.clip_depth.is_none() && manifest.shapes.contains_key(&c.char_id))
                {
                    let cm0 = parent_mat.mul(&local_mat);
                    let mut cc0 = parent_cx.mul(&local_cx);
                    cc0.am *= 1.0 - ctx.interp;
                    self.draw_placed_child_resolved(manifest, ch, &cm0, &cc0, ctx);

                    let cm1 = parent_mat.mul(&nch.matrix);
                    let mut cc1 = parent_cx.mul(&nch.cxform);
                    cc1.am *= ctx.interp;
                    self.draw_placed_child_resolved(manifest, nch, &cm1, &cc1, ctx);
                    return;
                }
            }
        }
        if let Some(name) = &ch.name {
            if let Some(&nx) = ctx.named_x_override.get(name) {
                local_mat.tx = nx;
            }
        }
        let cm = parent_mat.mul(&local_mat);
        let cc = parent_cx.mul(&local_cx);
        let prev_blur = ctx.active_blur;
        ctx.active_blur = (prev_blur.0.max(local_blur.0), prev_blur.1.max(local_blur.1));
        self.draw_placed_child_resolved(manifest, ch, &cm, &cc, ctx);
        ctx.active_blur = prev_blur;
    }

    fn draw_placed_child_resolved(
        &self,
        manifest: &GameManifest,
        ch: &PlacedChild,
        cm: &Matrix2D,
        cc: &ColorXform,
        ctx: &mut DrawContext,
    ) {
        // Dynamic EditText override (e.g. "typey" Stage 1 / Stage 8 hint)
        if let Some(name) = &ch.name {
            if let Some(txt) = ctx.named_texts.get(name) {
                if let Some(td) = manifest.texts.get(&ch.char_id) {
                    self.draw_text(td, Some(txt), cm, cc);
                    return;
                }
            }
        }

        if let Some(name) = &ch.name {
            if let Some(&f) = ctx.named_frames.get(name) {
                if let Some(&nf) = ctx.named_next_frames.get(name) {
                    if let Some(sp) = manifest.sprites.get(&ch.char_id) {
                        self.draw_sprite_frame_interp(manifest, sp, f, nf, cm, cc, ctx);
                        return;
                    }
                }
                self.draw_char(manifest, ch.char_id, f, cm, cc, ctx);
                return;
            }
        }

        // Main-menu tumbling 3D block (Sprite 117): use crisp smooth 3D rotation when enabled
        // (and zero-ghosting, zero-blank-frame SWF playback otherwise).
        if ch.char_id == 117 {
            let tick = ctx.menu_block_tick.unwrap_or(ctx.anim_tick);
            if tick >= 50 && ctx.smooth_3d_block {
                if let Some(b3d) = &self.block3d {
                    let b = Box3D {
                        x0: 0.0,
                        x1: 1.0,
                        y0: -1.0,
                        y1: 0.0,
                        z0: 0.0,
                        z1: 2.0,
                        roll_axis: RollAxis::None,
                        roll_t: 0.0,
                    };
                    // Calibrated to exact stage center (401.4, 146.0) of Sprite 117 F51..F59
                    let screen_offset = vec2(cm.tx - 1.0, cm.ty - 131.0);
                    let tumble_t = (tick - 50) as f32 + ctx.interp;
                    let tumble_angle = tumble_t * (std::f32::consts::PI / 9.0);
                    b3d.draw_falling_block(&b, screen_offset, tumble_angle, RollAxis::Down);
                    return;
                }
            }
            if let Some(sp) = manifest.sprites.get(&117) {
                let f0 = self.auto_subframe(manifest, 117, tick);
                self.draw_sprite_frame(manifest, sp, f0, cm, cc, ctx);
                return;
            }
        }

        // For looping/decorative sub-sprites (32, 44, 173, 312, 316), interpolate smoothly!
        if let Some(sp) = manifest.sprites.get(&ch.char_id) {
            let f0 = self.auto_subframe(manifest, ch.char_id, ctx.anim_tick);
            let f1 = self.auto_subframe(manifest, ch.char_id, ctx.anim_tick.wrapping_add(1));
            self.draw_sprite_frame_interp(manifest, sp, f0, f1, cm, cc, ctx);
            return;
        }

        self.draw_char(manifest, ch.char_id, 1, cm, cc, ctx);
    }
}

fn transform_rect_world(r: &SwfRect, m: &Matrix2D) -> SwfRect {
    let pts = [
        m.transform_point(r.x_min, r.y_min),
        m.transform_point(r.x_max, r.y_min),
        m.transform_point(r.x_max, r.y_max),
        m.transform_point(r.x_min, r.y_max),
    ];
    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    for (x, y) in pts {
        x_min = x_min.min(x);
        x_max = x_max.max(x);
        y_min = y_min.min(y);
        y_max = y_max.max(y);
    }
    SwfRect {
        x_min,
        x_max,
        y_min,
        y_max,
    }
}

fn strip_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}
