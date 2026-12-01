// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use crate::settings::Language;
use fontdue::{Font, FontSettings};
use macroquad::prelude::{FilterMode, Texture2D};
use std::collections::HashMap;
use std::path::PathBuf;

mod packs;

/// All localized dynamic text strings for a given language (F2 overlay + Stage 1/8 hints).
#[allow(dead_code)]
pub struct UiStrings {
    pub f2_title: &'static str,
    pub f2_language: &'static str,
    pub f2_fps_limit: &'static str,
    pub f2_smooth_3d: &'static str,
    pub f2_interp: &'static str,
    pub f2_show_fps: &'static str,
    pub f2_fullscreen: &'static str,
    pub f2_close: &'static str,
    pub f2_footer: &'static str,
    pub val_smooth_3d_on: &'static str,
    pub val_smooth_3d_off: &'static str,
    pub val_enabled: &'static str,
    pub val_disabled: &'static str,
    pub val_on: &'static str,
    pub val_off: &'static str,
    pub val_windowed: &'static str,
    pub val_fullscreen: &'static str,
    pub hint_stage_1: &'static str,
    pub hint_stage_8: &'static str,
    pub btn_continue: &'static str,
    pub f2_resolution: &'static str,
    pub f2_textures: &'static str,
    pub f2_widescreen: &'static str,
    pub val_widescreen_on: &'static str,
    pub val_widescreen_off: &'static str,
    pub btn_settings: &'static str,
    pub intro_ported_by: &'static str,
    pub f2_header: &'static str,
    pub sec_general: &'static str,
    pub sec_video: &'static str,
    pub sec_perf: &'static str,
}

pub fn ui_strings(lang: Language) -> &'static UiStrings {
    static EN: UiStrings = UiStrings {
        f2_title: "BLOXORZ PC PORT - SETTINGS (F2)",
        f2_language: "Language",
        f2_fps_limit: "FPS Limit",
        f2_smooth_3d: "Smooth 3D Block",
        f2_interp: "Animation Interpolation",
        f2_show_fps: "Show FPS Counter",
        f2_fullscreen: "Fullscreen (F11)",
        f2_close: "Close Menu",
        f2_footer: "Arrows/Mouse: change   |   F2 or ESC: close",
        val_smooth_3d_on: "On (3D Smooth)",
        val_smooth_3d_off: "Off (Classic SWF)",
        val_enabled: "Enabled",
        val_disabled: "Disabled",
        val_on: "On",
        val_off: "Off",
        val_windowed: "Windowed",
        val_fullscreen: "Fullscreen",
        hint_stage_1: "Use the up, down, left and right arrow keys to move your block around.",
        hint_stage_8: "Remember to use the Spacebar to toggle between the two small blocks.",
        btn_continue: "Continue",
        f2_resolution: "Internal Resolution",
        f2_textures: "Texture Quality",
        f2_widescreen: "Widescreen Mode",
        val_widescreen_on: "Natural (No Stretch)",
        val_widescreen_off: "Original (11:6 Bars)",
        btn_settings: "Settings (F2)",
        intro_ported_by: "PORTED BY",
        f2_header: "Settings",
        sec_general: "GENERAL",
        sec_video: "DISPLAY & GRAPHICS",
        sec_perf: "PERFORMANCE & MOTION",
    };

    static ES: UiStrings = UiStrings {
        f2_title: "BLOXORZ PC PORT - AJUSTES (F2)",
        f2_language: "Idioma",
        f2_fps_limit: "Límite de FPS",
        f2_smooth_3d: "Bloque 3D Suave",
        f2_interp: "Interpolación de Animación",
        f2_show_fps: "Mostrar Contador de FPS",
        f2_fullscreen: "Pantalla Completa (F11)",
        f2_close: "Cerrar Menú",
        f2_footer: "Flechas/Ratón: cambiar   |   F2 o ESC: cerrar",
        val_smooth_3d_on: "Activado (3D Suave)",
        val_smooth_3d_off: "Desactivado (SWF Clásico)",
        val_enabled: "Activada",
        val_disabled: "Desactivada",
        val_on: "Sí",
        val_off: "No",
        val_windowed: "Ventana",
        val_fullscreen: "Completa",
        hint_stage_1: "Usa las flechas arriba, abajo, izquierda y derecha para mover el bloque.",
        hint_stage_8: "Recuerda usar la barra espaciadora para cambiar entre los dos bloques pequeños.",
        btn_continue: "Continuar",
        f2_resolution: "Resolución Interna",
        f2_textures: "Calidad de Texturas",
        f2_widescreen: "Modo Panorámico",
        val_widescreen_on: "Natural (Sin Estirar)",
        val_widescreen_off: "Original (11:6)",
        btn_settings: "Ajustes (F2)",
        intro_ported_by: "PORTEADO POR",
        f2_header: "Ajustes",
        sec_general: "GENERAL",
        sec_video: "PANTALLA Y GRÁFICOS",
        sec_perf: "RENDIMIENTO Y FLUIDEZ",
    };

    static PT: UiStrings = UiStrings {
        f2_title: "BLOXORZ PC PORT - CONFIGURAÇÕES (F2)",
        f2_language: "Idioma",
        f2_fps_limit: "Limite de FPS",
        f2_smooth_3d: "Bloco 3D Suave",
        f2_interp: "Interpolação de Animação",
        f2_show_fps: "Mostrar Contador FPS",
        f2_fullscreen: "Tela Cheia (F11)",
        f2_close: "Fechar Menu",
        f2_footer: "Setas/Mouse: alterar   |   F2 ou ESC: fechar",
        val_smooth_3d_on: "Ligado (3D Suave)",
        val_smooth_3d_off: "Desligado (SWF Clássico)",
        val_enabled: "Ativada",
        val_disabled: "Desativada",
        val_on: "Ligado",
        val_off: "Desligado",
        val_windowed: "Janela",
        val_fullscreen: "Tela Cheia",
        hint_stage_1: "Use as setas para cima, baixo, esquerda e direita para mover o bloco.",
        hint_stage_8: "Lembre-se de usar a barra de espaço para alternar entre os dois blocos pequenos.",
        btn_continue: "Continuar",
        f2_resolution: "Resolução Interna",
        f2_textures: "Qualidade das Texturas",
        f2_widescreen: "Modo Widescreen",
        val_widescreen_on: "Natural (Sem Esticar)",
        val_widescreen_off: "Original (11:6)",
        btn_settings: "Configurações (F2)",
        intro_ported_by: "PORTADO POR",
        f2_header: "Configurações",
        sec_general: "GERAL",
        sec_video: "TELA E GRÁFICOS",
        sec_perf: "DESEMPENHO E FLUIDEZ",
    };

    match lang {
        Language::En => &EN,
        Language::Es => &ES,
        Language::Pt => &PT,
        Language::Fr => &packs::FR_UI,
        Language::De => &packs::DE_UI,
        Language::It => &packs::IT_UI,
        Language::Ru => &packs::RU_UI,
        Language::Pl => &packs::PL_UI,
        Language::Tr => &packs::TR_UI,
        Language::Nl => &packs::NL_UI,
    }
}

