// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod achievements;
mod assets;
mod audio;
mod block3d;
mod cursor;
mod extractor;
mod game;
mod gamepad;
mod lang;
mod renderer;
mod save;
mod settings;
mod settings_ui;

use assets::AssetBundle;
use audio::AudioEngine;
use cursor::CursorManager;
use game::Game;
use gamepad::{GamepadFrameEvents, GamepadManager};
use macroquad::prelude::*;
use renderer::Renderer;
use settings::PortSettings;
use settings_ui::SettingsOverlayState;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn app_icon() -> miniquad::conf::Icon {
    miniquad::conf::Icon {
        small: *include_bytes!("../assets/icon_16.rgba"),
        medium: *include_bytes!("../assets/icon_32.rgba"),
        big: *include_bytes!("../assets/icon_64.rgba"),
    }
}

fn window_conf() -> Conf {
    let (win_w, win_h) = std::env::var("BLOXORZ_WINDOW")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some((w.trim().parse::<i32>().ok()?, h.trim().parse::<i32>().ok()?))
        })
        .unwrap_or((1280, 720));
    Conf {
        window_title: "Bloxorz".to_owned(),
        window_width: win_w,
        window_height: win_h,
        window_resizable: true,
        high_dpi: true,
        icon: Some(app_icon()),
        platform: miniquad::conf::Platform {
            swap_interval: Some(0), // Desbloqueia o FPS (sem trava de VSync em 60Hz)
            ..Default::default()
        },
        ..Default::default()
    }
}

