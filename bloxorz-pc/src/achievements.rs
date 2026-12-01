// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg/Bloxorz-Port)

//! RecompAchievements SDK v1 client (events, leaderboards, rich presence, fairness flags)
//! plus local persistence (`bloxorz_achievements.json`) and in-game toast queue when playing
//! outside RecompLauncher.
//!
//! Protocol specification: https://github.com/elripalda/RecompAchievements/blob/main/docs/SPEC.md
//! - Zero external crates beyond `serde` / `serde_json` (pure Rust, Windows + Linux + macOS).
//! - Safe outside RecompLauncher: when `RL_SESSION` is unset, pipe I/O is a zero-cost no-op.

use crate::settings::Language;
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::io::Write;
use std::path::PathBuf;

pub const PORT_GAME_ID: &str = "bloxorz-port";
pub const PORT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy)]
pub struct AchievementDef {
    #[allow(dead_code)]
    pub id: u32,
    pub event: &'static str,
    pub points: u32,
    pub title_en: &'static str,
    pub title_pt: &'static str,
    pub title_es: &'static str,
    pub desc_en: &'static str,
    pub desc_pt: &'static str,
    pub desc_es: &'static str,
}

impl AchievementDef {
    pub fn localized_title(&self, lang: Language) -> &'static str {
        match lang {
            Language::Pt => self.title_pt,
            Language::Es => self.title_es,
            _ => self.title_en,
        }
    }

    pub fn localized_desc(&self, lang: Language) -> &'static str {
        match lang {
            Language::Pt => self.desc_pt,
            Language::Es => self.desc_es,
            _ => self.desc_en,
        }
    }
}