/// Label for the main-menu "Continue" button, e.g. "Continuar - Fase 12".
pub fn continue_label(lang: Language, level: usize) -> String {
    let word = match locale_texts(lang) {
        Some(l) => {
            let lower = l.stage_title.to_lowercase();
            let mut c = lower.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        }
        None => "Stage".to_string(),
    };
    format!("{} - {} {}", ui_strings(lang).btn_continue, word, level)
}

/// Loads a crisp geometric bold TrueType font from the OS font folder so we get full
/// Spanish/Portuguese Latin-1 accents without embedding copyrighted font files in source code.
pub fn load_system_font_bytes() -> Option<Vec<u8>> {
    let mut dirs = Vec::new();
    if let Ok(windir) = std::env::var("WINDIR") {
        dirs.push(PathBuf::from(windir).join("Fonts"));
    }
    // Windows
    dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
    // macOS
    dirs.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
    dirs.push(PathBuf::from("/System/Library/Fonts"));
    dirs.push(PathBuf::from("/Library/Fonts"));
    // Linux (Debian/Ubuntu, Arch, Fedora, SteamOS, etc.)
    dirs.push(PathBuf::from("/usr/share/fonts/truetype/dejavu"));
    dirs.push(PathBuf::from("/usr/share/fonts/truetype/liberation"));
    dirs.push(PathBuf::from("/usr/share/fonts/truetype/noto"));
    dirs.push(PathBuf::from("/usr/share/fonts/truetype/freefont"));
    dirs.push(PathBuf::from("/usr/share/fonts/TTF"));
    dirs.push(PathBuf::from("/usr/share/fonts/dejavu"));
    dirs.push(PathBuf::from("/usr/share/fonts/dejavu-sans-fonts"));
    dirs.push(PathBuf::from("/usr/share/fonts/liberation"));
    dirs.push(PathBuf::from("/usr/share/fonts/liberation-sans"));
    dirs.push(PathBuf::from("/usr/share/fonts/noto"));
    dirs.push(PathBuf::from("/usr/share/fonts/google-noto"));

    let candidates = [
        // Windows
        "segoeuib.ttf",
        "tahomabd.ttf",
        "arialbd.ttf",
        "segoeui.ttf",
        "arial.ttf",
        // macOS
        "Arial Bold.ttf",
        "Verdana Bold.ttf",
        "SFNS.ttf",
        "Arial.ttf",
        // Linux
        "DejaVuSans-Bold.ttf",
        "LiberationSans-Bold.ttf",
        "NotoSans-Bold.ttf",
        "FreeSansBold.ttf",
        "DejaVuSans.ttf",
        "LiberationSans-Regular.ttf",
        "NotoSans-Regular.ttf",
    ];

    for dir in &dirs {
        for name in &candidates {
            let p = dir.join(name);
            if let Ok(bytes) = std::fs::read(&p) {
                return Some(bytes);
            }
        }
    }
    None
}

#[derive(Clone, Copy)]
enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy)]
enum Style {
    /// White text with Bloxorz's signature fiery orange-red outer glow on opaque black bg
    GlowWhite { glow_radius: usize, glow_gain: f32 },
    /// White text with orange-red glow on transparent bg (for HUD hover button over the orange sky)
    GlowTransparent { glow_radius: usize, glow_gain: f32 },
    /// Crisp dark text on transparent bg (for HUD labels sitting over the orange sky)
    HudDark,
}