fn find_swf(exe_dir: &Path) -> Option<PathBuf> {
    let candidates = [
        exe_dir.join("flash_bloxorz.swf"),
        exe_dir.join("bloxorz.swf"),
        exe_dir.join("flash_bloxorz").join("flash_bloxorz.swf"),
        exe_dir.join("..").join("flash_bloxorz").join("flash_bloxorz.swf"),
        PathBuf::from("flash_bloxorz.swf"),
        PathBuf::from("flash_bloxorz/flash_bloxorz.swf"),
        PathBuf::from("../flash_bloxorz/flash_bloxorz.swf"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

fn parse_cli_paths(args: &[String]) -> (Option<PathBuf>, Option<PathBuf>) {
    let mut swf_path: Option<PathBuf> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut i = 1;
    while i < args.len() {
        let a = args[i].as_str();
        if let Some(v) = a.strip_prefix("--game=").or_else(|| a.strip_prefix("--swf=")) {
            let trimmed = v.trim().trim_matches('"');
            if !trimmed.is_empty() && !trimmed.contains("{input:") && !trimmed.contains("{game}") {
                swf_path = Some(PathBuf::from(trimmed));
            }
        } else if matches!(a, "--game" | "--swf") {
            if let Some(next) = args.get(i + 1) {
                let trimmed = next.trim().trim_matches('"');
                if !trimmed.is_empty() && !trimmed.contains("{input:") && !trimmed.contains("{game}") {
                    swf_path = Some(PathBuf::from(trimmed));
                }
                i += 1;
            }
        } else if let Some(v) = a.strip_prefix("--data=") {
            let trimmed = v.trim().trim_matches('"');
            if !trimmed.is_empty() && !trimmed.contains("{data}") {
                data_dir = Some(PathBuf::from(trimmed));
            }
        } else if a == "--data" {
            if let Some(next) = args.get(i + 1) {
                let trimmed = next.trim().trim_matches('"');
                if !trimmed.is_empty() && !trimmed.contains("{data}") {
                    data_dir = Some(PathBuf::from(trimmed));
                }
                i += 1;
            }
        } else if !a.starts_with('-') && a.to_ascii_lowercase().ends_with(".swf") && swf_path.is_none() {
            swf_path = Some(PathBuf::from(a));
        }
        i += 1;
    }
    (swf_path, data_dir)
}

fn load_game_bundle(cli_swf: Option<&Path>) -> Result<AssetBundle, String> {
    let exe_path = std::env::current_exe().ok();
    let exe_dir = exe_path
        .as_ref()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    // 1. Pacote embutido diretamente dentro do proprio executavel (Windows / Linux standalone)
    if let Some(ep) = &exe_path {
        if let Some(bundle) = AssetBundle::try_load_from_exe(ep) {
            return Ok(bundle);
        }
    }

    // 2. SWF passado diretamente via --game=<path> / --swf=<path> (RecompLauncher Easy Setup em TODAS as versoes!)
    if let Some(swf_path) = cli_swf {
        let cache_path = settings::user_data_dir().map(|d| d.join("bloxorz.obrg"));
        if let (Some(cp), Ok(meta)) = (&cache_path, std::fs::metadata(swf_path)) {
            if cp.exists() {
                if let Some(cached) = AssetBundle::try_load_from_exe(cp) {
                    if cached.manifest.swf_size == meta.len() {
                        return Ok(cached);
                    }
                }
            }
        }
        let bundle = extractor::extract_swf_to_bundle(swf_path)
            .map_err(|e| format!("Erro ao ler o arquivo SWF ({}): {:#}", swf_path.display(), e))?;
        if let Some(cp) = &cache_path {
            let _ = bundle.write_pack_file(cp);
        }
        return Ok(bundle);
    }

    // 3. Pacote externo bloxorz.obrg (RecompLauncher {data}, macOS .app Resources, fallback recompdata ou sidecar)
    let mut pack_candidates = Vec::new();
    if let Some(ud) = settings::user_data_dir() {
        pack_candidates.push(ud.join("bloxorz.obrg"));
    }
    pack_candidates.push(exe_dir.join("bloxorz.obrg"));
    pack_candidates.push(exe_dir.join("..").join("Resources").join("bloxorz.obrg"));
    pack_candidates.push(exe_dir.join("..").join("..").join("..").join("recompdata").join("bloxorz.obrg"));
    pack_candidates.push(exe_dir.join("{data}").join("bloxorz.obrg"));
    pack_candidates.push(PathBuf::from("recompdata").join("bloxorz.obrg"));
    pack_candidates.push(PathBuf::from("bloxorz.obrg"));
    for pack_path in pack_candidates {
        if pack_path.exists() {
            if let Some(bundle) = AssetBundle::try_load_from_exe(&pack_path) {
                return Ok(bundle);
            }
        }
    }

    // 4. Pasta assets/ local (caso exista)
    for dir in [exe_dir.join("assets"), PathBuf::from("assets")] {
        if dir.join("manifest.json").exists() {
            if let Ok(bundle) = AssetBundle::load_from_dir(&dir) {
                return Ok(bundle);
            }
        }
    }

    // 5. Arquivo .swf por perto (auto-extracao)
    if let Some(swf_path) = find_swf(&exe_dir) {
        return extractor::extract_swf_to_bundle(&swf_path)
            .map_err(|e| format!("Erro ao ler o arquivo SWF: {:#}", e));
    }

    Err(
        "Jogo ainda nao montado! Execute o assistente Gerar Port da sua plataforma (Windows/Linux/macOS) ou passe --game=caminho/para/bloxorz.swf."
            .to_string(),
    )
}

fn run_recomp_cli(swf_path: &Path, out_exe_path: &Path) -> anyhow::Result<String> {
    let current_exe = std::env::current_exe()?;
    let bundle = extractor::extract_swf_to_bundle(swf_path)?;
    let n_bitmaps = bundle.manifest.bitmaps.len();
    let n_sounds = bundle.manifest.sounds.len();
    let n_levels = bundle.manifest.levels.len();
    bundle.write_self_contained_exe(&current_exe, out_exe_path)?;
    Ok(format!(
        "OK|{} imagens, {} sons e {} fases extraidos e empacotados em {}",
        n_bitmaps,
        n_sounds,
        n_levels,
        out_exe_path.display()
    ))
}

fn run_recomp_pack_cli(swf_path: &Path, out_pack_path: &Path) -> anyhow::Result<String> {
    let bundle = extractor::extract_swf_to_bundle(swf_path)?;
    let n_bitmaps = bundle.manifest.bitmaps.len();
    let n_sounds = bundle.manifest.sounds.len();
    let n_levels = bundle.manifest.levels.len();
    bundle.write_pack_file(out_pack_path)?;
    Ok(format!(
        "OK|{} imagens, {} sons e {} fases extraidos e salvos em {}",
        n_bitmaps,
        n_sounds,
        n_levels,
        out_pack_path.display()
    ))
}

/// Permanent provenance signature preserved in the release binary even with `strip = true`.
#[used]
pub static PORT_SIGNATURE: &[u8] =
    b"OFICINA-DO-BERG::BLOXORZ-PC-PORT::v1.2.1::GPL-3.0-or-later::https://github.com/Oficina-do-Berg/Bloxorz-Port\0";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if matches!(
        args.get(1).map(|s| s.as_str()),
        Some("--about") | Some("--version") | Some("-V")
    ) {
        let sig = std::str::from_utf8(&PORT_SIGNATURE[..PORT_SIGNATURE.len() - 1]).unwrap_or("");
        println!("Bloxorz Native PC Port v1.2.1");
        println!("Author : Oficina-do-Berg (https://github.com/Oficina-do-Berg)");
        println!("Repo   : https://github.com/Oficina-do-Berg/Bloxorz-Port");
        println!("License: GNU GPL v3.0 (GPL-3.0-or-later)");
        println!("Build  : {}", sig);
        return;
    }
    if matches!(
        args.get(1).map(|s| s.as_str()),
        Some("--recomp") | Some("--recomp-pack")
    ) {
        let pack_only = args.get(1).map(|s| s.as_str()) == Some("--recomp-pack");
        let swf = PathBuf::from(args.get(2).cloned().unwrap_or_default());
        let out_path = PathBuf::from(args.get(3).cloned().unwrap_or_else(|| {
            if pack_only {
                "bloxorz.obrg".to_string()
            } else {
                "Bloxorz.exe".to_string()
            }
        }));
        let status_file = args.get(4).map(PathBuf::from);

        let res = if pack_only {
            run_recomp_pack_cli(&swf, &out_path)
        } else {
            run_recomp_cli(&swf, &out_path)
        };
        match res {
            Ok(msg) => {
                if let Some(sf) = status_file {
                    let _ = std::fs::write(sf, &msg);
                }
                println!("{}", msg);
                return;
            }
            Err(e) => {
                let err_msg = format!("ERRO|{:#}", e);
                if let Some(sf) = status_file {
                    let _ = std::fs::write(sf, &err_msg);
                }
                eprintln!("{}", err_msg);
                std::process::exit(1);
            }
        }
    }

    let (_cli_swf, cli_data) = parse_cli_paths(&args);
    if let Some(d) = cli_data {
        settings::set_cli_data_dir(d);
    }

    // Install diagnostic panic hook so RecompLauncher crash reports & local logs show exact errors
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("Bloxorz PC Port panic: {}\n", info);
        eprintln!("{}", msg);
        if let Some(dir) = settings::user_data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join("bloxorz_crash.log"), &msg);
        }
    }));

    macroquad::Window::from_config(window_conf(), run_game());
}

