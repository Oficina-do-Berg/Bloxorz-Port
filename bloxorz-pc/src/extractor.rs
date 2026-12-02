// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use crate::assets::*;
use anyhow::{anyhow, Context, Result};
use flate2::read::ZlibDecoder;
use image::{ImageFormat, RgbaImage};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::Read;
use std::path::Path;
use swf::{
    AudioCompression, ColorTransform, FillStyle, Matrix, PlaceObjectAction, ShapeRecord,
    SoundFormat, Tag,
};

const IMA_STEP_TABLE: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

fn ima_index_adjust(n_bits: u8, magnitude: usize) -> i32 {
    match n_bits {
        2 => [-1, 2][magnitude & 1],
        3 => [-1, -1, 2, 4][magnitude & 3],
        4 => [-1, -1, -1, -1, 2, 4, 6, 8][magnitude & 7],
        5 => [
            -1, -1, -1, -1, -1, -1, -1, -1, 1, 2, 4, 6, 8, 10, 13, 16,
        ][magnitude & 15],
        _ => 0,
    }
}

struct SwfBitReader<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_pos: u8,
}

impl<'a> SwfBitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            byte_pos: 0,
            bit_pos: 0,
        }
    }

    fn read_ub(&mut self, bits: u8) -> Option<u32> {
        let mut val = 0u32;
        for _ in 0..bits {
            if self.byte_pos >= self.data.len() {
                return None;
            }
            let b = (self.data[self.byte_pos] >> (7 - self.bit_pos)) & 1;
            val = (val << 1) | (b as u32);
            self.bit_pos += 1;
            if self.bit_pos == 8 {
                self.bit_pos = 0;
                self.byte_pos += 1;
            }
        }
        Some(val)
    }

    fn read_sb(&mut self, bits: u8) -> Option<i32> {
        let u = self.read_ub(bits)?;
        let sign = 1u32 << (bits - 1);
        if (u & sign) != 0 {
            Some((u as i32) - ((1u32 << bits) as i32))
        } else {
            Some(u as i32)
        }
    }
}

fn decode_swf_adpcm(data: &[u8], is_stereo: bool, num_samples: u32) -> Vec<i16> {
    let mut br = SwfBitReader::new(data);
    let Some(code_size) = br.read_ub(2) else {
        return Vec::new();
    };
    let n_bits = (code_size as u8) + 2;
    let channels = if is_stereo { 2usize } else { 1usize };
    let sign_mask = 1u32 << (n_bits - 1);
    let mag_mask = sign_mask - 1;

    let mut out = Vec::with_capacity((num_samples as usize) * channels);
    let mut samples_decoded = 0u32;

    while samples_decoded < num_samples {
        let mut predictor = [0i32; 2];
        let mut index = [0i32; 2];

        let mut ok = true;
        for ch in 0..channels {
            let Some(p) = br.read_sb(16) else {
                ok = false;
                break;
            };
            let Some(idx) = br.read_ub(6) else {
                ok = false;
                break;
            };
            predictor[ch] = p;
            index[ch] = (idx as i32).clamp(0, 88);
            out.push(predictor[ch] as i16);
        }
        if !ok {
            break;
        }
        samples_decoded += 1;

        for _ in 0..4095 {
            if samples_decoded >= num_samples {
                break;
            }
            let mut ch_ok = true;
            for ch in 0..channels {
                let Some(delta) = br.read_ub(n_bits) else {
                    ch_ok = false;
                    break;
                };
                let step = IMA_STEP_TABLE[index[ch] as usize];
                let mag = delta & mag_mask;
                let mut vpdiff = step >> (n_bits - 1);
                for bit in 0..(n_bits - 1) {
                    if (mag & (1 << (n_bits - 2 - bit))) != 0 {
                        vpdiff += step >> bit;
                    }
                }
                if (delta & sign_mask) != 0 {
                    predictor[ch] -= vpdiff;
                } else {
                    predictor[ch] += vpdiff;
                }
                predictor[ch] = predictor[ch].clamp(-32768, 32767);
                index[ch] = (index[ch] + ima_index_adjust(n_bits, mag as usize)).clamp(0, 88);
                out.push(predictor[ch] as i16);
            }
            if !ch_ok {
                return out;
            }
            samples_decoded += 1;
        }
    }

    out
}

fn encode_wav(samples: &[i16], sample_rate: u32, is_stereo: bool) -> Vec<u8> {
    let channels: u16 = if is_stereo { 2 } else { 1 };
    let data_bytes = (samples.len() * 2) as u32;
    let byte_rate = sample_rate * (channels as u32) * 2;
    let block_align = channels * 2;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&channels.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&block_align.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    buf
}

fn encode_png(img: &RgbaImage) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut buf), ImageFormat::Png)?;
    Ok(buf)
}

fn clean_swf_jpeg(data: &[u8]) -> Vec<u8> {
    // SWF files sometimes have an erroneous 0xFF 0xD9 0xFF 0xD8 header before SOI
    let mut slice = data;
    if slice.len() >= 4 && slice[0] == 0xFF && slice[1] == 0xD9 && slice[2] == 0xFF && slice[3] == 0xD8
    {
        slice = &slice[4..];
    }
    // Also remove any stray embedded FF D9 FF D8 inside the stream
    let mut out = Vec::with_capacity(slice.len());
    let mut i = 0;
    while i < slice.len() {
        if i + 3 < slice.len()
            && slice[i] == 0xFF
            && slice[i + 1] == 0xD9
            && slice[i + 2] == 0xFF
            && slice[i + 3] == 0xD8
        {
            i += 4;
            continue;
        }
        out.push(slice[i]);
        i += 1;
    }
    out
}

fn merge_jpeg_tables(tables: &[u8], image_data: &[u8]) -> Vec<u8> {
    let t = clean_swf_jpeg(tables);
    let img = clean_swf_jpeg(image_data);
    // Strip trailing FF D9 from tables, strip leading FF D8 from image_data
    let t_end = if t.len() >= 2 && t[t.len() - 2] == 0xFF && t[t.len() - 1] == 0xD9 {
        t.len() - 2
    } else {
        t.len()
    };
    let img_start = if img.len() >= 2 && img[0] == 0xFF && img[1] == 0xD8 {
        2
    } else {
        0
    };
    let mut merged = Vec::with_capacity(t_end + img.len());
    merged.extend_from_slice(&t[..t_end]);
    merged.extend_from_slice(&img[img_start..]);
    merged
}