struct MaskCanvas {
    w: usize,
    h: usize,
    alpha: Vec<f32>,
}

impl MaskCanvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            alpha: vec![0.0; w * h],
        }
    }

    fn measure_line(font: &Font, text: &str, px: f32, tracking: f32) -> f32 {
        let mut w = 0.0f32;
        let mut prev: Option<char> = None;
        for ch in text.chars() {
            if let Some(p) = prev {
                if let Some(k) = font.horizontal_kern(p, ch, px) {
                    w += k;
                }
            }
            let m = font.metrics(ch, px);
            w += m.advance_width + tracking;
            prev = Some(ch);
        }
        w.max(0.0)
    }

    fn draw_line(
        &mut self,
        font: &Font,
        text: &str,
        x_anchor: f32,
        baseline_y: f32,
        px: f32,
        tracking: f32,
        align: Align,
    ) {
        let line_w = Self::measure_line(font, text, px, tracking);
        let mut cursor_x = match align {
            Align::Left => x_anchor,
            Align::Center => x_anchor - line_w * 0.5,
            Align::Right => x_anchor - line_w,
        };
        let mut prev: Option<char> = None;
        for ch in text.chars() {
            if let Some(p) = prev {
                if let Some(k) = font.horizontal_kern(p, ch, px) {
                    cursor_x += k;
                }
            }
            let (metrics, bitmap) = font.rasterize(ch, px);
            let gx = cursor_x.round() as isize + metrics.xmin as isize;
            let gy = baseline_y.round() as isize - metrics.height as isize - metrics.ymin as isize;

            for row in 0..metrics.height {
                let py = gy + row as isize;
                if py < 0 || py >= self.h as isize {
                    continue;
                }
                for col in 0..metrics.width {
                    let px_i = gx + col as isize;
                    if px_i < 0 || px_i >= self.w as isize {
                        continue;
                    }
                    let cov = bitmap[row * metrics.width + col] as f32 / 255.0;
                    let idx = (py as usize) * self.w + (px_i as usize);
                    // Porter-Duff over on alpha mask
                    self.alpha[idx] = 1.0 - (1.0 - self.alpha[idx]) * (1.0 - cov);
                }
            }

            cursor_x += metrics.advance_width + tracking;
            prev = Some(ch);
        }
    }

    fn draw_line_fit(
        &mut self,
        font: &Font,
        text: &str,
        x_anchor: f32,
        baseline_y: f32,
        mut px: f32,
        max_w: f32,
        tracking: f32,
        align: Align,
    ) {
        let w = Self::measure_line(font, text, px, tracking);
        if w > max_w && w > 1.0 {
            px *= (max_w / w).max(0.60);
        }
        self.draw_line(font, text, x_anchor, baseline_y, px, tracking, align);
    }

    /// Word-wraps `text` into lines; `None` entries are blank paragraph gaps.
    fn wrap_layout(font: &Font, text: &str, max_w: f32, px: f32) -> Vec<Option<String>> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            if paragraph.trim().is_empty() {
                lines.push(None);
                continue;
            }
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                let candidate = if line.is_empty() {
                    word.to_string()
                } else {
                    format!("{} {}", line, word)
                };
                if !line.is_empty() && Self::measure_line(font, &candidate, px, 0.3) > max_w {
                    lines.push(Some(std::mem::take(&mut line)));
                    line = word.to_string();
                } else {
                    line = candidate;
                }
            }
            if !line.is_empty() {
                lines.push(Some(line));
            }
        }
        lines
    }

    fn layout_height(lines: &[Option<String>], line_h: f32) -> f32 {
        let mut h = 0.0;
        for l in lines {
            h += if l.is_some() { line_h } else { line_h * 0.72 };
        }
        h
    }

    /// Wraps text and automatically shrinks the font until the block fits in `max_h` pixels
    /// (long German / Russian / Polish translations still fit inside the original 377x136 slides).
    fn draw_wrapped(
        &mut self,
        font: &Font,
        text: &str,
        x_left: f32,
        start_y: f32,
        max_w: f32,
        px: f32,
        line_h: f32,
        max_h: f32,
        align: Align,
    ) {
        let mut scale = 1.0f32;
        let mut lines = Self::wrap_layout(font, text, max_w, px);
        while scale > 0.62 && Self::layout_height(&lines, line_h * scale) - line_h * scale + 1.0 > max_h {
            scale -= 0.04;
            lines = Self::wrap_layout(font, text, max_w, px * scale);
        }
        let px = px * scale;
        let line_h = line_h * scale;
        let anchor_x = match align {
            Align::Left => x_left,
            Align::Center => x_left + max_w * 0.5,
            Align::Right => x_left + max_w,
        };
        let mut y = start_y;
        for l in &lines {
            match l {
                Some(s) => {
                    self.draw_line(font, s, anchor_x, y, px, 0.3, align);
                    y += line_h;
                }
                None => y += line_h * 0.72,
            }
        }
    }

    fn to_rgba(&self, style: Style, _base: Option<&image::RgbaImage>) -> Vec<u8> {
        let mut out = vec![0u8; self.w * self.h * 4];
        match style {
            Style::HudDark => {
                // Transparent background so localized HUD text blends seamlessly over Bmp 320 sunset sky!
                for i in 0..self.w * self.h {
                    let a = self.alpha[i].clamp(0.0, 1.0);
                    out[i * 4] = 16;
                    out[i * 4 + 1] = 6;
                    out[i * 4 + 2] = 0;
                    out[i * 4 + 3] = (a * 255.0).round() as u8;
                }
            }
            Style::GlowTransparent {
                glow_radius,
                glow_gain,
            } => {
                let glow = blur_mask(&self.alpha, self.w, self.h, glow_radius);
                for i in 0..self.w * self.h {
                    let fg = self.alpha[i].clamp(0.0, 1.0);
                    let ga = (glow[i] * glow_gain).clamp(0.0, 1.0);
                    let out_a = fg + ga * (1.0 - fg);
                    if out_a > 1e-4 {
                        let r = (255.0 * fg + 255.0 * ga * (1.0 - fg)) / out_a;
                        let g = (255.0 * fg + 130.0 * ga * (1.0 - fg)) / out_a;
                        let b = (255.0 * fg + 40.0 * ga * (1.0 - fg)) / out_a;
                        out[i * 4] = r.round().clamp(0.0, 255.0) as u8;
                        out[i * 4 + 1] = g.round().clamp(0.0, 255.0) as u8;
                        out[i * 4 + 2] = b.round().clamp(0.0, 255.0) as u8;
                        out[i * 4 + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
            Style::GlowWhite {
                glow_radius,
                glow_gain,
            } => {
                let glow = blur_mask(&self.alpha, self.w, self.h, glow_radius);
                for i in 0..self.w * self.h {
                    let fg = self.alpha[i].clamp(0.0, 1.0);
                    let ga = (glow[i] * glow_gain).clamp(0.0, 1.0);
                    // Composite white text over warm Bloxorz orange-red glow (255, 86, 22),
                    // on the same opaque black background as the original SWF bitmaps.
                    let r = 255.0 * fg + 255.0 * ga * (1.0 - fg);
                    let g = 255.0 * fg + 86.0 * ga * (1.0 - fg);
                    let b = 255.0 * fg + 22.0 * ga * (1.0 - fg);
                    out[i * 4] = r.round().clamp(0.0, 255.0) as u8;
                    out[i * 4 + 1] = g.round().clamp(0.0, 255.0) as u8;
                    out[i * 4 + 2] = b.round().clamp(0.0, 255.0) as u8;
                    out[i * 4 + 3] = 255;
                }
            }
        }
        out
    }
}

fn blur_mask(src: &[f32], w: usize, h: usize, radius: usize) -> Vec<f32> {
    if radius == 0 {
        return src.to_vec();
    }
    let sigma = (radius as f32 * 0.48).max(0.8);
    let mut kernel = Vec::with_capacity(radius * 2 + 1);
    let mut sum = 0.0f32;
    for k in -(radius as isize)..=(radius as isize) {
        let v = (-(k * k) as f32 / (2.0 * sigma * sigma)).exp();
        kernel.push(v);
        sum += v;
    }
    for v in &mut kernel {
        *v /= sum;
    }

    // Horizontal pass
    let mut tmp = vec![0.0f32; w * h];
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut acc = 0.0f32;
            for (ki, &kv) in kernel.iter().enumerate() {
                let sx = x as isize + ki as isize - radius as isize;
                if sx >= 0 && sx < w as isize {
                    acc += src[row + sx as usize] * kv;
                }
            }
            tmp[row + x] = acc;
        }
    }

    // Vertical pass
    let mut dst = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0f32;
            for (ki, &kv) in kernel.iter().enumerate() {
                let sy = y as isize + ki as isize - radius as isize;
                if sy >= 0 && sy < h as isize {
                    acc += tmp[(sy as usize) * w + x] * kv;
                }
            }
            dst[y * w + x] = acc;
        }
    }
    dst
}