async fn run_game() {
    let cli_args: Vec<String> = std::env::args().collect();
    let (cli_swf, _cli_data) = parse_cli_paths(&cli_args);
    let bundle = match load_game_bundle(cli_swf.as_deref()) {
        Ok(b) => b,
        Err(msg) => {
            eprintln!("Bloxorz startup error: {}", msg);
            loop {
                clear_background(Color::from_rgba(16, 16, 20, 255));
                draw_text("BLOXORZ - PC PORT", 40.0, 80.0, 36.0, WHITE);
                draw_text(&msg, 40.0, 135.0, 20.0, Color::from_rgba(255, 190, 120, 255));
                draw_text("Pressione ESC para fechar.", 40.0, 185.0, 20.0, GRAY);
                if is_key_pressed(KeyCode::Escape) {
                    break;
                }
                next_frame().await;
            }
            return;
        }
    };

    let fps = if bundle.manifest.fps > 1.0 {
        bundle.manifest.fps as f64
    } else {
        36.0
    };
    let step_dt = 1.0 / fps;

    let mut settings = PortSettings::load();
    let mut is_fullscreen = settings.apply_cli_overrides(&cli_args);
    if is_fullscreen {
        set_fullscreen(true);
    }
    let mut audio = AudioEngine::new(&bundle);
    let mut renderer = Renderer::new(
        &bundle,
        settings.language,
        settings.render_scale,
        settings.texture_quality,
        settings.widescreen,
    )
    .await;
    let mut game = Game::new(bundle.manifest);
    if let Ok(st) = std::env::var("BLOXORZ_AUTO_STAGE") {
        if let Ok(lvl) = st.trim().parse::<usize>() {
            game.jump_to_stage_for_preview(lvl, &mut audio);
        }
    }
    if let Ok(ev) = std::env::var("BLOXORZ_TEST_ACHIEVEMENT") {
        let name = ev.trim();
        if !name.is_empty() {
            game.achievements.fire_event(name);
        }
    }
    drop(bundle.files);

    let mut accumulator = 0.0f64;
    let run_start = Instant::now();
    let shot_request: Option<(String, f64)> = std::env::var("BLOXORZ_SCREENSHOT").ok().map(|v| {
        match v.rsplit_once(',') {
            Some((p, s)) if s.trim().parse::<f64>().is_ok() => (p.to_string(), s.trim().parse().unwrap()),
            _ => (v.clone(), 10.0),
        }
    });
    let mut pending_click = false;
    let mut settings_ui = SettingsOverlayState::new();
    if std::env::var("BLOXORZ_OPEN_F2").is_ok() {
        settings_ui.set_open(true);
    }
    let fake_gp_name = std::env::var("BLOXORZ_FAKE_GP").ok();
    let mut gamepad = GamepadManager::new();
    // Start in gamepad mode (cursor hidden) when a controller is already plugged in.
    let mut cursor = CursorManager::new(gamepad.connected_name().is_none(), mouse_position());
    let mut cursor_shown = true;

    // High-precision timing for unlocked FPS & accurate rolling FPS readout
    let mut last_frame_time = Instant::now();
    let mut fps_timer = Instant::now();
    let mut fps_frames: u32 = 0;
    let mut displayed_fps: u32 = 0;

    loop {
        let frame_start = Instant::now();
        let dt = (frame_start - last_frame_time).as_secs_f64().min(0.1);
        last_frame_time = frame_start;

        let gp_frame = gamepad.poll(dt);
        let mut just_opened_settings = false;

        // Toggle Port Settings Overlay with F2 or Gamepad Select/Back
        if is_key_pressed(KeyCode::F2) || gp_frame.toggle_settings {
            settings_ui.toggle();
            if settings_ui.open {
                just_opened_settings = true;
            }
        }

        // Toggle Fullscreen with F11 or Alt+Enter
        if is_key_pressed(KeyCode::F11)
            || (is_key_pressed(KeyCode::Enter)
                && (is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt)))
        {
            is_fullscreen = !is_fullscreen;
            set_fullscreen(is_fullscreen);
        }

        let (mx, my) = mouse_position();

        // Smart input-mode detection: mouse vs gamepad/keyboard. Hides the cursor when it is not
        // needed (gamepad in use, or mouse idle) and ignores a mouse parked over the window.
        let mouse_btn_or_wheel = is_mouse_button_pressed(MouseButton::Left)
            || is_mouse_button_pressed(MouseButton::Right)
            || is_mouse_button_pressed(MouseButton::Middle)
            || mouse_wheel() != (0.0, 0.0);
        let alt_down = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
        let key_activity = !alt_down
            && get_keys_pressed().iter().any(|k| {
                !matches!(
                    k,
                    KeyCode::F1
                        | KeyCode::F2
                        | KeyCode::F3
                        | KeyCode::F4
                        | KeyCode::F5
                        | KeyCode::F6
                        | KeyCode::F7
                        | KeyCode::F8
                        | KeyCode::F9
                        | KeyCode::F10
                        | KeyCode::F11
                        | KeyCode::F12
                        | KeyCode::LeftAlt
                        | KeyCode::RightAlt
                        | KeyCode::LeftControl
                        | KeyCode::RightControl
                        | KeyCode::LeftShift
                        | KeyCode::RightShift
                        | KeyCode::LeftSuper
                        | KeyCode::RightSuper
                )
            });
        let mouse_reactivated =
            cursor.update(dt, (mx, my), mouse_btn_or_wheel, gp_frame.activity || key_activity);
        if mouse_reactivated {
            game.on_mouse_activated();
        }
        let want_cursor = cursor.cursor_visible();
        if want_cursor != cursor_shown {
            show_mouse(want_cursor);
            cursor_shown = want_cursor;
        }
        let mouse_mode = cursor.mouse_mode();

        let mouse_stage = if mouse_mode {
            renderer.screen_to_stage(mx, my)
        } else {
            (game::NO_MOUSE_SENTINEL, game::NO_MOUSE_SENTINEL)
        };
        let mouse_down = mouse_mode && !settings_ui.open && is_mouse_button_down(MouseButton::Left);

        if !settings_ui.open {
            if mouse_mode && is_mouse_button_pressed(MouseButton::Left) {
                pending_click = true;
            }
            accumulator += dt;
            while accumulator >= step_dt {
                let clicked = std::mem::take(&mut pending_click);
                let gp_tick = gamepad.take_tick_input();
                game.tick(&mut audio, mouse_stage, clicked, gp_tick);
                game.ensure_stage_card_audio(&mut audio);
                accumulator -= step_dt;
            }
            if game.take_open_settings_request() {
                settings_ui.set_open(true);
                just_opened_settings = true;
            }
        } else {
            gamepad.clear_tick_buffer();
        }

        let interp = (accumulator / step_dt) as f32;
        game.render(&renderer, &settings, interp, mouse_stage, mouse_down);
        let (ox, oy, draw_w, draw_h) = renderer.present_stage_to_screen();

        // Optional FPS counter overlay
        fps_frames += 1;
        let elapsed_fps = fps_timer.elapsed().as_secs_f64();
        if elapsed_fps >= 0.25 {
            displayed_fps = ((fps_frames as f64) / elapsed_fps).round() as u32;
            fps_frames = 0;
            fps_timer = Instant::now();
        }
        if settings.show_fps {
            let label = format!("{} FPS", displayed_fps);
            let tw = measure_text(&label, None, 18, 1.0).width;
            let bx = ox + draw_w - tw - 16.0;
            let by = oy + draw_h - 28.0;
            draw_rectangle(bx - 6.0, by - 2.0, tw + 12.0, 22.0, Color::from_rgba(0, 0, 0, 150));
            draw_text(
                &label,
                bx,
                by + 14.0,
                18.0,
                Color::from_rgba(120, 255, 140, 255),
            );
        }

        if settings_ui.open {
            let overlay_gp = if just_opened_settings {
                GamepadFrameEvents::default()
            } else {
                gp_frame
            };
            let gp_label = gamepad.connected_name().or(fake_gp_name.as_deref());
            settings_ui.update_and_draw(
                dt as f32,
                &mut settings,
                &mut renderer,
                &audio,
                &mut is_fullscreen,
                overlay_gp,
                gp_label,
                mouse_mode,
            );
            if !settings_ui.open {
                gamepad.clear_tick_buffer();
            }
        }

        // Developer aid: BLOXORZ_SCREENSHOT=<file.png>[,<seconds>] saves one frame and exits.
        if let Some((path, secs)) = &shot_request {
            if run_start.elapsed().as_secs_f64() >= *secs {
                get_screen_data().export_png(path);
                return;
            }
        }

        next_frame().await;

        // Precise software FPS cap when a specific limit is chosen (Unlimited runs at max GPU rate)
        if let Some(target) = settings.fps_limit.target_fps() {
            let target_dur = Duration::from_secs_f64(1.0 / target);
            let spent = frame_start.elapsed();
            if spent < target_dur {
                let remaining = target_dur - spent;
                // Sleep coarse part, spin-wait final ~1.5ms for rock-solid frame pacing on Windows
                if remaining > Duration::from_micros(2000) {
                    std::thread::sleep(remaining - Duration::from_micros(1500));
                }
                while frame_start.elapsed() < target_dur {
                    std::hint::spin_loop();
                }
            }
        }
    }
}