fn conv_matrix(m: &Matrix) -> Matrix2D {
    Matrix2D {
        a: m.a.to_f32(),
        b: m.b.to_f32(),
        c: m.c.to_f32(),
        d: m.d.to_f32(),
        tx: m.tx.to_pixels() as f32,
        ty: m.ty.to_pixels() as f32,
    }
}

fn conv_cxform(c: &ColorTransform) -> ColorXform {
    ColorXform {
        rm: c.r_multiply.to_f32(),
        gm: c.g_multiply.to_f32(),
        bm: c.b_multiply.to_f32(),
        am: c.a_multiply.to_f32(),
        ra: c.r_add as f32 / 255.0,
        ga: c.g_add as f32 / 255.0,
        ba: c.b_add as f32 / 255.0,
        aa: c.a_add as f32 / 255.0,
    }
}

fn conv_rect(r: &swf::Rectangle<swf::Twips>) -> Rect {
    Rect {
        x_min: r.x_min.to_pixels() as f32,
        x_max: r.x_max.to_pixels() as f32,
        y_min: r.y_min.to_pixels() as f32,
        y_max: r.y_max.to_pixels() as f32,
    }
}

fn unpremultiply_rgba(r: u8, g: u8, b: u8, a: u8) -> [u8; 4] {
    if a == 0 {
        [0, 0, 0, 0]
    } else if a == 255 {
        [r, g, b, 255]
    } else {
        let af = a as f32 / 255.0;
        [
            ((r as f32 / af).round().clamp(0.0, 255.0)) as u8,
            ((g as f32 / af).round().clamp(0.0, 255.0)) as u8,
            ((b as f32 / af).round().clamp(0.0, 255.0)) as u8,
            a,
        ]
    }
}

fn decode_lossless(tag: &swf::DefineBitsLossless) -> Result<RgbaImage> {
    let mut decoder = ZlibDecoder::new(tag.data.as_ref());
    let mut raw = Vec::new();
    decoder
        .read_to_end(&mut raw)
        .with_context(|| format!("zlib decode failed for lossless bitmap {}", tag.id))?;

    let w = tag.width as u32;
    let h = tag.height as u32;
    let is_v2 = tag.version == 2;
    let mut img = RgbaImage::new(w, h);

    match tag.format {
        swf::BitmapFormat::ColorMap8 { num_colors } => {
            let palette_entries = (num_colors as usize) + 1;
            let entry_size = if is_v2 { 4 } else { 3 };
            let pal_bytes = palette_entries * entry_size;
            let stride = ((w as usize) + 3) & !3;
            for y in 0..h {
                for x in 0..w {
                    let idx_pos = pal_bytes + (y as usize) * stride + (x as usize);
                    let pidx = *raw.get(idx_pos).unwrap_or(&0) as usize;
                    let poff = pidx * entry_size;
                    let px = if poff + entry_size <= raw.len() {
                        if is_v2 {
                            unpremultiply_rgba(
                                raw[poff],
                                raw[poff + 1],
                                raw[poff + 2],
                                raw[poff + 3],
                            )
                        } else {
                            [raw[poff], raw[poff + 1], raw[poff + 2], 255]
                        }
                    } else {
                        [0, 0, 0, 0]
                    };
                    img.put_pixel(x, y, image::Rgba(px));
                }
            }
        }
        swf::BitmapFormat::Rgb15 => {
            let stride = (((w as usize) * 2) + 3) & !3;
            for y in 0..h {
                for x in 0..w {
                    let off = (y as usize) * stride + (x as usize) * 2;
                    let val = if off + 2 <= raw.len() {
                        u16::from_be_bytes([raw[off], raw[off + 1]])
                    } else {
                        0
                    };
                    let r = (((val >> 10) & 0x1F) * 255 / 31) as u8;
                    let g = (((val >> 5) & 0x1F) * 255 / 31) as u8;
                    let b = ((val & 0x1F) * 255 / 31) as u8;
                    img.put_pixel(x, y, image::Rgba([r, g, b, 255]));
                }
            }
        }
        swf::BitmapFormat::Rgb32 => {
            for y in 0..h {
                for x in 0..w {
                    let off = ((y * w + x) as usize) * 4;
                    let px = if off + 4 <= raw.len() {
                        if is_v2 {
                            unpremultiply_rgba(
                                raw[off + 1],
                                raw[off + 2],
                                raw[off + 3],
                                raw[off],
                            )
                        } else {
                            [raw[off + 1], raw[off + 2], raw[off + 3], 255]
                        }
                    } else {
                        [0, 0, 0, 0]
                    };
                    img.put_pixel(x, y, image::Rgba(px));
                }
            }
        }
    }

    Ok(img)
}

fn sample_gradient(records: &[swf::GradientRecord], t: f32) -> [u8; 4] {
    if records.is_empty() {
        return [0, 0, 0, 255];
    }
    let ratio = (t.clamp(0.0, 1.0) * 255.0).clamp(0.0, 255.0);
    if ratio <= records[0].ratio as f32 {
        let c = &records[0].color;
        return [c.r, c.g, c.b, c.a];
    }
    for w in records.windows(2) {
        let r0 = w[0].ratio as f32;
        let r1 = w[1].ratio as f32;
        if ratio <= r1 {
            let u = if (r1 - r0).abs() < 1e-4 {
                0.0
            } else {
                (ratio - r0) / (r1 - r0)
            };
            let c0 = &w[0].color;
            let c1 = &w[1].color;
            return [
                (c0.r as f32 + (c1.r as f32 - c0.r as f32) * u).round() as u8,
                (c0.g as f32 + (c1.g as f32 - c0.g as f32) * u).round() as u8,
                (c0.b as f32 + (c1.b as f32 - c0.b as f32) * u).round() as u8,
                (c0.a as f32 + (c1.a as f32 - c0.a as f32) * u).round() as u8,
            ];
        }
    }
    let c = &records.last().unwrap().color;
    [c.r, c.g, c.b, c.a]
}