struct BitmapLocale {
    start_new_game: &'static str,
    load_stage: &'static str,
    toggle_sound: &'static str,
    credits_btn: &'static str,
    type_passcode: &'static str,
    enter_btn: &'static str,
    credits_body: &'static str,
    congratulations: &'static str,
    victory_header: &'static str,
    victory_moves: &'static str,
    victory_time: &'static str,
    victory_fails: &'static str,
    next_btn: &'static str,
    back_to_menu: &'static str,
    skip_instructions: &'static str,
    prev_btn: &'static str,
    start_btn: &'static str,
    stage_title: &'static str,
    hud_menu: &'static str,
    hud_passcode: &'static str,
    hud_moves: &'static str,
    return_to_game: &'static str,
    quit_to_menu: &'static str,
    pause_stage: &'static str,
    pause_attempts: &'static str,
    pause_time: &'static str,
    slides: [&'static str; 9],
}

fn locale_texts(lang: Language) -> Option<&'static BitmapLocale> {
    // English: same wording as the original SWF bitmaps (transcribed 1:1), but re-rendered with
    // the crisp 3x-supersampled vector pipeline instead of the blurry 133x22 pixel bitmaps.
    static EN_HD: BitmapLocale = BitmapLocale {
        start_new_game: "Start New Game",
        load_stage: "Load Stage",
        toggle_sound: "Toggle Sound",
        credits_btn: "Credits",
        type_passcode: "Type passcode:",
        enter_btn: "Enter",
        credits_body: "All graphics, audio, actionscript and puzzles\nin Bloxorz created by Damien Clarke,\nDX Interactive, 21st June 2007.",
        congratulations: "CONGRATULATIONS!",
        victory_header: "You completed the 33 stages of Bloxorz!",
        victory_moves: "Moves Taken:",
        victory_time: "Time Taken:",
        victory_fails: "Failed Attempts:",
        next_btn: "Next >",
        back_to_menu: "< Back to Menu",
        skip_instructions: "Skip Instructions >",
        prev_btn: "< Prev",
        start_btn: "Start >",
        stage_title: "STAGE",
        hud_menu: "Menu",
        hud_passcode: "Passcode:",
        hud_moves: "Moves:",
        return_to_game: "Return to Game",
        quit_to_menu: "Quit to Menu",
        pause_stage: "Stage:",
        pause_attempts: "Attempts:",
        pause_time: "Time:",
        slides: [
            "The aim of the game is to get the block to fall into the square hole at the end of each stage.\nThere are 33 stages to complete.",
            "To move the block around the world, use the left, right, up and down arrow keys (or WASD).\n\nBe careful not to fall off the edges - the level will be restarted if this happens.",
            "Bridges and switches are located in many levels. The switches are activated when they are pressed down by the block.\n\nYou do not need to stay resting on the switch to keep bridges closed.",
            "There are two types of switches:\n'Heavy' X-shaped ones and 'Soft' round ones.\n\nSoft switches are activated when any part of your block presses it. Hard switches require much more pressure, so your block must be standing on its end to activate it.",
            "When activated, each switch may behave differently. Some will swap the bridges from open to closed to open each time it is used. Some will only ever make certain bridges open, and activating it again will not make it close.\n\nGreen or red coloured squares will flash to indicate which bridges are being operated.",
            "Orange tiles are more fragile than the rest of the land.\n\nIf your block stands up vertically on an orange tile, the tile will give way and your block will fall.",
            "Finally there is a third type of switch shaped like this: ( )\n\nIt teleports your block to different locations, splitting it into two smaller blocks at the same time. These can be controlled individually and will rejoin into a normal block when both are placed next to each other.",
            "You can select which small block to use at any time by pressing the spacebar.\n\nSmall blocks can still operate soft switches, but they aren't big enough to activate heavy switches. Also small blocks cannot go through the exit hole - only a complete block can finish the stage.",
            "Remember the passcode for each stage. It is located in the top right corner.\n\nYou can skip straight back to each stage later on by going to 'Load Stage' in the main menu and entering the 6 digit level code.\n\nEnjoy!",
        ],
    };

