// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use crate::assets::AssetBundle;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicTrack {
    None,
    Menu,
    Game,
}

pub struct AudioEngine {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    music_sink: Option<Sink>,
    sound_bytes: HashMap<u16, Arc<Vec<u8>>>,
    menu_id: Option<u16>,
    ambient_id: Option<u16>,
    current_music: MusicTrack,
    pub muted: bool,
}

impl AudioEngine {
    pub fn new(bundle: &AssetBundle) -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(e) => {
                eprintln!("Audio output unavailable ({e}); continuing silently.");
                (None, None)
            }
        };

        let mut sound_bytes = HashMap::new();
        let mut menu_id = None;
        let mut ambient_id = None;

        for (&id, sd) in &bundle.manifest.sounds {
            if sd.export_name.as_deref() == Some("menu") {
                menu_id = Some(id);
            } else if sd.export_name.as_deref() == Some("ambient") {
                ambient_id = Some(id);
            }
            if let Some(bytes) = bundle.files.get(&sd.file) {
                sound_bytes.insert(id, Arc::new(bytes.clone()));
            }
        }

        Self {
            _stream: stream,
            handle,
            music_sink: None,
            sound_bytes,
            menu_id,
            ambient_id,
            current_music: MusicTrack::None,
            muted: false,
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if let Some(sink) = &self.music_sink {
            if muted {
                sink.set_volume(0.0);
            } else {
                sink.set_volume(self.music_base_volume());
            }
        }
    }

    pub fn toggle_mute(&mut self) -> bool {
        let next = !self.muted;
        self.set_muted(next);
        next
    }

    fn music_base_volume(&self) -> f32 {
        match self.current_music {
            MusicTrack::Menu => 1.0,
            MusicTrack::Game => 0.18, // Exact original backs.setVolume(18)
            MusicTrack::None => 0.0,
        }
    }

    pub fn play_music(&mut self, track: MusicTrack) {
        if self.current_music == track {
            return;
        }
        self.current_music = track;
        if let Some(old) = self.music_sink.take() {
            old.stop();
        }
        let Some(handle) = &self.handle else { return };
        let sound_id = match track {
            MusicTrack::Menu => self.menu_id,
            MusicTrack::Game => self.ambient_id,
            MusicTrack::None => None,
        };
        let Some(id) = sound_id else { return };
        let Some(bytes) = self.sound_bytes.get(&id) else {
            return;
        };
        let Ok(sink) = Sink::try_new(handle) else {
            return;
        };
        let cursor = Cursor::new(bytes.as_ref().clone());
        if let Ok(decoder) = Decoder::new(cursor) {
            sink.append(decoder.repeat_infinite());
            sink.set_volume(if self.muted {
                0.0
            } else {
                self.music_base_volume()
            });
            self.music_sink = Some(sink);
        }
    }

    pub fn play_sfx(&self, sound_id: u16, volume: f32) {
        if self.muted {
            return;
        }
        let Some(handle) = &self.handle else { return };
        let Some(bytes) = self.sound_bytes.get(&sound_id) else {
            return;
        };
        let cursor = Cursor::new(bytes.as_ref().clone());
        if let Ok(decoder) = Decoder::new(cursor) {
            if let Ok(sink) = Sink::try_new(handle) {
                sink.set_volume(volume.clamp(0.0, 1.0));
                sink.append(decoder);
                sink.detach();
            }
        }
    }

    /// Play sound from the original Sprite 1149 (`clonk`) categories with exact original sound IDs
    pub fn play_clonk_category(&self, category: &str) {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        match category {
            "clonk" => {
                let ids = [1137, 1138, 1139, 1140, 1141, 1142];
                self.play_sfx(ids[rng.gen_range(0..ids.len())], 1.0);
            }
            "half" => {
                let ids = [1137, 1138, 1139, 1140, 1141, 1142];
                self.play_sfx(ids[rng.gen_range(0..ids.len())], 0.55);
            }
            "metal" => {
                let ids = [1143, 1144, 1145];
                self.play_sfx(ids[rng.gen_range(0..ids.len())], 1.0);
            }
            "halfmetal" => {
                let ids = [1143, 1144, 1145];
                self.play_sfx(ids[rng.gen_range(0..ids.len())], 0.55);
            }
            "hollow" => {
                let ids = [1146, 1147, 1148];
                self.play_sfx(ids[rng.gen_range(0..ids.len())], 1.0);
            }
            "smallswitch" => self.play_sfx(2, 1.0),
            "bigswitch" => self.play_sfx(3, 1.0),
            _ => {}
        }
    }
}
