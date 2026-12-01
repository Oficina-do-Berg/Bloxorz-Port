// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use crate::audio::AudioEngine;
use crate::gamepad::GamepadFrameEvents;
use crate::lang;
use crate::renderer::Renderer;
use crate::settings::PortSettings;
use macroquad::prelude::*;

/// Stateful UI animator for the F2 Settings modal — zero allocation per frame,
/// critically-damped smooth motion, and 100% interruptible input.
pub struct SettingsOverlayState {
    pub open: bool,
    pub selected_row: usize,
    open_anim: f32,
    sel_y_anim: f32,
    sel_y_init: bool,
    toggle_anim: [f32; 5], // fullscreen, widescreen, smooth_3d, interp, show_fps
    toggles_init: bool,
    last_mouse: (f32, f32),
}

impl SettingsOverlayState {
    pub fn new() -> Self {
        Self {
            open: false,
            selected_row: 0,
            open_anim: 0.0,
            sel_y_anim: 0.0,
            sel_y_init: false,
            toggle_anim: [0.0; 5],
            toggles_init: false,
            last_mouse: (-1.0, -1.0),
        }
    }

    pub fn set_open(&mut self, open: bool) {
        if open && !self.open {
            self.open_anim = 0.0;
            self.sel_y_init = false;
        }
        self.open = open;
    }

    pub fn toggle(&mut self) {
        let next = !self.open;
        self.set_open(next);
    }

