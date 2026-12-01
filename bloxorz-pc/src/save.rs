// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

//! Smart auto-save: `bloxorz_save.json` lives right next to `Bloxorz.exe` so players
//! (and you) can inspect, back up, copy or delete it by hand.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const SAVE_VERSION: u32 = 1;

fn default_port_author() -> String {
    "Oficina-do-Berg".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub version: u32,
    #[serde(default = "default_port_author")]
    pub port_author: String,
    /// Stage the player was on (1..=33). "Continue" resumes here.
    pub level: usize,
    /// Furthest stage ever reached (never goes down).
    pub best_level: usize,
    /// Run totals at the start of that stage (stage restarts cleanly on continue).
    pub timer: u64,
    pub moves: u32,
    pub falls: u32,
    /// 6-digit official passcode of `level` (handy for the "Load Stage" screen).
    pub passcode: String,
    /// Unix timestamp (seconds) of the last save.
    pub saved_at_unix: u64,
}

impl SaveData {
    pub fn path() -> Option<PathBuf> {
        crate::settings::user_data_dir().map(|d| d.join("bloxorz_save.json"))
    }

    /// Loads and validates the save; corrupt/out-of-range files are ignored (never crash).
    pub fn load(max_level: usize) -> Option<Self> {
        let text = std::fs::read_to_string(Self::path()?).ok()?;
        let mut s: SaveData = serde_json::from_str(&text).ok()?;
        if s.level < 1 || s.level > max_level {
            return None;
        }
        s.best_level = s.best_level.clamp(s.level, max_level);
        Some(s)
    }

    pub fn new(level: usize, prev_best: usize, timer: u64, moves: u32, falls: u32, passcode: &str) -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self {
            version: SAVE_VERSION,
            port_author: default_port_author(),
            level,
            best_level: prev_best.max(level),
            timer,
            moves,
            falls,
            passcode: passcode.to_string(),
            saved_at_unix: now,
        }
    }

    /// Atomic write (temp file + rename, with direct-write fallback on Windows)
    /// so a crash or brief AV lock mid-save can never lose progress.
    pub fn write(&self) {
        let Some(path) = Self::path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return;
        };
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, &text).is_ok() {
            if std::fs::rename(&tmp, &path).is_err() {
                let _ = std::fs::write(&path, &text);
                let _ = std::fs::remove_file(&tmp);
            }
        }
    }

    pub fn delete() {
        if let Some(path) = Self::path() {
            let _ = std::fs::remove_file(path);
        }
    }
}
