// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use crate::achievements::AchievementManager;
use crate::assets::{ColorXform, GameManifest, LevelData, Matrix2D, Rect as SwfRect, SwitchAction};
use crate::audio::{AudioEngine, MusicTrack};
use crate::block3d::{Box3D, RollAxis};
use crate::gamepad::GamepadTickInput;
use crate::renderer::{DrawContext, Renderer};
use crate::save::SaveData;
use crate::settings::PortSettings;
use ::rand::Rng;
use macroquad::prelude::{get_char_pressed, is_key_down, is_key_pressed, vec2, KeyCode, Vec2};
use std::collections::HashMap;

const X_START: f32 = 0.0;
const Y_START: f32 = 130.0;
const X_GAP: f32 = 32.0;
const Y_GAP: f32 = 16.0;
const X_SHIFT: f32 = 10.0;
const Y_SHIFT: f32 = 5.0;
const GRAVITY: f32 = 2.0;

/// Stage-space coordinate passed to `Game::tick` / `Game::render` when the mouse is not the
/// active input device (far outside every button rect).
pub const NO_MOUSE_SENTINEL: f32 = -9999.0;

fn open_external_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn grid_to_stage(xp: i32, yp: i32) -> (f32, f32) {
    (
        X_START + (xp as f32) * X_GAP + (yp as f32) * X_SHIFT,
        Y_START - (xp as f32) * Y_SHIFT + (yp as f32) * Y_GAP,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Intro,
    Menu,
    Instructions,
    StageCard,
    BuildWorld,
    Gameplay,
    ScatterWorld,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SelectedBlock {
    Main,
    Mini2,
    Mini3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MoveDir {
    None,
    Left,
    Up,
    Right,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockPose {
    Up,
    Far,
    Long,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SurfaceType {
    None,
    Stone,
    Metal,
    Hollow,
}

#[derive(Debug, Clone)]
struct TileState {
    xp: i32,
    yp: i32,
    ch: char,
    x: f32,
    y: f32,
    prev_x: f32,
    prev_y: f32,
    alpha: f32, // 0..100 matching Flash _alpha
    prev_alpha: f32,
    depth: i32,
    frame: u16,
    playing: bool,
    starton: bool,
    passable: bool,
    mask_visible: bool,
    blockfall: u32,
    flasher_frame: u16,
    flasher_playing: bool,
}

impl TileState {
    fn new(xp: i32, yp: i32, ch: char, initial_i: i32, rng: &mut impl Rng) -> Self {
        let (x, y) = grid_to_stage(xp, yp);
        let start_frame = match ch {
            'b' => 2,
            'l' | 'k' => 30,
            's' => 48,
            'h' => 71,
            'e' => 94,
            'r' | 'q' => 120,
            'v' => 138,
            'f' => 161,
            _ => 2,
        };
        let is_door = matches!(ch, 'l' | 'k' | 'r' | 'q');
        let starton = matches!(ch, 'k' | 'q');
        Self {
            xp,
            yp,
            ch,
            x,
            y,
            prev_x: x,
            prev_y: y,
            alpha: 100.0,
            prev_alpha: 100.0,
            depth: 16384 + initial_i,
            frame: start_frame,
            playing: false,
            starton,
            passable: !is_door,
            mask_visible: ch != 'e' && !is_door,
            blockfall: rng.gen_range(0..6),
            flasher_frame: 1,
            flasher_playing: false,
        }
    }

    fn is_door_open(&self) -> bool {
        match self.ch {
            'l' | 'k' => self.frame == 40,
            'r' | 'q' => self.frame == 130,
            _ => true,
        }
    }

    fn is_door_closed(&self) -> bool {
        match self.ch {
            'l' | 'k' => self.frame == 33,
            'r' | 'q' => self.frame == 123,
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
struct MainBlockState {
    xp: i32,
    yp: i32,
    x: f32,
    y: f32,
    prev_x: f32,
    prev_y: f32,
    xs: f32,
    ys: f32,
    frame: u16,
    playing: bool,
    visible: bool,
    shadow_visible: bool,
    dir: MoveDir,
    falling: bool,
    fall_ticks: u32,
    fall_pose: BlockPose,
    deptherised: bool,
    depth: i32,
}

#[derive(Debug, Clone)]
struct MiniBlockState {
    xp: i32,
    yp: i32,
    x: f32,
    y: f32,
    prev_x: f32,
    prev_y: f32,
    xs: f32,
    ys: f32,
    frame: u16,
    playing: bool,
    visible: bool,
    shadow_visible: bool,
    dir: MoveDir,
    falling: bool,
    fall_ticks: u32,
    deptherised: bool,
    depth: i32,
    selecta_frame: u16,
    selecta_playing: bool,
}

impl MiniBlockState {
    fn new(depth: i32) -> Self {
        Self {
            xp: 0,
            yp: 0,
            x: 0.0,
            y: 0.0,
            prev_x: 0.0,
            prev_y: 0.0,
            xs: 0.0,
            ys: 0.0,
            frame: 1,
            playing: false,
            visible: false,
            shadow_visible: false,
            dir: MoveDir::None,
            falling: false,
            fall_ticks: 0,
            deptherised: false,
            depth,
            selecta_frame: 1,
            selecta_playing: false,
        }
    }

    fn reposition(&mut self) {
        let (x, y) = grid_to_stage(self.xp, self.yp);
        self.x = x;
        self.y = y;
        self.prev_x = x;
        self.prev_y = y;
    }
}

pub struct Game {
    pub manifest: GameManifest,
    pub scene: Scene,
    pub anim_tick: u32,

    // Persistent run stats (matching _root timer, moves, falls, _global.level)
    pub level: usize, // 1..=33
    pub timer: u64,   // increments at 1/2 frame rate (Sprite 6 is 2-frame loop -> 18/s? Wait: Sprite 6 increments on Frame 1 of 2-frame loop when _currentframe > 40)
    timer_toggle: bool,
    pub moves: u32,
    pub movesrem: u32,
    pub falls: u32,
    pub skiptomenu: bool,
    pub skiptoend: bool,

    // Scene timelines
    intro_frame: u16,
    menu_frame: u16,
    menu_playing: bool,
    menu_block_ticks: u32,
    passcode_digits: [char; 6],
    instr_frame: u16,
    instr_playing: bool,
    instr_reverse: bool,
    stage_card_tick: u16,

    // Gameplay world state
    tiles: Vec<TileState>,
    tile_index: HashMap<(i32, i32), usize>,
    landable: Vec<(i32, i32)>,
    build_countdown: i32,
    total_i: i32,

    selected: SelectedBlock,
    block: MainBlockState,
    block2: MiniBlockState,
    block3: MiniBlockState,
    detractor: bool,
    winning: bool,
    exiting: bool,
    pauseness: bool,

    // HUD & pause menu timelines
    sky_frame: u16,
    sky_playing: bool,
    moves_buffer: [u32; 9],
    menuness_frame: u16,
    menuness_playing: bool,
    shadow_depth: i32,

    // Scatter world
    blockfalltime: u32,
    scatter_frames: u32,

    // UI button tracking
    last_buttons: Vec<(u16, SwfRect)>,
    hovered_button: Option<u16>,

    // Save system (bloxorz_save.json next to the exe)
    save: Option<SaveData>,
    continue_hover: bool,
    settings_hover: bool,
    github_hover: bool,
    open_settings_requested: bool,
    prev_hovered_button: Option<u16>,

    // Gamepad menu navigation & passcode editing state
    gamepad_nav_active: bool,
    gamepad_focus_idx: usize,
    gamepad_focus_screen: u8,
    last_mouse_stage: (f32, f32),
    passcode_cursor: usize,
    easter_egg_ticks: u32,

    // RecompAchievements v1 + local tracker & run challenge state
    pub achievements: AchievementManager,
    stage_falls: u32,
    streak_no_fall: u32,
    started_from_stage_1: bool,
    passcode_used: bool,
}

/// Secret 6-digit author passcode ("BERG" = 2-3-7-4 on a T9 phone keypad, padded to 6 digits).
/// Verified unused by all 33 original Bloxorz stage passcodes.
const AUTHOR_PASSCODE: &str = "002374";
const EASTER_EGG_DURATION_TICKS: u32 = 216; // 6.0s at 36 Hz

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GamepadFocus {
    Continue,
    Settings,
    Button(u16),
}

impl Game {
    pub fn new(manifest: GameManifest) -> Self {
        let save = SaveData::load(manifest.levels.len());
        Self {
            save,
            continue_hover: false,
            settings_hover: false,
            github_hover: false,
            open_settings_requested: false,
            gamepad_nav_active: false,
            gamepad_focus_idx: 0,
            gamepad_focus_screen: 0,
            last_mouse_stage: (-9999.0, -9999.0),
            passcode_cursor: 0,
            easter_egg_ticks: 0,
            achievements: AchievementManager::init(),
            stage_falls: 0,
            streak_no_fall: 0,
            started_from_stage_1: true,
            passcode_used: false,
            manifest,
            scene: Scene::Intro,
            anim_tick: 0,
            level: 1,
            timer: 0,
            timer_toggle: false,
            moves: 0,
            movesrem: 0,
            falls: 0,
            skiptomenu: false,
            skiptoend: false,
            intro_frame: 1,
            menu_frame: 1,
            menu_playing: true,
            menu_block_ticks: 0,
            passcode_digits: [' '; 6],
            instr_frame: 1,
            instr_playing: true,
            instr_reverse: false,
            stage_card_tick: 0,
            tiles: Vec::new(),
            tile_index: HashMap::new(),
            landable: Vec::new(),
            build_countdown: 16,
            total_i: 0,
            selected: SelectedBlock::Main,
            block: MainBlockState {
                xp: 0,
                yp: 0,
                x: 0.0,
                y: 0.0,
                prev_x: 0.0,
                prev_y: 0.0,
                xs: 0.0,
                ys: 0.0,
                frame: 1,
                playing: false,
                visible: false,
                shadow_visible: false,
                dir: MoveDir::None,
                falling: false,
                fall_ticks: 0,
                fall_pose: BlockPose::Up,
                deptherised: false,
                depth: 16500,
            },
            block2: MiniBlockState::new(16502),
            block3: MiniBlockState::new(16503),
            detractor: true,
            winning: false,
            exiting: false,
            pauseness: false,
            sky_frame: 1,
            sky_playing: true,
            moves_buffer: [0; 9],
            menuness_frame: 1,
            menuness_playing: false,
            shadow_depth: 16490,
            blockfalltime: 0,
            scatter_frames: 0,
            last_buttons: Vec::new(),
            hovered_button: None,
            prev_hovered_button: None,
        }
    }

    /// Developer helper for automated stage preview screenshots (never touches save file).
    pub fn jump_to_stage_for_preview(&mut self, lvl: usize, audio: &mut AudioEngine) {
        self.level = lvl.clamp(1, self.manifest.levels.len());
        self.timer = 0;
        self.moves = 0;
        self.falls = 0;
        audio.play_music(MusicTrack::Game);
        self.enter_build_world();
    }

    fn current_level(&self) -> &LevelData {
        let idx = self.level.saturating_sub(1).min(self.manifest.levels.len() - 1);
        &self.manifest.levels[idx]
    }

    fn tile_char_at(&self, xp: i32, yp: i32) -> char {
        if xp < 0 || xp >= 15 || yp < 0 || yp >= 10 {
            return ' ';
        }
        self.current_level()
            .grid
            .get(yp as usize)
            .and_then(|row| row.as_bytes().get(xp as usize))
            .map(|&b| b as char)
            .unwrap_or(' ')
    }

    fn enter_menu(&mut self, audio: &mut AudioEngine) {
        self.scene = Scene::Menu;
        self.level = 1;
        audio.play_music(MusicTrack::Menu);
        self.achievements.set_presence("Main Menu");
        if self.skiptoend {
            self.menu_frame = 320;
            self.menu_block_ticks = 50;
        } else if self.skiptomenu {
            self.menu_frame = 105;
            self.menu_block_ticks = 50;
        } else {
            self.menu_frame = 1;
            self.menu_block_ticks = 0;
        }
        self.menu_playing = true;
        self.passcode_digits = [' '; 6];
    }

    fn enter_instructions(&mut self) {
        self.scene = Scene::Instructions;
        self.instr_frame = 1;
        self.instr_playing = true;
        self.instr_reverse = false;
    }

    fn start_new_game(&mut self, audio: &mut AudioEngine) {
        // Main Frame 40
        self.timer = 0;
        self.moves = 0;
        self.falls = 0;
        self.stage_falls = 0;
        self.streak_no_fall = 0;
        self.started_from_stage_1 = self.level == 1 && !self.passcode_used;
        self.enter_stage_card(audio);
    }

    /// Resumes the saved stage with the run's timer / moves / falls restored.
    fn continue_saved_game(&mut self, audio: &mut AudioEngine) {
        let Some(s) = self.save.clone() else { return };
        self.level = s.level.clamp(1, self.manifest.levels.len());
        self.timer = s.timer;
        self.moves = s.moves;
        self.falls = s.falls;
        self.stage_falls = 0;
        self.streak_no_fall = 0;
        self.started_from_stage_1 = self.level == 1;
        self.passcode_used = false;
        self.skiptomenu = false;
        self.skiptoend = false;
        self.achievements.notify_save_loaded();
        self.enter_stage_card(audio);
    }

    fn autosave(&mut self) {
        self.autosave_for_level(self.level, self.movesrem);
    }

    fn autosave_for_level(&mut self, target_level: usize, moves_val: u32) {
        // A fresh run on stage 1 must not wipe real progress: the existing save is only replaced
        // once the player clears stage 1 (or loads/continues a later stage).
        if target_level == 1 && self.save.as_ref().map_or(false, |s| s.level > 1) {
            return;
        }
        if target_level < 1 || target_level > self.manifest.levels.len() {
            return;
        }
        let prev_best = self.save.as_ref().map_or(0, |s| s.best_level);
        let pass = self.manifest.levels[target_level - 1].passcode.clone();
        let data = SaveData::new(target_level, prev_best, self.timer, moves_val, self.falls, &pass);
        data.write();
        self.save = Some(data);
    }

    pub fn take_open_settings_request(&mut self) -> bool {
        std::mem::take(&mut self.open_settings_requested)
    }

    /// Centers & gently scales (0.88x) the Main Menu foreground group (BLOXORZ logo,
    /// tumbling 3D block, and buttons) so the whole menu sits balanced in the middle of the screen.
    fn menu_fg_mat() -> Matrix2D {
        Matrix2D {
            a: 0.88,
            b: 0.0,
            c: 0.0,
            d: 0.88,
            tx: 24.2,
            ty: -24.2,
        }
    }

    fn transform_menu_rect(r: SwfRect) -> SwfRect {
        let m = Self::menu_fg_mat();
        let (x0, y0) = m.transform_point(r.x_min, r.y_min);
        let (x1, y1) = m.transform_point(r.x_max, r.y_max);
        SwfRect {
            x_min: x0.min(x1),
            x_max: x0.max(x1),
            y_min: y0.min(y1),
            y_max: y0.max(y1),
        }
    }

    fn continue_rect() -> SwfRect {
        Self::transform_menu_rect(SwfRect {
            x_min: 142.5,
            x_max: 142.5 + 165.0,
            y_min: 240.5,
            y_max: 258.0,
        })
    }

    fn settings_rect(&self) -> SwfRect {
        let y_min = if self.save.is_some() { 258.5 } else { 240.5 };
        Self::transform_menu_rect(SwfRect {
            x_min: 142.5,
            x_max: 142.5 + 148.0,
            y_min,
            y_max: y_min + 17.5,
        })
    }

    fn github_rect() -> SwfRect {
        SwfRect {
            x_min: 458.0,
            x_max: 544.0,
            y_min: 7.0,
            y_max: 21.0,
        }
    }

    fn enter_stage_card(&mut self, audio: &mut AudioEngine) {
        // Main Frame 46
        self.scene = Scene::StageCard;
        audio.play_music(MusicTrack::Game);
        audio.play_sfx(318, 1.0); // Stage transition whoosh (Main Frame 46 StartSound 318)
        self.movesrem = self.moves;
        self.stage_falls = 0;
        self.pauseness = false;
        self.stage_card_tick = 1;
        self.autosave();
        self.achievements
            .set_presence(&format!("Stage {}/33 · {} moves", self.level, self.moves));
    }

    fn enter_build_world(&mut self) {
        // Main Frame 47
        self.scene = Scene::BuildWorld;
        self.selected = SelectedBlock::Main;
        self.winning = false;
        self.exiting = false;
        self.pauseness = false;
        self.detractor = true;
        self.blockfalltime = 0;
        self.scatter_frames = 0;

        self.tiles.clear();
        self.tile_index.clear();
        self.landable.clear();

        let mut rng = ::rand::thread_rng();
        let mut i: i32 = 0;
        for yp in 0..10 {
            for xp in (0..15).rev() {
                i += 1;
                let ch = self.tile_char_at(xp, yp);
                if ch != ' ' {
                    let tile = TileState::new(xp, yp, ch, i, &mut rng);
                    let idx = self.tiles.len();
                    self.tiles.push(tile);
                    self.tile_index.insert((xp, yp), idx);
                    self.landable.push((xp, yp));
                }
            }
        }
        self.total_i = i;
        self.build_countdown = 16;

        // Sky HUD starts at frame 1 and plays to frame 30
        self.sky_frame = 1;
        self.sky_playing = true;
        self.moves_buffer = [self.moves; 9];
        self.menuness_frame = 1;
        self.menuness_playing = false;

        // Hide blocks during tile build
        self.block.visible = false;
        self.block.shadow_visible = false;
        self.block2.visible = false;
        self.block2.shadow_visible = false;
        self.block3.visible = false;
        self.block3.shadow_visible = false;
    }

    fn enter_gameplay(&mut self, audio: &AudioEngine) {
        // Main Frame 50
        self.scene = Scene::Gameplay;
        let lvl = self.current_level();
        let sx = lvl.start_x;
        let sy = lvl.start_y;
        let (bx, by) = grid_to_stage(sx, sy);

        self.selected = SelectedBlock::Main;
        self.detractor = true;
        self.shadow_depth = 16384 + self.total_i + 4;

        self.block = MainBlockState {
            xp: sx,
            yp: sy,
            x: bx,
            y: by,
            prev_x: bx,
            prev_y: by,
            xs: 0.0,
            ys: 0.0,
            frame: 240, // 'land'
            playing: true,
            visible: true,
            shadow_visible: true,
            dir: MoveDir::None,
            falling: false,
            fall_ticks: 0,
            fall_pose: BlockPose::Up,
            deptherised: false,
            depth: 16384 + self.total_i + 10,
        };
        self.block2 = MiniBlockState::new(16384 + self.total_i + 12);
        self.block3 = MiniBlockState::new(16384 + self.total_i + 13);

        self.play_sprite_frame_sounds(1136, 240, audio);
    }

    fn enter_scatter_world(&mut self, audio: &AudioEngine) {
        if self.scene == Scene::ScatterWorld {
            return;
        }
        self.scene = Scene::ScatterWorld;
        self.blockfalltime = 0;
        self.scatter_frames = 0;
        // Sky plays frames 31..57 then triggers unload!
        self.sky_playing = true;
        if self.sky_frame <= 30 {
            self.sky_frame = 31;
        }
        // Sprite 336 plays sound 126 if winning, else sound 335!
        if self.winning {
            audio.play_sfx(126, 1.0);
        } else {
            audio.play_sfx(335, 1.0);
        }
    }

    fn unload_world(&mut self, audio: &mut AudioEngine) {
        // Main Frame 53
        if self.winning {
            self.level += 1;
            if self.level > self.manifest.levels.len() {
                // Game finished: the run is over, so there is nothing left to continue.
                SaveData::delete();
                self.save = None;
                self.skiptoend = true;
                self.enter_menu(audio);
            } else {
                self.enter_stage_card(audio);
            }
        } else if self.exiting {
            self.autosave();
            self.skiptomenu = true;
            self.enter_menu(audio);
        } else {
            self.falls += 1;
            self.stage_falls += 1;
            self.streak_no_fall = 0;
            self.achievements.fire_event("first_fall");
            self.moves = self.movesrem;
            self.autosave();
            self.enter_build_world();
        }
    }

    fn play_sprite_frame_sounds(&self, sprite_id: u16, frame_1based: u16, audio: &AudioEngine) {
        if let Some(sp) = self.manifest.sprites.get(&sprite_id) {
            if let Some(fr) = sp.frames.get(frame_1based.saturating_sub(1) as usize) {
                for ev in &fr.sounds {
                    if !ev.stop {
                        audio.play_sfx(ev.sound_id, ev.volume);
                    }
                }
            }
        }
    }

    /// Called by the port when the player goes back to using the mouse (moved / clicked it),
    /// so hover highlights take over from the gamepad focus immediately.
    pub fn on_mouse_activated(&mut self) {
        self.gamepad_nav_active = false;
    }

    fn menu_focus_items(&self) -> (u8, Vec<GamepadFocus>) {
        // Screen 1: Main Menu idle (frame 134) — strictly top-to-bottom visual order
        if self.scene == Scene::Menu && self.menu_frame == 134 && !self.menu_playing {
            let mut items = Vec::with_capacity(6);
            items.push(GamepadFocus::Button(137)); // Start New Game
            items.push(GamepadFocus::Button(136)); // Load Stage
            items.push(GamepadFocus::Button(135)); // Sound On/Off
            items.push(GamepadFocus::Button(138)); // Credits
            if self.save.is_some() {
                items.push(GamepadFocus::Continue);
            }
            items.push(GamepadFocus::Settings);    // Port Settings (F2)
            return (1, items);
        }
        // Screen 2: Credits idle (frame 275)
        if self.scene == Scene::Menu && self.menu_frame == 275 && !self.menu_playing {
            let back_id = self
                .last_buttons
                .iter()
                .map(|(bid, _)| *bid)
                .find(|bid| matches!(bid, 161 | 168))
                .unwrap_or(168);
            let mut items = vec![GamepadFocus::Button(back_id)];
            if self.last_buttons.iter().any(|(bid, _)| *bid == 135) {
                items.push(GamepadFocus::Button(135));
            }
            return (2, items);
        }
        // Screen 3: Victory idle (frame 357)
        if self.scene == Scene::Menu && self.menu_frame == 357 && !self.menu_playing {
            return (3, vec![GamepadFocus::Button(180)]);
        }
        // Screen 4: Gameplay Pause menu idle (menuness_frame 13) — top-to-bottom visual order
        if self.scene == Scene::Gameplay && self.menuness_frame == 13 && !self.menuness_playing {
            return (
                4,
                vec![
                    GamepadFocus::Button(1153), // Resume
                    GamepadFocus::Button(135),  // Sound On/Off
                    GamepadFocus::Button(1157), // Main Menu
                ],
            );
        }
        (0, Vec::new())
    }

    // =========================================================================
    // Per-tick update at exact 36 FPS
    // =========================================================================
    pub fn tick(
        &mut self,
        audio: &mut AudioEngine,
        mouse_stage: (f32, f32),
        clicked: bool,
        gp: GamepadTickInput,
    ) {
        self.anim_tick = self.anim_tick.wrapping_add(1);
        self.achievements.tick();
        if self.easter_egg_ticks > 0 {
            self.easter_egg_ticks -= 1;
        }

        // Snapshot previous positions/alphas for sub-frame high-FPS interpolation
        for tile in &mut self.tiles {
            tile.prev_x = tile.x;
            tile.prev_y = tile.y;
            tile.prev_alpha = tile.alpha;
        }
        self.block.prev_x = self.block.x;
        self.block.prev_y = self.block.y;
        self.block2.prev_x = self.block2.x;
        self.block2.prev_y = self.block2.y;
        self.block3.prev_x = self.block3.x;
        self.block3.prev_y = self.block3.y;

        // Detect mouse movement vs gamepad menu navigation.
        // `mouse_stage.0 <= NO_MOUSE` means the port decided the mouse is not the active input
        // device (gamepad/keyboard in use), so a stationary pointer must not hover anything.
        let has_mouse = mouse_stage.0 > NO_MOUSE_SENTINEL + 1.0;
        let mut mouse_moved = clicked;
        if has_mouse {
            mouse_moved = (mouse_stage.0 - self.last_mouse_stage.0).abs() > 1.5
                || (mouse_stage.1 - self.last_mouse_stage.1).abs() > 1.5
                || clicked;
            self.last_mouse_stage = mouse_stage;
        }
        if mouse_moved {
            self.gamepad_nav_active = false;
        }

        let (focus_screen, focus_items) = self.menu_focus_items();
        if focus_screen != self.gamepad_focus_screen {
            self.gamepad_focus_screen = focus_screen;
            self.gamepad_focus_idx = if focus_screen == 1 {
                focus_items
                    .iter()
                    .position(|f| *f == GamepadFocus::Continue)
                    .unwrap_or(0)
            } else {
                0
            };
            // Always show a clear default selection indicator when a menu finishes opening
            // (moving or clicking the mouse immediately switches focus to the cursor).
            if matches!(focus_screen, 1 | 4) && !mouse_moved {
                self.gamepad_nav_active = true;
            }
        }

        let mut gp_activated: Option<GamepadFocus> = None;
        if focus_screen != 0 && !focus_items.is_empty() {
            self.gamepad_focus_idx = self.gamepad_focus_idx.min(focus_items.len() - 1);

            let kb_nav_up = is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W);
            let kb_nav_down = is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S);
            let kb_confirm = self.gamepad_nav_active
                && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space));
            let kb_cancel_credits = focus_screen == 2 && is_key_pressed(KeyCode::Escape);

            // Sync focus to whichever button the mouse was hovering when transitioning to keyboard/gamepad nav
            let mouse_focus_idx = if !self.gamepad_nav_active {
                let cur = if self.continue_hover {
                    Some(GamepadFocus::Continue)
                } else if self.settings_hover {
                    Some(GamepadFocus::Settings)
                } else {
                    self.hovered_button.map(GamepadFocus::Button)
                };
                cur.and_then(|c| focus_items.iter().position(|it| *it == c))
            } else {
                None
            };

            if gp.nav_up || gp.nav_left || kb_nav_up {
                if !self.gamepad_nav_active {
                    self.gamepad_nav_active = true;
                    if let Some(ci) = mouse_focus_idx {
                        self.gamepad_focus_idx = (ci + focus_items.len() - 1) % focus_items.len();
                    }
                } else {
                    self.gamepad_focus_idx =
                        (self.gamepad_focus_idx + focus_items.len() - 1) % focus_items.len();
                }
            } else if gp.nav_down || gp.nav_right || kb_nav_down {
                if !self.gamepad_nav_active {
                    self.gamepad_nav_active = true;
                    if let Some(ci) = mouse_focus_idx {
                        self.gamepad_focus_idx = (ci + 1) % focus_items.len();
                    }
                } else {
                    self.gamepad_focus_idx = (self.gamepad_focus_idx + 1) % focus_items.len();
                }
            } else if gp.any_nav() {
                self.gamepad_nav_active = true;
            }

            // Quick mute toggle with Y / Triangle on menus
            if gp.mute_toggle && focus_items.contains(&GamepadFocus::Button(135)) {
                self.handle_button_click(135, audio);
            }

            // Back / Cancel / Resume shortcuts
            if gp.cancel || kb_cancel_credits {
                match focus_screen {
                    2 => {
                        let back_id = focus_items
                            .first()
                            .and_then(|f| match f {
                                GamepadFocus::Button(b) => Some(*b),
                                _ => None,
                            })
                            .unwrap_or(168);
                        self.handle_button_click(back_id, audio);
                        return;
                    }
                    3 => {
                        self.handle_button_click(180, audio);
                        return;
                    }
                    4 => {
                        self.handle_button_click(1153, audio);
                        return;
                    }
                    _ => {}
                }
            }

            if gp.start {
                match focus_screen {
                    1 | 3 => {
                        gp_activated = Some(focus_items[self.gamepad_focus_idx]);
                    }
                    4 => {
                        self.handle_button_click(1153, audio);
                        return;
                    }
                    _ => {}
                }
            }

            if (gp.confirm || kb_confirm) && gp_activated.is_none() {
                gp_activated = Some(focus_items[self.gamepad_focus_idx]);
            }
        }

        let menu_idle =
            self.scene == Scene::Menu && self.menu_frame == 134 && !self.menu_playing;
        let cont_visible = menu_idle && self.save.is_some();

        // Determine hovered button (keyboard/gamepad focus takes precedence while navigating)
        let (next_hovered_button, cont_hover, set_hover, gh_hover) =
            if self.gamepad_nav_active && focus_screen != 0 && !focus_items.is_empty() {
                match focus_items[self.gamepad_focus_idx] {
                    GamepadFocus::Continue => (None, cont_visible, false, false),
                    GamepadFocus::Settings => (None, false, menu_idle, false),
                    GamepadFocus::Button(bid) => (Some(bid), false, false, false),
                }
            } else {
                // Pick the containing button whose vertical center is closest to the cursor
                // so slightly overlapping stacked SWF menu buttons get equal, fair hit strips.
                let mut hb = None;
                let mut best_dy = f32::INFINITY;
                for &(bid, rect) in &self.last_buttons {
                    if matches!(bid, 16 | 165) {
                        continue;
                    }
                    if rect.contains(mouse_stage.0, mouse_stage.1) {
                        let cy = (rect.y_min + rect.y_max) * 0.5;
                        let dy = (mouse_stage.1 - cy).abs();
                        if dy <= best_dy {
                            best_dy = dy;
                            hb = Some(bid);
                        }
                    }
                }
                let ch =
                    cont_visible && Self::continue_rect().contains(mouse_stage.0, mouse_stage.1);
                let sh = menu_idle && self.settings_rect().contains(mouse_stage.0, mouse_stage.1);
                let gh = menu_idle && Self::github_rect().contains(mouse_stage.0, mouse_stage.1);
                (hb, ch, sh, gh)
            };

        self.hovered_button = next_hovered_button;
        if self.hovered_button != self.prev_hovered_button {
            if let Some(bid) = self.hovered_button {
                // Most UI buttons play hover sound (Sprite 4 frame 2 -> Sound 2)
                if !matches!(bid, 16 | 161 | 165 | 191 | 196 | 208) {
                    audio.play_sfx(2, 1.0);
                }
            }
            self.prev_hovered_button = self.hovered_button;
        }

        // Global game timer (Sprite 6 increments every 2 frames when in StageCard..ScatterWorld)
        if matches!(
            self.scene,
            Scene::StageCard | Scene::BuildWorld | Scene::Gameplay | Scene::ScatterWorld
        ) {
            self.timer_toggle = !self.timer_toggle;
            if self.timer_toggle {
                self.timer += 1;
            }
        }

        if cont_hover && !self.continue_hover {
            audio.play_sfx(2, 1.0);
        }
        self.continue_hover = cont_hover;

        if set_hover && !self.settings_hover {
            audio.play_sfx(2, 1.0);
        }
        self.settings_hover = set_hover;

        if gh_hover && !self.github_hover {
            audio.play_sfx(2, 1.0);
        }
        self.github_hover = gh_hover;

        // Handle gamepad confirmation on active menu item
        if let Some(target) = gp_activated {
            match target {
                GamepadFocus::Continue => {
                    if cont_visible {
                        audio.play_sfx(3, 1.0);
                        self.continue_saved_game(audio);
                        return;
                    }
                }
                GamepadFocus::Settings => {
                    audio.play_sfx(3, 1.0);
                    self.open_settings_requested = true;
                    return;
                }
                GamepadFocus::Button(bid) => {
                    self.handle_button_click(bid, audio);
                    return;
                }
            }
        }

        if cont_visible
            && ((clicked && cont_hover)
                || is_key_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::C))
        {
            audio.play_sfx(3, 1.0);
            self.continue_saved_game(audio);
            return;
        }

        if menu_idle && clicked && set_hover {
            audio.play_sfx(3, 1.0);
            self.open_settings_requested = true;
            return;
        }

        if menu_idle && clicked && gh_hover {
            audio.play_sfx(3, 1.0);
            open_external_url("https://github.com/Oficina-do-Berg/Bloxorz-Port");
            return;
        }

        // Handle mouse button clicks
        if clicked {
            if let Some(bid) = self.hovered_button {
                self.handle_button_click(bid, audio);
            }
        }

        match self.scene {
            Scene::Intro => self.tick_intro(audio, clicked, gp),
            Scene::Menu => self.tick_menu(audio, gp),
            Scene::Instructions => self.tick_instructions(gp),
            Scene::StageCard => self.tick_stage_card(),
            Scene::BuildWorld => self.tick_build_world(audio),
            Scene::Gameplay => self.tick_gameplay(audio, gp),
            Scene::ScatterWorld => self.tick_scatter_world(audio),
        }
    }

    fn handle_button_click(&mut self, bid: u16, audio: &mut AudioEngine) {
        // Click sound (Sprite 4 frame 4 -> Sound 3)
        if !matches!(bid, 16 | 161 | 165 | 191 | 196 | 208) {
            audio.play_sfx(3, 1.0);
        }
        match bid {
            // Mute toggle buttons (Menu 135, Passcode 156, Pause 135)
            135 | 156 => {
                let muted = audio.toggle_mute();
                if !muted {
                    audio.play_sfx(3, 1.0);
                }
            }
            // Main Menu (Sprite 182 Frame 134)
            137 => {
                // Start New Game -> plays 135..165 -> Instructions
                self.level = 1;
                self.passcode_used = false;
                self.menu_playing = true;
            }
            136 => {
                // Load Stage -> Passcode drawer (Frame 167..176)
                self.menu_frame = 167;
                self.menu_playing = true;
                self.passcode_digits = [' '; 6];
                self.passcode_cursor = 0;
            }
            138 => {
                // Credits (Frame 251..275)
                self.menu_frame = 251;
                self.menu_playing = true;
            }
            // Passcode screen (Sprite 182 Frame 176)
            155 => {
                self.menu_frame = 296;
                self.menu_playing = true;
            }
            157 => {
                // Check entered 6-digit passcode (plus Oficina-do-Berg secret signature code 002374)
                let entered: String = self.passcode_digits.iter().collect();
                if entered == AUTHOR_PASSCODE {
                    self.easter_egg_ticks = EASTER_EGG_DURATION_TICKS;
                    self.passcode_digits = [' '; 6];
                    self.passcode_cursor = 0;
                    audio.play_sfx(126, 1.0);
                    self.achievements.fire_event("secret_berg");
                } else if let Some(lvl) = self.manifest.levels.iter().find(|l| l.passcode == entered) {
                    self.level = lvl.number;
                    if lvl.number > 1 {
                        self.passcode_used = true;
                        self.started_from_stage_1 = false;
                        self.achievements.notify_casual("passcode");
                    } else {
                        self.passcode_used = false;
                    }
                    self.menu_frame = 187;
                    self.menu_playing = true;
                }
            }
            158 => {
                // Start New Game from passcode drawer -> 219..249 -> Instructions
                self.level = 1;
                self.passcode_used = false;
                self.menu_frame = 219;
                self.menu_playing = true;
            }
            159 | 161 | 168 => {
                // Close drawer / Back from credits
                self.menu_playing = true;
            }
            // Victory screen (Sprite 181 Button 180)
            180 => {
                self.menu_playing = true;
            }
            // Instructions (Sprite 250)
            191 | 197 | 208 | 209 => {
                self.instr_reverse = true;
                self.instr_playing = false;
            }
            196 | 199 | 249 => {
                self.instr_reverse = false;
                self.instr_playing = true;
            }
            198 => {
                // Skip instructions -> jump to 186 -> 196 starts game
                self.instr_reverse = false;
                self.instr_frame = 186;
                self.instr_playing = true;
            }
            // Gameplay HUD Menu button (Sprite 329 Button 327)
            327 => {
                if self.scene == Scene::Gameplay && !self.block.falling {
                    self.menuness_playing = true;
                    if self.menuness_frame == 1 {
                        self.pauseness = true;
                    }
                }
            }
            // Pause menu Resume (Sprite 1163 Button 1153)
            1153 => {
                self.menuness_playing = true;
            }
            // Pause menu Exit to Main Menu (Sprite 1163 Button 1157)
            1157 => {
                self.menuness_frame = 26;
                self.menuness_playing = true;
            }
            _ => {}
        }
    }

    fn tick_intro(&mut self, audio: &mut AudioEngine, clicked: bool, gp: GamepadTickInput) {
        self.play_sprite_frame_sounds(25, self.intro_frame, audio);
        if clicked
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Escape)
            || gp.any_skip
        {
            if gp.any_skip {
                self.gamepad_nav_active = true;
            }
            self.enter_menu(audio);
            return;
        }
        if self.intro_frame >= 139 {
            self.enter_menu(audio);
        } else {
            self.intro_frame += 1;
        }
    }

    fn tick_menu(&mut self, audio: &mut AudioEngine, gp: GamepadTickInput) {
        if self.menu_frame >= 62 && self.menu_frame <= 319 {
            self.menu_block_ticks = self.menu_block_ticks.wrapping_add(1);
        }
        // Handle keyboard & gamepad input when on Passcode screen (frame 176)
        if self.menu_frame == 176 && !self.menu_playing {
            while let Some(c) = get_char_pressed() {
                if c.is_ascii_digit() {
                    if let Some(idx) = self.passcode_digits.iter().position(|d| *d == ' ') {
                        self.passcode_digits[idx] = c;
                        self.passcode_cursor = (idx + 1).min(5);
                    }
                }
            }
            if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete) {
                for j in (0..6).rev() {
                    if self.passcode_digits[j] != ' ' {
                        self.passcode_digits[j] = ' ';
                        self.passcode_cursor = j;
                        break;
                    }
                }
            }
            if is_key_pressed(KeyCode::Enter) || gp.start {
                self.handle_button_click(157, audio);
            }
            if is_key_pressed(KeyCode::Escape) || gp.cancel {
                self.handle_button_click(159, audio);
            }
            if gp.mute_toggle {
                self.handle_button_click(156, audio);
            }

            // Gamepad digit picker: Up/Down cycles 0-9, Right/A advances, Left/X clears/steps back
            self.passcode_cursor = self.passcode_cursor.min(5);
            if gp.nav_up {
                let d = &mut self.passcode_digits[self.passcode_cursor];
                *d = match *d {
                    ' ' => '0',
                    '9' => '0',
                    c if c.is_ascii_digit() => ((c as u8) + 1) as char,
                    _ => '0',
                };
                audio.play_sfx(2, 0.8);
            } else if gp.nav_down {
                let d = &mut self.passcode_digits[self.passcode_cursor];
                *d = match *d {
                    ' ' => '9',
                    '0' => '9',
                    c if c.is_ascii_digit() => ((c as u8) - 1) as char,
                    _ => '9',
                };
                audio.play_sfx(2, 0.8);
            } else if gp.nav_right {
                if self.passcode_digits[self.passcode_cursor] == ' ' {
                    self.passcode_digits[self.passcode_cursor] = '0';
                }
                if self.passcode_cursor < 5 {
                    self.passcode_cursor += 1;
                }
                audio.play_sfx(2, 0.8);
            } else if gp.nav_left || gp.backspace {
                if self.passcode_digits[self.passcode_cursor] != ' ' {
                    self.passcode_digits[self.passcode_cursor] = ' ';
                    audio.play_sfx(2, 0.8);
                } else if self.passcode_cursor > 0 {
                    self.passcode_cursor -= 1;
                    self.passcode_digits[self.passcode_cursor] = ' ';
                    audio.play_sfx(2, 0.8);
                }
            } else if gp.confirm {
                if self.passcode_digits.iter().all(|d| *d != ' ') {
                    self.handle_button_click(157, audio);
                } else {
                    if self.passcode_digits[self.passcode_cursor] == ' ' {
                        self.passcode_digits[self.passcode_cursor] = '0';
                    }
                    if self.passcode_cursor < 5 {
                        self.passcode_cursor += 1;
                    }
                    audio.play_sfx(2, 0.8);
                }
            }
        }

        if !self.menu_playing {
            return;
        }
        self.menu_frame += 1;
        self.play_sprite_frame_sounds(182, self.menu_frame, audio);

        // Exact Sprite 182 frame actions from disassembly
        match self.menu_frame {
            134 | 176 | 275 | 357 => {
                self.menu_playing = false;
            }
            165 | 249 => {
                self.enter_instructions();
            }
            186 => {
                self.menu_frame = 134;
                self.menu_playing = false;
            }
            217 => {
                self.start_new_game(audio);
            }
            295 => {
                self.menu_frame = 134;
                self.menu_playing = false;
            }
            319 => {
                self.menu_frame = 275;
                self.menu_playing = false;
            }
            365 => {
                self.skiptoend = false;
                self.skiptomenu = false;
                self.menu_frame = 1;
                self.menu_block_ticks = 0;
                self.menu_playing = true;
            }
            _ => {}
        }
    }

    fn tick_instructions(&mut self, gp: GamepadTickInput) {
        if self.instr_reverse {
            if self.instr_frame > 1 {
                self.instr_frame -= 1;
            }
            if self.instr_frame == 1 {
                self.skiptomenu = true;
                self.scene = Scene::Menu;
                self.menu_frame = 105;
                self.menu_block_ticks = 50;
                self.menu_playing = true;
                return;
            }
            if matches!(
                self.instr_frame,
                14 | 34 | 54 | 74 | 94 | 114 | 134 | 154 | 174
            ) {
                self.instr_reverse = false;
            }
            return;
        }

        if !self.instr_playing {
            if is_key_pressed(KeyCode::Right)
                || is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::Enter)
                || gp.nav_right
                || gp.confirm
            {
                self.instr_playing = true;
            } else if is_key_pressed(KeyCode::Left) || gp.nav_left {
                self.instr_reverse = true;
            } else if is_key_pressed(KeyCode::Escape) || gp.cancel || gp.start {
                self.instr_frame = 186;
                self.instr_playing = true;
            }
            return;
        }

        self.instr_frame += 1;
        match self.instr_frame {
            14 | 34 | 54 | 74 | 94 | 114 | 134 | 154 | 174 => {
                self.instr_playing = false;
            }
            184 | 196 => {
                // Start New Game (Main Frame 40)
                self.timer = 0;
                self.moves = 0;
                self.falls = 0;
                self.scene = Scene::StageCard;
                self.stage_card_tick = 0; // triggers sound & init next tick
            }
            _ => {}
        }
    }

    fn tick_stage_card(&mut self) {
        // If transitioned directly from Instructions without audio ref, play StageCard audio on tick 0
        if self.stage_card_tick == 0 {
            self.stage_card_tick = 1;
        }
        // Sprite 316 plays 75 frames then advances to Main Frame 47 (BuildWorld)
        self.stage_card_tick += 1;
        if self.stage_card_tick >= 75 {
            self.enter_build_world();
        }
    }

    pub fn ensure_stage_card_audio(&mut self, audio: &mut AudioEngine) {
        if self.scene == Scene::StageCard && self.stage_card_tick == 1 {
            audio.play_music(MusicTrack::Game);
            audio.play_sfx(318, 1.0);
            self.movesrem = self.moves;
            self.pauseness = false;
            self.autosave();
        }
    }

    fn tick_tiles(&mut self, in_gameplay: bool, audio: &AudioEngine) -> bool {
        let mut trigger_overair_after_door_close = false;
        for tile in &mut self.tiles {
            // Tick flasher sub-sprite (Sprite 254: stops at 1; 2..8 -> 1; 22..28 -> 1)
            if tile.flasher_playing {
                tile.flasher_frame += 1;
                if tile.flasher_frame == 8 || tile.flasher_frame >= 28 {
                    tile.flasher_frame = 1;
                    tile.flasher_playing = false;
                }
            }

            if !tile.playing {
                continue;
            }
            tile.frame += 1;
            // Play tile sound events (door open 37/127, door close 43/133, crumble 184)
            match tile.frame {
                37 | 127 => audio.play_sfx(269, 1.0),
                43 | 133 => audio.play_sfx(276, 1.0),
                184 => audio.play_sfx(304, 1.0),
                _ => {}
            }

            // Exact Sprite 305 frame actions
            match tile.frame {
                16 => {
                    tile.frame = 25;
                    tile.playing = false;
                }
                25 | 26 | 27 => {
                    tile.playing = false;
                }
                32 => {
                    if in_gameplay {
                        if tile.starton {
                            tile.frame = 34;
                        } else {
                            tile.frame = 33;
                            tile.playing = false;
                            tile.mask_visible = false;
                        }
                    } else {
                        tile.frame = 31;
                    }
                }
                33 => {
                    tile.playing = false;
                    tile.mask_visible = false;
                }
                40 => {
                    tile.playing = false;
                    tile.passable = true;
                    tile.mask_visible = true;
                }
                41 => {
                    tile.passable = false;
                    tile.mask_visible = false;
                    trigger_overair_after_door_close = true;
                }
                47 => {
                    tile.frame = 33;
                    tile.playing = false;
                    tile.mask_visible = false;
                }
                49 => {
                    tile.frame = 57;
                }
                70 => {
                    tile.playing = false;
                }
                72 => {
                    tile.frame = 79;
                }
                93 => {
                    tile.playing = false;
                }
                96 => {
                    if in_gameplay {
                        tile.frame = 97;
                    } else {
                        tile.frame = 95;
                    }
                }
                115 => {
                    tile.playing = false;
                }
                122 => {
                    if in_gameplay {
                        if tile.starton {
                            tile.frame = 124;
                        } else {
                            tile.frame = 123;
                            tile.playing = false;
                            tile.mask_visible = false;
                        }
                    } else {
                        tile.frame = 121;
                    }
                }
                123 => {
                    tile.playing = false;
                    tile.mask_visible = false;
                }
                130 => {
                    tile.playing = false;
                    tile.passable = true;
                    tile.mask_visible = true;
                }
                131 => {
                    tile.passable = false;
                    tile.mask_visible = false;
                    trigger_overair_after_door_close = true;
                }
                137 => {
                    tile.frame = 123;
                    tile.playing = false;
                    tile.mask_visible = false;
                }
                139 => {
                    tile.frame = 145;
                }
                160 => {
                    tile.playing = false;
                }
                162 => {
                    tile.frame = 168;
                }
                183 | 204 => {
                    tile.playing = false;
                }
                _ => {}
            }
        }
        trigger_overair_after_door_close
    }

    fn tick_sky(&mut self) {
        // Shift 9-frame moves display delay buffer (exact sky enterFrame)
        for k in (1..9).rev() {
            self.moves_buffer[k] = self.moves_buffer[k - 1];
        }
        self.moves_buffer[0] = self.moves;

        if self.sky_playing {
            self.sky_frame += 1;
            if self.sky_frame == 30 {
                self.sky_playing = false;
            }
        }
    }

    fn tick_build_world(&mut self, audio: &AudioEngine) {
        self.tick_sky();
        // Main Frame 48 spawns 3 random tiles per 2 frames (Frame 48 -> Frame 49 -> Frame 48 loop)
        if self.anim_tick % 2 == 0 {
            if self.landable.is_empty() {
                self.build_countdown -= 1;
            } else {
                let mut rng = ::rand::thread_rng();
                for _ in 0..3 {
                    if self.landable.is_empty() {
                        break;
                    }
                    let idx = rng.gen_range(0..self.landable.len());
                    let (xp, yp) = self.landable.swap_remove(idx);
                    if let Some(&ti) = self.tile_index.get(&(xp, yp)) {
                        self.tiles[ti].playing = true;
                    }
                }
            }
        }

        self.tick_tiles(false, audio);

        if self.build_countdown <= 0 {
            self.enter_gameplay(audio);
        }
    }

    fn tick_gameplay(&mut self, audio: &mut AudioEngine, gp: GamepadTickInput) {
        self.tick_sky();

        // Pause menu shortcut with Escape or Gamepad Start
        if (is_key_pressed(KeyCode::Escape) || gp.start) && !self.block.falling {
            if self.menuness_frame == 1 && !self.menuness_playing {
                self.menuness_playing = true;
                self.pauseness = true;
                if gp.start {
                    self.gamepad_nav_active = true;
                }
            } else if self.menuness_frame == 13 && !self.menuness_playing {
                self.menuness_playing = true;
            }
        }

        // Tick menuness (Sprite 1163)
        if self.menuness_playing {
            self.menuness_frame += 1;
            match self.menuness_frame {
                13 => {
                    self.menuness_playing = false;
                    self.pauseness = true;
                }
                25 => {
                    self.menuness_frame = 1;
                    self.menuness_playing = false;
                    self.pauseness = false;
                }
                38 => {
                    self.menuness_playing = false;
                    self.exiting = true;
                    if self.selected == SelectedBlock::Main {
                        self.block.frame = 350;
                        self.block.playing = true;
                    }
                    self.block2.frame = 105;
                    self.block2.playing = true;
                    self.block3.frame = 105;
                    self.block3.playing = true;
                    self.enter_scatter_world(audio);
                    return;
                }
                _ => {}
            }
        }

        // Tick tiles (and if a door closed under a block, run overair2 immediately!)
        let door_closed = self.tick_tiles(true, audio);
        if door_closed {
            match self.selected {
                SelectedBlock::Main => {
                    let pose = match self.block.frame {
                        1 => Some(BlockPose::Up),
                        41 => Some(BlockPose::Far),
                        81 => Some(BlockPose::Long),
                        _ => None,
                    };
                    if let Some(p) = pose {
                        self.main_overair2(p, false, audio);
                    }
                }
                SelectedBlock::Mini2 | SelectedBlock::Mini3 => {
                    self.mini_overair2(false, false, audio);
                    self.mini_overair2(true, false, audio);
                }
            }
        }

        // Spacebar / Gamepad (A, X, LB, RB) toggle between split blocks
        if (is_key_pressed(KeyCode::Space) || gp.split_toggle) && !self.pauseness {
            match self.selected {
                SelectedBlock::Mini3 => {
                    self.block2.selecta_frame = 2;
                    self.block2.selecta_playing = true;
                    if self.block3.selecta_frame < 30 {
                        self.block3.selecta_frame = 30;
                        self.block3.selecta_playing = true;
                    }
                    self.selected = SelectedBlock::Mini2;
                }
                SelectedBlock::Mini2 => {
                    self.block3.selecta_frame = 2;
                    self.block3.selecta_playing = true;
                    if self.block2.selecta_frame < 30 {
                        self.block2.selecta_frame = 30;
                        self.block2.selecta_playing = true;
                    }
                    self.selected = SelectedBlock::Mini3;
                }
                SelectedBlock::Main => {}
            }
        }

        // Tick main block animation
        if self.block.playing {
            self.block.frame += 1;
            self.play_sprite_frame_sounds(1136, self.block.frame, audio);
            self.handle_main_block_frame(audio);
        }

        // Main block falling physics
        if self.selected == SelectedBlock::Main && self.block.falling {
            if !self.block.deptherised {
                self.block.deptherised = true;
                self.main_deptheriser();
            }
            self.block.fall_ticks += 1;
            self.block.x += self.block.xs;
            self.block.y += self.block.ys;
            self.block.ys += GRAVITY;
        }

        // Main block movement input (arrows + WASD + gamepad D-Pad / Left Stick)
        let left_down = is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || gp.left_down;
        let up_down = is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) || gp.up_down;
        let right_down = is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || gp.right_down;
        let down_down = is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) || gp.down_down;

        if self.selected == SelectedBlock::Main && !self.pauseness && !self.block.playing {
            if left_down {
                match self.block.frame {
                    1 => { self.block.frame = 2; self.block.playing = true; self.block.dir = MoveDir::Left; self.moves += 1; }
                    41 => { self.block.frame = 42; self.block.playing = true; self.block.dir = MoveDir::Left; self.moves += 1; }
                    81 => { self.block.frame = 82; self.block.playing = true; self.block.dir = MoveDir::Left; self.moves += 1; }
                    _ => {}
                }
            } else if up_down {
                match self.block.frame {
                    1 => { self.block.frame = 12; self.block.playing = true; self.block.dir = MoveDir::Up; self.moves += 1; }
                    41 => { self.block.frame = 52; self.block.playing = true; self.block.dir = MoveDir::Up; self.moves += 1; }
                    81 => { self.block.frame = 92; self.block.playing = true; self.block.dir = MoveDir::Up; self.moves += 1; }
                    _ => {}
                }
            } else if right_down {
                match self.block.frame {
                    1 => { self.block.frame = 22; self.block.playing = true; self.block.dir = MoveDir::Right; self.moves += 1; }
                    41 => { self.block.frame = 62; self.block.playing = true; self.block.dir = MoveDir::Right; self.moves += 1; }
                    81 => { self.block.frame = 102; self.block.playing = true; self.block.dir = MoveDir::Right; self.moves += 1; }
                    _ => {}
                }
            } else if down_down {
                match self.block.frame {
                    1 => { self.block.frame = 32; self.block.playing = true; self.block.dir = MoveDir::Down; self.moves += 1; }
                    41 => { self.block.frame = 72; self.block.playing = true; self.block.dir = MoveDir::Down; self.moves += 1; }
                    81 => { self.block.frame = 112; self.block.playing = true; self.block.dir = MoveDir::Down; self.moves += 1; }
                    _ => {}
                }
            }
        }

        // Tick split blocks (block2 & block3)
        self.tick_mini_block(false, left_down, up_down, right_down, down_down, audio);
        self.tick_mini_block(true, left_down, up_down, right_down, down_down, audio);

        // Dynamic depth sorting between block2 & block3 (exact block enterFrame logic)
        if self.selected != SelectedBlock::Main {
            let pb2x = self.block2.xp;
            let mut pb2y = self.block2.yp;
            let pb3x = self.block3.xp;
            let mut pb3y = self.block3.yp;
            if self.block2.frame > 11 && self.block2.frame < 21 { pb2y -= 1; }
            if self.block3.frame > 11 && self.block3.frame < 21 { pb3y -= 1; }
            if self.block2.frame > 31 && self.block2.frame < 41 { pb2y += 1; }
            if self.block3.frame > 31 && self.block3.frame < 41 { pb3y += 1; }
            if pb2y != pb3y {
                if (pb2y < pb3y) == (self.block2.depth > self.block3.depth) {
                    std::mem::swap(&mut self.block2.depth, &mut self.block3.depth);
                }
            } else if (pb2x > pb3x) == (self.block2.depth > self.block3.depth) {
                std::mem::swap(&mut self.block2.depth, &mut self.block3.depth);
            }
        }

        // Check fall-off-screen -> scatter world
        if self.block.y > 1000.0 || self.block2.y > 1000.0 || self.block3.y > 1000.0 {
            if self.block2.y > 1000.0 {
                self.block3.frame = 105;
                self.block3.playing = true;
            }
            if self.block3.y > 1000.0 {
                self.block2.frame = 105;
                self.block2.playing = true;
            }
            self.enter_scatter_world(audio);
        }
    }

    fn handle_main_block_frame(&mut self, audio: &AudioEngine) {
        match self.block.frame {
            1 | 41 | 81 => {
                self.block.playing = false;
                self.block.dir = MoveDir::None;
            }
            2 | 42 | 82 => self.block.dir = MoveDir::Left,
            12 | 52 | 92 => self.block.dir = MoveDir::Up,
            22 | 62 | 102 => self.block.dir = MoveDir::Right,
            32 | 72 | 112 => self.block.dir = MoveDir::Down,
            10 => { self.block.xp -= 2; self.reposition_main(); self.main_overair2(BlockPose::Long, true, audio); }
            20 => { self.block.yp -= 1; self.reposition_main(); self.main_overair2(BlockPose::Far, true, audio); }
            30 => { self.block.xp += 1; self.reposition_main(); self.main_overair2(BlockPose::Long, true, audio); }
            40 => { self.block.yp += 2; self.reposition_main(); self.main_overair2(BlockPose::Far, true, audio); }
            50 => { self.block.xp -= 1; self.reposition_main(); self.main_overair2(BlockPose::Far, true, audio); }
            60 => { self.block.yp -= 2; self.reposition_main(); self.main_overair2(BlockPose::Up, true, audio); }
            70 => { self.block.xp += 1; self.reposition_main(); self.main_overair2(BlockPose::Far, true, audio); }
            80 => { self.block.yp += 1; self.reposition_main(); self.main_overair2(BlockPose::Up, true, audio); }
            90 => { self.block.xp -= 1; self.reposition_main(); self.main_overair2(BlockPose::Up, true, audio); }
            100 => { self.block.yp -= 1; self.reposition_main(); self.main_overair2(BlockPose::Long, true, audio); }
            110 => { self.block.xp += 2; self.reposition_main(); self.main_overair2(BlockPose::Up, true, audio); }
            121 => { self.block.yp += 1; self.reposition_main(); self.main_overair2(BlockPose::Long, true, audio); }
            // Falling animation loops
            131 => self.block.frame = 122,
            140 => self.block.frame = 132,
            150 => self.block.frame = 141,
            159 => self.block.frame = 151,
            169 => self.block.frame = 160,
            179 => self.block.frame = 170,
            189 => self.block.frame = 180,
            199 => self.block.frame = 190,
            209 => self.block.frame = 200,
            219 => self.block.frame = 210,
            229 => self.block.frame = 220,
            239 => self.block.frame = 230,
            // Landing finished -> idle up
            257 => {
                self.block.frame = 1;
                self.block.playing = false;
                self.block.dir = MoveDir::None;
            }
            // End hole win drop
            267 => {
                self.winning = true;
                self.block.y += 100.0;
            }
            268 => {
                self.block.frame = 267;
                self.winning = true;
                self.block.y += 100.0;
            }
            // Split teleport finish (frame 282)
            282 => {
                self.block.playing = false;
                self.block.visible = false;
                self.block.shadow_visible = false;
                self.selected = SelectedBlock::Mini2;
                self.achievements.fire_event("split_personality");

                let key = format!("swatch{}{}", self.block.xp, self.block.yp);
                if let Some(sp) = self.current_level().splits.get(&key).copied() {
                    self.block2.xp = sp.x1;
                    self.block2.yp = sp.y1;
                    self.block2.reposition();
                    self.block2.visible = true;
                    self.block2.shadow_visible = false;
                    self.block2.falling = false;
                    self.block2.fall_ticks = 0;
                    self.block2.deptherised = false;
                    self.block2.frame = 83; // spawn
                    self.block2.playing = true;
                    self.block2.selecta_frame = 2;
                    self.block2.selecta_playing = true;
                    self.play_sprite_frame_sounds(813, 83, audio);

                    self.block3.xp = sp.x2;
                    self.block3.yp = sp.y2;
                    self.block3.reposition();
                    self.block3.visible = true;
                    self.block3.shadow_visible = false;
                    self.block3.falling = false;
                    self.block3.fall_ticks = 0;
                    self.block3.deptherised = false;
                    self.block3.frame = 97; // spawn2
                    self.block3.playing = true;
                    self.block3.selecta_frame = 1;
                    self.block3.selecta_playing = false;

                    if self.block2.depth > self.block3.depth {
                        std::mem::swap(&mut self.block2.depth, &mut self.block3.depth);
                    }
                }
            }
            // Rejoin animations
            296 => {
                self.block.frame = 81;
                self.block.playing = false;
                self.block.dir = MoveDir::None;
            }
            316 => {
                self.block.frame = 41;
                self.block.playing = false;
                self.block.dir = MoveDir::None;
            }
            // Fallsquare stop / exit phase stop
            340 | 362 => {
                self.block.playing = false;
            }
            _ => {}
        }
    }

    fn reposition_main(&mut self) {
        let (x, y) = grid_to_stage(self.block.xp, self.block.yp);
        self.block.x = x;
        self.block.y = y;
        self.block.prev_x = x;
        self.block.prev_y = y;
    }

    fn is_tile_solid(&self, xp: i32, yp: i32) -> bool {
        let ch = self.tile_char_at(xp, yp);
        if (ch as u32) <= 47 {
            return false;
        }
        if matches!(ch, 'l' | 'k' | 'r' | 'q') {
            if let Some(&idx) = self.tile_index.get(&(xp, yp)) {
                return self.tiles[idx].is_door_open();
            }
            return false;
        }
        true
    }

    fn surface_type(&self, xp: i32, yp: i32, solid: bool) -> SurfaceType {
        if !solid {
            return SurfaceType::None;
        }
        match self.tile_char_at(xp, yp) {
            'b' | 's' | 'v' | 'h' => SurfaceType::Stone,
            'f' => SurfaceType::Hollow,
            'l' | 'r' | 'k' | 'q' => SurfaceType::Metal,
            _ => SurfaceType::None,
        }
    }

    fn launch_speed(kind: &str, dir: MoveDir) -> (f32, f32) {
        // Exact arrays from block onClipEvent(load) (InitArray reverses push order!)
        // Push 'up', 3, -3, 2 -> [-3, 3] (xs=-3, ys=3)
        // Push 'down', 8, 3, 2 -> [3, 8]
        // Push 'left', 5, -6, 2 -> [-6, 5]
        // Push 'right', 0, 6, 2 -> [6, 0]
        match (kind, dir) {
            (_, MoveDir::Up) => (-3.0, 3.0),
            (_, MoveDir::Down) => (3.0, 8.0),
            ("full", MoveDir::Left) => (0.0, 5.0),
            ("full", MoveDir::Right) => (1.0, 0.0),
            ("tall", MoveDir::Left) => (-3.0, 5.0),
            ("tall", MoveDir::Right) => (3.0, 0.0),
            (_, MoveDir::Left) => (-6.0, 5.0),
            (_, MoveDir::Right) => (6.0, 0.0),
            (_, MoveDir::None) => (0.0, 0.0),
        }
    }

    fn fall_frame_for(pose: BlockPose, dir: MoveDir) -> u16 {
        match (pose, dir) {
            (BlockPose::Up, MoveDir::Up) => 122,
            (BlockPose::Up, MoveDir::Left) => 132,
            (BlockPose::Up, MoveDir::Down) => 141,
            (BlockPose::Up, MoveDir::Right) => 151,
            (BlockPose::Far, MoveDir::Up) => 160,
            (BlockPose::Far, MoveDir::Right) => 170,
            (BlockPose::Far, MoveDir::Down) => 180,
            (BlockPose::Far, MoveDir::Left) => 190,
            (BlockPose::Long, MoveDir::Left) => 200,
            (BlockPose::Long, MoveDir::Down) => 210,
            (BlockPose::Long, MoveDir::Right) => 220,
            (BlockPose::Long, MoveDir::Up) => 230,
            _ => 122,
        }
    }

    fn trigger_switch_at(&mut self, xp: i32, yp: i32) {
        let key = format!("swatch{}{}", xp, yp);
        let targets = match self.current_level().switches.get(&key) {
            Some(t) => t.clone(),
            None => return,
        };
        for target in targets {
            if let Some(&idx) = self.tile_index.get(&(target.x, target.y)) {
                let tile = &mut self.tiles[idx];
                let is_open = tile.is_door_open();
                let is_closed = tile.is_door_closed();

                if target.action == SwitchAction::Off
                    || (target.action == SwitchAction::OnOff && is_open)
                {
                    tile.flasher_frame = 2;
                    tile.flasher_playing = true;
                }
                if target.action == SwitchAction::On
                    || (target.action == SwitchAction::OnOff && is_closed)
                {
                    tile.flasher_frame = 22;
                    tile.flasher_playing = true;
                }

                if is_closed && target.action != SwitchAction::Off {
                    tile.playing = true;
                } else if is_open && target.action != SwitchAction::On {
                    tile.playing = true;
                }
            }
        }
    }

    fn main_overair2(&mut self, pose: BlockPose, buttoncheck: bool, audio: &AudioEngine) {
        let xp = self.block.xp;
        let yp = self.block.yp;
        let upsquare = self.is_tile_solid(xp, yp);
        let longsquare = self.is_tile_solid(xp + 1, yp);
        let farsquare = self.is_tile_solid(xp, yp - 1);

        let uptype = self.surface_type(xp, yp, upsquare);
        let longtype = self.surface_type(xp + 1, yp, longsquare);
        let fartype = self.surface_type(xp, yp - 1, farsquare);

        match pose {
            BlockPose::Long => {
                if self.block.dir == MoveDir::Left || self.block.dir == MoveDir::Right {
                    if upsquare && longsquare {
                        audio.play_clonk_category("clonk");
                        self.block.frame = 81;
                        self.block.playing = false;
                        self.block.dir = MoveDir::None;
                    } else if !upsquare && !longsquare {
                        self.start_main_fall(pose, "full", self.block.dir, false);
                    } else {
                        self.start_main_fall(pose, "half", self.block.dir, true);
                    }
                } else if upsquare && longsquare {
                    self.block.frame = 81;
                    self.block.playing = false;
                    self.block.dir = MoveDir::None;
                    audio.play_clonk_category("clonk");
                } else if !upsquare && !longsquare {
                    self.start_main_fall(pose, "roll", self.block.dir, true);
                } else if !upsquare && longsquare {
                    self.block.dir = MoveDir::Left;
                    self.start_main_fall(pose, "half", MoveDir::Left, true);
                } else if upsquare && !longsquare {
                    self.block.dir = MoveDir::Right;
                    self.start_main_fall(pose, "half", MoveDir::Right, true);
                }
            }
            BlockPose::Far => {
                if self.block.dir == MoveDir::Up || self.block.dir == MoveDir::Down {
                    if upsquare && farsquare {
                        self.block.frame = 41;
                        self.block.playing = false;
                        self.block.dir = MoveDir::None;
                    } else if !upsquare && !farsquare {
                        self.start_main_fall(pose, "full", self.block.dir, false);
                    } else {
                        self.start_main_fall(pose, "half", self.block.dir, true);
                    }
                } else if upsquare && farsquare {
                    self.block.frame = 41;
                    self.block.playing = false;
                    self.block.dir = MoveDir::None;
                } else if !upsquare && !farsquare {
                    self.start_main_fall(pose, "roll", self.block.dir, true);
                } else if !upsquare && farsquare {
                    self.block.dir = MoveDir::Down;
                    self.start_main_fall(pose, "half", MoveDir::Down, true);
                } else if upsquare && !farsquare {
                    self.block.dir = MoveDir::Up;
                    self.start_main_fall(pose, "half", MoveDir::Up, true);
                }
            }
            BlockPose::Up => {
                if upsquare {
                    self.block.frame = 1;
                    self.block.playing = false;
                    self.block.dir = MoveDir::None;
                } else {
                    self.start_main_fall(pose, "tall", self.block.dir, false);
                }
            }
        }

        // Special upright tiles
        let cur_ch = self.tile_char_at(xp, yp);
        if pose == BlockPose::Up {
            if cur_ch == 'e' {
                self.block.frame = 259; // end
                self.block.playing = true;
                self.play_sprite_frame_sounds(1136, 259, audio);
                // Save the next stage immediately on goal entry so progress is never lost
                // even if the player closes the game during the win/scatter animation.
                let next_level = self.level + 1;
                if next_level <= self.manifest.levels.len() {
                    self.autosave_for_level(next_level, self.moves);
                } else {
                    SaveData::delete();
                    self.save = None;
                }
                // Fire RecompAchievements events & leaderboards
                let stage_moves = self.moves.saturating_sub(self.movesrem);
                match self.level {
                    1 => {
                        self.achievements.fire_event("first_drop");
                        if stage_moves == 7 {
                            self.achievements.fire_event("minimalist");
                        }
                    }
                    4 => self.achievements.fire_event("bridge_builder"),
                    6 => self.achievements.fire_event("orange_caution"),
                    10 => self.achievements.fire_event("stage_10"),
                    20 => self.achievements.fire_event("stage_20"),
                    30 => self.achievements.fire_event("stage_30"),
                    33 => {
                        self.achievements.fire_event("beat_game");
                        let elapsed_secs = (self.timer / 18) as i32;
                        if self.started_from_stage_1 && !self.passcode_used {
                            if self.falls == 0 {
                                self.achievements.fire_event("iron_will");
                            }
                            if elapsed_secs < 900 {
                                self.achievements.fire_event("speed_roller");
                            }
                            self.achievements.submit_leaderboard(1, self.moves as i32);
                            self.achievements.submit_leaderboard(2, elapsed_secs);
                        }
                    }
                    _ => {}
                }
                if self.stage_falls == 0 {
                    self.streak_no_fall += 1;
                    if self.level >= 5 {
                        self.achievements.fire_event("flawless_stage");
                    }
                    if self.streak_no_fall >= 5 {
                        self.achievements.fire_event("no_falls_5");
                    }
                }
                self.achievements
                    .set_presence(&format!("Cleared Stage {}/33!", self.level));
            } else if cur_ch == 'v' {
                self.block.frame = 270; // split
                self.block.playing = true;
            } else if cur_ch == 'f' {
                self.block.frame = 320; // fallsquare
                self.block.playing = true;
                if let Some(&ti) = self.tile_index.get(&(xp, yp)) {
                    self.tiles[ti].playing = true;
                }
                self.block.deptherised = false;
                self.block.falling = true;
                self.block.fall_ticks = 0;
                self.block.fall_pose = BlockPose::Up;
                self.detractor = false;
                self.block.xs = 0.0;
                self.block.ys = 0.0;
            }
        }

        // Switch triggers + landing audio
        if buttoncheck {
            for h in 0..2 {
                let mut xp3 = xp;
                let mut yp3 = yp;
                if pose == BlockPose::Far && h == 1 {
                    yp3 -= 1;
                } else if pose == BlockPose::Long && h == 1 {
                    xp3 += 1;
                } else if pose == BlockPose::Up && h == 1 {
                    break;
                }
                let c3 = self.tile_char_at(xp3, yp3);
                if c3 == 's' {
                    audio.play_clonk_category("smallswitch");
                }
                if c3 == 'h' && pose == BlockPose::Up {
                    audio.play_clonk_category("bigswitch");
                }
                if c3 == 's' || (c3 == 'h' && pose == BlockPose::Up) {
                    self.trigger_switch_at(xp3, yp3);
                }
            }

            // Surface landing clonks (exact ActionScript logic)
            match pose {
                BlockPose::Up => match uptype {
                    SurfaceType::Stone => audio.play_clonk_category("clonk"),
                    SurfaceType::Metal => audio.play_clonk_category("metal"),
                    SurfaceType::Hollow => audio.play_clonk_category("hollow"),
                    SurfaceType::None => {}
                },
                BlockPose::Long => self.play_dual_surface_clonk(uptype, longtype, audio),
                BlockPose::Far => self.play_dual_surface_clonk(uptype, fartype, audio),
            }
        }
    }

    fn play_dual_surface_clonk(&self, a: SurfaceType, b: SurfaceType, audio: &AudioEngine) {
        if a == SurfaceType::Stone && b == SurfaceType::Stone {
            audio.play_clonk_category("clonk");
        } else if a == SurfaceType::Metal && b == SurfaceType::Metal {
            audio.play_clonk_category("metal");
        } else if a == SurfaceType::Hollow && b == SurfaceType::Hollow {
            audio.play_clonk_category("hollow");
        } else {
            for s in [a, b] {
                match s {
                    SurfaceType::Stone => audio.play_clonk_category("half"),
                    SurfaceType::Metal => audio.play_clonk_category("halfmetal"),
                    SurfaceType::Hollow => audio.play_clonk_category("hollow"),
                    SurfaceType::None => {}
                }
            }
        }
    }

    fn start_main_fall(&mut self, pose: BlockPose, speed_kind: &str, dir: MoveDir, keep_detractor: bool) {
        self.block.deptherised = false;
        self.block.falling = true;
        self.block.fall_ticks = 0;
        self.block.fall_pose = pose;
        if !keep_detractor {
            self.detractor = false;
        }
        let (xs, ys) = Self::launch_speed(speed_kind, dir);
        self.block.xs = xs;
        self.block.ys = ys;
        self.block.frame = Self::fall_frame_for(pose, dir);
        self.block.playing = true;
    }

    fn main_deptheriser(&mut self) {
        let mut xp2 = self.block.xp;
        let mut yp2 = self.block.yp;
        if self.detractor {
            match self.block.dir {
                MoveDir::Up => yp2 -= 1,
                MoveDir::Down => yp2 += 1,
                MoveDir::Left => xp2 -= 1,
                _ => {}
            }
        }
        for tile in &mut self.tiles {
            if tile.yp > yp2 || tile.xp < xp2 {
                tile.depth += 200;
            }
        }
    }

    fn tick_mini_block(
        &mut self,
        is_block3: bool,
        left_down: bool,
        up_down: bool,
        right_down: bool,
        down_down: bool,
        audio: &AudioEngine,
    ) {
        // Tick selecta ring (Sprite 694: 1 stopped, 2..38 stops at 38)
        {
            let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
            if mb.selecta_playing {
                mb.selecta_frame += 1;
                if mb.selecta_frame >= 38 {
                    mb.selecta_frame = 38;
                    mb.selecta_playing = false;
                }
            }
        }

        // Tick mini-block animation
        let playing = if is_block3 { self.block3.playing } else { self.block2.playing };
        if playing {
            let new_frame = {
                let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                mb.frame += 1;
                mb.frame
            };
            self.play_sprite_frame_sounds(813, new_frame, audio);
            match new_frame {
                1 => {
                    let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                    mb.playing = false;
                    mb.dir = MoveDir::None;
                }
                2 => {
                    let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                    mb.dir = MoveDir::Left;
                }
                10 => {
                    {
                        let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                        mb.xp -= 1;
                        mb.reposition();
                    }
                    self.mini_overair2(is_block3, true, audio);
                }
                12 => {
                    let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                    mb.dir = MoveDir::Up;
                }
                20 => {
                    {
                        let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                        mb.yp -= 1;
                        mb.reposition();
                    }
                    self.mini_overair2(is_block3, true, audio);
                }
                22 => {
                    let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                    mb.dir = MoveDir::Right;
                }
                30 => {
                    {
                        let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                        mb.xp += 1;
                        mb.reposition();
                    }
                    self.mini_overair2(is_block3, true, audio);
                }
                32 => {
                    let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                    mb.dir = MoveDir::Down;
                }
                40 => {
                    {
                        let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                        mb.yp += 1;
                        mb.reposition();
                    }
                    self.mini_overair2(is_block3, true, audio);
                }
                51 => { (if is_block3 { &mut self.block3 } else { &mut self.block2 }).frame = 42; }
                61 => { (if is_block3 { &mut self.block3 } else { &mut self.block2 }).frame = 52; }
                71 => { (if is_block3 { &mut self.block3 } else { &mut self.block2 }).frame = 62; }
                81 => { (if is_block3 { &mut self.block3 } else { &mut self.block2 }).frame = 72; }
                85 => {
                    if !is_block3 {
                        self.block2.shadow_visible = true;
                    }
                }
                96 => {
                    let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                    mb.frame = 1;
                    mb.playing = false;
                    mb.dir = MoveDir::None;
                }
                99 => {
                    if is_block3 {
                        self.block3.shadow_visible = true;
                    }
                }
                101 => {
                    let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                    mb.frame = 83;
                    mb.reposition();
                }
                112 => {
                    let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                    mb.playing = false;
                }
                _ => {}
            }
        }

        // Falling physics for mini block
        let is_falling = if is_block3 { self.block3.falling } else { self.block2.falling };
        if is_falling {
            let need_depth = if is_block3 { !self.block3.deptherised } else { !self.block2.deptherised };
            if need_depth {
                if is_block3 {
                    self.block3.deptherised = true;
                } else {
                    self.block2.deptherised = true;
                }
                self.mini_deptheriser(is_block3);
            }
            let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
            mb.fall_ticks += 1;
            mb.x += mb.xs;
            mb.y += mb.ys;
            mb.ys += GRAVITY;
        }

        // Input for selected mini block
        let is_selected = if is_block3 {
            self.selected == SelectedBlock::Mini3
        } else {
            self.selected == SelectedBlock::Mini2
        };
        if is_selected && !self.pauseness {
            let idle = {
                let mb = if is_block3 { &self.block3 } else { &self.block2 };
                !mb.playing && mb.frame == 1 && !mb.falling
            };
            if idle {
                let start_move = if left_down {
                    Some((2u16, MoveDir::Left))
                } else if up_down {
                    Some((12u16, MoveDir::Up))
                } else if right_down {
                    Some((22u16, MoveDir::Right))
                } else if down_down {
                    Some((32u16, MoveDir::Down))
                } else {
                    None
                };
                if let Some((fr, dir)) = start_move {
                    let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
                    if mb.selecta_frame < 30 && mb.selecta_frame > 1 {
                        mb.selecta_frame = 30;
                        mb.selecta_playing = true;
                    }
                    mb.frame = fr;
                    mb.dir = dir;
                    mb.playing = true;
                    self.moves += 1;
                }
            }
        }
    }

    fn mini_overair2(&mut self, is_block3: bool, buttoncheck: bool, audio: &AudioEngine) {
        let (xp, yp, dir) = {
            let mb = if is_block3 { &self.block3 } else { &self.block2 };
            (mb.xp, mb.yp, mb.dir)
        };
        let solid = self.is_tile_solid(xp, yp);
        let surf = self.surface_type(xp, yp, solid);

        if solid {
            let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
            mb.frame = 1;
            mb.playing = false;
            mb.dir = MoveDir::None;
        } else {
            let (xs, ys) = Self::launch_speed("roll", dir);
            let fall_frame = match dir {
                MoveDir::Left => 42,
                MoveDir::Up => 52,
                MoveDir::Right => 62,
                MoveDir::Down => 72,
                MoveDir::None => 42,
            };
            let mb = if is_block3 { &mut self.block3 } else { &mut self.block2 };
            mb.deptherised = false;
            mb.falling = true;
            mb.fall_ticks = 0;
            mb.xs = xs;
            mb.ys = ys;
            mb.frame = fall_frame;
            mb.playing = true;
            return;
        }

        if buttoncheck {
            let ch = self.tile_char_at(xp, yp);
            if ch == 's' {
                audio.play_clonk_category("smallswitch");
                self.trigger_switch_at(xp, yp);
            }

            // Check automatic rejoin with the other mini-block!
            let (ox, oy) = if is_block3 {
                (self.block2.xp, self.block2.yp)
            } else {
                (self.block3.xp, self.block3.yp)
            };
            let other_falling = if is_block3 { self.block2.falling } else { self.block3.falling };
            if !other_falling {
                if yp == oy && xp + 1 == ox {
                    self.rejoin_blocks(xp, yp, BlockPose::Long, audio);
                    return;
                } else if yp == oy && xp - 1 == ox {
                    self.rejoin_blocks(ox, oy, BlockPose::Long, audio);
                    return;
                } else if yp - 1 == oy && xp == ox {
                    self.rejoin_blocks(xp, yp, BlockPose::Far, audio);
                    return;
                } else if yp + 1 == oy && xp == ox {
                    self.rejoin_blocks(ox, oy, BlockPose::Far, audio);
                    return;
                }
            }

            match surf {
                SurfaceType::Stone => audio.play_clonk_category("clonk"),
                SurfaceType::Metal => audio.play_clonk_category("metal"),
                SurfaceType::Hollow => audio.play_clonk_category("hollow"),
                SurfaceType::None => {}
            }
        }
    }

    fn rejoin_blocks(&mut self, bx: i32, by: i32, pose: BlockPose, audio: &AudioEngine) {
        self.selected = SelectedBlock::Main;
        self.achievements.fire_event("reunited");
        self.block2.visible = false;
        self.block2.shadow_visible = false;
        self.block2.playing = false;
        self.block3.visible = false;
        self.block3.shadow_visible = false;
        self.block3.playing = false;

        self.block.xp = bx;
        self.block.yp = by;
        self.reposition_main();
        self.block.visible = true;
        self.block.shadow_visible = true;
        self.block.falling = false;
        self.block.fall_ticks = 0;
        self.block.deptherised = false;
        self.block.dir = MoveDir::None;
        let join_frame = if pose == BlockPose::Long { 290 } else { 310 };
        self.block.frame = join_frame;
        self.block.playing = true;
        self.play_sprite_frame_sounds(1136, join_frame, audio);
    }

    fn mini_deptheriser(&mut self, is_block3: bool) {
        let (xp, mut yp, dir) = {
            let mb = if is_block3 { &self.block3 } else { &self.block2 };
            (mb.xp, mb.yp, mb.dir)
        };
        match dir {
            MoveDir::Up => yp -= 1,
            MoveDir::Down => yp += 2,
            _ => {}
        }
        let (ox, oy) = if is_block3 {
            (self.block2.xp, self.block2.yp)
        } else {
            (self.block3.xp, self.block3.yp)
        };
        for tile in &mut self.tiles {
            if tile.yp > yp || tile.xp < xp {
                tile.depth += 200;
                if tile.xp == ox && tile.yp == oy {
                    if is_block3 {
                        self.block2.depth += 200;
                    } else {
                        self.block3.depth += 200;
                    }
                    self.shadow_depth += 200;
                }
            }
        }
    }

    fn tick_scatter_world(&mut self, audio: &mut AudioEngine) {
        self.tick_sky();
        self.scatter_frames += 1;

        // Tick exiting block phase-out animations
        if self.block.playing {
            self.block.frame += 1;
            if self.block.frame >= 362 {
                self.block.playing = false;
                self.block.visible = false;
                self.block.shadow_visible = false;
            }
        }
        if self.block2.playing {
            self.block2.frame += 1;
            if self.block2.frame >= 112 {
                self.block2.playing = false;
                self.block2.visible = false;
                self.block2.shadow_visible = false;
            }
        }
        if self.block3.playing {
            self.block3.frame += 1;
            if self.block3.frame >= 112 {
                self.block3.playing = false;
                self.block3.visible = false;
                self.block3.shadow_visible = false;
            }
        }

        // Smooth per-tick ScatterWorld math (exact same total travel & duration as Flash's 2-frame
        // loop, but stepping every 36 Hz tick so high-FPS interpolation has zero 18Hz double-frame stutter!)
        let exp = self.block.xp as f32 + 0.5;
        let eyp = self.block.yp as f32 - 0.5;
        let rxp = X_START + exp * X_GAP + eyp * X_SHIFT;
        let ryp = Y_START - exp * Y_SHIFT + eyp * Y_GAP;

        for tile in &mut self.tiles {
            if self.blockfalltime > tile.blockfall * 2 {
                if self.winning {
                    let theta = (rxp - tile.x).atan2(tile.y - ryp);
                    tile.alpha = (tile.alpha - 2.5).max(0.0);
                    let speed = (100.0 - tile.alpha) * 0.25;
                    tile.x -= speed * theta.sin();
                    tile.y -= speed * theta.cos();
                } else {
                    tile.alpha = (tile.alpha - 5.0).max(0.0);
                    tile.y += (100.0 - tile.alpha) * 0.25;
                }
            }
        }
        self.blockfalltime += 1;

        // Sky frame 57 triggers Main Frame 53 (unload world)!
        if self.sky_frame >= 57 {
            self.unload_world(audio);
        }
    }

    /// Computes exact continuous 3D box geometry for the main 1x1x2 block during idle & rolling states.
    /// Returns `None` during special SWF animations (sky landing, falling off edge, end-hole drop, split/rejoin).
    fn main_block_3d(&self, interp: f32) -> Option<Box3D> {
        if self.block.falling || !self.block.visible {
            return None;
        }
        let xp = self.block.xp as f32;
        let yp = self.block.yp as f32;
        let f = self.block.frame;

        let roll_t = |start: u16, end: u16| -> f32 {
            let steps = (end - start) as f32;
            (((f - start) as f32 + interp) / steps).clamp(0.0, 1.0)
        };

        let (x0, x1, y0, y1, z0, z1, axis, t) = match f {
            // Up idle & 4 rolls (occupies [xp, xp+1] x [yp-1, yp] x [0, 2])
            1 => (xp, xp + 1.0, yp - 1.0, yp, 0.0, 2.0, RollAxis::None, 0.0),
            2..=9 => (xp, xp + 1.0, yp - 1.0, yp, 0.0, 2.0, RollAxis::Left, roll_t(2, 10)),
            12..=19 => (xp, xp + 1.0, yp - 1.0, yp, 0.0, 2.0, RollAxis::Up, roll_t(12, 20)),
            22..=29 => (xp, xp + 1.0, yp - 1.0, yp, 0.0, 2.0, RollAxis::Right, roll_t(22, 30)),
            32..=39 => (xp, xp + 1.0, yp - 1.0, yp, 0.0, 2.0, RollAxis::Down, roll_t(32, 40)),
            // Far idle & 4 rolls (occupies [xp, xp+1] x [yp-2, yp] x [0, 1])
            41 => (xp, xp + 1.0, yp - 2.0, yp, 0.0, 1.0, RollAxis::None, 0.0),
            42..=49 => (xp, xp + 1.0, yp - 2.0, yp, 0.0, 1.0, RollAxis::Left, roll_t(42, 50)),
            52..=59 => (xp, xp + 1.0, yp - 2.0, yp, 0.0, 1.0, RollAxis::Up, roll_t(52, 60)),
            62..=69 => (xp, xp + 1.0, yp - 2.0, yp, 0.0, 1.0, RollAxis::Right, roll_t(62, 70)),
            72..=79 => (xp, xp + 1.0, yp - 2.0, yp, 0.0, 1.0, RollAxis::Down, roll_t(72, 80)),
            // Long idle & 4 rolls (occupies [xp, xp+2] x [yp-1, yp] x [0, 1])
            81 => (xp, xp + 2.0, yp - 1.0, yp, 0.0, 1.0, RollAxis::None, 0.0),
            82..=89 => (xp, xp + 2.0, yp - 1.0, yp, 0.0, 1.0, RollAxis::Left, roll_t(82, 90)),
            92..=99 => (xp, xp + 2.0, yp - 1.0, yp, 0.0, 1.0, RollAxis::Up, roll_t(92, 100)),
            102..=109 => (xp, xp + 2.0, yp - 1.0, yp, 0.0, 1.0, RollAxis::Right, roll_t(102, 110)),
            112..=120 => (xp, xp + 2.0, yp - 1.0, yp, 0.0, 1.0, RollAxis::Down, roll_t(112, 121)),
            _ => return None,
        };

        Some(Box3D {
            x0,
            x1,
            y0,
            y1,
            z0,
            z1,
            roll_axis: axis,
            roll_t: t,
        })
    }

    fn mini_block_3d(mb: &MiniBlockState, interp: f32) -> Option<Box3D> {
        if mb.falling || !mb.visible {
            return None;
        }
        let xp = mb.xp as f32;
        let yp = mb.yp as f32;
        let f = mb.frame;
        let roll_t = |start: u16, end: u16| -> f32 {
            let steps = (end - start) as f32;
            (((f - start) as f32 + interp) / steps).clamp(0.0, 1.0)
        };
        let (axis, t) = match f {
            1 => (RollAxis::None, 0.0),
            2..=9 => (RollAxis::Left, roll_t(2, 10)),
            12..=19 => (RollAxis::Up, roll_t(12, 20)),
            22..=29 => (RollAxis::Right, roll_t(22, 30)),
            32..=39 => (RollAxis::Down, roll_t(32, 40)),
            _ => return None,
        };
        Some(Box3D {
            x0: xp,
            x1: xp + 1.0,
            y0: yp - 1.0,
            y1: yp,
            z0: 0.0,
            z1: 1.0,
            roll_axis: axis,
            roll_t: t,
        })
    }

    fn main_falling_3d(&self, bx: f32, by: f32, interp: f32) -> Option<(Box3D, Vec2, f32, RollAxis)> {
        if !self.block.falling || !self.block.visible {
            return None;
        }
        let xp = self.block.xp as f32;
        let yp = self.block.yp as f32;
        let (base_x, base_y) = grid_to_stage(self.block.xp, self.block.yp);
        let screen_offset = vec2(bx - base_x, by - base_y);
        let (x0, x1, y0, y1, z0, z1) = match self.block.fall_pose {
            BlockPose::Up => (xp, xp + 1.0, yp - 1.0, yp, 0.0, 2.0),
            BlockPose::Far => (xp, xp + 1.0, yp - 2.0, yp, 0.0, 1.0),
            BlockPose::Long => (xp, xp + 2.0, yp - 1.0, yp, 0.0, 1.0),
        };
        let tumble_axis = if self.block.frame >= 320 {
            // Fragile orange tile fallsquare: drops straight down without tumbling
            RollAxis::None
        } else {
            match self.block.dir {
                MoveDir::Left => RollAxis::Left,
                MoveDir::Right => RollAxis::Right,
                MoveDir::Up => RollAxis::Up,
                MoveDir::Down => RollAxis::Down,
                MoveDir::None => RollAxis::None,
            }
        };
        let tumble_t = self.block.fall_ticks.saturating_sub(1) as f32 + interp;
        let tumble_angle = tumble_t * (std::f32::consts::PI / 9.0);
        Some((
            Box3D {
                x0,
                x1,
                y0,
                y1,
                z0,
                z1,
                roll_axis: RollAxis::None,
                roll_t: 0.0,
            },
            screen_offset,
            tumble_angle,
            tumble_axis,
        ))
    }

    fn mini_falling_3d(
        mb: &MiniBlockState,
        mbx: f32,
        mby: f32,
        interp: f32,
    ) -> Option<(Box3D, Vec2, f32, RollAxis)> {
        if !mb.falling || !mb.visible {
            return None;
        }
        let xp = mb.xp as f32;
        let yp = mb.yp as f32;
        let (base_x, base_y) = grid_to_stage(mb.xp, mb.yp);
        let screen_offset = vec2(mbx - base_x, mby - base_y);
        let tumble_axis = match mb.dir {
            MoveDir::Left => RollAxis::Left,
            MoveDir::Right => RollAxis::Right,
            MoveDir::Up => RollAxis::Up,
            MoveDir::Down => RollAxis::Down,
            MoveDir::None => RollAxis::None,
        };
        let tumble_t = mb.fall_ticks.saturating_sub(1) as f32 + interp;
        let tumble_angle = tumble_t * (std::f32::consts::PI / 9.0);
        Some((
            Box3D {
                x0: xp,
                x1: xp + 1.0,
                y0: yp - 1.0,
                y1: yp,
                z0: 0.0,
                z1: 1.0,
                roll_axis: RollAxis::None,
                roll_t: 0.0,
            },
            screen_offset,
            tumble_angle,
            tumble_axis,
        ))
    }

    fn next_tile_frame(tile: &TileState) -> u16 {
        if !tile.playing {
            return tile.frame;
        }
        match tile.frame {
            // Matrix-tweened tile rises (normal, switches, end-hole mask, fragile) & crumble fall,
            // plus hinged bridge door open/close crossfades — never crosses blank/jump frames!
            3..=14
            | 34..=39
            | 41..=45
            | 57..=69
            | 79..=92
            | 97..=113
            | 124..=129
            | 131..=135
            | 145..=159
            | 168..=182
            | 184..=202 => tile.frame + 1,
            _ => tile.frame,
        }
    }

    fn next_flasher_frame(tile: &TileState) -> u16 {
        if !tile.flasher_playing {
            return tile.flasher_frame;
        }
        match tile.flasher_frame {
            2..=6 | 22..=26 => tile.flasher_frame + 1,
            _ => tile.flasher_frame,
        }
    }

    fn next_main_block_frame(&self) -> u16 {
        if !self.block.playing {
            return self.block.frame;
        }
        match self.block.frame {
            // Sky land drop, end-hole win drop, split teleport, rejoin, exit phase-out
            240..=255 | 259..=265 | 270..=280 | 290..=294 | 310..=314 | 350..=360 => {
                self.block.frame + 1
            }
            _ => self.block.frame,
        }
    }

    fn next_mini_block_frame(mb: &MiniBlockState) -> u16 {
        if !mb.playing {
            return mb.frame;
        }
        match mb.frame {
            83..=94 | 105..=110 => mb.frame + 1,
            _ => mb.frame,
        }
    }

    fn next_selecta_frame(mb: &MiniBlockState) -> u16 {
        if !mb.selecta_playing {
            return mb.selecta_frame;
        }
        if (2..=36).contains(&mb.selecta_frame) {
            mb.selecta_frame + 1
        } else {
            mb.selecta_frame
        }
    }

    // =========================================================================
    // Rendering
    // =========================================================================
    pub fn render(
        &mut self,
        renderer: &Renderer,
        settings: &PortSettings,
        raw_interp: f32,
        mouse_stage: (f32, f32),
        mouse_down: bool,
    ) {
        let interp = if settings.interpolation {
            raw_interp.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.last_buttons.clear();
        let mut hit_buttons = Vec::new();

        renderer.begin_stage();

        match self.scene {
            Scene::Intro => {
                let frame_f = (self.intro_frame as f32 + interp).min(139.0);
                let ported_by = crate::lang::ui_strings(settings.language).intro_ported_by;
                renderer.draw_intro_splash(frame_f, ported_by);
            }
            Scene::Menu => {
                let mut ctx = DrawContext::new(
                    self.anim_tick,
                    interp,
                    mouse_stage,
                    mouse_down,
                    &mut hit_buttons,
                    self.hovered_button,
                );
                ctx.smooth_3d_block = settings.smooth_3d_block;
                ctx.menu_block_tick = Some(self.menu_block_ticks);
                ctx.menu_fg_mat = Some(Self::menu_fg_mat());
                // Passcode digits for Sprite 148 (`passcoder`)
                if self.menu_frame == 176 {
                    for i in 1..=6usize {
                        let ch = self.passcode_digits[i - 1];
                        let fr = if ch == ' ' {
                            // Cursor underscore on first blank, else empty blank
                            let prev_blank = i >= 2 && self.passcode_digits[i - 2] == ' ';
                            if prev_blank { 12 } else { 11 }
                        } else {
                            (ch as u16 - b'0' as u16) + 1
                        };
                        ctx.named_frames.insert(format!("digit{}", i), fr);
                    }
                }
                // Victory stats screen digits for Sprite 181 (frames 320..365)
                if self.menu_frame >= 320 {
                    self.fill_time_digits(&mut ctx.named_frames);
                    self.fill_falls_digits(&mut ctx.named_frames);
                    self.fill_victory_moves_digits(&mut ctx.named_frames);
                }
                if let Some(sp) = self.manifest.sprites.get(&182) {
                    let next_f = if self.menu_playing {
                        (self.menu_frame + 1).min(sp.num_frames)
                    } else {
                        self.menu_frame
                    };
                    renderer.draw_sprite_frame_interp(
                        &self.manifest,
                        sp,
                        self.menu_frame,
                        next_f,
                        &Matrix2D::identity(),
                        &ColorXform::identity(),
                        &mut ctx,
                    );
                }
                if self.menu_frame == 134 && !self.menu_playing {
                    let click_down = mouse_down && !self.gamepad_nav_active;
                    if let Some(s) = &self.save {
                        let label = crate::lang::continue_label(settings.language, s.level);
                        let r = Self::continue_rect();
                        renderer.draw_glow_button(
                            r.x_min,
                            r.y_min,
                            r.x_max - r.x_min,
                            r.y_max - r.y_min,
                            &label,
                            self.continue_hover,
                            self.anim_tick,
                            click_down && self.continue_hover,
                        );
                    }
                    let set_label = crate::lang::ui_strings(settings.language).btn_settings;
                    let sr = self.settings_rect();
                    renderer.draw_glow_button(
                        sr.x_min,
                        sr.y_min,
                        sr.x_max - sr.x_min,
                        sr.y_max - sr.y_min,
                        set_label,
                        self.settings_hover,
                        self.anim_tick,
                        click_down && self.settings_hover,
                    );
                    let gr = Self::github_rect();
                    renderer.draw_github_badge(
                        gr.x_min,
                        gr.y_min,
                        gr.x_max - gr.x_min,
                        gr.y_max - gr.y_min,
                        "Oficina-do-Berg",
                        self.github_hover,
                    );
                }
                if !self.menu_playing {
                    self.draw_hovered_swf_selection(renderer, &hit_buttons, mouse_down);
                }
                if self.easter_egg_ticks > 0 {
                    renderer.draw_easter_egg_toast(
                        self.easter_egg_ticks,
                        EASTER_EGG_DURATION_TICKS,
                        interp,
                    );
                }
            }
            Scene::Instructions => {
                let mut ctx = DrawContext::new(
                    self.anim_tick,
                    interp,
                    mouse_stage,
                    mouse_down,
                    &mut hit_buttons,
                    self.hovered_button,
                );
                if let Some(sp) = self.manifest.sprites.get(&250) {
                    let next_f = if self.instr_reverse && self.instr_frame > 1 {
                        self.instr_frame - 1
                    } else if self.instr_playing {
                        (self.instr_frame + 1).min(sp.num_frames)
                    } else {
                        self.instr_frame
                    };
                    renderer.draw_sprite_frame_interp(
                        &self.manifest,
                        sp,
                        self.instr_frame,
                        next_f,
                        &Matrix2D::translate(8.9, 163.0),
                        &ColorXform::identity(),
                        &mut ctx,
                    );
                }
                if !self.instr_playing && !self.instr_reverse {
                    self.draw_hovered_swf_selection(renderer, &hit_buttons, mouse_down);
                }
            }
            Scene::StageCard => {
                // Exact Sprite 317 digit layout + kerning from Main Frame 46 ClipActions!
                let d01 = (self.level / 10) as u16;
                let d02 = (self.level % 10) as u16;
                let d1_x = 175.0f32;
                let d2_x = d1_x + if d01 == 1 { 18.0 } else { 33.0 };
                let wideness = d2_x + if d02 == 1 { 18.0 } else { 33.0 };
                let root_x = 270.0 - wideness * 0.5;

                let mut ctx = DrawContext::new(
                    self.stage_card_tick as u32,
                    interp,
                    mouse_stage,
                    mouse_down,
                    &mut hit_buttons,
                    self.hovered_button,
                );
                ctx.named_frames.insert("digit1".to_string(), d01 + 1);
                ctx.named_frames.insert("digit2".to_string(), d02 + 1);
                ctx.named_x_override.insert("digit2".to_string(), d2_x);
                if let Some(sp) = self.manifest.sprites.get(&317) {
                    renderer.draw_sprite_frame(
                        &self.manifest,
                        sp,
                        1,
                        &Matrix2D::translate(root_x, 149.0),
                        &ColorXform::identity(),
                        &mut ctx,
                    );
                }
            }
            Scene::BuildWorld | Scene::Gameplay | Scene::ScatterWorld => {
                self.render_world(renderer, settings, interp, mouse_stage, mouse_down, &mut hit_buttons);
            }
        }

        if let Some(toast) = &self.achievements.active_toast {
            renderer.draw_achievement_toast(toast, settings.language, interp);
        }

        self.last_buttons = hit_buttons;
    }

    fn render_world(
        &self,
        renderer: &Renderer,
        settings: &PortSettings,
        interp: f32,
        mouse_stage: (f32, f32),
        mouse_down: bool,
        hit_buttons: &mut Vec<(u16, SwfRect)>,
    ) {
        let use_3d = settings.smooth_3d_block && renderer.block3d.is_some();
        let main_3d = if use_3d { self.main_block_3d(interp) } else { None };
        let mini2_3d = if use_3d { Self::mini_block_3d(&self.block2, interp) } else { None };
        let mini3_3d = if use_3d { Self::mini_block_3d(&self.block3, interp) } else { None };

        let bx = self.block.prev_x + (self.block.x - self.block.prev_x) * interp;
        let by = self.block.prev_y + (self.block.y - self.block.prev_y) * interp;
        let b2x = self.block2.prev_x + (self.block2.x - self.block2.prev_x) * interp;
        let b2y = self.block2.prev_y + (self.block2.y - self.block2.prev_y) * interp;
        let b3x = self.block3.prev_x + (self.block3.x - self.block3.prev_x) * interp;
        let b3y = self.block3.prev_y + (self.block3.y - self.block3.prev_y) * interp;

        let main_fall_3d = if use_3d {
            self.main_falling_3d(bx, by, interp)
        } else {
            None
        };
        let mini2_fall_3d = if use_3d {
            Self::mini_falling_3d(&self.block2, b2x, b2y, interp)
        } else {
            None
        };
        let mini3_fall_3d = if use_3d {
            Self::mini_falling_3d(&self.block3, b3x, b3y, interp)
        } else {
            None
        };

        // 1. Pre-render landmask (Shape 306 diamond for every visible solid tile)
        let draw_shadows = self.scene == Scene::Gameplay
            && (self.block.shadow_visible || self.block2.shadow_visible || self.block3.shadow_visible);
        if draw_shadows {
            renderer.begin_mask_pass();
            if let Some(mask_shape) = self.manifest.shapes.get(&306) {
                for tile in &self.tiles {
                    if tile.mask_visible && tile.alpha > 1.0 {
                        let tx = tile.prev_x + (tile.x - tile.prev_x) * interp;
                        let ty = tile.prev_y + (tile.y - tile.prev_y) * interp;
                        renderer.draw_shape(
                            mask_shape,
                            &Matrix2D::translate(tx, ty),
                            &ColorXform::identity(),
                        );
                    }
                }
            }

            // 2. Pre-render shadowsandglow (50% alpha matching Flash _alpha = 50)
            renderer.begin_shadow_pass();
            let mut dummy_btns = Vec::new();
            let mut sctx = DrawContext::new(self.anim_tick, interp, mouse_stage, mouse_down, &mut dummy_btns, None);
            let half_alpha = ColorXform::with_alpha(0.5);
            if self.block.shadow_visible {
                if let (Some(b3d), Some(b)) = (&renderer.block3d, main_3d) {
                    b3d.draw_shadow(&b);
                } else if let Some(sp) = self.manifest.sprites.get(&606) {
                    renderer.draw_sprite_frame_interp(
                        &self.manifest,
                        sp,
                        self.block.frame,
                        self.next_main_block_frame(),
                        &Matrix2D::translate(bx - 1.0, by),
                        &half_alpha,
                        &mut sctx,
                    );
                }
            }
            if self.block2.shadow_visible {
                if let (Some(b3d), Some(b)) = (&renderer.block3d, mini2_3d) {
                    b3d.draw_shadow(&b);
                } else if let Some(sp) = self.manifest.sprites.get(&687) {
                    renderer.draw_sprite_frame_interp(
                        &self.manifest,
                        sp,
                        self.block2.frame,
                        Self::next_mini_block_frame(&self.block2),
                        &Matrix2D::translate(b2x - 1.0, b2y),
                        &half_alpha,
                        &mut sctx,
                    );
                }
            }
            if self.block3.shadow_visible {
                if let (Some(b3d), Some(b)) = (&renderer.block3d, mini3_3d) {
                    b3d.draw_shadow(&b);
                } else if let Some(sp) = self.manifest.sprites.get(&687) {
                    renderer.draw_sprite_frame_interp(
                        &self.manifest,
                        sp,
                        self.block3.frame,
                        Self::next_mini_block_frame(&self.block3),
                        &Matrix2D::translate(b3x - 1.0, b3y),
                        &half_alpha,
                        &mut sctx,
                    );
                }
            }
            renderer.resume_stage();
        }

        // 3. Draw sky background + HUD (Sprite 337 at (275.0, 151.0))
        let mut sky_named = HashMap::new();
        let code = &self.current_level().passcode;
        for (idx, b) in code.bytes().take(6).enumerate() {
            let d = (b.saturating_sub(b'0') as u16) + 1;
            sky_named.insert(format!("digit{}", idx + 1), d);
        }
        // Buffered moves display (digit1a..digit6a, blank = frame 12)
        let shown_moves = self.moves_buffer[8];
        let mut mv = shown_moves;
        let mut mv_digits = [0u16; 6];
        for i in (0..6).rev() {
            mv_digits[i] = (mv % 10) as u16;
            mv /= 10;
        }
        let mut leading = true;
        for i in 0..6 {
            let fr = if leading && mv_digits[i] == 0 && i < 5 {
                12
            } else {
                leading = false;
                mv_digits[i] + 1
            };
            sky_named.insert(format!("digit{}a", i + 1), fr);
        }

        let mut sky_texts = HashMap::new();
        let strings = crate::lang::ui_strings(settings.language);
        let hint = match self.level {
            1 => strings.hint_stage_1,
            8 => strings.hint_stage_8,
            _ => "",
        };
        sky_texts.insert("typey".to_string(), hint.to_string());

        let mut sky_ctx = DrawContext::new(
            self.anim_tick,
            interp,
            mouse_stage,
            mouse_down,
            hit_buttons,
            self.hovered_button,
        );
        sky_ctx.named_frames = sky_named;
        sky_ctx.named_texts = sky_texts;
        if let Some(sp) = self.manifest.sprites.get(&337) {
            let next_sky = if self.sky_playing {
                (self.sky_frame + 1).min(sp.num_frames)
            } else {
                self.sky_frame
            };
            renderer.draw_sprite_frame_interp(
                &self.manifest,
                sp,
                self.sky_frame,
                next_sky,
                &Matrix2D::translate(275.0, 151.0),
                &ColorXform::identity(),
                &mut sky_ctx,
            );
        }

        // 4. Depth-sorted world pass (Tiles + Masked Shadows + Block + Block2 + Block3)!
        enum RenderItem {
            Tile(usize),
            Shadows,
            MainBlock,
            Mini2,
            Mini3,
        }
        let mut items: Vec<(i32, RenderItem)> = Vec::with_capacity(self.tiles.len() + 4);
        for (idx, tile) in self.tiles.iter().enumerate() {
            if tile.alpha > 0.5 || tile.prev_alpha > 0.5 {
                items.push((tile.depth, RenderItem::Tile(idx)));
            }
        }
        if draw_shadows {
            items.push((self.shadow_depth, RenderItem::Shadows));
        }
        if self.block.visible {
            items.push((self.block.depth, RenderItem::MainBlock));
        }
        if self.block2.visible {
            items.push((self.block2.depth, RenderItem::Mini2));
        }
        if self.block3.visible {
            items.push((self.block3.depth, RenderItem::Mini3));
        }
        items.sort_by_key(|(d, _)| *d);

        let mut world_dummy_btns = Vec::new();
        for (_, item) in items {
            match item {
                RenderItem::Tile(idx) => {
                    let tile = &self.tiles[idx];
                    if let Some(sp) = self.manifest.sprites.get(&305) {
                        let tx = tile.prev_x + (tile.x - tile.prev_x) * interp;
                        let ty = tile.prev_y + (tile.y - tile.prev_y) * interp;
                        let ta = tile.prev_alpha + (tile.alpha - tile.prev_alpha) * interp;
                        let mut ctx = DrawContext::new(
                            self.anim_tick,
                            interp,
                            mouse_stage,
                            mouse_down,
                            &mut world_dummy_btns,
                            None,
                        );
                        ctx.named_frames.insert("flasher".to_string(), tile.flasher_frame);
                        ctx.named_next_frames
                            .insert("flasher".to_string(), Self::next_flasher_frame(tile));
                        renderer.draw_sprite_frame_interp(
                            &self.manifest,
                            sp,
                            tile.frame,
                            Self::next_tile_frame(tile),
                            &Matrix2D::translate(tx, ty),
                            &ColorXform::with_alpha((ta / 100.0).clamp(0.0, 1.0)),
                            &mut ctx,
                        );
                    }
                }
                RenderItem::Shadows => {
                    renderer.composite_masked_shadows();
                }
                RenderItem::MainBlock => {
                    if let (Some(b3d), Some(b)) = (&renderer.block3d, main_3d) {
                        b3d.draw_block(&b);
                    } else if let (Some(b3d), Some((b, off, ang, axis))) =
                        (&renderer.block3d, main_fall_3d)
                    {
                        b3d.draw_falling_block(&b, off, ang, axis);
                    } else if let Some(sp) = self.manifest.sprites.get(&1136) {
                        let mut ctx = DrawContext::new(
                            self.anim_tick,
                            interp,
                            mouse_stage,
                            mouse_down,
                            &mut world_dummy_btns,
                            None,
                        );
                        renderer.draw_sprite_frame_interp(
                            &self.manifest,
                            sp,
                            self.block.frame,
                            self.next_main_block_frame(),
                            &Matrix2D::translate(bx, by),
                            &ColorXform::identity(),
                            &mut ctx,
                        );
                    }
                }
                RenderItem::Mini2 => {
                    if let (Some(b3d), Some(b)) = (&renderer.block3d, mini2_3d) {
                        b3d.draw_block(&b);
                        if self.block2.selecta_frame > 1 && self.block2.selecta_frame < 38 {
                            if let Some(sel_sp) = self.manifest.sprites.get(&694) {
                                let mut ctx = DrawContext::new(
                                    self.anim_tick,
                                    interp,
                                    mouse_stage,
                                    mouse_down,
                                    &mut world_dummy_btns,
                                    None,
                                );
                                renderer.draw_sprite_frame_interp(
                                    &self.manifest,
                                    sel_sp,
                                    self.block2.selecta_frame,
                                    Self::next_selecta_frame(&self.block2),
                                    &Matrix2D::translate(b2x, b2y),
                                    &ColorXform::identity(),
                                    &mut ctx,
                                );
                            }
                        }
                    } else if let (Some(b3d), Some((b, off, ang, axis))) =
                        (&renderer.block3d, mini2_fall_3d)
                    {
                        b3d.draw_falling_block(&b, off, ang, axis);
                    } else if let Some(sp) = self.manifest.sprites.get(&813) {
                        let mut ctx = DrawContext::new(
                            self.anim_tick,
                            interp,
                            mouse_stage,
                            mouse_down,
                            &mut world_dummy_btns,
                            None,
                        );
                        ctx.named_frames.insert("selecta".to_string(), self.block2.selecta_frame);
                        ctx.named_next_frames
                            .insert("selecta".to_string(), Self::next_selecta_frame(&self.block2));
                        renderer.draw_sprite_frame_interp(
                            &self.manifest,
                            sp,
                            self.block2.frame,
                            Self::next_mini_block_frame(&self.block2),
                            &Matrix2D::translate(b2x, b2y),
                            &ColorXform::identity(),
                            &mut ctx,
                        );
                    }
                }
                RenderItem::Mini3 => {
                    if let (Some(b3d), Some(b)) = (&renderer.block3d, mini3_3d) {
                        b3d.draw_block(&b);
                        if self.block3.selecta_frame > 1 && self.block3.selecta_frame < 38 {
                            if let Some(sel_sp) = self.manifest.sprites.get(&694) {
                                let mut ctx = DrawContext::new(
                                    self.anim_tick,
                                    interp,
                                    mouse_stage,
                                    mouse_down,
                                    &mut world_dummy_btns,
                                    None,
                                );
                                renderer.draw_sprite_frame_interp(
                                    &self.manifest,
                                    sel_sp,
                                    self.block3.selecta_frame,
                                    Self::next_selecta_frame(&self.block3),
                                    &Matrix2D::translate(b3x, b3y),
                                    &ColorXform::identity(),
                                    &mut ctx,
                                );
                            }
                        }
                    } else if let (Some(b3d), Some((b, off, ang, axis))) =
                        (&renderer.block3d, mini3_fall_3d)
                    {
                        b3d.draw_falling_block(&b, off, ang, axis);
                    } else if let Some(sp) = self.manifest.sprites.get(&813) {
                        let mut ctx = DrawContext::new(
                            self.anim_tick,
                            interp,
                            mouse_stage,
                            mouse_down,
                            &mut world_dummy_btns,
                            None,
                        );
                        ctx.named_frames.insert("selecta".to_string(), self.block3.selecta_frame);
                        ctx.named_next_frames
                            .insert("selecta".to_string(), Self::next_selecta_frame(&self.block3));
                        renderer.draw_sprite_frame_interp(
                            &self.manifest,
                            sp,
                            self.block3.frame,
                            Self::next_mini_block_frame(&self.block3),
                            &Matrix2D::translate(b3x, b3y),
                            &ColorXform::identity(),
                            &mut ctx,
                        );
                    }
                }
            }
        }

        // 5. Pause menu overlay (menuness Sprite 1163 at (6.0, 235.5), depth 10000)
        if self.scene == Scene::Gameplay && (self.menuness_frame > 1 || self.menuness_playing) {
            let mut pctx = DrawContext::new(
                self.anim_tick,
                interp,
                mouse_stage,
                mouse_down,
                hit_buttons,
                self.hovered_button,
            );
            self.fill_time_digits(&mut pctx.named_frames);
            self.fill_falls_digits(&mut pctx.named_frames);
            // Stage number digits digita / digitb (Sprite 1162)
            pctx.named_frames.insert("digita".to_string(), (self.level / 10) as u16 + 1);
            pctx.named_frames.insert("digitb".to_string(), (self.level % 10) as u16 + 1);
            if let Some(sp) = self.manifest.sprites.get(&1163) {
                let next_m = if self.menuness_playing {
                    (self.menuness_frame + 1).min(sp.num_frames)
                } else {
                    self.menuness_frame
                };
                renderer.draw_sprite_frame_interp(
                    &self.manifest,
                    sp,
                    self.menuness_frame,
                    next_m,
                    &Matrix2D::translate(6.0, 235.5),
                    &ColorXform::identity(),
                    &mut pctx,
                );
            }
            if self.menuness_frame == 13 && !self.menuness_playing {
                self.draw_hovered_swf_selection(renderer, hit_buttons, mouse_down);
            }
        }
    }

    /// Draws a Bloxorz-themed glowing selection frame over the currently hovered/focused SWF
    /// menu button after the sprite pass so adjacent opaque button plates never clip it.
    fn draw_hovered_swf_selection(
        &self,
        renderer: &Renderer,
        hit_buttons: &[(u16, SwfRect)],
        mouse_down: bool,
    ) {
        let Some(bid) = self.hovered_button else {
            return;
        };
        // Skip decorative/non-menu buttons and HUD Menu (327), which already swaps dark -> glowing white.
        if matches!(bid, 16 | 165 | 327) {
            return;
        }
        let Some(&(_, rect)) = hit_buttons.iter().rev().find(|(id, _)| *id == bid) else {
            return;
        };
        let is_vertical_menu = matches!(
            bid,
            135 | 136 | 137 | 138 | 155 | 156 | 157 | 158 | 159 | 161 | 168 | 1153 | 1157
        );
        let (pad_x, trim_y) = if is_vertical_menu {
            (3.0f32, 2.6f32)
        } else {
            (2.0f32, 2.0f32)
        };
        let x0 = (rect.x_min - pad_x).max(2.0);
        let x1 = (rect.x_max + pad_x).min(renderer.stage_width - 2.0);
        let y0 = rect.y_min + trim_y;
        let y1 = rect.y_max - trim_y;
        if x1 <= x0 + 4.0 || y1 <= y0 + 4.0 {
            return;
        }
        let pressed = mouse_down && !self.gamepad_nav_active;
        renderer.draw_selection_box(
            x0,
            y0,
            x1 - x0,
            y1 - y0,
            self.anim_tick,
            pressed,
            is_vertical_menu,
        );
    }

    fn fill_time_digits(&self, map: &mut HashMap<String, u16>) {
        // Exact Sprite 181 & Sprite 1162 math: timer divided by 30 for seconds -> HH:MM:SS
        let total_secs = self.timer / 30;
        let secs = total_secs % 60;
        let mins = (total_secs / 60) % 60;
        let hours = (total_secs / 3600) % 100;
        let d1 = (hours / 10) as u16;
        let d2 = (hours % 10) as u16;
        let d3 = (mins / 10) as u16;
        let d4 = (mins % 10) as u16;
        let d5 = (secs / 10) as u16;
        let d6 = (secs % 10) as u16;
        map.insert("digit1".to_string(), if d1 == 0 { 12 } else { d1 + 1 });
        map.insert("digit2".to_string(), d2 + 1);
        map.insert("digit3".to_string(), d3 + 1);
        map.insert("digit4".to_string(), d4 + 1);
        map.insert("digit5".to_string(), d5 + 1);
        map.insert("digit6".to_string(), d6 + 1);
    }

    fn fill_falls_digits(&self, map: &mut HashMap<String, u16>) {
        let f = self.falls;
        let dw = ((f / 1000) % 10) as u16;
        let dx = ((f / 100) % 10) as u16;
        let dy = ((f / 10) % 10) as u16;
        let dz = (f % 10) as u16;
        map.insert("digitw".to_string(), if dw == 0 { 12 } else { dw + 1 });
        map.insert("digitx".to_string(), if dw == 0 && dx == 0 { 12 } else { dx + 1 });
        map.insert("digity".to_string(), if dw == 0 && dx == 0 && dy == 0 { 12 } else { dy + 1 });
        map.insert("digitz".to_string(), dz + 1);
    }

    fn fill_victory_moves_digits(&self, map: &mut HashMap<String, u16>) {
        let mut m = self.moves;
        let mut ds = [0u16; 6];
        for i in (0..6).rev() {
            ds[i] = (m % 10) as u16;
            m /= 10;
        }
        let keys = ["digita", "digitb", "digitc", "digitd", "digite", "digitf"];
        let mut leading = true;
        for i in 0..6 {
            let fr = if leading && ds[i] == 0 && i < 5 {
                12
            } else {
                leading = false;
                ds[i] + 1
            };
            map.insert(keys[i].to_string(), fr);
        }
    }
}