    static ES: BitmapLocale = BitmapLocale {
        start_new_game: "Nueva Partida",
        load_stage: "Cargar Nivel",
        toggle_sound: "Alternar Sonido",
        credits_btn: "Créditos",
        type_passcode: "Código:",
        enter_btn: "Entrar",
        credits_body: "Todos los gráficos, audio, código y puzles\nde Bloxorz creados por Damien Clarke,\nDX Interactive, 21 de junio de 2007.",
        congratulations: "¡FELICIDADES!",
        victory_header: "¡Completaste los 33 niveles de Bloxorz!",
        victory_moves: "Movimientos:",
        victory_time: "Tiempo total:",
        victory_fails: "Intentos fallidos:",
        next_btn: "Siguiente >",
        back_to_menu: "< Volver al Menú",
        skip_instructions: "Saltar Instrucciones >",
        prev_btn: "< Anterior",
        start_btn: "Iniciar >",
        stage_title: "NIVEL",
        hud_menu: "Menú",
        hud_passcode: "Código:",
        hud_moves: "Movs.:",
        return_to_game: "Volver al Juego",
        quit_to_menu: "Salir al Menú",
        pause_stage: "Nivel:",
        pause_attempts: "Intentos:",
        pause_time: "Tiempo:",
        slides: [
            "El objetivo del juego es hacer que el bloque caiga en el agujero cuadrado al final de cada nivel.\nHay 33 niveles por completar.",
            "Para mover el bloque por el escenario, usa las flechas izquierda, derecha, arriba y abajo (o WASD).\n\nTen cuidado de no caer por los bordes: el nivel se reiniciará si esto ocurre.",
            "Muchos niveles tienen puentes e interruptores. Los interruptores se activan al ser presionados por el bloque.\n\nNo necesitas quedarte sobre el interruptor para mantener los puentes abiertos.",
            "Hay dos tipos de interruptores:\nlos 'pesados' en forma de X y los 'suaves' redondos.\n\nLos suaves se activan con cualquier parte del bloque. Los pesados requieren más presión: el bloque debe quedar de pie sobre ellos.",
            "Al activarse, cada interruptor actúa de forma distinta. Algunos alternan puentes entre abierto y cerrado. Otros solo abren ciertos puentes y no los vuelven a cerrar.\n\nCuadros verdes o rojos parpadearán para indicar qué puentes se activaron.",
            "Las losas naranjas son más frágiles que el resto del suelo.\n\nSi tu bloque queda de pie verticalmente sobre una losa naranja, esta cederá y tu bloque caerá.",
            "Por último, hay un tercer tipo de interruptor con esta forma: ( )\n\nTeletransporta tu bloque a distintos lugares y lo divide en dos bloques pequeños. Se controlan por separado y vuelven a unirse al quedar juntos.",
            "Puedes elegir qué bloque pequeño controlar en cualquier momento pulsando la barra espaciadora.\n\nLos bloques pequeños activan interruptores suaves, pero no los pesados, y tampoco pueden entrar en el agujero final: solo el bloque completo termina el nivel.",
            "Recuerda el código de cada nivel. Aparece en la esquina superior derecha.\n\nPuedes volver directo a ese nivel después yendo a 'Cargar Nivel' en el menú principal e introduciendo el código de 6 dígitos.\n\n¡Disfruta!",
        ],
    };