fn rasterize_gradient_shape(
    shape_id: u16,
    bounds: Rect,
    fill: &FillStyle,
    files: &mut HashMap<String, Vec<u8>>,
    bitmaps: &mut HashMap<u16, BitmapDef>,
) -> Option<ShapePart> {
    let (grad, is_radial) = match fill {
        FillStyle::LinearGradient(g) => (g, false),
        FillStyle::RadialGradient(g) => (g, true),
        _ => return None,
    };
    let w = bounds.width().ceil().max(1.0) as u32;
    let h = bounds.height().ceil().max(1.0) as u32;
    // Gradient space in SWF is [-16384, 16384] twips ([-819.2, 819.2] px) mapped by grad.matrix
    let mut gm = conv_matrix(&grad.matrix);
    // In SWF gradient matrix, the canonical gradient square is [-16384, 16384] twips -> scale by 16384/20 = 819.2 px
    // Wait: swf::Matrix translates in twips and scales unit-square [-16384..16384] twips!
    // So in pixel coords, a point (px, py) maps into normalized gradient space (-1..1) via:
    // inv(gm_in_px) * (px, py) / 819.2
    gm.a *= 819.2;
    gm.b *= 819.2;
    gm.c *= 819.2;
    gm.d *= 819.2;
    let inv = gm.invert().unwrap_or_default();

    let mut img = RgbaImage::new(w, h);
    for py in 0..h {
        let sy = bounds.y_min + py as f32 + 0.5;
        for px in 0..w {
            let sx = bounds.x_min + px as f32 + 0.5;
            let (gx, gy) = inv.transform_point(sx, sy);
            let t = if is_radial {
                (gx * gx + gy * gy).sqrt()
            } else {
                (gx + 1.0) * 0.5
            };
            let rgba = sample_gradient(&grad.records, t);
            img.put_pixel(px, py, image::Rgba(rgba));
        }
    }

    // Synthetic bitmap id in upper range (50000 + shape_id)
    let bid = 50000u16.saturating_add(shape_id);
    let rel = format!("bitmaps/grad_{}.png", shape_id);
    if let Ok(png_bytes) = encode_png(&img) {
        files.insert(rel.clone(), png_bytes);
        bitmaps.insert(
            bid,
            BitmapDef {
                id: bid,
                width: w,
                height: h,
                file: rel,
            },
        );
        return Some(ShapePart::BitmapFill {
            bitmap_id: bid,
            bounds,
            matrix: Matrix2D::translate(bounds.x_min, bounds.y_min),
            smoothed: true,
        });
    }
    None
}

