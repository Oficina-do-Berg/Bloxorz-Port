// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use gilrs::{Axis, Button, Gilrs};

const STICK_DEADZONE: f32 = 0.45;
const REPEAT_INITIAL_DELAY: f64 = 0.36;
const REPEAT_INTERVAL: f64 = 0.12;

/// Continuous directional holds + edge-triggered/repeated button events consumed per 36Hz game tick.
#[derive(Debug, Clone, Copy, Default)]
pub struct GamepadTickInput {
    // Continuous held directions (D-Pad + Left Stick dominant axis) for block rolling
    pub left_down: bool,
    pub up_down: bool,
    pub right_down: bool,
    pub down_down: bool,

    // Edge-triggered / auto-repeated directional presses for menus, instructions, passcode
    pub nav_left: bool,
    pub nav_up: bool,
    pub nav_right: bool,
    pub nav_down: bool,

    // Buffered button press events
    pub confirm: bool,      // A / Cross (South)
    pub cancel: bool,       // B / Circle (East)
    pub backspace: bool,    // X / Square (West)
    pub mute_toggle: bool,  // Y / Triangle (North)
    pub start: bool,        // Start / Options
    pub split_toggle: bool, // A / X / LB / RB
    pub any_skip: bool,     // Any face button or Start (for skipping intro)
}

impl GamepadTickInput {
    pub fn any_nav(&self) -> bool {
        self.nav_left
            || self.nav_up
            || self.nav_right
            || self.nav_down
            || self.confirm
            || self.cancel
            || self.backspace
            || self.mute_toggle
            || self.start
    }
}

/// Render-frame-rate gamepad events used by the main window loop and F2 settings overlay.
#[derive(Debug, Clone, Copy, Default)]
pub struct GamepadFrameEvents {
    pub toggle_settings: bool, // Select / Back / Share
    pub nav_up: bool,
    pub nav_down: bool,
    pub nav_left: bool,
    pub nav_right: bool,
    pub confirm: bool,
    pub cancel: bool,
    /// Any new button / direction press this frame (used to switch from mouse to gamepad mode).
    pub activity: bool,
}

#[derive(Debug, Clone, Copy, Default)]
struct RawButtons {
    left: bool,
    up: bool,
    right: bool,
    down: bool,
    south: bool,
    east: bool,
    west: bool,
    north: bool,
    start: bool,
    select: bool,
    lb: bool,
    rb: bool,
}

impl RawButtons {
    /// True if any control is pressed now that was not pressed in `prev`.
    fn newly_pressed_any(&self, prev: &RawButtons) -> bool {
        (self.left && !prev.left)
            || (self.up && !prev.up)
            || (self.right && !prev.right)
            || (self.down && !prev.down)
            || (self.south && !prev.south)
            || (self.east && !prev.east)
            || (self.west && !prev.west)
            || (self.north && !prev.north)
            || (self.start && !prev.start)
            || (self.select && !prev.select)
            || (self.lb && !prev.lb)
            || (self.rb && !prev.rb)
    }
}

#[derive(Debug, Default)]
struct RepeatTimer {
    held_time: f64,
    next_fire: f64,
}

impl RepeatTimer {
    fn update(&mut self, down: bool, dt: f64) -> bool {
        if !down {
            self.held_time = 0.0;
            self.next_fire = 0.0;
            return false;
        }
        if self.next_fire == 0.0 {
            self.held_time = 0.0;
            self.next_fire = REPEAT_INITIAL_DELAY;
            return true;
        }
        self.held_time += dt;
        if self.held_time >= self.next_fire {
            self.next_fire += REPEAT_INTERVAL;
            return true;
        }
        false
    }
}

pub struct GamepadManager {
    gilrs: Option<Gilrs>,
    prev: RawButtons,
    curr: RawButtons,
    rep_left: RepeatTimer,
    rep_up: RepeatTimer,
    rep_right: RepeatTimer,
    rep_down: RepeatTimer,
    pending_tick: GamepadTickInput,
    frame_events: GamepadFrameEvents,
    connected_name: Option<String>,
}

impl GamepadManager {
    pub fn new() -> Self {
        let gilrs = Gilrs::new().ok();
        let mut mgr = Self {
            gilrs,
            prev: RawButtons::default(),
            curr: RawButtons::default(),
            rep_left: RepeatTimer::default(),
            rep_up: RepeatTimer::default(),
            rep_right: RepeatTimer::default(),
            rep_down: RepeatTimer::default(),
            pending_tick: GamepadTickInput::default(),
            frame_events: GamepadFrameEvents::default(),
            connected_name: None,
        };
        mgr.refresh_connected_name();
        mgr
    }

