// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::OnceLock;

static CLI_DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn set_cli_data_dir(path: PathBuf) {
    let _ = CLI_DATA_DIR.set(path);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    En,
    Es,
    Pt,
    Fr,
    De,
    It,
    Ru,
    Pl,
    Tr,
    Nl,
}

impl Default for Language {
    fn default() -> Self {
        Language::En
    }
}

impl Language {
    pub const ALL: [Language; 10] = [
        Language::En,
        Language::Es,
        Language::Pt,
        Language::Fr,
        Language::De,
        Language::It,
        Language::Ru,
        Language::Pl,
        Language::Tr,
        Language::Nl,
    ];

    pub fn display_name(&self) -> &'static str {
        match self {
            Language::En => "English (Original)",
            Language::Es => "Español",
            Language::Pt => "Português (BR)",
            Language::Fr => "Français",
            Language::De => "Deutsch",
            Language::It => "Italiano",
            Language::Ru => "Русский",
            Language::Pl => "Polski",
            Language::Tr => "Türkçe",
            Language::Nl => "Nederlands",
        }
    }

    fn index(&self) -> usize {
        Self::ALL.iter().position(|l| l == self).unwrap_or(0)
    }

    pub fn next(&self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn prev(&self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FpsLimit {
    Unlimited,
    Fps240,
    Fps144,
    Fps120,
    Fps60,
    Classic36,
}

impl FpsLimit {
    pub fn label(&self, lang: Language) -> &'static str {
        match self {
            FpsLimit::Unlimited => match lang {
                Language::En => "Unlimited (Max)",
                Language::Es | Language::Pt => "Ilimitado (Máx)",
                Language::Fr => "Illimité (Max)",
                Language::De => "Unbegrenzt (Max)",
                Language::It => "Illimitato (Max)",
                Language::Ru => "Без лимита (макс.)",
                Language::Pl => "Bez limitu (maks.)",
                Language::Tr => "Sınırsız (Maks.)",
                Language::Nl => "Onbeperkt (Max)",
            },
            FpsLimit::Fps240 => "240 FPS",
            FpsLimit::Fps144 => "144 FPS",
            FpsLimit::Fps120 => "120 FPS",
            FpsLimit::Fps60 => "60 FPS",
            FpsLimit::Classic36 => match lang {
                Language::It => "36 FPS (Originale)",
                Language::Ru => "36 FPS (Оригинал)",
                Language::Pl => "36 FPS (Oryginał)",
                Language::Tr => "36 FPS (Orijinal)",
                Language::Nl => "36 FPS (Origineel)",
                _ => "36 FPS (Original)",
            },
        }
    }
    pub fn target_fps(&self) -> Option<f64> {
        match self {
            FpsLimit::Unlimited => None,
            FpsLimit::Fps240 => Some(240.0),
            FpsLimit::Fps144 => Some(144.0),
            FpsLimit::Fps120 => Some(120.0),
            FpsLimit::Fps60 => Some(60.0),
            FpsLimit::Classic36 => Some(36.0),
        }
    }

    pub fn next(&self) -> Self {
        match self {
            FpsLimit::Unlimited => FpsLimit::Fps240,
            FpsLimit::Fps240 => FpsLimit::Fps144,
            FpsLimit::Fps144 => FpsLimit::Fps120,
            FpsLimit::Fps120 => FpsLimit::Fps60,
            FpsLimit::Fps60 => FpsLimit::Classic36,
            FpsLimit::Classic36 => FpsLimit::Unlimited,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            FpsLimit::Unlimited => FpsLimit::Classic36,
            FpsLimit::Fps240 => FpsLimit::Unlimited,
            FpsLimit::Fps144 => FpsLimit::Fps240,
            FpsLimit::Fps120 => FpsLimit::Fps144,
            FpsLimit::Fps60 => FpsLimit::Fps120,
            FpsLimit::Classic36 => FpsLimit::Fps60,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenderScale {
    X1,
    X2,
    X4,
}

impl Default for RenderScale {
    fn default() -> Self {
        RenderScale::X4
    }
}

impl RenderScale {
    pub fn factor(&self) -> u32 {
        match self {
            RenderScale::X1 => 1,
            RenderScale::X2 => 2,
            RenderScale::X4 => 4,
        }
    }

    pub fn label(&self, lang: Language) -> &'static str {
        match self {
            RenderScale::X4 => "4x Ultra HD (2200x1200)",
            RenderScale::X2 => "2x HD (1100x600)",
            RenderScale::X1 => match lang {
                Language::En => "1x Original (550x300)",
                Language::Ru => "1x Оригинал (550x300)",
                Language::Pl => "1x Oryginał (550x300)",
                Language::Tr => "1x Orijinal (550x300)",
                Language::Nl => "1x Origineel (550x300)",
                Language::It => "1x Originale (550x300)",
                _ => "1x Original (550x300)",
            },
        }
    }

    pub fn next(&self) -> Self {
        match self {
            RenderScale::X4 => RenderScale::X2,
            RenderScale::X2 => RenderScale::X1,
            RenderScale::X1 => RenderScale::X4,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            RenderScale::X4 => RenderScale::X1,
            RenderScale::X2 => RenderScale::X4,
            RenderScale::X1 => RenderScale::X2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextureQuality {
    Hd,
    Smooth,
    Pixel,
}

impl Default for TextureQuality {
    fn default() -> Self {
        TextureQuality::Hd
    }
}

impl TextureQuality {
    pub fn label(&self, lang: Language) -> &'static str {
        match (self, lang) {
            (TextureQuality::Hd, Language::En) => "HD Upscale (Sharp)",
            (TextureQuality::Hd, Language::Es) => "HD Mejorado (Nítido)",
            (TextureQuality::Hd, Language::Pt) => "HD Melhorado (Nítido)",
            (TextureQuality::Hd, Language::Fr) => "HD Amélioré (Net)",
            (TextureQuality::Hd, Language::De) => "HD Hochskaliert (Scharf)",
            (TextureQuality::Hd, Language::It) => "HD Migliorato (Nitido)",
            (TextureQuality::Hd, Language::Ru) => "HD Апскейл (Чёткий)",
            (TextureQuality::Hd, Language::Pl) => "HD Upscale (Ostry)",
            (TextureQuality::Hd, Language::Tr) => "HD Yükseltme (Keskin)",
            (TextureQuality::Hd, Language::Nl) => "HD Upscale (Scherp)",

            (TextureQuality::Smooth, Language::En) => "Original (Smooth)",
            (TextureQuality::Smooth, Language::Es) => "Original (Suave)",
            (TextureQuality::Smooth, Language::Pt) => "Original (Suave)",
            (TextureQuality::Smooth, Language::Fr) => "Original (Doux)",
            (TextureQuality::Smooth, Language::De) => "Original (Weich)",
            (TextureQuality::Smooth, Language::It) => "Originale (Morbido)",
            (TextureQuality::Smooth, Language::Ru) => "Оригинал (Мягкий)",
            (TextureQuality::Smooth, Language::Pl) => "Oryginał (Gładki)",
            (TextureQuality::Smooth, Language::Tr) => "Orijinal (Yumuşak)",
            (TextureQuality::Smooth, Language::Nl) => "Origineel (Zacht)",

            (TextureQuality::Pixel, Language::En) => "Pixel Crisp (Nearest)",
            (TextureQuality::Pixel, Language::Es) => "Píxel Nítido",
            (TextureQuality::Pixel, Language::Pt) => "Pixel Nítido",
            (TextureQuality::Pixel, Language::Fr) => "Pixel Net",
            (TextureQuality::Pixel, Language::De) => "Pixel-Scharf",
            (TextureQuality::Pixel, Language::It) => "Pixel Nitido",
            (TextureQuality::Pixel, Language::Ru) => "Пиксельный",
            (TextureQuality::Pixel, Language::Pl) => "Ostry piksel",
            (TextureQuality::Pixel, Language::Tr) => "Keskin Piksel",
            (TextureQuality::Pixel, Language::Nl) => "Scherpe pixels",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            TextureQuality::Hd => TextureQuality::Smooth,
            TextureQuality::Smooth => TextureQuality::Pixel,
            TextureQuality::Pixel => TextureQuality::Hd,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            TextureQuality::Hd => TextureQuality::Pixel,
            TextureQuality::Smooth => TextureQuality::Hd,
            TextureQuality::Pixel => TextureQuality::Smooth,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortSettings {
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub render_scale: RenderScale,
    #[serde(default)]
    pub texture_quality: TextureQuality,
    #[serde(default = "default_true")]
    pub widescreen: bool,
    pub fps_limit: FpsLimit,
    pub interpolation: bool,
    pub smooth_3d_block: bool,
    pub show_fps: bool,
}

impl Default for PortSettings {
    fn default() -> Self {
        Self {
            language: Language::En,
            render_scale: RenderScale::X4,
            texture_quality: TextureQuality::Hd,
            widescreen: true,
            fps_limit: FpsLimit::Unlimited,
            interpolation: true,
            smooth_3d_block: true,
            show_fps: false,
        }
    }
}

/// Directory where `bloxorz_config.json`, `bloxorz_save.json`, and `bloxorz_achievements.json` are stored.
/// - RecompLauncher (`RECOMPLAUNCHER_DATA` env var set): always uses `{data}` so backups,
///   cloud saves, and in-place updates keep player files safe.
/// - Windows & Linux (and standalone binaries): right next to the executable (100% portable).
/// - macOS `.app` bundle (`.../Bloxorz.app/Contents/MacOS/bloxorz`):
///   `~/Library/Application Support/Bloxorz-Oficina-do-Berg` so moving `Bloxorz.app`
///   into `/Applications` never hits read-only permissions.
pub fn user_data_dir() -> Option<PathBuf> {
    if let Some(cli) = CLI_DATA_DIR.get() {
        return Some(cli.clone());
    }
    if let Ok(rl_data) = std::env::var("RECOMPLAUNCHER_DATA") {
        let trimmed = rl_data.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    let exe = std::env::current_exe().ok()?;
    let exe_dir = exe.parent()?.to_path_buf();
    #[cfg(target_os = "macos")]
    {
        let in_app_bundle = exe_dir.file_name().and_then(|s| s.to_str()) == Some("MacOS")
            && exe_dir
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                == Some("Contents");
        if in_app_bundle {
            if let Ok(home) = std::env::var("HOME") {
                return Some(
                    PathBuf::from(home)
                        .join("Library")
                        .join("Application Support")
                        .join("Bloxorz-Oficina-do-Berg"),
                );
            }
        }
    }
    Some(exe_dir)
}

impl PortSettings {
    fn config_path() -> Option<PathBuf> {
        user_data_dir().map(|d| d.join("bloxorz_config.json"))
    }

    pub fn load() -> Self {
        if let Some(path) = Self::config_path() {
            if let Ok(text) = std::fs::read_to_string(path) {
                if let Ok(cfg) = serde_json::from_str::<PortSettings>(&text) {
                    return cfg;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(text) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(path, text);
            }
        }
    }

    /// Applies optional RecompLauncher / CLI overrides (e.g. `--lang=pt`, `--scale=4x`,
    /// `--widescreen=on`, `--fps=unlimited`, `--fullscreen`). Returns `true` if fullscreen was requested.
    pub fn apply_cli_overrides(&mut self, args: &[String]) -> bool {
        let mut req_fullscreen = false;
        for arg in args.iter().skip(1) {
            if arg == "--fullscreen" {
                req_fullscreen = true;
                continue;
            }
            let Some((k, v)) = arg.split_once('=') else {
                continue;
            };
            let v_low = v.trim().to_ascii_lowercase();
            match k {
                "--lang" => {
                    self.language = match v_low.as_str() {
                        "en" => Language::En,
                        "es" => Language::Es,
                        "pt" | "pt-br" => Language::Pt,
                        "fr" => Language::Fr,
                        "de" => Language::De,
                        "it" => Language::It,
                        "ru" => Language::Ru,
                        "pl" => Language::Pl,
                        "tr" => Language::Tr,
                        "nl" => Language::Nl,
                        _ => self.language,
                    };
                }
                "--scale" => {
                    self.render_scale = match v_low.as_str() {
                        "1x" | "1" => RenderScale::X1,
                        "2x" | "2" => RenderScale::X2,
                        "4x" | "4" => RenderScale::X4,
                        _ => self.render_scale,
                    };
                }
                "--texture" => {
                    self.texture_quality = match v_low.as_str() {
                        "hd" => TextureQuality::Hd,
                        "smooth" => TextureQuality::Smooth,
                        "pixel" => TextureQuality::Pixel,
                        _ => self.texture_quality,
                    };
                }
                "--widescreen" => match v_low.as_str() {
                    "on" | "true" | "1" => self.widescreen = true,
                    "off" | "false" | "0" => self.widescreen = false,
                    _ => {}
                },
                "--fps" => {
                    self.fps_limit = match v_low.as_str() {
                        "unlimited" | "max" | "0" => FpsLimit::Unlimited,
                        "240" => FpsLimit::Fps240,
                        "144" => FpsLimit::Fps144,
                        "120" => FpsLimit::Fps120,
                        "60" => FpsLimit::Fps60,
                        "36" | "classic" => FpsLimit::Classic36,
                        _ => self.fps_limit,
                    };
                }
                "--block3d" => match v_low.as_str() {
                    "on" | "true" | "1" => self.smooth_3d_block = true,
                    "off" | "false" | "0" => self.smooth_3d_block = false,
                    _ => {}
                },
                "--interpolation" => match v_low.as_str() {
                    "on" | "true" | "1" => self.interpolation = true,
                    "off" | "false" | "0" => self.interpolation = false,
                    _ => {}
                },
                "--show-fps" => match v_low.as_str() {
                    "on" | "true" | "1" => self.show_fps = true,
                    "off" | "false" | "0" => self.show_fps = false,
                    _ => {}
                },
                _ => {}
            }
        }
        req_fullscreen
    }
}