fn extract_shape(
    shape: &swf::Shape,
    files: &mut HashMap<String, Vec<u8>>,
    bitmaps: &mut HashMap<u16, BitmapDef>,
) -> ShapeDef {
    let bounds = conv_rect(&shape.shape_bounds);
    let mut parts = Vec::new();

    // Check if there are bitmap fill styles (almost all 503 shapes in Bloxorz!)
    let mut fill_styles = shape.styles.fill_styles.clone();
    let mut line_styles = shape.styles.line_styles.clone();

    // Track current drawing state to extract solid polygons and bitmap fills cleanly
    let mut cur_x = 0.0f32;
    let mut cur_y = 0.0f32;
    let mut cur_fill0: usize = 0;
    let mut cur_fill1: usize = 0;
    let mut cur_line: usize = 0;

    // Collect directed edges per solid fill style index (1-based)
    let mut fill_edges: HashMap<usize, Vec<([f32; 2], [f32; 2])>> = HashMap::new();
    let mut bitmap_fills_used: HashMap<usize, Rect> = HashMap::new();
    let mut stroke_segments: HashMap<usize, Vec<([f32; 2], [f32; 2])>> = HashMap::new();

    let flush_styles = |fill_styles: &[FillStyle],
                        line_styles: &[swf::LineStyle],
                        fill_edges: &mut HashMap<usize, Vec<([f32; 2], [f32; 2])>>,
                        bitmap_fills_used: &mut HashMap<usize, Rect>,
                        stroke_segments: &mut HashMap<usize, Vec<([f32; 2], [f32; 2])>>,
                        parts: &mut Vec<ShapePart>| {
        // Emit bitmap fills
        for (&idx, &rect) in bitmap_fills_used.iter() {
            if let Some(FillStyle::Bitmap {
                id,
                matrix,
                is_smoothed,
                ..
            }) = fill_styles.get(idx.saturating_sub(1))
            {
                let mut m = conv_matrix(matrix);
                // SWF bitmap fill matrices are in twips -> pixels (scale by 1/20)
                m.a /= 20.0;
                m.b /= 20.0;
                m.c /= 20.0;
                m.d /= 20.0;
                parts.push(ShapePart::BitmapFill {
                    bitmap_id: *id,
                    bounds: rect,
                    matrix: m,
                    smoothed: *is_smoothed,
                });
            }
        }
        bitmap_fills_used.clear();

        // Emit solid polygons by stitching directed edges
        for (&idx, edges) in fill_edges.iter() {
            if let Some(FillStyle::Color(c)) = fill_styles.get(idx.saturating_sub(1)) {
                for loop_pts in stitch_edges(edges) {
                    if loop_pts.len() >= 3 {
                        parts.push(ShapePart::SolidPoly {
                            color: [c.r, c.g, c.b, c.a],
                            vertices: loop_pts,
                        });
                    }
                }
            }
        }
        fill_edges.clear();

        // Emit stroke lines
        for (&idx, segs) in stroke_segments.iter() {
            if let Some(ls) = line_styles.get(idx.saturating_sub(1)) {
                let color = match ls.fill_style() {
                    FillStyle::Color(c) => [c.r, c.g, c.b, c.a],
                    _ => [255, 255, 255, 255],
                };
                let width = (ls.width().to_pixels() as f32).max(1.0);
                for (a, b) in segs {
                    parts.push(ShapePart::StrokeLine {
                        color,
                        width,
                        points: vec![*a, *b],
                    });
                }
            }
        }
        stroke_segments.clear();
    };

    let record_edge = |p0: [f32; 2],
                           p1: [f32; 2],
                           f0: usize,
                           f1: usize,
                           ln: usize,
                           fill_styles: &[FillStyle],
                           fill_edges: &mut HashMap<usize, Vec<([f32; 2], [f32; 2])>>,
                           bitmap_fills_used: &mut HashMap<usize, Rect>,
                           stroke_segments: &mut HashMap<usize, Vec<([f32; 2], [f32; 2])>>| {
        for (fi, rev) in [(f0, false), (f1, true)] {
            if fi == 0 {
                continue;
            }
            match fill_styles.get(fi - 1) {
                Some(FillStyle::Bitmap { .. }) => {
                    let r = Rect {
                        x_min: p0[0].min(p1[0]),
                        x_max: p0[0].max(p1[0]),
                        y_min: p0[1].min(p1[1]),
                        y_max: p0[1].max(p1[1]),
                    };
                    bitmap_fills_used
                        .entry(fi)
                        .and_modify(|e| *e = e.union(&r))
                        .or_insert(r);
                }
                Some(FillStyle::Color(_)) => {
                    let edge = if rev { (p1, p0) } else { (p0, p1) };
                    fill_edges.entry(fi).or_default().push(edge);
                }
                _ => {}
            }
        }
        if ln > 0 {
            stroke_segments.entry(ln).or_default().push((p0, p1));
        }
    };

    for rec in &shape.shape {
        match rec {
            ShapeRecord::StyleChange(sc) => {
                if let Some(new_styles) = &sc.new_styles {
                    flush_styles(
                        &fill_styles,
                        &line_styles,
                        &mut fill_edges,
                        &mut bitmap_fills_used,
                        &mut stroke_segments,
                        &mut parts,
                    );
                    fill_styles = new_styles.fill_styles.clone();
                    line_styles = new_styles.line_styles.clone();
                    cur_fill0 = 0;
                    cur_fill1 = 0;
                    cur_line = 0;
                }
                if let Some(m) = &sc.move_to {
                    cur_x = m.x.to_pixels() as f32;
                    cur_y = m.y.to_pixels() as f32;
                }
                if let Some(f0) = sc.fill_style_0 {
                    cur_fill0 = f0 as usize;
                }
                if let Some(f1) = sc.fill_style_1 {
                    cur_fill1 = f1 as usize;
                }
                if let Some(ln) = sc.line_style {
                    cur_line = ln as usize;
                }
            }
            ShapeRecord::StraightEdge { delta } => {
                let nx = cur_x + delta.dx.to_pixels() as f32;
                let ny = cur_y + delta.dy.to_pixels() as f32;
                record_edge(
                    [cur_x, cur_y],
                    [nx, ny],
                    cur_fill0,
                    cur_fill1,
                    cur_line,
                    &fill_styles,
                    &mut fill_edges,
                    &mut bitmap_fills_used,
                    &mut stroke_segments,
                );
                cur_x = nx;
                cur_y = ny;
            }
            ShapeRecord::CurvedEdge {
                control_delta,
                anchor_delta,
            } => {
                let cx = cur_x + control_delta.dx.to_pixels() as f32;
                let cy = cur_y + control_delta.dy.to_pixels() as f32;
                let ax = cx + anchor_delta.dx.to_pixels() as f32;
                let ay = cy + anchor_delta.dy.to_pixels() as f32;
                // Subdivide quadratic Bezier into 6 segments
                let steps = 6;
                let mut prev = [cur_x, cur_y];
                for s in 1..=steps {
                    let t = s as f32 / steps as f32;
                    let mt = 1.0 - t;
                    let px = mt * mt * cur_x + 2.0 * mt * t * cx + t * t * ax;
                    let py = mt * mt * cur_y + 2.0 * mt * t * cy + t * t * ay;
                    record_edge(
                        prev,
                        [px, py],
                        cur_fill0,
                        cur_fill1,
                        cur_line,
                        &fill_styles,
                        &mut fill_edges,
                        &mut bitmap_fills_used,
                        &mut stroke_segments,
                    );
                    prev = [px, py];
                }
                cur_x = ax;
                cur_y = ay;
            }
        }
    }

    flush_styles(
        &fill_styles,
        &line_styles,
        &mut fill_edges,
        &mut bitmap_fills_used,
        &mut stroke_segments,
        &mut parts,
    );

    if parts.is_empty() {
        for fill in &shape.styles.fill_styles {
            if let Some(p) = rasterize_gradient_shape(shape.id, bounds, fill, files, bitmaps) {
                parts.push(p);
                break;
            }
        }
    }

    ShapeDef {
        id: shape.id,
        bounds,
        parts,
    }
}

fn pts_close(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.25 && (a[1] - b[1]).abs() < 0.25
}

fn stitch_edges(edges: &[([f32; 2], [f32; 2])]) -> Vec<Vec<[f32; 2]>> {
    let mut used = vec![false; edges.len()];
    let mut loops = Vec::new();
    for i in 0..edges.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let start = edges[i].0;
        let mut cur = edges[i].1;
        let mut pts = vec![start];
        while !pts_close(cur, start) {
            pts.push(cur);
            let mut found = None;
            for j in 0..edges.len() {
                if !used[j] && pts_close(edges[j].0, cur) {
                    found = Some(j);
                    break;
                }
            }
            if let Some(j) = found {
                used[j] = true;
                cur = edges[j].1;
            } else {
                break;
            }
        }
        if pts.len() >= 3 {
            loops.push(pts);
        }
    }
    loops
}

fn extract_sound_event(id: u16, info: &swf::SoundInfo) -> SoundEvent {
    let volume = if let Some(env) = &info.envelope {
        if let Some(first) = env.first() {
            ((first.left_volume as f32 + first.right_volume as f32) * 0.5 / 32768.0)
                .clamp(0.0, 1.0)
        } else {
            1.0
        }
    } else {
        1.0
    };
    SoundEvent {
        sound_id: id,
        volume,
        loops: info.num_loops,
        stop: info.event == swf::SoundEvent::Stop,
    }
}

fn extract_blur(filters: &Option<Vec<swf::Filter>>) -> Option<(f32, f32)> {
    let list = filters.as_ref()?;
    let mut bx = 0.0f32;
    let mut by = 0.0f32;
    for f in list {
        if let swf::Filter::BlurFilter(bf) = f {
            bx = bx.max(bf.blur_x.to_f32().max(0.0));
            by = by.max(bf.blur_y.to_f32().max(0.0));
        }
    }
    Some((bx, by))
}