pub const ACHIEVEMENTS: &[AchievementDef] = &[
    AchievementDef {
        id: 1,
        event: "first_drop",
        points: 5,
        title_en: "First Drop",
        title_pt: "Primeira Queda",
        title_es: "Primer Salto",
        desc_en: "Clear Stage 1.",
        desc_pt: "Conclua a Fase 1.",
        desc_es: "Completa el Nivel 1.",
    },
    AchievementDef {
        id: 2,
        event: "bridge_builder",
        points: 5,
        title_en: "Bridge Builder",
        title_pt: "Construtor de Pontes",
        title_es: "Constructor de Puentes",
        desc_en: "Clear Stage 4.",
        desc_pt: "Conclua a Fase 4.",
        desc_es: "Completa el Nivel 4.",
    },
    AchievementDef {
        id: 3,
        event: "orange_caution",
        points: 10,
        title_en: "Fragile Ground",
        title_pt: "Chão Frágil",
        title_es: "Suelo Frágil",
        desc_en: "Clear Stage 6 with fragile orange tiles.",
        desc_pt: "Conclua a Fase 6 com pisos laranja frágeis.",
        desc_es: "Completa el Nivel 6 con losas naranjas frágiles.",
    },
    AchievementDef {
        id: 4,
        event: "split_personality",
        points: 10,
        title_en: "Split Personality",
        title_pt: "Dupla Personalidade",
        title_es: "Personalidad Dividida",
        desc_en: "Split the block into two mini-blocks via a teleporter.",
        desc_pt: "Divida o bloco em dois blocos menores pelo teleporte.",
        desc_es: "Divide el bloque en dos minibloques mediante un teletransporte.",
    },
    AchievementDef {
        id: 5,
        event: "reunited",
        points: 10,
        title_en: "Back Together",
        title_pt: "De Volta em Um Só",
        title_es: "Reunidos",
        desc_en: "Rejoin two split mini-blocks back into one.",
        desc_pt: "Una dois blocos menores novamente em um só.",
        desc_es: "Vuelve a unir dos minibloques en uno solo.",
    },
    AchievementDef {
        id: 6,
        event: "stage_10",
        points: 10,
        title_en: "Into the Depths",
        title_pt: "Nas Profundezas",
        title_es: "En las Profundidades",
        desc_en: "Clear Stage 10.",
        desc_pt: "Conclua a Fase 10.",
        desc_es: "Completa el Nivel 10.",
    },
    AchievementDef {
        id: 7,
        event: "stage_20",
        points: 25,
        title_en: "Steel Resolve",
        title_pt: "Vontade de Aço",
        title_es: "Voluntad de Acero",
        desc_en: "Clear Stage 20.",
        desc_pt: "Conclua a Fase 20.",
        desc_es: "Completa el Nivel 20.",
    },
    AchievementDef {
        id: 8,
        event: "stage_30",
        points: 25,
        title_en: "Final Stretch",
        title_pt: "Reta Final",
        title_es: "Recta Final",
        desc_en: "Clear Stage 30.",
        desc_pt: "Conclua a Fase 30.",
        desc_es: "Completa el Nivel 30.",
    },
    AchievementDef {
        id: 9,
        event: "beat_game",
        points: 50,
        title_en: "Bloxorz Master",
        title_pt: "Mestre do Bloxorz",
        title_es: "Maestro de Bloxorz",
        desc_en: "Complete all 33 stages.",
        desc_pt: "Conclua todas as 33 fases.",
        desc_es: "Completa los 33 niveles.",
    },
    AchievementDef {
        id: 10,
        event: "first_fall",
        points: 5,
        title_en: "Gravity Wins",
        title_pt: "A Gravidade Venceu",
        title_es: "La Gravedad Gana",
        desc_en: "Tumble off the board for the first time.",
        desc_pt: "Caia do tabuleiro pela primeira vez.",
        desc_es: "Cae del tablero por primera vez.",
    },
    AchievementDef {
        id: 11,
        event: "flawless_stage",
        points: 10,
        title_en: "Clean Run",
        title_pt: "Fase Limpa",
        title_es: "Nivel Impecable",
        desc_en: "Clear Stage 5 or later with zero falls on that stage.",
        desc_pt: "Conclua a Fase 5 ou posterior sem nenhuma queda.",
        desc_es: "Completa el Nivel 5 o superior sin caer.",
    },
    AchievementDef {
        id: 12,
        event: "no_falls_5",
        points: 25,
        title_en: "Steady Hands",
        title_pt: "Mãos Firmes",
        title_es: "Pulso Firme",
        desc_en: "Clear 5 stages in a row without falling.",
        desc_pt: "Conclua 5 fases seguidas sem cair.",
        desc_es: "Completa 5 niveles seguidos sin caer.",
    },
    AchievementDef {
        id: 13,
        event: "minimalist",
        points: 10,
        title_en: "Precision Roll",
        title_pt: "Rolagem Perfeita",
        title_es: "Giro de Precisión",
        desc_en: "Clear Stage 1 in the minimum 7 moves.",
        desc_pt: "Conclua a Fase 1 no mínimo exato de 7 movimentos.",
        desc_es: "Completa el Nivel 1 en el mínimo exacto de 7 movimientos.",
    },
    AchievementDef {
        id: 14,
        event: "iron_will",
        points: 50,
        title_en: "Unbreakable",
        title_pt: "Inquebrável",
        title_es: "Inquebrantable",
        desc_en: "Beat all 33 stages from Stage 1 with zero total falls.",
        desc_pt: "Zere as 33 fases desde a Fase 1 com zero quedas.",
        desc_es: "Completa los 33 niveles desde el Nivel 1 sin caer.",
    },
    AchievementDef {
        id: 15,
        event: "speed_roller",
        points: 25,
        title_en: "Speed Roller",
        title_pt: "Velocista",
        title_es: "Velocista",
        desc_en: "Beat all 33 stages from Stage 1 in under 15 minutes.",
        desc_pt: "Zere as 33 fases desde a Fase 1 em menos de 15 minutos.",
        desc_es: "Completa los 33 niveles desde el Nivel 1 en menos de 15 minutos.",
    },
    AchievementDef {
        id: 16,
        event: "secret_berg",
        points: 5,
        title_en: "Oficina-do-Berg",
        title_pt: "Oficina-do-Berg",
        title_es: "Oficina-do-Berg",
        desc_en: "Discover the secret author passcode (002374).",
        desc_pt: "Descubra a senha secreta do autor (002374).",
        desc_es: "Descubre el código secreto del autor (002374).",
    },
];