    static PT: BitmapLocale = BitmapLocale {
        start_new_game: "Novo Jogo",
        load_stage: "Carregar Fase",
        toggle_sound: "Alternar Som",
        credits_btn: "Créditos",
        type_passcode: "Digite a senha:",
        enter_btn: "Confirmar",
        credits_body: "Todos os gráficos, áudio, código e enigmas\nde Bloxorz criados por Damien Clarke,\nDX Interactive, 21 de junho de 2007.",
        congratulations: "PARABÉNS!",
        victory_header: "Você completou as 33 fases de Bloxorz!",
        victory_moves: "Movimentos:",
        victory_time: "Tempo total:",
        victory_fails: "Tentativas falhas:",
        next_btn: "Próximo >",
        back_to_menu: "< Voltar ao Menu",
        skip_instructions: "Pular Instruções >",
        prev_btn: "< Anterior",
        start_btn: "Iniciar >",
        stage_title: "FASE",
        hud_menu: "Menu",
        hud_passcode: "Senha:",
        hud_moves: "Movs.:",
        return_to_game: "Voltar ao Jogo",
        quit_to_menu: "Sair ao Menu",
        pause_stage: "Fase:",
        pause_attempts: "Tentativas:",
        pause_time: "Tempo:",
        slides: [
            "O objetivo do jogo é fazer o bloco cair no buraco quadrado no final de cada fase.\nHá 33 fases para completar.",
            "Para mover o bloco pelo cenário, use as setas esquerda, direita, cima e baixo (ou WASD).\n\nCuidado para não cair pelas bordas: a fase será reiniciada se isso acontecer.",
            "Muitas fases têm pontes e interruptores. Os interruptores são ativados quando pressionados pelo bloco.\n\nVocê não precisa permanecer sobre o interruptor para manter as pontes abertas.",
            "Existem dois tipos de interruptores:\nos 'pesados' em forma de X e os 'leves' redondos.\n\nOs leves são ativados por qualquer parte do bloco. Os pesados exigem mais pressão: o bloco precisa ficar em pé sobre eles.",
            "Ao serem ativados, cada interruptor pode agir diferente. Alguns alternam pontes entre aberto e fechado. Outros apenas abrem certas pontes e não as fecham novamente.\n\nQuadrados verdes ou vermelhos piscarão indicando quais pontes foram acionadas.",
            "Os pisos laranja são mais frágeis que o restante do chão.\n\nSe o seu bloco ficar em pé na vertical sobre um piso laranja, ele vai quebrar e seu bloco cairá.",
            "Por fim, há um terceiro tipo de interruptor com este formato: ( )\n\nEle teletransporta seu bloco para locais diferentes, dividindo-o em dois blocos menores. Eles são controlados separadamente e voltam a se unir ao encostarem um no outro.",
            "Você pode alternar entre os dois blocos pequenos a qualquer momento pressionando a barra de espaço.\n\nBlocos pequenos acionam interruptores leves, mas não os pesados, e não podem cair no buraco final: apenas o bloco completo conclui a fase.",
            "Anote a senha de cada fase. Ela fica no canto superior direito.\n\nVocê pode voltar direto para essa fase depois indo em 'Carregar Fase' no menu principal e digitando o código de 6 dígitos.\n\nBom jogo!",
        ],
    };

    match lang {
        Language::En => Some(&EN_HD),
        Language::Es => Some(&ES),
        Language::Pt => Some(&PT),
        Language::Fr => Some(&packs::FR_BMP),
        Language::De => Some(&packs::DE_BMP),
        Language::It => Some(&packs::IT_BMP),
        Language::Ru => Some(&packs::RU_BMP),
        Language::Pl => Some(&packs::PL_BMP),
        Language::Tr => Some(&packs::TR_BMP),
        Language::Nl => Some(&packs::NL_BMP),
    }
}

/// Generates 2x supersampled localized Texture2D replacements for all 32 SWF UI text bitmaps.
/// For `Language::En` the original wording is re-rendered with the same crisp pipeline (HD text).
pub fn build_localized_textures(
    lang: Language,
    font_bytes: Option<&[u8]>,
    bases: &HashMap<u16, image::RgbaImage>,
) -> HashMap<u16, Texture2D> {
    build_localized_rgba(lang, font_bytes, bases)
        .into_iter()
        .map(|(id, (w, h, rgba))| {
            let tex = Texture2D::from_rgba8(w as u16, h as u16, &rgba);
            tex.set_filter(FilterMode::Linear);
            (id, tex)
        })
        .collect()
}