fn extract_sprite(sprite: &swf::Sprite) -> SpriteDef {
    let mut display: BTreeMap<u16, PlacedChild> = BTreeMap::new();
    let mut frames = Vec::with_capacity(sprite.num_frames as usize);
    let mut labels = HashMap::new();
    let mut frame_sounds = Vec::new();
    let mut current_frame: u16 = 1;

    for tag in &sprite.tags {
        match tag {
            Tag::FrameLabel(fl) => {
                let lbl = fl.label.to_str_lossy(swf::UTF_8).into_owned();
                labels.insert(lbl, current_frame);
            }
            Tag::PlaceObject(po) => {
                let depth = po.depth;
                let blur = extract_blur(&po.filters);
                match po.action {
                    PlaceObjectAction::Place(cid) => {
                        let (blur_x, blur_y) = blur.unwrap_or((0.0, 0.0));
                        display.insert(
                            depth,
                            PlacedChild {
                                depth,
                                char_id: cid,
                                name: po.name.map(|n| n.to_str_lossy(swf::UTF_8).into_owned()),
                                matrix: po.matrix.as_ref().map(conv_matrix).unwrap_or_default(),
                                cxform: po
                                    .color_transform
                                    .as_ref()
                                    .map(conv_cxform)
                                    .unwrap_or_default(),
                                clip_depth: po.clip_depth,
                                blur_x,
                                blur_y,
                            },
                        );
                    }
                    PlaceObjectAction::Modify => {
                        if let Some(entry) = display.get_mut(&depth) {
                            if let Some(m) = &po.matrix {
                                entry.matrix = conv_matrix(m);
                            }
                            if let Some(c) = &po.color_transform {
                                entry.cxform = conv_cxform(c);
                            }
                            if let Some(n) = po.name {
                                entry.name = Some(n.to_str_lossy(swf::UTF_8).into_owned());
                            }
                            if let Some(cd) = po.clip_depth {
                                entry.clip_depth = Some(cd);
                            }
                            if let Some((bx, by)) = blur {
                                entry.blur_x = bx;
                                entry.blur_y = by;
                            }
                        }
                    }
                    PlaceObjectAction::Replace(cid) => {
                        let prev = display.get(&depth).cloned();
                        let (blur_x, blur_y) = blur
                            .or_else(|| prev.as_ref().map(|p| (p.blur_x, p.blur_y)))
                            .unwrap_or((0.0, 0.0));
                        display.insert(
                            depth,
                            PlacedChild {
                                depth,
                                char_id: cid,
                                name: po
                                    .name
                                    .map(|n| n.to_str_lossy(swf::UTF_8).into_owned())
                                    .or_else(|| prev.as_ref().and_then(|p| p.name.clone())),
                                matrix: po
                                    .matrix
                                    .as_ref()
                                    .map(conv_matrix)
                                    .or_else(|| prev.as_ref().map(|p| p.matrix))
                                    .unwrap_or_default(),
                                cxform: po
                                    .color_transform
                                    .as_ref()
                                    .map(conv_cxform)
                                    .or_else(|| prev.as_ref().map(|p| p.cxform))
                                    .unwrap_or_default(),
                                clip_depth: po
                                    .clip_depth
                                    .or_else(|| prev.as_ref().and_then(|p| p.clip_depth)),
                                blur_x,
                                blur_y,
                            },
                        );
                    }
                }
            }
            Tag::RemoveObject(ro) => {
                display.remove(&ro.depth);
            }
            Tag::StartSound(ss) => {
                frame_sounds.push(extract_sound_event(ss.id, &ss.sound_info));
            }
            Tag::ShowFrame => {
                frames.push(SpriteFrame {
                    children: display.values().cloned().collect(),
                    sounds: std::mem::take(&mut frame_sounds),
                });
                current_frame += 1;
            }
            _ => {}
        }
    }

    SpriteDef {
        id: sprite.id,
        num_frames: sprite.num_frames,
        labels,
        frames,
    }
}

fn transform_rect(r: &Rect, m: &Matrix2D) -> Rect {
    let pts = [
        m.transform_point(r.x_min, r.y_min),
        m.transform_point(r.x_max, r.y_min),
        m.transform_point(r.x_max, r.y_max),
        m.transform_point(r.x_min, r.y_max),
    ];
    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    for (x, y) in pts {
        x_min = x_min.min(x);
        x_max = x_max.max(x);
        y_min = y_min.min(y);
        y_max = y_max.max(y);
    }
    Rect {
        x_min,
        x_max,
        y_min,
        y_max,
    }
}

fn char_bounds(
    cid: u16,
    shapes: &HashMap<u16, ShapeDef>,
    sprites: &HashMap<u16, SpriteDef>,
    texts: &HashMap<u16, TextDef>,
) -> Option<Rect> {
    if let Some(s) = shapes.get(&cid) {
        return Some(s.bounds);
    }
    if let Some(t) = texts.get(&cid) {
        return Some(t.bounds);
    }
    if let Some(sp) = sprites.get(&cid) {
        if let Some(f0) = sp.frames.first() {
            let mut acc: Option<Rect> = None;
            for ch in &f0.children {
                if let Some(cb) = char_bounds(ch.char_id, shapes, sprites, texts) {
                    let tr = transform_rect(&cb, &ch.matrix);
                    acc = Some(match acc {
                        Some(a) => a.union(&tr),
                        None => tr,
                    });
                }
            }
            return acc;
        }
    }
    None
}

// =========================================================================
// Mini AVM1 Evaluator strictly for extracting Frame 15's level definitions
// =========================================================================

fn read_cstr(buf: &[u8], pos: &mut usize) -> String {
    let start = *pos;
    while *pos < buf.len() && buf[*pos] != 0 {
        *pos += 1;
    }
    let s = String::from_utf8_lossy(&buf[start..*pos]).into_owned();
    if *pos < buf.len() {
        *pos += 1;
    }
    s
}

