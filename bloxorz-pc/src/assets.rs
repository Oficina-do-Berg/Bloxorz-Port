// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Matrix2D {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}

impl Default for Matrix2D {
    fn default() -> Self {
        Self::identity()
    }
}

impl Matrix2D {
    pub fn identity() -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
    }

    pub fn translate(tx: f32, ty: f32) -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx,
            ty,
        }
    }

    /// Standard 2D affine composition: self * other (apply other first, then self)
    pub fn mul(&self, other: &Matrix2D) -> Matrix2D {
        Matrix2D {
            a: self.a * other.a + self.c * other.b,
            b: self.b * other.a + self.d * other.b,
            c: self.a * other.c + self.c * other.d,
            d: self.b * other.c + self.d * other.d,
            tx: self.a * other.tx + self.c * other.ty + self.tx,
            ty: self.b * other.tx + self.d * other.ty + self.ty,
        }
    }

    pub fn transform_point(&self, x: f32, y: f32) -> (f32, f32) {
        (
            self.a * x + self.c * y + self.tx,
            self.b * x + self.d * y + self.ty,
        )
    }

    pub fn invert(&self) -> Option<Matrix2D> {
        let det = self.a * self.d - self.b * self.c;
        if det.abs() < 1e-8 {
            return None;
        }
        let inv = 1.0 / det;
        Some(Matrix2D {
            a: self.d * inv,
            b: -self.b * inv,
            c: -self.c * inv,
            d: self.a * inv,
            tx: (self.c * self.ty - self.d * self.tx) * inv,
            ty: (self.b * self.tx - self.a * self.ty) * inv,
        })
    }

    pub fn lerp(&self, other: &Matrix2D, t: f32) -> Matrix2D {
        Matrix2D {
            a: self.a + (other.a - self.a) * t,
            b: self.b + (other.b - self.b) * t,
            c: self.c + (other.c - self.c) * t,
            d: self.d + (other.d - self.d) * t,
            tx: self.tx + (other.tx - self.tx) * t,
            ty: self.ty + (other.ty - self.ty) * t,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ColorXform {
    pub rm: f32,
    pub gm: f32,
    pub bm: f32,
    pub am: f32,
    pub ra: f32,
    pub ga: f32,
    pub ba: f32,
    pub aa: f32,
}

impl Default for ColorXform {
    fn default() -> Self {
        Self::identity()
    }
}

impl ColorXform {
    pub fn identity() -> Self {
        Self {
            rm: 1.0,
            gm: 1.0,
            bm: 1.0,
            am: 1.0,
            ra: 0.0,
            ga: 0.0,
            ba: 0.0,
            aa: 0.0,
        }
    }

    pub fn with_alpha(alpha: f32) -> Self {
        Self {
            am: alpha,
            ..Self::identity()
        }
    }

    pub fn mul(&self, child: &ColorXform) -> ColorXform {
        ColorXform {
            rm: self.rm * child.rm,
            gm: self.gm * child.gm,
            bm: self.bm * child.bm,
            am: self.am * child.am,
            ra: self.ra + self.rm * child.ra,
            ga: self.ga + self.gm * child.ga,
            ba: self.ba + self.bm * child.ba,
            aa: self.aa + self.am * child.aa,
        }
    }

    pub fn apply_rgba(&self, rgba: [u8; 4]) -> [f32; 4] {
        [
            ((rgba[0] as f32 / 255.0) * self.rm + self.ra).clamp(0.0, 1.0),
            ((rgba[1] as f32 / 255.0) * self.gm + self.ga).clamp(0.0, 1.0),
            ((rgba[2] as f32 / 255.0) * self.bm + self.ba).clamp(0.0, 1.0),
            ((rgba[3] as f32 / 255.0) * self.am + self.aa).clamp(0.0, 1.0),
        ]
    }

    pub fn lerp(&self, other: &ColorXform, t: f32) -> ColorXform {
        ColorXform {
            rm: self.rm + (other.rm - self.rm) * t,
            gm: self.gm + (other.gm - self.gm) * t,
            bm: self.bm + (other.bm - self.bm) * t,
            am: self.am + (other.am - self.am) * t,
            ra: self.ra + (other.ra - self.ra) * t,
            ga: self.ga + (other.ga - self.ga) * t,
            ba: self.ba + (other.ba - self.ba) * t,
            aa: self.aa + (other.aa - self.aa) * t,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x_min: f32,
    pub x_max: f32,
    pub y_min: f32,
    pub y_max: f32,
}

impl Rect {
    pub fn width(&self) -> f32 {
        self.x_max - self.x_min
    }
    pub fn height(&self) -> f32 {
        self.y_max - self.y_min
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x_min && x <= self.x_max && y >= self.y_min && y <= self.y_max
    }
    pub fn union(&self, other: &Rect) -> Rect {
        Rect {
            x_min: self.x_min.min(other.x_min),
            x_max: self.x_max.max(other.x_max),
            y_min: self.y_min.min(other.y_min),
            y_max: self.y_max.max(other.y_max),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ShapePart {
    BitmapFill {
        bitmap_id: u16,
        bounds: Rect,
        matrix: Matrix2D,
        smoothed: bool,
    },
    SolidPoly {
        color: [u8; 4],
        vertices: Vec<[f32; 2]>,
    },
    StrokeLine {
        color: [u8; 4],
        width: f32,
        points: Vec<[f32; 2]>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShapeDef {
    pub id: u16,
    pub bounds: Rect,
    pub parts: Vec<ShapePart>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacedChild {
    pub depth: u16,
    pub char_id: u16,
    pub name: Option<String>,
    pub matrix: Matrix2D,
    pub cxform: ColorXform,
    pub clip_depth: Option<u16>,
    #[serde(default)]
    pub blur_x: f32,
    #[serde(default)]
    pub blur_y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundEvent {
    pub sound_id: u16,
    pub volume: f32,
    pub loops: u16,
    pub stop: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpriteFrame {
    pub children: Vec<PlacedChild>,
    pub sounds: Vec<SoundEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpriteDef {
    pub id: u16,
    pub num_frames: u16,
    pub labels: HashMap<String, u16>,
    pub frames: Vec<SpriteFrame>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonStateEntry {
    pub char_id: u16,
    pub depth: u16,
    pub matrix: Matrix2D,
    pub cxform: ColorXform,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonDef {
    pub id: u16,
    pub up: Vec<ButtonStateEntry>,
    pub over: Vec<ButtonStateEntry>,
    pub down: Vec<ButtonStateEntry>,
    pub hit_bounds: Rect,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextDef {
    pub id: u16,
    pub bounds: Rect,
    pub text: String,
    pub font_size: f32,
    pub color: [u8; 4],
    pub variable_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BitmapDef {
    pub id: u16,
    pub width: u32,
    pub height: u32,
    pub file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundDef {
    pub id: u16,
    pub file: String,
    pub export_name: Option<String>,
    pub sample_rate: u32,
    pub is_mp3: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwitchAction {
    On,
    Off,
    OnOff,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchTarget {
    pub x: i32,
    pub y: i32,
    pub action: SwitchAction,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SplitTarget {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelData {
    pub number: usize,
    pub name: String,
    pub passcode: String,
    pub grid: Vec<String>,
    pub start_x: i32,
    pub start_y: i32,
    pub switches: HashMap<String, Vec<SwitchTarget>>,
    pub splits: HashMap<String, SplitTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameManifest {
    pub swf_size: u64,
    pub stage_width: f32,
    pub stage_height: f32,
    pub fps: f32,
    pub bg_color: [u8; 4],
    pub bitmaps: HashMap<u16, BitmapDef>,
    pub shapes: HashMap<u16, ShapeDef>,
    pub sprites: HashMap<u16, SpriteDef>,
    pub buttons: HashMap<u16, ButtonDef>,
    pub texts: HashMap<u16, TextDef>,
    pub sounds: HashMap<u16, SoundDef>,
    pub main_timeline: SpriteDef,
    pub levels: Vec<LevelData>,
}

/// Oficina-do-Berg self-contained asset pack magic (OBRG = Oficina-do-Berg).
const PACK_MAGIC: &[u8; 8] = b"OBRGPAK1";
const LEGACY_PACK_MAGIC: &[u8; 8] = b"BLOXPAK1";

fn is_valid_pack_magic(tail: &[u8]) -> bool {
    tail == PACK_MAGIC || tail == LEGACY_PACK_MAGIC
}

pub struct AssetBundle {
    pub manifest: GameManifest,
    pub files: HashMap<String, Vec<u8>>,
}

impl AssetBundle {
    pub fn encode(&self) -> anyhow::Result<Vec<u8>> {
        use flate2::write::ZlibEncoder;
        use flate2::Compression;
        use std::io::Write;

        let manifest_json = serde_json::to_vec(&self.manifest)?;
        let mut raw = Vec::with_capacity(manifest_json.len() + 3_000_000);
        raw.extend_from_slice(&(manifest_json.len() as u32).to_le_bytes());
        raw.extend_from_slice(&manifest_json);
        raw.extend_from_slice(&(self.files.len() as u32).to_le_bytes());
        for (key, data) in &self.files {
            let kb = key.as_bytes();
            raw.extend_from_slice(&(kb.len() as u16).to_le_bytes());
            raw.extend_from_slice(kb);
            raw.extend_from_slice(&(data.len() as u32).to_le_bytes());
            raw.extend_from_slice(data);
        }

        let mut enc = ZlibEncoder::new(Vec::new(), Compression::fast());
        enc.write_all(&raw)?;
        Ok(enc.finish()?)
    }

    pub fn decode(compressed: &[u8]) -> anyhow::Result<Self> {
        use anyhow::{anyhow, Context};
        use flate2::read::ZlibDecoder;
        use std::io::Read;

        let mut dec = ZlibDecoder::new(compressed);
        let mut raw = Vec::new();
        dec.read_to_end(&mut raw)
            .context("Falha ao descomprimir pacote de assets embutido")?;

        let mut p = 0usize;
        if raw.len() < 8 {
            return Err(anyhow!("Pacote de assets invalido"));
        }
        let mlen = u32::from_le_bytes(raw[p..p + 4].try_into()?) as usize;
        p += 4;
        if p + mlen > raw.len() {
            return Err(anyhow!("Manifesto truncado no pacote"));
        }
        let manifest: GameManifest = serde_json::from_slice(&raw[p..p + mlen])?;
        p += mlen;

        let fcount = u32::from_le_bytes(raw[p..p + 4].try_into()?) as usize;
        p += 4;
        let mut files = HashMap::with_capacity(fcount);
        for _ in 0..fcount {
            let klen = u16::from_le_bytes(raw[p..p + 2].try_into()?) as usize;
            p += 2;
            let key = String::from_utf8(raw[p..p + klen].to_vec())?;
            p += klen;
            let dlen = u32::from_le_bytes(raw[p..p + 4].try_into()?) as usize;
            p += 4;
            let data = raw[p..p + dlen].to_vec();
            p += dlen;
            files.insert(key, data);
        }

        Ok(Self { manifest, files })
    }

    pub fn try_load_from_exe(exe_path: & std::path::Path) -> Option<Self> {
        use std::io::{Read, Seek, SeekFrom};
        let mut f = std::fs::File::open(exe_path).ok()?;
        let total = f.metadata().ok()?.len();
        if total < 24 {
            return None;
        }
        f.seek(SeekFrom::End(-24)).ok()?;
        let mut trailer = [0u8; 24];
        f.read_exact(&mut trailer).ok()?;
        if !is_valid_pack_magic(&trailer[16..24]) {
            return None;
        }
        let offset = u64::from_le_bytes(trailer[0..8].try_into().ok()?);
        let len = u64::from_le_bytes(trailer[8..16].try_into().ok()?);
        if offset.saturating_add(len).saturating_add(24) != total {
            return None;
        }
        f.seek(SeekFrom::Start(offset)).ok()?;
        let mut buf = vec![0u8; len as usize];
        f.read_exact(&mut buf).ok()?;
        Self::decode(&buf).ok()
    }

    pub fn write_self_contained_exe(
        &self,
        base_exe_path: &std::path::Path,
        out_exe_path: &std::path::Path,
    ) -> anyhow::Result<()> {
        use anyhow::Context;
        let exe_bytes = std::fs::read(base_exe_path)
            .with_context(|| format!("Nao foi possivel ler o executavel base {:?}", base_exe_path))?;

        // Strip existing OBRGPAK1/BLOXPAK1 overlay if base_exe already had one
        let clean_len =
            if exe_bytes.len() >= 24 && is_valid_pack_magic(&exe_bytes[exe_bytes.len() - 8..]) {
            let off = u64::from_le_bytes(exe_bytes[exe_bytes.len() - 24..exe_bytes.len() - 16].try_into()?) as usize;
            if off <= exe_bytes.len() - 24 {
                off
            } else {
                exe_bytes.len()
            }
        } else {
            exe_bytes.len()
        };

        let packed = self.encode()?;
        let offset = clean_len as u64;
        let len = packed.len() as u64;

        let mut out = Vec::with_capacity(clean_len + packed.len() + 24);
        out.extend_from_slice(&exe_bytes[..clean_len]);
        out.extend_from_slice(&packed);
        out.extend_from_slice(&offset.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(PACK_MAGIC);

        if let Some(parent) = out_exe_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(out_exe_path, out)
            .with_context(|| format!("Nao foi possivel gravar {:?}", out_exe_path))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(out_exe_path, std::fs::Permissions::from_mode(0o755));
        }
        Ok(())
    }

    /// Writes a standalone `bloxorz.obrg` pack file (same `OBRGPAK1` format, offset 0).
    /// Used on macOS inside `Bloxorz.app/Contents/Resources/bloxorz.obrg` so the Mach-O
    /// executable binary and its code signature remain untouched.
    pub fn write_pack_file(&self, out_pack_path: &std::path::Path) -> anyhow::Result<()> {
        use anyhow::Context;
        let packed = self.encode()?;
        let offset = 0u64;
        let len = packed.len() as u64;

        let mut out = Vec::with_capacity(packed.len() + 24);
        out.extend_from_slice(&packed);
        out.extend_from_slice(&offset.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(PACK_MAGIC);

        if let Some(parent) = out_pack_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(out_pack_path, out)
            .with_context(|| format!("Nao foi possivel gravar {:?}", out_pack_path))?;
        Ok(())
    }

    pub fn load_from_dir(assets_dir: &std::path::Path) -> anyhow::Result<Self> {
        let json = std::fs::read_to_string(assets_dir.join("manifest.json"))?;
        let manifest: GameManifest = serde_json::from_str(&json)?;
        let mut files = HashMap::new();
        for bd in manifest.bitmaps.values() {
            if let Ok(b) = std::fs::read(assets_dir.join(&bd.file)) {
                files.insert(bd.file.clone(), b);
            }
        }
        for sd in manifest.sounds.values() {
            if let Ok(b) = std::fs::read(assets_dir.join(&sd.file)) {
                files.insert(sd.file.clone(), b);
            }
        }
        Ok(Self { manifest, files })
    }
}