    pub fn update_and_draw(
        &mut self,
        dt: f32,
        settings: &mut PortSettings,
        renderer: &mut Renderer,
        audio: &AudioEngine,
        is_fullscreen: &mut bool,
        gp: GamepadFrameEvents,
        gamepad_name: Option<&str>,
        mouse_mode: bool,
    ) {
        if !self.open {
            return;
        }

        // Fast, snappy 150ms ease-out entrance (never blocks input!)
        let dt_c = dt.clamp(0.001, 0.05);
        self.open_anim = (self.open_anim + dt_c / 0.14).min(1.0);
        let ease = 1.0 - (1.0 - self.open_anim).powi(3);

        // Initialize or smoothly animate toggle switch thumbs
        let toggle_targets = [
            if *is_fullscreen { 1.0 } else { 0.0 },
            if settings.widescreen { 1.0 } else { 0.0 },
            if settings.smooth_3d_block { 1.0 } else { 0.0 },
            if settings.interpolation { 1.0 } else { 0.0 },
            if settings.show_fps { 1.0 } else { 0.0 },
        ];
        if !self.toggles_init {
            self.toggle_anim = toggle_targets;
            self.toggles_init = true;
        } else {
            let k = 1.0 - (-22.0 * dt_c).exp();
            for i in 0..5 {
                self.toggle_anim[i] += (toggle_targets[i] - self.toggle_anim[i]) * k;
            }
        }

        let sw = screen_width();
        let sh = screen_height();
        let tr = lang::ui_strings(settings.language);
        let font = renderer.ui_font.as_ref();

        // Compact responsive layout (scales cleanly from 1100x600 up to 4K!)
        let compact = sh < 580.0;
        let row_h = if compact { 32.0 } else { 36.0 };
        let header_h = if compact { 48.0 } else { 56.0 };
        let footer_h = if compact { 44.0 } else { 50.0 };
        let sec_hdr_h = if compact { 18.0 } else { 22.0 };
        let card_pad_v = 4.0;
        let sec_gap = if compact { 8.0 } else { 11.0 };

        // 3 logical sections: General (2 rows), Video (3 rows), Performance (4 rows)
        let card0_h = 2.0 * row_h + card_pad_v * 2.0;
        let card1_h = 3.0 * row_h + card_pad_v * 2.0;
        let card2_h = 4.0 * row_h + card_pad_v * 2.0;
        let content_h = (sec_hdr_h + card0_h)
            + sec_gap
            + (sec_hdr_h + card1_h)
            + sec_gap
            + (sec_hdr_h + card2_h);

        let panel_w = 604.0f32.min(sw - 32.0);
        let panel_h = header_h + 8.0 + content_h + 12.0 + footer_h;
        let px = ((sw - panel_w) * 0.5).round();
        let slide_y = (1.0 - ease) * 10.0;
        let py = ((sh - panel_h) * 0.5 + slide_y).round();

        // 1. Dimming scrim
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.015, 0.012, 0.70 * ease));

        // 2. Soft multi-layer elevation drop shadow
        for &(spread, dy, a) in &[(18.0f32, 10.0f32, 0.14f32), (10.0, 6.0, 0.22), (4.0, 2.0, 0.30)] {
            draw_rrect(
                px - spread,
                py - spread * 0.5 + dy,
                panel_w + spread * 2.0,
                panel_h + spread * 1.5,
                16.0 + spread * 0.35,
                Color::new(0.0, 0.0, 0.0, a * ease),
            );
        }

        // 3. Main obsidian modal card + subtle rim light
        draw_rrect(
            px,
            py,
            panel_w,
            panel_h,
            14.0,
            Color::new(0.075, 0.067, 0.063, 0.96 * ease),
        );
        // Subtle warm outer hairline border
        draw_rrect_outline(
            px,
            py,
            panel_w,
            panel_h,
            14.0,
            1.2,
            Color::new(1.0, 0.62, 0.30, 0.24 * ease),
        );
        // Top light-catch specular edge (Apple material depth)
        draw_line(
            px + 18.0,
            py + 1.0,
            px + panel_w - 18.0,
            py + 1.0,
            1.0,
            Color::new(1.0, 0.85, 0.70, 0.20 * ease),
        );

        // 4. Header: Clean title + F2 keycap on left, Gamepad pill + X button on right (ZERO collision!)
        let title_y = py + header_h * 0.5 + 7.0;
        draw_ui_text(
            tr.f2_header,
            px + 22.0,
            title_y,
            21,
            Color::new(1.0, 0.96, 0.92, ease),
            font,
        );
        let title_w = measure_text(tr.f2_header, font, 21, 1.0).width;
        let f2_w = draw_keycap(
            px + 22.0 + title_w + 10.0,
            py + header_h * 0.5 - 10.0,
            "F2",
            font,
            ease,
            true,
        );

        // Top-right close 'X' button
        let (mx, my) = if mouse_mode {
            mouse_position()
        } else {
            (-9999.0, -9999.0)
        };
        let clicked = mouse_mode && is_mouse_button_pressed(MouseButton::Left);
        let mouse_moved = mouse_mode
            && ((mx - self.last_mouse.0).abs() > 1.5 || (my - self.last_mouse.1).abs() > 1.5);
        if mouse_mode {
            self.last_mouse = (mx, my);
        }

        let close_sz = 26.0;
        let close_x = px + panel_w - 18.0 - close_sz;
        let close_y = py + (header_h - close_sz) * 0.5;
        let close_x_hover = mx >= close_x && mx <= close_x + close_sz && my >= close_y && my <= close_y + close_sz;
        draw_rrect(
            close_x,
            close_y,
            close_sz,
            close_sz,
            7.0,
            if close_x_hover {
                Color::new(1.0, 0.45, 0.15, 0.28 * ease)
            } else {
                Color::new(1.0, 1.0, 1.0, 0.06 * ease)
            },
        );
        let xcol = if close_x_hover {
            Color::new(1.0, 0.96, 0.92, ease)
        } else {
            Color::new(0.75, 0.72, 0.70, ease)
        };
        let cxm = close_x + close_sz * 0.5;
        let cym = close_y + close_sz * 0.5;
        draw_line(cxm - 4.5, cym - 4.5, cxm + 4.5, cym + 4.5, 1.6, xcol);
        draw_line(cxm + 4.5, cym - 4.5, cxm - 4.5, cym + 4.5, 1.6, xcol);
        if clicked && close_x_hover {
            audio.play_sfx(3, 0.65);
            self.open = false;
            return;
        }

        // Sleek Gamepad status pill to the left of the X button
        let mut right_limit = close_x - 12.0;
        if let Some(gp_name) = gamepad_name {
            let short_name: String = gp_name.chars().take(18).collect();
            let text_w = measure_text(&short_name, font, 12, 1.0).width;
            let pill_w = 22.0 + text_w + 10.0;
            let pill_h = 22.0;
            let pill_x = close_x - 10.0 - pill_w;
            let pill_y = py + (header_h - pill_h) * 0.5;
            right_limit = pill_x - 12.0;
            draw_rrect(
                pill_x,
                pill_y,
                pill_w,
                pill_h,
                11.0,
                Color::new(0.14, 0.58, 0.28, 0.22 * ease),
            );
            draw_rrect_outline(
                pill_x,
                pill_y,
                pill_w,
                pill_h,
                11.0,
                1.0,
                Color::new(0.38, 0.92, 0.52, 0.45 * ease),
            );
            draw_circle(
                pill_x + 11.0,
                pill_y + pill_h * 0.5,
                3.2,
                Color::new(0.40, 0.95, 0.54, ease),
            );
            draw_ui_text(
                &short_name,
                pill_x + 20.0,
                pill_y + 15.0,
                12,
                Color::new(0.76, 0.98, 0.82, ease),
                font,
            );
        }

        // Subtle author & version watermark in header (drawn only when space is clear)
        let sig_txt = "v1.1 · Oficina-do-Berg";
        let sig_x = px + 22.0 + title_w + 10.0 + f2_w + 12.0;
        let sig_w = measure_text(sig_txt, font, 11, 1.0).width;
        if sig_x + sig_w <= right_limit {
            draw_ui_text(
                sig_txt,
                sig_x,
                py + header_h * 0.5 + 4.0,
                11,
                Color::new(0.60, 0.56, 0.53, 0.72 * ease),
                font,
            );
        }

        // Soft header divider
        draw_line(
            px + 18.0,
            py + header_h,
            px + panel_w - 18.0,
            py + header_h,
            1.0,
            Color::new(1.0, 1.0, 1.0, 0.08 * ease),
        );

        // 5. Compute exact row rects across the 3 grouped cards
        let card_x = px + 18.0;
        let card_w = panel_w - 36.0;
        let sec0_y = py + header_h + 8.0;
        let card0_y = sec0_y + sec_hdr_h;
        let sec1_y = card0_y + card0_h + sec_gap;
        let card1_y = sec1_y + sec_hdr_h;
        let sec2_y = card1_y + card1_h + sec_gap;
        let card2_y = sec2_y + sec_hdr_h;

        let sections = [
            (sec0_y, card0_y, card0_h, tr.sec_general),
            (sec1_y, card1_y, card1_h, tr.sec_video),
            (sec2_y, card2_y, card2_h, tr.sec_perf),
        ];

        for &(sy, cy, ch, sec_label) in &sections {
            draw_ui_text(
                sec_label,
                card_x + 6.0,
                sy + sec_hdr_h - 6.0,
                11,
                Color::new(0.95, 0.60, 0.30, 0.78 * ease),
                font,
            );
            draw_rrect(
                card_x,
                cy,
                card_w,
                ch,
                10.0,
                Color::new(1.0, 1.0, 1.0, 0.038 * ease),
            );
            draw_rrect_outline(
                card_x,
                cy,
                card_w,
                ch,
                10.0,
                1.0,
                Color::new(1.0, 1.0, 1.0, 0.065 * ease),
            );
        }

        // Row Y coordinates (rows 0..=8 inside cards, row 9 = footer Close button)
        let row_ys: [f32; 9] = [
            card0_y + card_pad_v + 0.0 * row_h,
            card0_y + card_pad_v + 1.0 * row_h,
            card1_y + card_pad_v + 0.0 * row_h,
            card1_y + card_pad_v + 1.0 * row_h,
            card1_y + card_pad_v + 2.0 * row_h,
            card2_y + card_pad_v + 0.0 * row_h,
            card2_y + card_pad_v + 1.0 * row_h,
            card2_y + card_pad_v + 2.0 * row_h,
            card2_y + card_pad_v + 3.0 * row_h,
        ];

        // Subtle inner row separators inside each card
        for &(card_y, count) in &[(card0_y, 2usize), (card1_y, 3), (card2_y, 4)] {
            for r in 1..count {
                let ly = card_y + card_pad_v + (r as f32) * row_h;
                draw_line(
                    card_x + 12.0,
                    ly,
                    card_x + card_w - 12.0,
                    ly,
                    1.0,
                    Color::new(1.0, 1.0, 1.0, 0.045 * ease),
                );
            }
        }

        // Footer bar & Close pill button (row 9)
        let footer_y = py + panel_h - footer_h;
        draw_line(
            px + 18.0,
            footer_y,
            px + panel_w - 18.0,
            footer_y,
            1.0,
            Color::new(1.0, 1.0, 1.0, 0.08 * ease),
        );
        let done_w = (measure_text(tr.f2_close, font, 14, 1.0).width + 40.0).max(112.0);
        let done_h = 28.0;
        let done_x = px + panel_w - 18.0 - done_w;
        let done_y = footer_y + (footer_h - done_h) * 0.5;

        // Keyboard / Gamepad navigation (10 selectable items: 0..=8 settings + 9 Close)
        const TOTAL_ITEMS: usize = 10;
        let prev_sel = self.selected_row;
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || gp.nav_up {
            self.selected_row = (self.selected_row + TOTAL_ITEMS - 1) % TOTAL_ITEMS;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) || gp.nav_down {
            self.selected_row = (self.selected_row + 1) % TOTAL_ITEMS;
        }
        if self.selected_row != prev_sel {
            audio.play_sfx(2, 0.45);
        }

        let mut activate_dir: i32 = 0;
        if is_key_pressed(KeyCode::Right)
            || is_key_pressed(KeyCode::D)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
            || gp.nav_right
            || gp.confirm
        {
            activate_dir = 1;
        } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) || gp.nav_left {
            activate_dir = -1;
        }

        // Row metadata
        enum ControlKind {
            Stepper(String),
            Toggle { anim_idx: usize, hint: Option<&'static str> },
        }
        let rows: [(&str, ControlKind); 9] = [
            (tr.f2_language, ControlKind::Stepper(settings.language.display_name().to_string())),
            (
                tr.f2_fullscreen,
                ControlKind::Toggle {
                    anim_idx: 0,
                    hint: Some(if *is_fullscreen { tr.val_fullscreen } else { tr.val_windowed }),
                },
            ),
            (
                tr.f2_resolution,
                ControlKind::Stepper(settings.render_scale.label(settings.language).to_string()),
            ),
            (
                tr.f2_textures,
                ControlKind::Stepper(settings.texture_quality.label(settings.language).to_string()),
            ),
            (
                tr.f2_widescreen,
                ControlKind::Toggle {
                    anim_idx: 1,
                    hint: Some(if settings.widescreen {
                        tr.val_widescreen_on
                    } else {
                        tr.val_widescreen_off
                    }),
                },
            ),
            (
                tr.f2_fps_limit,
                ControlKind::Stepper(settings.fps_limit.label(settings.language).to_string()),
            ),
            (
                tr.f2_smooth_3d,
                ControlKind::Toggle {
                    anim_idx: 2,
                    hint: Some(if settings.smooth_3d_block {
                        tr.val_smooth_3d_on
                    } else {
                        tr.val_smooth_3d_off
                    }),
                },
            ),
            (
                tr.f2_interp,
                ControlKind::Toggle {
                    anim_idx: 3,
                    hint: None,
                },
            ),
            (
                tr.f2_show_fps,
                ControlKind::Toggle {
                    anim_idx: 4,
                    hint: None,
                },
            ),
        ];

        // Hover hit-testing for rows 0..=8 and Close button (row 9)
        let stepper_w = 248.0f32.min(card_w * 0.48);
        let stepper_x = card_x + card_w - 10.0 - stepper_w;
        let arrow_btn_w = 26.0;

        for idx in 0..9 {
            let ry = row_ys[idx];
            let hovered = mx >= card_x + 4.0 && mx <= card_x + card_w - 4.0 && my >= ry && my <= ry + row_h;
            if hovered && (mouse_moved || clicked) {
                if self.selected_row != idx && mouse_moved {
                    audio.play_sfx(2, 0.35);
                }
                self.selected_row = idx;
                if clicked {
                    // For steppers, clicking the left arrow steps backward (-1), right/body steps forward (+1)
                    if matches!(rows[idx].1, ControlKind::Stepper(_))
                        && mx >= stepper_x
                        && mx <= stepper_x + arrow_btn_w + 6.0
                    {
                        activate_dir = -1;
                    } else {
                        activate_dir = 1;
                    }
                }
            }
        }
        let done_hover = mx >= done_x && mx <= done_x + done_w && my >= done_y && my <= done_y + done_h;
        if done_hover && (mouse_moved || clicked) {
            self.selected_row = 9;
            if clicked {
                activate_dir = 1;
            }
        }

        // Smooth gliding selection highlight inside the cards (rows 0..=8)
        if self.selected_row < 9 {
            let target_y = row_ys[self.selected_row];
            if !self.sel_y_init {
                self.sel_y_anim = target_y;
                self.sel_y_init = true;
            } else {
                let k = 1.0 - (-26.0 * dt_c).exp();
                self.sel_y_anim += (target_y - self.sel_y_anim) * k;
            }
            let hy = self.sel_y_anim;
            draw_rrect(
                card_x + 4.0,
                hy + 2.0,
                card_w - 8.0,
                row_h - 4.0,
                7.0,
                Color::new(0.95, 0.48, 0.12, 0.17 * ease),
            );
            draw_rrect_outline(
                card_x + 4.0,
                hy + 2.0,
                card_w - 8.0,
                row_h - 4.0,
                7.0,
                1.0,
                Color::new(1.0, 0.62, 0.26, 0.50 * ease),
            );
            // Warm glowing left accent bar
            draw_rrect(
                card_x + 5.0,
                hy + 6.0,
                3.0,
                row_h - 12.0,
                1.5,
                Color::new(1.0, 0.72, 0.34, 0.95 * ease),
            );
        }

        // 6. Draw all 9 settings rows with crisp labels + tactile steppers / pill toggles
        for (idx, (label, kind)) in rows.iter().enumerate() {
            let ry = row_ys[idx];
            let is_sel = self.selected_row == idx;
            let text_col = if is_sel {
                Color::new(1.0, 0.98, 0.96, ease)
            } else {
                Color::new(0.84, 0.81, 0.79, ease)
            };
            draw_ui_text(label, card_x + 16.0, ry + row_h * 0.5 + 5.5, 15, text_col, font);

            match kind {
                ControlKind::Stepper(val) => {
                    let pill_h = 24.0;
                    let pill_y = ry + (row_h - pill_h) * 0.5;
                    draw_rrect(
                        stepper_x,
                        pill_y,
                        stepper_w,
                        pill_h,
                        6.0,
                        if is_sel {
                            Color::new(0.05, 0.04, 0.035, 0.72 * ease)
                        } else {
                            Color::new(0.04, 0.035, 0.03, 0.45 * ease)
                        },
                    );
                    draw_rrect_outline(
                        stepper_x,
                        pill_y,
                        stepper_w,
                        pill_h,
                        6.0,
                        1.0,
                        if is_sel {
                            Color::new(1.0, 0.64, 0.30, 0.42 * ease)
                        } else {
                            Color::new(1.0, 1.0, 1.0, 0.08 * ease)
                        },
                    );

                    // Left & Right chevron buttons
                    let left_hov = is_sel && mx >= stepper_x && mx <= stepper_x + arrow_btn_w && my >= pill_y && my <= pill_y + pill_h;
                    let right_hov = is_sel && mx >= stepper_x + stepper_w - arrow_btn_w && mx <= stepper_x + stepper_w && my >= pill_y && my <= pill_y + pill_h;
                    if left_hov {
                        draw_rrect(stepper_x + 1.0, pill_y + 1.0, arrow_btn_w - 2.0, pill_h - 2.0, 5.0, Color::new(1.0, 0.55, 0.18, 0.30 * ease));
                    }
                    if right_hov {
                        draw_rrect(stepper_x + stepper_w - arrow_btn_w + 1.0, pill_y + 1.0, arrow_btn_w - 2.0, pill_h - 2.0, 5.0, Color::new(1.0, 0.55, 0.18, 0.30 * ease));
                    }

                    let chev_col = if is_sel {
                        Color::new(1.0, 0.76, 0.42, ease)
                    } else {
                        Color::new(0.55, 0.52, 0.50, ease)
                    };
                    draw_chevron(stepper_x + arrow_btn_w * 0.5, pill_y + pill_h * 0.5, -1.0, chev_col);
                    draw_chevron(stepper_x + stepper_w - arrow_btn_w * 0.5, pill_y + pill_h * 0.5, 1.0, chev_col);

                    // Value text centered between the chevrons (auto-fit if long!)
                    let mut v_size: u16 = 14;
                    let max_vw = stepper_w - arrow_btn_w * 2.0 - 6.0;
                    let mut vw = measure_text(val, font, v_size, 1.0).width;
                    if vw > max_vw && v_size > 11 {
                        v_size = 12;
                        vw = measure_text(val, font, v_size, 1.0).width;
                    }
                    let vx = stepper_x + (stepper_w - vw) * 0.5;
                    let val_col = if is_sel {
                        Color::new(1.0, 0.88, 0.68, ease)
                    } else {
                        Color::new(0.74, 0.71, 0.69, ease)
                    };
                    draw_ui_text(val, vx, pill_y + pill_h * 0.5 + 4.8, v_size, val_col, font);
                }
                ControlKind::Toggle { anim_idx, hint } => {
                    let t = self.toggle_anim[*anim_idx];
                    let sw_w = 40.0;
                    let sw_h = 21.0;
                    let sw_x = card_x + card_w - 12.0 - sw_w;
                    let sw_y = ry + (row_h - sw_h) * 0.5;

                    // Optional subtle status hint to the left of the switch
                    if let Some(h_txt) = hint {
                        let hw = measure_text(h_txt, font, 12, 1.0).width;
                        let h_col = if t > 0.5 {
                            Color::new(1.0, 0.80, 0.54, 0.88 * ease)
                        } else {
                            Color::new(0.56, 0.53, 0.51, 0.85 * ease)
                        };
                        draw_ui_text(h_txt, sw_x - 10.0 - hw, ry + row_h * 0.5 + 4.5, 12, h_col, font);
                    }

                    // Track color blends smoothly from muted dark slate -> warm Bloxorz orange
                    let track_col = Color::new(
                        0.20 + (0.92 - 0.20) * t,
                        0.18 + (0.45 - 0.18) * t,
                        0.17 + (0.11 - 0.17) * t,
                        ease,
                    );
                    draw_rrect(sw_x, sw_y, sw_w, sw_h, sw_h * 0.5, track_col);
                    draw_rrect_outline(
                        sw_x,
                        sw_y,
                        sw_w,
                        sw_h,
                        sw_h * 0.5,
                        1.0,
                        Color::new(1.0, 1.0, 1.0, (0.10 + 0.18 * t) * ease),
                    );

                    // Crisp white circular thumb gliding inside track
                    let thumb_r = 7.8;
                    let thumb_cx = sw_x + 10.5 + (sw_w - 21.0) * t;
                    let thumb_cy = sw_y + sw_h * 0.5;
                    draw_circle(thumb_cx, thumb_cy + 0.8, thumb_r, Color::new(0.0, 0.0, 0.0, 0.28 * ease));
                    draw_circle(thumb_cx, thumb_cy, thumb_r, Color::new(1.0, 0.98, 0.96, ease));
                }
            }
        }

        // 7. Footer: keycap hints on left + primary Close pill on right
        let mut kx = px + 20.0;
        let ky = footer_y + (footer_h - 20.0) * 0.5;
        kx += draw_keycap(kx, ky, "↑↓", font, ease, false) + 6.0;
        kx += draw_keycap(kx, ky, "←→", font, ease, false) + 10.0;
        let nav_lbl = tr.f2_footer.split('|').next().unwrap_or("").trim();
        let short_hint = nav_lbl.split(':').nth(1).map(|s| s.trim()).unwrap_or(nav_lbl);
        draw_ui_text(
            short_hint,
            kx,
            ky + 14.0,
            13,
            Color::new(0.62, 0.59, 0.57, ease),
            font,
        );
        kx += measure_text(short_hint, font, 13, 1.0).width + 16.0;
        kx += draw_keycap(kx, ky, "ESC", font, ease, false) + 6.0;
        if gamepad_name.is_some() {
            let _ = draw_keycap(kx, ky, "B", font, ease, false);
        } else {
            let _ = draw_keycap(kx, ky, "F2", font, ease, false);
        }

        let done_sel = self.selected_row == 9;
        draw_rrect(
            done_x,
            done_y,
            done_w,
            done_h,
            8.0,
            if done_sel || done_hover {
                Color::new(0.94, 0.47, 0.12, 0.92 * ease)
            } else {
                Color::new(1.0, 1.0, 1.0, 0.09 * ease)
            },
        );
        draw_rrect_outline(
            done_x,
            done_y,
            done_w,
            done_h,
            8.0,
            1.0,
            if done_sel || done_hover {
                Color::new(1.0, 0.76, 0.44, 0.90 * ease)
            } else {
                Color::new(1.0, 1.0, 1.0, 0.14 * ease)
            },
        );
        let dw = measure_text(tr.f2_close, font, 14, 1.0).width;
        draw_ui_text(
            tr.f2_close,
            done_x + (done_w - dw) * 0.5,
            done_y + done_h * 0.5 + 5.0,
            14,
            if done_sel || done_hover {
                Color::new(1.0, 1.0, 1.0, ease)
            } else {
                Color::new(0.88, 0.85, 0.82, ease)
            },
            font,
        );

        // 8. Apply action with same-frame audio feedback
        if activate_dir != 0 {
            audio.play_sfx(3, 0.70);
            let mut changed = true;
            match self.selected_row {
                0 => {
                    settings.language = if activate_dir > 0 {
                        settings.language.next()
                    } else {
                        settings.language.prev()
                    };
                    renderer.set_language(settings.language);
                }
                1 => {
                    *is_fullscreen = !*is_fullscreen;
                    set_fullscreen(*is_fullscreen);
                    changed = false;
                }
                2 => {
                    settings.render_scale = if activate_dir > 0 {
                        settings.render_scale.next()
                    } else {
                        settings.render_scale.prev()
                    };
                    renderer.apply_visual_settings(
                        settings.render_scale,
                        settings.texture_quality,
                        settings.widescreen,
                    );
                }
                3 => {
                    settings.texture_quality = if activate_dir > 0 {
                        settings.texture_quality.next()
                    } else {
                        settings.texture_quality.prev()
                    };
                    renderer.apply_visual_settings(
                        settings.render_scale,
                        settings.texture_quality,
                        settings.widescreen,
                    );
                }
                4 => {
                    settings.widescreen = !settings.widescreen;
                    renderer.apply_visual_settings(
                        settings.render_scale,
                        settings.texture_quality,
                        settings.widescreen,
                    );
                }
                5 => {
                    settings.fps_limit = if activate_dir > 0 {
                        settings.fps_limit.next()
                    } else {
                        settings.fps_limit.prev()
                    };
                }
                6 => settings.smooth_3d_block = !settings.smooth_3d_block,
                7 => settings.interpolation = !settings.interpolation,
                8 => settings.show_fps = !settings.show_fps,
                9 => {
                    self.open = false;
                    changed = false;
                }
                _ => changed = false,
            }
            if changed {
                settings.save();
            }
        }

        if is_key_pressed(KeyCode::Escape) || gp.cancel {
            audio.play_sfx(3, 0.55);
            self.open = false;
        }
    }
}