fn parse_frame15_levels(bytecode: &[u8]) -> Result<Vec<LevelData>> {
    #[allow(dead_code)]
    #[derive(Debug, Clone)]
    enum Val {
        Str(String),
        Num(f64),
        Bool(bool),
        VarRef(String),
        Arr(Vec<Val>),
        Obj(HashMap<String, Val>),
        Undef,
    }

    impl Val {
        fn as_str(&self) -> String {
            match self {
                Val::Str(s) => s.clone(),
                Val::Num(n) => format!("{}", n),
                _ => String::new(),
            }
        }
        fn as_i32(&self) -> i32 {
            match self {
                Val::Num(n) => *n as i32,
                Val::Str(s) => s.parse().unwrap_or(0),
                _ => 0,
            }
        }
    }

    let mut vars: HashMap<String, Val> = HashMap::new();
    let mut stack: Vec<Val> = Vec::new();
    let mut pool: Vec<String> = Vec::new();

    let mut p = 0usize;
    while p < bytecode.len() {
        let op = bytecode[p];
        p += 1;
        if op == 0 {
            break;
        }
        let payload = if op >= 0x80 {
            let len = u16::from_le_bytes([bytecode[p], bytecode[p + 1]]) as usize;
            p += 2;
            let sl = &bytecode[p..p + len];
            p += len;
            sl
        } else {
            &[]
        };

        match op {
            0x88 => {
                let count = u16::from_le_bytes([payload[0], payload[1]]) as usize;
                pool.clear();
                let mut cp = 2;
                for _ in 0..count {
                    pool.push(read_cstr(payload, &mut cp));
                }
            }
            0x96 => {
                let mut cp = 0;
                while cp < payload.len() {
                    let t = payload[cp];
                    cp += 1;
                    match t {
                        0 => stack.push(Val::Str(read_cstr(payload, &mut cp))),
                        1 => {
                            let v = f32::from_le_bytes(payload[cp..cp + 4].try_into().unwrap());
                            cp += 4;
                            stack.push(Val::Num(v as f64));
                        }
                        2 | 3 => stack.push(Val::Undef),
                        5 => {
                            let b = payload[cp] != 0;
                            cp += 1;
                            stack.push(Val::Bool(b));
                        }
                        6 => {
                            let b = &payload[cp..cp + 8];
                            cp += 8;
                            let bytes = [b[4], b[5], b[6], b[7], b[0], b[1], b[2], b[3]];
                            stack.push(Val::Num(f64::from_le_bytes(bytes)));
                        }
                        7 => {
                            let v = i32::from_le_bytes(payload[cp..cp + 4].try_into().unwrap());
                            cp += 4;
                            stack.push(Val::Num(v as f64));
                        }
                        8 => {
                            let idx = payload[cp] as usize;
                            cp += 1;
                            stack.push(Val::Str(pool.get(idx).cloned().unwrap_or_default()));
                        }
                        9 => {
                            let idx =
                                u16::from_le_bytes([payload[cp], payload[cp + 1]]) as usize;
                            cp += 2;
                            stack.push(Val::Str(pool.get(idx).cloned().unwrap_or_default()));
                        }
                        _ => break,
                    }
                }
            }
            0x1C => {
                let name = stack.pop().unwrap_or(Val::Undef).as_str();
                stack.push(Val::VarRef(name));
            }
            0x1D => {
                let val = stack.pop().unwrap_or(Val::Undef);
                let name = stack.pop().unwrap_or(Val::Undef).as_str();
                vars.insert(name, val);
            }
            0x42 => {
                let count = stack.pop().unwrap_or(Val::Num(0.0)).as_i32().max(0) as usize;
                let mut arr = Vec::with_capacity(count);
                for _ in 0..count {
                    arr.push(stack.pop().unwrap_or(Val::Undef));
                }
                stack.push(Val::Arr(arr));
            }
            0x43 => {
                let count = stack.pop().unwrap_or(Val::Num(0.0)).as_i32().max(0) as usize;
                let mut obj = HashMap::new();
                for _ in 0..count {
                    let val = stack.pop().unwrap_or(Val::Undef);
                    let key = stack.pop().unwrap_or(Val::Undef).as_str();
                    obj.insert(key, val);
                }
                stack.push(Val::Obj(obj));
            }
            0x52 => {
                let method = stack.pop().unwrap_or(Val::Undef).as_str();
                let target = stack.pop().unwrap_or(Val::Undef);
                let argc = stack.pop().unwrap_or(Val::Num(0.0)).as_i32().max(0) as usize;
                let mut args = Vec::with_capacity(argc);
                for _ in 0..argc {
                    args.push(stack.pop().unwrap_or(Val::Undef));
                }
                if method == "push" {
                    if let Val::VarRef(vname) = target {
                        if let Some(Val::Arr(arr)) = vars.get_mut(&vname) {
                            for a in args {
                                arr.push(a);
                            }
                        }
                    }
                }
                stack.push(Val::Undef);
            }
            0x17 => {
                stack.pop();
            }
            _ => {}
        }
    }

    let level_refs = match vars.get("levels") {
        Some(Val::Arr(a)) => a.clone(),
        _ => return Err(anyhow!("Could not find 'levels' array in Frame 15")),
    };
    let level_codes = match vars.get("levelcodes") {
        Some(Val::Arr(a)) => a.clone(),
        _ => return Err(anyhow!("Could not find 'levelcodes' array in Frame 15")),
    };

    let mut out = Vec::new();
    // Index 0 in levels/levelcodes is '' (unused); stages are 1..=33!
    for idx in 1..level_refs.len() {
        let lvl_name = match &level_refs[idx] {
            Val::VarRef(n) => n.clone(),
            Val::Str(s) => s.clone(),
            _ => continue,
        };
        let passcode = level_codes
            .get(idx)
            .map(|v| v.as_str())
            .unwrap_or_else(|| "000000".to_string());
        let Some(Val::Arr(items)) = vars.get(&lvl_name) else {
            return Err(anyhow!("Missing level array '{}'", lvl_name));
        };
        if items.len() < 11 {
            return Err(anyhow!("Level '{}' has too few entries ({})", lvl_name, items.len()));
        }
        let mut grid = Vec::with_capacity(10);
        for row in 0..10 {
            let mut s = items[row].as_str();
            while s.len() < 15 {
                s.push(' ');
            }
            grid.push(s);
        }
        let (start_x, start_y) = match &items[10] {
            Val::Arr(pos) if pos.len() >= 2 => (pos[0].as_i32(), pos[1].as_i32()),
            _ => (0, 0),
        };

        let mut switches = HashMap::new();
        if let Some(Val::Obj(sw_obj)) = items.get(11) {
            for (k, v) in sw_obj {
                if let Val::Arr(targets) = v {
                    let mut list = Vec::new();
                    for t in targets {
                        if let Val::Arr(entry) = t {
                            if entry.len() >= 3 {
                                let x = entry[0].as_i32();
                                let y = entry[1].as_i32();
                                let action = match entry[2].as_str().as_str() {
                                    "on" => SwitchAction::On,
                                    "off" => SwitchAction::Off,
                                    _ => SwitchAction::OnOff,
                                };
                                list.push(SwitchTarget { x, y, action });
                            }
                        }
                    }
                    switches.insert(k.clone(), list);
                }
            }
        }

        let mut splits = HashMap::new();
        if let Some(Val::Obj(sp_obj)) = items.get(12) {
            for (k, v) in sp_obj {
                if let Val::Arr(coords) = v {
                    if coords.len() >= 4 {
                        splits.insert(
                            k.clone(),
                            SplitTarget {
                                x1: coords[0].as_i32(),
                                y1: coords[1].as_i32(),
                                x2: coords[2].as_i32(),
                                y2: coords[3].as_i32(),
                            },
                        );
                    }
                }
            }
        }

        out.push(LevelData {
            number: idx,
            name: lvl_name,
            passcode,
            grid,
            start_x,
            start_y,
            switches,
            splits,
        });
    }

    Ok(out)
}