pub fn find_achievement(event: &str) -> Option<&'static AchievementDef> {
    ACHIEVEMENTS.iter().find(|a| a.event == event)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct LocalAchStore {
    version: u32,
    unlocked: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ActiveToast {
    pub def: &'static AchievementDef,
    pub ticks_left: u32,
    pub total_ticks: u32,
}

// ---------------------------------------------------------------------------
// Platform-specific non-blocking IPC transport for `RL_SESSION`
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod transport {
    use std::ffi::CString;
    use std::ptr;

    type Handle = *mut core::ffi::c_void;
    const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const OPEN_EXISTING: u32 = 3;
    const ERROR_PIPE_BUSY: u32 = 231;
    const PIPE_READMODE_BYTE: u32 = 0x0000_0000;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateFileA(
            lpFileName: *const i8,
            dwDesiredAccess: u32,
            dwShareMode: u32,
            lpSecurityAttributes: *mut core::ffi::c_void,
            dwCreationDisposition: u32,
            dwFlagsAndAttributes: u32,
            hTemplateFile: Handle,
        ) -> Handle;
        fn WaitNamedPipeA(lpNamedPipeName: *const i8, nTimeOut: u32) -> i32;
        fn SetNamedPipeHandleState(
            hNamedPipe: Handle,
            lpMode: *const u32,
            lpMaxCollectionCount: *const u32,
            lpCollectDataTimeout: *const u32,
        ) -> i32;
        fn PeekNamedPipe(
            hNamedPipe: Handle,
            lpBuffer: *mut core::ffi::c_void,
            nBufferSize: u32,
            lpBytesRead: *mut u32,
            lpTotalBytesAvail: *mut u32,
            lpBytesLeftThisMessage: *mut u32,
        ) -> i32;
        fn ReadFile(
            hFile: Handle,
            lpBuffer: *mut u8,
            nNumberOfBytesToRead: u32,
            lpNumberOfBytesRead: *mut u32,
            lpOverlapped: *mut core::ffi::c_void,
        ) -> i32;
        fn WriteFile(
            hFile: Handle,
            lpBuffer: *const u8,
            nNumberOfBytesToWrite: u32,
            lpNumberOfBytesWritten: *mut u32,
            lpOverlapped: *mut core::ffi::c_void,
        ) -> i32;
        fn CloseHandle(hObject: Handle) -> i32;
        fn GetLastError() -> u32;
    }

    pub struct RlPipe {
        handle: Handle,
    }

    impl RlPipe {
        pub fn connect(session: &str) -> Option<Self> {
            let full = if session.starts_with(r"\\.\pipe\") {
                session.to_string()
            } else {
                format!(r"\\.\pipe\{}", session)
            };
            let cpath = CString::new(full).ok()?;
            let mut h = INVALID_HANDLE_VALUE;
            for _ in 0..4 {
                h = unsafe {
                    CreateFileA(
                        cpath.as_ptr(),
                        GENERIC_READ | GENERIC_WRITE,
                        0,
                        ptr::null_mut(),
                        OPEN_EXISTING,
                        0,
                        ptr::null_mut(),
                    )
                };
                if h != INVALID_HANDLE_VALUE {
                    break;
                }
                if unsafe { GetLastError() } != ERROR_PIPE_BUSY {
                    break;
                }
                if unsafe { WaitNamedPipeA(cpath.as_ptr(), 1000) } == 0 {
                    break;
                }
            }
            if h == INVALID_HANDLE_VALUE {
                return None;
            }
            let mode = PIPE_READMODE_BYTE;
            unsafe {
                SetNamedPipeHandleState(h, &mode, ptr::null(), ptr::null());
            }
            Some(Self { handle: h })
        }

        pub fn write_all_bytes(&mut self, data: &[u8]) -> bool {
            let mut written = 0u32;
            let ok = unsafe {
                WriteFile(
                    self.handle,
                    data.as_ptr(),
                    data.len() as u32,
                    &mut written,
                    ptr::null_mut(),
                )
            };
            ok != 0 && written as usize == data.len()
        }

        /// Non-blocking read: Ok(0) = nothing available, Ok(n) = bytes read, Err(()) = disconnected.
        pub fn try_read(&mut self, buf: &mut [u8]) -> Result<usize, ()> {
            let mut avail = 0u32;
            let ok = unsafe {
                PeekNamedPipe(
                    self.handle,
                    ptr::null_mut(),
                    0,
                    ptr::null_mut(),
                    &mut avail,
                    ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(());
            }
            if avail == 0 {
                return Ok(0);
            }
            let to_read = (avail as usize).min(buf.len()) as u32;
            let mut got = 0u32;
            let rok = unsafe {
                ReadFile(
                    self.handle,
                    buf.as_mut_ptr(),
                    to_read,
                    &mut got,
                    ptr::null_mut(),
                )
            };
            if rok == 0 {
                return Err(());
            }
            Ok(got as usize)
        }
    }

    impl Drop for RlPipe {
        fn drop(&mut self) {
            if self.handle != INVALID_HANDLE_VALUE {
                unsafe {
                    CloseHandle(self.handle);
                }
                self.handle = INVALID_HANDLE_VALUE;
            }
        }
    }
}

#[cfg(unix)]
mod transport {
    use std::io::{ErrorKind, Read, Write};
    use std::os::unix::net::UnixStream;

    pub struct RlPipe {
        stream: UnixStream,
    }

    impl RlPipe {
        pub fn connect(session: &str) -> Option<Self> {
            let stream = UnixStream::connect(session).ok()?;
            let _ = stream.set_nonblocking(true);
            Some(Self { stream })
        }

        pub fn write_all_bytes(&mut self, data: &[u8]) -> bool {
            let mut off = 0;
            while off < data.len() {
                match self.stream.write(&data[off..]) {
                    Ok(0) => return false,
                    Ok(n) => off += n,
                    Err(e) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::Interrupted => {
                        continue;
                    }
                    Err(_) => return false,
                }
            }
            true
        }

        pub fn try_read(&mut self, buf: &mut [u8]) -> Result<usize, ()> {
            match self.stream.read(buf) {
                Ok(0) => Err(()),
                Ok(n) => Ok(n),
                Err(e) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::Interrupted => {
                    Ok(0)
                }
                Err(_) => Err(()),
            }
        }
    }
}

pub struct AchievementManager {
    pipe: Option<transport::RlPipe>,
    inbuf: Vec<u8>,
    frame: u64,
    quiet_toasts: bool,
    last_presence: String,
    session_events_sent: HashSet<String>,
    local_unlocked: HashSet<String>,
    toast_queue: VecDeque<&'static AchievementDef>,
    pub active_toast: Option<ActiveToast>,
}

const TOAST_DURATION_TICKS: u32 = 162; // 4.5s at 36 Hz

impl AchievementManager {
    pub fn init() -> Self {
        let local_unlocked = Self::load_local_unlocked();
        let pipe = std::env::var("RL_SESSION")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .and_then(|s| transport::RlPipe::connect(s.trim()));

        let mut mgr = Self {
            pipe,
            inbuf: Vec::new(),
            frame: 0,
            quiet_toasts: false,
            last_presence: String::new(),
            session_events_sent: HashSet::new(),
            local_unlocked,
            toast_queue: VecDeque::new(),
            active_toast: None,
        };

        if mgr.pipe.is_some() {
            let hello = serde_json::json!({
                "t": "hello",
                "sdk": 1,
                "console": "pc",
                "memory": false,
                "game": PORT_GAME_ID,
                "version": PORT_VERSION,
            });
            mgr.send_json(&hello);
        }

        mgr
    }

    fn store_path() -> Option<PathBuf> {
        crate::settings::user_data_dir().map(|d| d.join("bloxorz_achievements.json"))
    }

    fn load_local_unlocked() -> HashSet<String> {
        let Some(path) = Self::store_path() else {
            return HashSet::new();
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return HashSet::new();
        };
        let Ok(store) = serde_json::from_str::<LocalAchStore>(&text) else {
            return HashSet::new();
        };
        store.unlocked.into_iter().collect()
    }

    fn save_local_unlocked(&self) {
        let Some(path) = Self::store_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut unlocked: Vec<String> = self.local_unlocked.iter().cloned().collect();
        unlocked.sort();
        let store = LocalAchStore {
            version: 1,
            unlocked,
        };
        if let Ok(text) = serde_json::to_string_pretty(&store) {
            let _ = std::fs::write(path, text);
        }
    }

    fn send_json(&mut self, val: &serde_json::Value) {
        let Some(pipe) = self.pipe.as_mut() else {
            return;
        };
        let mut line = Vec::with_capacity(128);
        if serde_json::to_writer(&mut line, val).is_err() {
            return;
        }
        let _ = line.write_all(b"\n");
        if !pipe.write_all_bytes(&line) {
            self.pipe = None;
        }
    }

    /// Must be called once per 36 Hz logic tick to pump incoming launcher messages and animate toasts.
    pub fn tick(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        self.pump();

        if let Some(toast) = self.active_toast.as_mut() {
            if toast.ticks_left > 0 {
                toast.ticks_left -= 1;
            }
            if toast.ticks_left == 0 {
                self.active_toast = None;
            }
        }
        if self.active_toast.is_none() && !self.quiet_toasts {
            if let Some(next_def) = self.toast_queue.pop_front() {
                self.active_toast = Some(ActiveToast {
                    def: next_def,
                    ticks_left: TOAST_DURATION_TICKS,
                    total_ticks: TOAST_DURATION_TICKS,
                });
            }
        }
    }

    fn pump(&mut self) {
        if self.pipe.is_none() {
            return;
        }
        let mut chunk = [0u8; 4096];
        loop {
            let read_res = match self.pipe.as_mut() {
                Some(p) => p.try_read(&mut chunk),
                None => break,
            };
            match read_res {
                Ok(0) => break,
                Ok(n) => {
                    if self.inbuf.len() + n > 256 * 1024 {
                        self.inbuf.clear();
                        continue;
                    }
                    self.inbuf.extend_from_slice(&chunk[..n]);
                    while let Some(pos) = self.inbuf.iter().position(|&b| b == b'\n') {
                        let line_bytes: Vec<u8> = self.inbuf.drain(..=pos).collect();
                        if let Ok(line) = std::str::from_utf8(&line_bytes[..pos]) {
                            self.handle_launcher_line(line.trim());
                        }
                    }
                }
                Err(()) => {
                    self.pipe = None;
                    break;
                }
            }
        }
    }

    fn handle_launcher_line(&mut self, line: &str) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            return;
        };
        match v.get("t").and_then(|t| t.as_str()) {
            Some("quiet") => {
                self.quiet_toasts = true;
                self.active_toast = None;
                self.toast_queue.clear();
            }
            Some("list") => {
                // Events-based ports let the launcher match events directly, so report 0 memory rules.
                let ack = serde_json::json!({
                    "t": "list_ok",
                    "rules": 0,
                    "boards": 0,
                    "presence": false,
                });
                self.send_json(&ack);
            }
            _ => {}
        }
    }

    /// Fires a RecompAchievements code event (and queues an in-game toast if newly unlocked locally).
    pub fn fire_event(&mut self, name: &str) {
        if self.session_events_sent.insert(name.to_string()) {
            let ev = serde_json::json!({
                "t": "event",
                "name": name,
                "frame": self.frame,
            });
            self.send_json(&ev);
        }

        if self.local_unlocked.insert(name.to_string()) {
            self.save_local_unlocked();
            if !self.quiet_toasts {
                if let Some(def) = find_achievement(name) {
                    self.toast_queue.push_back(def);
                }
            }
        }
    }

    /// Submits a leaderboard score/time to RecompLauncher.
    pub fn submit_leaderboard(&mut self, board_id: u32, value: i32) {
        let msg = serde_json::json!({
            "t": "lboard",
            "id": board_id,
            "value": value,
            "frame": self.frame,
        });
        self.send_json(&msg);
    }

    /// Updates Rich Presence text on RecompLauncher (only sent when changed).
    pub fn set_presence(&mut self, text: &str) {
        if self.pipe.is_none() || self.last_presence == text {
            return;
        }
        self.last_presence.clear();
        self.last_presence.push_str(text);
        let msg = serde_json::json!({
            "t": "presence",
            "text": self.last_presence,
        });
        self.send_json(&msg);
    }

    /// Notifies RecompLauncher that a save file was loaded (Ranked fairness rule).
    pub fn notify_save_loaded(&mut self) {
        let msg = serde_json::json!({
            "t": "save_loaded",
            "frame": self.frame,
        });
        self.send_json(&msg);
    }

    /// Flags the current session as Casual (e.g. when skipping ahead via stage passcode).
    pub fn notify_casual(&mut self, reason: &str) {
        let msg = serde_json::json!({
            "t": "casual",
            "reason": reason,
        });
        self.send_json(&msg);
    }
}