fn draw_ui_text(text: &str, x: f32, y: f32, size: u16, color: Color, font: Option<&Font>) {
    if let Some(f) = font {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: Some(f),
                font_size: size,
                color,
                ..Default::default()
            },
        );
    } else {
        draw_text(text, x, y, size as f32, color);
    }
}

fn draw_keycap(x: f32, y: f32, label: &str, font: Option<&Font>, alpha: f32, accent: bool) -> f32 {
    let tw = measure_text(label, font, 11, 1.0).width;
    let w = (tw + 12.0).max(22.0);
    let h = 20.0;
    let (bg, border, fg) = if accent {
        (
            Color::new(0.95, 0.48, 0.14, 0.22 * alpha),
            Color::new(1.0, 0.62, 0.28, 0.55 * alpha),
            Color::new(1.0, 0.78, 0.48, alpha),
        )
    } else {
        (
            Color::new(1.0, 1.0, 1.0, 0.07 * alpha),
            Color::new(1.0, 1.0, 1.0, 0.16 * alpha),
            Color::new(0.80, 0.77, 0.75, alpha),
        )
    };
    draw_rrect(x, y, w, h, 5.0, bg);
    draw_rrect_outline(x, y, w, h, 5.0, 1.0, border);
    draw_ui_text(label, x + (w - tw) * 0.5, y + 14.0, 11, fg, font);
    w
}