pub fn extract_swf_to_bundle(swf_path: &Path) -> Result<AssetBundle> {
    let swf_bytes = fs::read(swf_path).with_context(|| {
        format!(
            "Nao foi possivel ler o arquivo selecionado ({}). Verifique se ele existe.",
            swf_path.display()
        )
    })?;
    if swf_bytes.len() < 8
        || !matches!(&swf_bytes[0..3], b"FWS" | b"CWS" | b"ZWS")
    {
        return Err(anyhow!(
            "O arquivo selecionado nao e um arquivo Flash (.swf) valido."
        ));
    }
    let swf_size = swf_bytes.len() as u64;

    let swf_buf = swf::decompress_swf(&swf_bytes[..])
        .context("O arquivo .swf parece estar corrompido (falha ao descomprimir).")?;
    let swf_file = swf::parse_swf(&swf_buf)
        .context("Nao foi possivel ler a estrutura interna do .swf.")?;

    let mut files: HashMap<String, Vec<u8>> = HashMap::new();

    let stage_rect = conv_rect(&swf_file.header.stage_size());
    let fps = swf_file.header.frame_rate().to_f32();
    let mut bg_color = [0, 0, 0, 255];

    let mut jpeg_tables: Vec<u8> = Vec::new();
    let mut exports: HashMap<u16, String> = HashMap::new();
    let mut bitmaps: HashMap<u16, BitmapDef> = HashMap::new();
    let mut shapes: HashMap<u16, ShapeDef> = HashMap::new();
    let mut sprites: HashMap<u16, SpriteDef> = HashMap::new();
    let mut raw_buttons: Vec<swf::Button> = Vec::new();
    let mut texts: HashMap<u16, TextDef> = HashMap::new();
    let mut sounds: HashMap<u16, SoundDef> = HashMap::new();
    let mut levels: Vec<LevelData> = Vec::new();

    let mut main_frame: u16 = 1;

    for tag in &swf_file.tags {
        match tag {
            Tag::SetBackgroundColor(c) => {
                bg_color = [c.r, c.g, c.b, 255];
            }
            Tag::JpegTables(jt) => {
                jpeg_tables = jt.to_vec();
            }
            Tag::ExportAssets(exps) => {
                for e in exps {
                    exports.insert(e.id, e.name.to_str_lossy(swf::UTF_8).into_owned());
                }
            }
            Tag::DefineBits { id, jpeg_data } => {
                let merged = merge_jpeg_tables(&jpeg_tables, jpeg_data);
                let img = image::load_from_memory_with_format(&merged, ImageFormat::Jpeg)
                    .with_context(|| format!("DefineBits JPEG decode failed for id {}", id))?
                    .to_rgba8();
                let rel = format!("bitmaps/{}.png", id);
                files.insert(rel.clone(), encode_png(&img)?);
                bitmaps.insert(
                    *id,
                    BitmapDef {
                        id: *id,
                        width: img.width(),
                        height: img.height(),
                        file: rel,
                    },
                );
            }
            Tag::DefineBitsJpeg2 { id, jpeg_data } => {
                let cleaned = clean_swf_jpeg(jpeg_data);
                let img = image::load_from_memory(&cleaned)
                    .with_context(|| format!("DefineBitsJpeg2 decode failed for id {}", id))?
                    .to_rgba8();
                let rel = format!("bitmaps/{}.png", id);
                files.insert(rel.clone(), encode_png(&img)?);
                bitmaps.insert(
                    *id,
                    BitmapDef {
                        id: *id,
                        width: img.width(),
                        height: img.height(),
                        file: rel,
                    },
                );
            }
            Tag::DefineBitsJpeg3(j3) => {
                let cleaned = clean_swf_jpeg(j3.data);
                let mut img = image::load_from_memory(&cleaned)
                    .with_context(|| format!("DefineBitsJpeg3 decode failed for id {}", j3.id))?
                    .to_rgba8();
                if !j3.alpha_data.is_empty() {
                    let mut dec = ZlibDecoder::new(j3.alpha_data);
                    let mut alpha = Vec::new();
                    dec.read_to_end(&mut alpha).with_context(|| {
                        format!("DefineBitsJpeg3 alpha decode failed for id {}", j3.id)
                    })?;
                    let w = img.width();
                    let h = img.height();
                    for y in 0..h {
                        for x in 0..w {
                            let idx = (y * w + x) as usize;
                            if let Some(&a) = alpha.get(idx) {
                                let p = img.get_pixel_mut(x, y);
                                p.0[3] = a;
                            }
                        }
                    }
                }
                let rel = format!("bitmaps/{}.png", j3.id);
                files.insert(rel.clone(), encode_png(&img)?);
                bitmaps.insert(
                    j3.id,
                    BitmapDef {
                        id: j3.id,
                        width: img.width(),
                        height: img.height(),
                        file: rel,
                    },
                );
            }
            Tag::DefineBitsLossless(ll) => {
                let img = decode_lossless(ll)?;
                let rel = format!("bitmaps/{}.png", ll.id);
                files.insert(rel.clone(), encode_png(&img)?);
                bitmaps.insert(
                    ll.id,
                    BitmapDef {
                        id: ll.id,
                        width: img.width(),
                        height: img.height(),
                        file: rel,
                    },
                );
            }
            Tag::DefineShape(shape) => {
                let sd = extract_shape(shape, &mut files, &mut bitmaps);
                shapes.insert(sd.id, sd);
            }
            Tag::DefineSprite(sprite) => {
                let sp = extract_sprite(sprite);
                sprites.insert(sp.id, sp);
            }
            Tag::DefineButton2(btn) => {
                raw_buttons.push((**btn).clone());
            }
            Tag::DefineEditText(et) => {
                let text = et
                    .initial_text()
                    .map(|t| t.to_str_lossy(swf::UTF_8).into_owned())
                    .unwrap_or_default();
                let color = et
                    .color()
                    .map(|c| [c.r, c.g, c.b, c.a])
                    .unwrap_or([255, 255, 255, 255]);
                let font_size = et
                    .height()
                    .map(|h| h.to_pixels() as f32)
                    .unwrap_or(12.0);
                let vn = et.variable_name().to_str_lossy(swf::UTF_8).into_owned();
                let variable_name = if vn.is_empty() { None } else { Some(vn) };
                texts.insert(
                    et.id(),
                    TextDef {
                        id: et.id(),
                        bounds: conv_rect(et.bounds()),
                        text,
                        font_size,
                        color,
                        variable_name,
                    },
                );
            }
            Tag::DefineSound(sound) => {
                let SoundFormat {
                    compression,
                    sample_rate,
                    is_stereo,
                    ..
                } = sound.format;
                let sr = sample_rate as u32;
                let export_name = exports.get(&sound.id).cloned();
                match compression {
                    AudioCompression::Mp3 => {
                        let rel = format!("audio/sound_{}.mp3", sound.id);
                        let mp3_bytes = if sound.data.len() > 2 {
                            &sound.data[2..]
                        } else {
                            &sound.data[..]
                        };
                        files.insert(rel.clone(), mp3_bytes.to_vec());
                        sounds.insert(
                            sound.id,
                            SoundDef {
                                id: sound.id,
                                file: rel,
                                export_name,
                                sample_rate: sr,
                                is_mp3: true,
                            },
                        );
                    }
                    AudioCompression::Adpcm => {
                        let rel = format!("audio/sound_{}.wav", sound.id);
                        let pcm = decode_swf_adpcm(&sound.data, is_stereo, sound.num_samples);
                        files.insert(rel.clone(), encode_wav(&pcm, sr, is_stereo));
                        sounds.insert(
                            sound.id,
                            SoundDef {
                                id: sound.id,
                                file: rel,
                                export_name,
                                sample_rate: sr,
                                is_mp3: false,
                            },
                        );
                    }
                    _ => {}
                }
            }
            Tag::DoAction(actions) => {
                // Scan any frame for the 33-stage Bloxorz level table (original uses Frame 15,
                // while sponsor/preloader SWF variants may shift it by 1–3 frames).
                if levels.is_empty() {
                    if let Ok(found) = parse_frame15_levels(actions) {
                        if found.len() == 33 {
                            levels = found;
                        }
                    }
                }
            }
            Tag::ShowFrame => {
                main_frame += 1;
            }
            _ => {}
        }
    }
    let _ = main_frame;

    if levels.len() != 33 || bitmaps.len() < 100 {
        return Err(anyhow!(
            "Este arquivo .swf nao e o jogo Bloxorz original (encontradas {} fases e {} imagens; esperado: 33 fases do Bloxorz).",
            levels.len(),
            bitmaps.len()
        ));
    }

    // Apply export names that may have appeared after DefineSound
    for (id, name) in &exports {
        if let Some(sd) = sounds.get_mut(id) {
            sd.export_name = Some(name.clone());
        }
    }

    // Resolve buttons now that shapes/sprites/texts are all known
    let mut buttons: HashMap<u16, ButtonDef> = HashMap::new();
    for btn in raw_buttons {
        let mut up = Vec::new();
        let mut over = Vec::new();
        let mut down = Vec::new();
        let mut hit_acc: Option<Rect> = None;
        for rec in &btn.records {
            let entry = ButtonStateEntry {
                char_id: rec.id,
                depth: rec.depth,
                matrix: conv_matrix(&rec.matrix),
                cxform: conv_cxform(&rec.color_transform),
            };
            if rec.states.contains(swf::ButtonState::UP) {
                up.push(entry.clone());
            }
            if rec.states.contains(swf::ButtonState::OVER) {
                over.push(entry.clone());
            }
            if rec.states.contains(swf::ButtonState::DOWN) {
                down.push(entry.clone());
            }
            if rec.states.contains(swf::ButtonState::HIT_TEST) {
                if let Some(cb) = char_bounds(rec.id, &shapes, &sprites, &texts) {
                    let tr = transform_rect(&cb, &entry.matrix);
                    hit_acc = Some(match hit_acc {
                        Some(a) => a.union(&tr),
                        None => tr,
                    });
                }
            }
        }
        up.sort_by_key(|e| e.depth);
        over.sort_by_key(|e| e.depth);
        down.sort_by_key(|e| e.depth);
        buttons.insert(
            btn.id,
            ButtonDef {
                id: btn.id,
                up,
                over,
                down,
                hit_bounds: hit_acc.unwrap_or_default(),
            },
        );
    }

    let main_timeline = extract_sprite(&swf::Sprite {
        id: 0,
        num_frames: swf_file.header.num_frames(),
        tags: swf_file.tags,
    });

    let manifest = GameManifest {
        swf_size,
        stage_width: stage_rect.width(),
        stage_height: stage_rect.height(),
        fps,
        bg_color,
        bitmaps,
        shapes,
        sprites,
        buttons,
        texts,
        sounds,
        main_timeline,
        levels,
    };

    Ok(AssetBundle { manifest, files })
}