/// Pure-CPU rasterizer producing `(width, height, rgba8)` for every localized UI bitmap.
pub fn build_localized_rgba(
    lang: Language,
    font_bytes: Option<&[u8]>,
    bases: &HashMap<u16, image::RgbaImage>,
) -> HashMap<u16, (usize, usize, Vec<u8>)> {
    let mut map = HashMap::new();
    let Some(loc) = locale_texts(lang) else {
        return map;
    };
    let Some(bytes) = font_bytes else {
        return map;
    };
    let Ok(font) = Font::from_bytes(bytes, FontSettings::default()) else {
        return map;
    };

    const S: usize = 3; // 3x supersampling for razor-sharp HD/4K typography & glow
    const SF: f32 = S as f32;
    let glow_sm = Style::GlowWhite {
        glow_radius: 3 * S,
        glow_gain: 1.95,
    };
    let glow_lg = Style::GlowWhite {
        glow_radius: 5 * S,
        glow_gain: 2.15,
    };

    // Helper for standard 133x22 (or custom width x 22) single-line glowing buttons/labels
    let mut add_btn = |bid: u16, w: usize, h: usize, text: &str, max_w: f32| {
        let mut c = MaskCanvas::new(w * S, h * S);
        c.draw_line_fit(
            &font,
            text,
            4.0 * SF,
            15.5 * SF,
            12.2 * SF,
            max_w * SF,
            0.35 * SF,
            Align::Left,
        );
        map.insert(bid, (c.w, c.h, c.to_rgba(glow_sm, None)));
    };

    // Main Menu & Navigation buttons
    add_btn(118, 133, 22, loc.start_new_game, 125.0);
    add_btn(122, 133, 22, loc.load_stage, 125.0);
    add_btn(127, 133, 22, loc.toggle_sound, 125.0);
    add_btn(131, 133, 22, loc.credits_btn, 125.0);
    add_btn(139, 200, 22, loc.type_passcode, 126.0); // digits start at x=136
    add_btn(149, 133, 22, loc.enter_btn, 125.0);
    add_btn(177, 133, 22, loc.next_btn, 125.0);
    add_btn(188, 133, 22, loc.back_to_menu, 125.0);
    add_btn(192, 170, 22, loc.skip_instructions, 162.0);
    add_btn(205, 133, 22, loc.prev_btn, 125.0);
    add_btn(245, 133, 22, loc.start_btn, 125.0);

    // Pause menu buttons & stat labels (digits at x=55 for Time, x=105 for Stage, x=85 for Attempts)
    add_btn(1150, 133, 22, loc.return_to_game, 125.0);
    add_btn(1154, 133, 22, loc.quit_to_menu, 125.0);
    add_btn(1158, 133, 22, loc.pause_stage, 96.0);
    add_btn(1159, 133, 22, loc.pause_attempts, 78.0);
    add_btn(1160, 133, 22, loc.pause_time, 49.0);

    // Credits body (Bmp 166: 360x100 centered)
    {
        let mut c = MaskCanvas::new(360 * S, 100 * S);
        c.draw_wrapped(
            &font,
            loc.credits_body,
            10.0 * SF,
            24.0 * SF,
            340.0 * SF,
            12.5 * SF,
            17.5 * SF,
            72.0 * SF,
            Align::Center,
        );
        map.insert(166, (c.w, c.h, c.to_rgba(glow_sm, None)));
    }

    // Victory title (Bmp 170: 500x42 large glowing centered)
    {
        let mut c = MaskCanvas::new(500 * S, 42 * S);
        c.draw_line_fit(
            &font,
            loc.congratulations,
            250.0 * SF,
            32.0 * SF,
            30.0 * SF,
            470.0 * SF,
            2.2 * SF,
            Align::Center,
        );
        map.insert(170, (c.w, c.h, c.to_rgba(glow_lg, None)));
    }

    // Victory stats body (Bmp 175: 360x100; dynamic digits sit at local x=212.5, y=61/77/93)
    {
        let mut c = MaskCanvas::new(360 * S, 100 * S);
        c.draw_line_fit(
            &font,
            loc.victory_header,
            180.0 * SF,
            21.0 * SF,
            13.0 * SF,
            340.0 * SF,
            0.4 * SF,
            Align::Center,
        );
        c.draw_line_fit(
            &font,
            loc.victory_moves,
            205.0 * SF,
            56.5 * SF,
            11.8 * SF,
            195.0 * SF,
            0.3 * SF,
            Align::Right,
        );
        c.draw_line_fit(
            &font,
            loc.victory_time,
            205.0 * SF,
            72.5 * SF,
            11.8 * SF,
            195.0 * SF,
            0.3 * SF,
            Align::Right,
        );
        c.draw_line_fit(
            &font,
            loc.victory_fails,
            205.0 * SF,
            88.5 * SF,
            11.8 * SF,
            195.0 * SF,
            0.3 * SF,
            Align::Right,
        );
        map.insert(175, (c.w, c.h, c.to_rgba(glow_sm, None)));
    }

    // Stage Card title (Bmp 309: 226x42; stage digits start at x=175)
    {
        let mut c = MaskCanvas::new(226 * S, 42 * S);
        c.draw_line_fit(
            &font,
            loc.stage_title,
            158.0 * SF,
            34.0 * SF,
            33.0 * SF,
            152.0 * SF,
            2.4 * SF,
            Align::Right,
        );
        map.insert(309, (c.w, c.h, c.to_rgba(glow_lg, None)));
    }

    // HUD top-right "Passcode: / Moves:" (Bmp 319: 86x40 dark text on transparent bg over sky)
    {
        let mut c = MaskCanvas::new(86 * S, 40 * S);
        c.draw_line_fit(
            &font,
            loc.hud_passcode,
            81.0 * SF,
            17.5 * SF,
            11.8 * SF,
            78.0 * SF,
            0.2 * SF,
            Align::Right,
        );
        c.draw_line_fit(
            &font,
            loc.hud_moves,
            81.0 * SF,
            33.5 * SF,
            11.8 * SF,
            78.0 * SF,
            0.2 * SF,
            Align::Right,
        );
        map.insert(319, (c.w, c.h, c.to_rgba(Style::HudDark, bases.get(&319))));
    }

    // HUD "Menu" button UP (Bmp 322: 50x23 dark text) & OVER (Bmp 324: 50x23 glowing white)
    {
        let mut c_up = MaskCanvas::new(50 * S, 23 * S);
        c_up.draw_line_fit(
            &font,
            loc.hud_menu,
            25.0 * SF,
            16.0 * SF,
            12.2 * SF,
            44.0 * SF,
            0.2 * SF,
            Align::Center,
        );
        map.insert(322, (c_up.w, c_up.h, c_up.to_rgba(Style::HudDark, bases.get(&322))));

        let mut c_over = MaskCanvas::new(50 * S, 23 * S);
        c_over.draw_line_fit(
            &font,
            loc.hud_menu,
            25.0 * SF,
            16.0 * SF,
            12.2 * SF,
            44.0 * SF,
            0.2 * SF,
            Align::Center,
        );
        let glow_hud = Style::GlowTransparent {
            glow_radius: 3 * S,
            glow_gain: 1.85,
        };
        map.insert(324, (c_over.w, c_over.h, c_over.to_rgba(glow_hud, None)));
    }

    // All 9 Instruction Slides (377x136 each)
    let slide_ids = [186u16, 203, 213, 218, 223, 228, 233, 238, 243];
    for (idx, &bid) in slide_ids.iter().enumerate() {
        let mut c = MaskCanvas::new(377 * S, 136 * S);
        c.draw_wrapped(
            &font,
            loc.slides[idx],
            8.0 * SF,
            17.0 * SF,
            360.0 * SF,
            11.6 * SF,
            15.6 * SF,
            112.0 * SF,
            Align::Left,
        );
        map.insert(bid, (c.w, c.h, c.to_rgba(glow_sm, None)));
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_all_localized_bitmaps() {
        let font_bytes = load_system_font_bytes().expect("System TTF font must be found");
        for lang in Language::ALL {
            let map = build_localized_rgba(lang, Some(&font_bytes), &HashMap::new());
            assert_eq!(map.len(), 32, "Expected all 32 UI text bitmaps for {:?}", lang);

            if let Ok(out_dir) = std::env::var("BLOXORZ_LANG_PREVIEW_DIR") {
                let mut ids: Vec<u16> = map.keys().copied().collect();
                ids.sort();
                let cw = 780u32;
                let ch = 290u32;
                let cols = 3u32;
                let rows = ((ids.len() as u32) + cols - 1) / cols;
                let mut sheet = image::RgbaImage::from_pixel(
                    cols * cw,
                    rows * ch,
                    image::Rgba([14, 12, 12, 255]),
                );
                for (i, id) in ids.iter().enumerate() {
                    let (w, h, rgba) = &map[id];
                    let r = (i as u32) / cols;
                    let c = (i as u32) % cols;
                    let ox = c * cw + 12;
                    let oy = r * ch + 12;
                    // Orange backing behind HUD dark textures (319, 322) so dark text is clearly visible
                    let is_dark = matches!(*id, 319 | 322);
                    for py in 0..(*h as u32).min(ch - 20) {
                        for px in 0..(*w as u32).min(cw - 20) {
                            let idx = (py as usize * *w + px as usize) * 4;
                            let sr = rgba[idx] as f32;
                            let sg = rgba[idx + 1] as f32;
                            let sb = rgba[idx + 2] as f32;
                            let sa = rgba[idx + 3] as f32 / 255.0;
                            let (br, bg, bb) = if is_dark {
                                (200.0f32, 70.0f32, 10.0f32)
                            } else {
                                (0.0f32, 0.0f32, 0.0f32)
                            };
                            let dr = (sr * sa + br * (1.0 - sa)).round().clamp(0.0, 255.0) as u8;
                            let dg = (sg * sa + bg * (1.0 - sa)).round().clamp(0.0, 255.0) as u8;
                            let db = (sb * sa + bb * (1.0 - sa)).round().clamp(0.0, 255.0) as u8;
                            sheet.put_pixel(ox + px, oy + py, image::Rgba([dr, dg, db, 255]));
                        }
                    }
                }
                let fname = format!("preview_{:?}.png", lang);
                let path = std::path::Path::new(&out_dir).join(fname);
                sheet.save(&path).expect("save preview sheet");
            }
        }
    }
}