fn draw_chevron(cx: f32, cy: f32, dir: f32, col: Color) {
    let dx = 3.2 * dir;
    draw_line(cx - dx * 0.5, cy - 4.0, cx + dx * 0.7, cy, 1.6, col);
    draw_line(cx + dx * 0.7, cy, cx - dx * 0.5, cy + 4.0, 1.6, col);
}

/// Zero-overlap single-pass convex triangle-fan rounded rectangle.
/// Because no triangles overlap, semi-transparent glass surfaces and shadows blend cleanly with zero corner seams.
fn draw_rrect(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    if r < 0.5 {
        draw_rectangle(x, y, w, h, color);
        return;
    }
    let col: [u8; 4] = [
        (color.r * 255.0).round().clamp(0.0, 255.0) as u8,
        (color.g * 255.0).round().clamp(0.0, 255.0) as u8,
        (color.b * 255.0).round().clamp(0.0, 255.0) as u8,
        (color.a * 255.0).round().clamp(0.0, 255.0) as u8,
    ];
    let segs: usize = 8;
    let corners = [
        (x + w - r, y + r, -std::f32::consts::FRAC_PI_2, 0.0),
        (x + w - r, y + h - r, 0.0, std::f32::consts::FRAC_PI_2),
        (x + r, y + h - r, std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (x + r, y + r, std::f32::consts::PI, std::f32::consts::PI * 1.5),
    ];
    let mut vertices = Vec::with_capacity(1 + 4 * (segs + 1));
    vertices.push(Vertex {
        position: vec3(x + w * 0.5, y + h * 0.5, 0.0),
        uv: vec2(0.5, 0.5),
        color: col,
        normal: vec4(0.0, 0.0, 1.0, 0.0),
    });
    for &(cx, cy, a0, a1) in &corners {
        for s in 0..=segs {
            let a = a0 + (a1 - a0) * (s as f32 / segs as f32);
            vertices.push(Vertex {
                position: vec3(cx + a.cos() * r, cy + a.sin() * r, 0.0),
                uv: vec2(0.0, 0.0),
                color: col,
                normal: vec4(0.0, 0.0, 1.0, 0.0),
            });
        }
    }
    let ring = vertices.len() - 1;
    let mut indices = Vec::with_capacity(ring * 3);
    for i in 0..ring {
        let next = if i + 1 == ring { 1 } else { (i + 2) as u16 };
        indices.push(0);
        indices.push((i + 1) as u16);
        indices.push(next);
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

/// Lightweight rounded rectangle outline using straight edges + 4 smooth quarter-arcs.
fn draw_rrect_outline(x: f32, y: f32, w: f32, h: f32, radius: f32, thickness: f32, color: Color) {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    if r < 0.5 {
        draw_rectangle_lines(x, y, w, h, thickness, color);
        return;
    }
    draw_line(x + r, y, x + w - r, y, thickness, color);
    draw_line(x + r, y + h, x + w - r, y + h, thickness, color);
    draw_line(x, y + r, x, y + h - r, thickness, color);
    draw_line(x + w, y + r, x + w, y + h - r, thickness, color);

    let corners = [
        (x + r, y + r, std::f32::consts::PI, std::f32::consts::FRAC_PI_2 * 3.0),
        (x + w - r, y + r, std::f32::consts::FRAC_PI_2 * 3.0, std::f32::consts::TAU),
        (x + w - r, y + h - r, 0.0, std::f32::consts::FRAC_PI_2),
        (x + r, y + h - r, std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
    ];
    let segs = 6;
    for &(cx, cy, a0, a1) in &corners {
        for s in 0..segs {
            let t0 = a0 + (a1 - a0) * (s as f32 / segs as f32);
            let t1 = a0 + (a1 - a0) * ((s + 1) as f32 / segs as f32);
            draw_line(
                cx + t0.cos() * r,
                cy + t0.sin() * r,
                cx + t1.cos() * r,
                cy + t1.sin() * r,
                thickness,
                color,
            );
        }
    }
}
