// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

//! Smart mouse-cursor management: tracks whether the player is currently using the mouse or a
//! gamepad/keyboard, hides the cursor when it is not needed (and after a short idle period) and
//! lets the game ignore a stationary mouse that is parked over the window.
//! Any real mouse movement / click / wheel instantly brings the cursor and mouse controls back.

/// Minimum accumulated pointer travel (in window pixels) that counts as "the user moved the mouse".
const MOVE_THRESHOLD_PX: f32 = 2.0;
/// Seconds without any mouse activity after which the cursor is hidden (mouse stays functional).
const IDLE_HIDE_SECS: f64 = 2.5;

pub struct CursorManager {
    mouse_mode: bool,
    anchor: (f32, f32),
    idle_secs: f64,
}

impl CursorManager {
    /// `start_in_mouse_mode`: false when a gamepad is already connected at startup.
    pub fn new(start_in_mouse_mode: bool, mouse_pos: (f32, f32)) -> Self {
        Self {
            mouse_mode: start_in_mouse_mode,
            anchor: mouse_pos,
            idle_secs: 0.0,
        }
    }

    /// Feed one frame of input activity. Returns `true` on the frame the player switches
    /// from gamepad/keyboard back to the mouse.
    pub fn update(
        &mut self,
        dt: f64,
        mouse_pos: (f32, f32),
        mouse_button_or_wheel: bool,
        pad_or_key_activity: bool,
    ) -> bool {
        let dx = mouse_pos.0 - self.anchor.0;
        let dy = mouse_pos.1 - self.anchor.1;
        let moved = dx * dx + dy * dy >= MOVE_THRESHOLD_PX * MOVE_THRESHOLD_PX;
        if moved {
            // Re-anchor only on real movement so very slow drags still accumulate.
            self.anchor = mouse_pos;
        }

        let mouse_activity = moved || mouse_button_or_wheel;
        let mut activated = false;

        if mouse_activity {
            self.idle_secs = 0.0;
            if !self.mouse_mode {
                self.mouse_mode = true;
                activated = true;
            }
        } else if pad_or_key_activity {
            self.mouse_mode = false;
        } else {
            self.idle_secs += dt;
        }
        activated
    }

    /// True while the mouse is the active input device (hover / clicks are honoured).
    pub fn mouse_mode(&self) -> bool {
        self.mouse_mode
    }

    /// Whether the OS cursor should currently be drawn.
    pub fn cursor_visible(&self) -> bool {
        self.mouse_mode && self.idle_secs < IDLE_HIDE_SECS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_after_idle_and_returns_on_move() {
        let mut c = CursorManager::new(true, (100.0, 100.0));
        assert!(c.cursor_visible());
        for _ in 0..200 {
            c.update(0.016, (100.0, 100.0), false, false);
        }
        assert!(!c.cursor_visible(), "cursor must hide after idle");
        assert!(c.mouse_mode(), "mouse stays functional while idle-hidden");
        c.update(0.016, (140.0, 100.0), false, false);
        assert!(c.cursor_visible(), "moving the mouse shows the cursor again");
    }

    #[test]
    fn gamepad_activity_switches_mode_and_mouse_takes_it_back() {
        let mut c = CursorManager::new(true, (50.0, 50.0));
        assert!(!c.update(0.016, (50.0, 50.0), false, true));
        assert!(!c.mouse_mode());
        assert!(!c.cursor_visible());
        // Parked mouse must not steal control back.
        for _ in 0..100 {
            assert!(!c.update(0.016, (50.0, 50.0), false, false));
        }
        assert!(!c.mouse_mode());
        // Sub-threshold jitter is ignored.
        assert!(!c.update(0.016, (50.5, 50.5), false, false));
        // Real movement reactivates the mouse.
        assert!(c.update(0.016, (80.0, 50.0), false, false));
        assert!(c.mouse_mode() && c.cursor_visible());
    }

    #[test]
    fn click_activates_mouse_and_slow_drag_accumulates() {
        let mut c = CursorManager::new(false, (10.0, 10.0));
        assert!(c.update(0.016, (10.0, 10.0), true, false));
        let mut c = CursorManager::new(false, (0.0, 0.0));
        assert!(!c.update(0.016, (1.0, 0.0), false, false));
        assert!(c.update(0.016, (2.5, 0.0), false, false));
    }

    #[test]
    fn mouse_wins_when_both_active_same_frame() {
        let mut c = CursorManager::new(false, (0.0, 0.0));
        assert!(c.update(0.016, (30.0, 0.0), false, true));
        assert!(c.mouse_mode());
    }
}