    fn refresh_connected_name(&mut self) {
        self.connected_name = self.gilrs.as_ref().and_then(|g| {
            g.gamepads()
                .find(|(_, gp)| gp.is_connected())
                .map(|(_, gp)| gp.name().trim().to_string())
        });
    }

    pub fn connected_name(&self) -> Option<&str> {
        self.connected_name.as_deref()
    }

    /// Poll all connected gamepads once per render frame.
    pub fn poll(&mut self, dt: f64) -> GamepadFrameEvents {
        self.prev = self.curr;
        let mut next = RawButtons::default();
        let mut active_name: Option<String> = None;

        if let Some(gilrs) = &mut self.gilrs {
            while let Some(_ev) = gilrs.next_event() {}

            for (_, gp) in gilrs.gamepads() {
                if !gp.is_connected() {
                    continue;
                }
                if active_name.is_none() {
                    let n = gp.name().trim();
                    if !n.is_empty() {
                        active_name = Some(n.to_string());
                    }
                }

                // D-Pad directions
                let mut g_left = gp.is_pressed(Button::DPadLeft);
                let mut g_up = gp.is_pressed(Button::DPadUp);
                let mut g_right = gp.is_pressed(Button::DPadRight);
                let mut g_down = gp.is_pressed(Button::DPadDown);

                // Left analog stick: snap to dominant cardinal direction past deadzone
                // to avoid accidental diagonals in 4-way grid movement.
                if !(g_left || g_up || g_right || g_down) {
                    let lx = gp.value(Axis::LeftStickX);
                    let ly = gp.value(Axis::LeftStickY);
                    if lx.hypot(ly) >= STICK_DEADZONE {
                        if lx.abs() >= ly.abs() {
                            if lx < 0.0 {
                                g_left = true;
                            } else {
                                g_right = true;
                            }
                        } else if ly > 0.0 {
                            g_up = true;
                        } else {
                            g_down = true;
                        }
                    }
                }

                next.left |= g_left;
                next.up |= g_up;
                next.right |= g_right;
                next.down |= g_down;

                next.south |= gp.is_pressed(Button::South);
                next.east |= gp.is_pressed(Button::East);
                next.west |= gp.is_pressed(Button::West);
                next.north |= gp.is_pressed(Button::North);
                next.start |= gp.is_pressed(Button::Start);
                next.select |= gp.is_pressed(Button::Select);
                next.lb |= gp.is_pressed(Button::LeftTrigger);
                next.rb |= gp.is_pressed(Button::RightTrigger);
            }
        }

        self.connected_name = active_name;
        self.curr = next;

        let nav_left = self.rep_left.update(next.left, dt);
        let nav_up = self.rep_up.update(next.up, dt);
        let nav_right = self.rep_right.update(next.right, dt);
        let nav_down = self.rep_down.update(next.down, dt);

        let south_p = next.south && !self.prev.south;
        let east_p = next.east && !self.prev.east;
        let west_p = next.west && !self.prev.west;
        let north_p = next.north && !self.prev.north;
        let start_p = next.start && !self.prev.start;
        let select_p = next.select && !self.prev.select;
        let lb_p = next.lb && !self.prev.lb;
        let rb_p = next.rb && !self.prev.rb;

        self.frame_events = GamepadFrameEvents {
            toggle_settings: select_p,
            nav_up,
            nav_down,
            nav_left,
            nav_right,
            confirm: south_p,
            cancel: east_p,
            activity: next.newly_pressed_any(&self.prev),
        };

        // Buffer edge-triggered events for the 36Hz fixed-step game simulation
        self.pending_tick.nav_left |= nav_left;
        self.pending_tick.nav_up |= nav_up;
        self.pending_tick.nav_right |= nav_right;
        self.pending_tick.nav_down |= nav_down;
        self.pending_tick.confirm |= south_p;
        self.pending_tick.cancel |= east_p;
        self.pending_tick.backspace |= west_p;
        self.pending_tick.mute_toggle |= north_p;
        self.pending_tick.start |= start_p;
        self.pending_tick.split_toggle |= south_p || west_p || lb_p || rb_p;
        self.pending_tick.any_skip |= south_p || east_p || west_p || north_p || start_p;

        self.frame_events
    }

    /// Consume buffered press events and snapshot current continuous directional holds for one game tick.
    pub fn take_tick_input(&mut self) -> GamepadTickInput {
        let mut out = std::mem::take(&mut self.pending_tick);
        out.left_down = self.curr.left;
        out.up_down = self.curr.up;
        out.right_down = self.curr.right;
        out.down_down = self.curr.down;
        out
    }

    /// Clear buffered tick events (e.g. while settings overlay is open so inputs do not leak into gameplay).
    pub fn clear_tick_buffer(&mut self) {
        self.pending_tick = GamepadTickInput::default();
    }
}
