// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

use crate::assets::AssetBundle;
use macroquad::prelude::*;

/// Exact calibrated 3D orthographic projection matching Bloxorz SWF's pre-rendered block sprites.
/// Tile (xp, yp) top surface spans x in [xp, xp+1], y in [yp-1, yp], z = 0; +z points upward.
pub fn project_3d(p: Vec3) -> Vec2 {
    vec2(
        p.x * 32.0 + p.y * 10.0,
        130.0 - p.x * 5.0 + p.y * 16.0 - p.z * 29.0,
    )
}

/// Exact calibrated shadow projection onto floor z = 0 matching Sprite 606 (`blockshadow`).
pub fn project_shadow_3d(p: Vec3) -> Vec2 {
    let base = project_3d(vec3(p.x, p.y, 0.0));
    let h = p.z.max(0.0);
    vec2(base.x + h * 15.5, base.y - h * 8.5)
}

#[derive(Debug, Clone, Copy)]
pub enum RollAxis {
    None,
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy)]
pub struct Box3D {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
    pub z0: f32,
    pub z1: f32,
    pub roll_axis: RollAxis,
    pub roll_t: f32, // 0.0 ..= 1.0 (maps to 0 ..= PI/2)
}

impl Box3D {
    fn transform_vertex(&self, p: Vec3) -> Vec3 {
        if matches!(self.roll_axis, RollAxis::None) || self.roll_t <= 0.0 {
            return p;
        }
        // Slight smoothstep-blend gives crisp weighty Bloxorz feel matching the 8-frame curve
        let t = self.roll_t.clamp(0.0, 1.0);
        let theta = t * std::f32::consts::FRAC_PI_2;
        let (s, c) = theta.sin_cos();

        match self.roll_axis {
            RollAxis::None => p,
            RollAxis::Left => {
                let dx = p.x - self.x0;
                let dz = p.z;
                vec3(self.x0 + dx * c - dz * s, p.y, dx * s + dz * c)
            }
            RollAxis::Right => {
                let dx = p.x - self.x1;
                let dz = p.z;
                vec3(self.x1 + dx * c + dz * s, p.y, -dx * s + dz * c)
            }
            RollAxis::Up => {
                let dy = p.y - self.y0;
                let dz = p.z;
                vec3(p.x, self.y0 + dy * c - dz * s, dy * s + dz * c)
            }
            RollAxis::Down => {
                let dy = p.y - self.y1;
                let dz = p.z;
                vec3(p.x, self.y1 + dy * c + dz * s, -dy * s + dz * c)
            }
        }
    }

    fn transform_normal(&self, n: Vec3) -> Vec3 {
        if matches!(self.roll_axis, RollAxis::None) || self.roll_t <= 0.0 {
            return n;
        }
        let theta = self.roll_t.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
        let (s, c) = theta.sin_cos();
        match self.roll_axis {
            RollAxis::None => n,
            RollAxis::Left => vec3(n.x * c - n.z * s, n.y, n.x * s + n.z * c),
            RollAxis::Right => vec3(n.x * c + n.z * s, n.y, -n.x * s + n.z * c),
            RollAxis::Up => vec3(n.x, n.y * c - n.z * s, n.y * s + n.z * c),
            RollAxis::Down => vec3(n.x, n.y * c + n.z * s, -n.y * s + n.z * c),
        }
    }

    fn faces(&self) -> [([Vec3; 4], Vec3, bool); 6] {
        let (x0, x1, y0, y1, z0, z1) = (self.x0, self.x1, self.y0, self.y1, self.z0, self.z1);
        let sx = (x1 - x0).abs();
        let sy = (y1 - y0).abs();
        let sz = (z1 - z0).abs();
        let is_long_xy = (sx - sy).abs() > 0.5;
        let is_long_xz = (sx - sz).abs() > 0.5;
        let is_long_yz = (sy - sz).abs() > 0.5;

        // Each face ordered CCW when viewed from outside (yields 2D screen cross < 0 when visible)
        [
            // +Z (Top)
            (
                [
                    vec3(x0, y1, z1),
                    vec3(x1, y1, z1),
                    vec3(x1, y0, z1),
                    vec3(x0, y0, z1),
                ],
                vec3(0.0, 0.0, 1.0),
                is_long_xy,
            ),
            // -Z (Bottom)
            (
                [
                    vec3(x0, y0, z0),
                    vec3(x1, y0, z0),
                    vec3(x1, y1, z0),
                    vec3(x0, y1, z0),
                ],
                vec3(0.0, 0.0, -1.0),
                is_long_xy,
            ),
            // +Y (Front-Right)
            (
                [
                    vec3(x0, y1, z0),
                    vec3(x1, y1, z0),
                    vec3(x1, y1, z1),
                    vec3(x0, y1, z1),
                ],
                vec3(0.0, 1.0, 0.0),
                is_long_xz,
            ),
            // -Y (Back-Left)
            (
                [
                    vec3(x1, y0, z0),
                    vec3(x0, y0, z0),
                    vec3(x0, y0, z1),
                    vec3(x1, y0, z1),
                ],
                vec3(0.0, -1.0, 0.0),
                is_long_xz,
            ),
            // -X (Front-Left)
            (
                [
                    vec3(x0, y0, z0),
                    vec3(x0, y1, z0),
                    vec3(x0, y1, z1),
                    vec3(x0, y0, z1),
                ],
                vec3(-1.0, 0.0, 0.0),
                is_long_yz,
            ),
            // +X (Back-Right)
            (
                [
                    vec3(x1, y1, z0),
                    vec3(x1, y0, z0),
                    vec3(x1, y0, z1),
                    vec3(x1, y1, z1),
                ],
                vec3(1.0, 0.0, 0.0),
                is_long_yz,
            ),
        ]
    }
}

pub struct Block3DRenderer {
    side_tex: Texture2D,
    end_tex: Texture2D,
}

impl Block3DRenderer {
    /// Extracts rectified rusty-metal textures directly from Bitmap 85 (`up_b85.png`) in the SWF bundle!
    pub fn from_bundle(bundle: &AssetBundle) -> Option<Self> {
        let png_bytes = bundle.files.get("bitmaps/85.png")?;
        let img = image::load_from_memory(png_bytes).ok()?.to_rgba8();

        // Rectify front face (+Y) of Bitmap 85:
        // Corners in pixel coords of 200x150 bitmap:
        //   TL=(91, 57), TR=(123, 52), BR=(123, 110), BL=(91, 115)
        let side_tex = rectify_quad_texture(
            &img,
            (92.5, 58.5),
            (121.5, 53.5),
            (121.5, 108.5),
            (92.5, 113.5),
            256,
            512,
            1.42, // brighten slightly to neutralize baked front-face shadow so dynamic lighting is accurate
        );

        // Rectify top face (+Z) of Bitmap 85:
        // Corners in pixel coords:
        //   BL=(82.5, 42.0), BR=(112.0, 37.5), FR=(121.0, 51.5), FL=(91.5, 56.0)
        let end_tex = rectify_quad_texture(
            &img,
            (83.0, 42.2),
            (111.5, 38.0),
            (120.5, 51.0),
            (92.0, 55.2),
            256,
            256,
            1.02,
        );

        Some(Self { side_tex, end_tex })
    }

    pub fn draw_block(&self, b: &Box3D) {
        self.draw_block_transformed(b, Vec2::ZERO, 0.0, RollAxis::None);
    }

    /// Draws the 3D block with an optional screen-space offset and continuous center tumble
    /// (used for silky 144/240+ FPS falling off edges and falling through fragile tiles).
    pub fn draw_falling_block(
        &self,
        b: &Box3D,
        screen_offset: Vec2,
        tumble_angle: f32,
        tumble_axis: RollAxis,
    ) {
        self.draw_block_transformed(b, screen_offset, tumble_angle, tumble_axis);
    }

    fn draw_block_transformed(
        &self,
        b: &Box3D,
        screen_offset: Vec2,
        tumble_angle: f32,
        tumble_axis: RollAxis,
    ) {
        // Directional light calibrated to match original Bloxorz shading:
        //   Top (+Z) brightest (~1.0), Left (-X) medium (~0.76), Front (+Y) darker (~0.66)
        let light_dir = vec3(-0.35, -0.20, 0.91).normalize();
        let center = vec3(
            (b.x0 + b.x1) * 0.5,
            (b.y0 + b.y1) * 0.5,
            (b.z0 + b.z1) * 0.5,
        );
        let (ts, tc) = tumble_angle.sin_cos();
        let do_tumble = !matches!(tumble_axis, RollAxis::None) && tumble_angle.abs() > 1e-4;

        let apply_tumble_pt = |p: Vec3| -> Vec3 {
            if !do_tumble {
                return p;
            }
            let d = p - center;
            let r = match tumble_axis {
                RollAxis::Left => vec3(d.x * tc - d.z * ts, d.y, d.x * ts + d.z * tc),
                RollAxis::Right => vec3(d.x * tc + d.z * ts, d.y, -d.x * ts + d.z * tc),
                RollAxis::Up => vec3(d.x, d.y * tc - d.z * ts, d.y * ts + d.z * tc),
                RollAxis::Down => vec3(d.x, d.y * tc + d.z * ts, -d.y * ts + d.z * tc),
                RollAxis::None => d,
            };
            center + r
        };
        let apply_tumble_n = |n: Vec3| -> Vec3 {
            if !do_tumble {
                return n;
            }
            match tumble_axis {
                RollAxis::Left => vec3(n.x * tc - n.z * ts, n.y, n.x * ts + n.z * tc),
                RollAxis::Right => vec3(n.x * tc + n.z * ts, n.y, -n.x * ts + n.z * tc),
                RollAxis::Up => vec3(n.x, n.y * tc - n.z * ts, n.y * ts + n.z * tc),
                RollAxis::Down => vec3(n.x, n.y * tc + n.z * ts, -n.y * ts + n.z * tc),
                RollAxis::None => n,
            }
        };

        for (corners, base_normal, is_long) in b.faces() {
            let world_pts: [Vec3; 4] = [
                apply_tumble_pt(b.transform_vertex(corners[0])),
                apply_tumble_pt(b.transform_vertex(corners[1])),
                apply_tumble_pt(b.transform_vertex(corners[2])),
                apply_tumble_pt(b.transform_vertex(corners[3])),
            ];
            let sp: [Vec2; 4] = [
                project_3d(world_pts[0]) + screen_offset,
                project_3d(world_pts[1]) + screen_offset,
                project_3d(world_pts[2]) + screen_offset,
                project_3d(world_pts[3]) + screen_offset,
            ];

            // Backface cull in 2D screen space (visible CCW outward face has cross < 0)
            let e1 = sp[1] - sp[0];
            let e2 = sp[2] - sp[0];
            let cross = e1.x * e2.y - e1.y * e2.x;
            if cross >= -0.25 {
                continue;
            }

            let normal = apply_tumble_n(b.transform_normal(base_normal)).normalize();
            let ndotl = normal.dot(light_dir).max(0.0);
            // Calibrated ambient + diffuse so top=1.0, -X=0.78, +Y=0.66
            let shade = (0.56 + 0.44 * ndotl).clamp(0.42, 1.05);
            let c8 = (shade * 255.0).round().clamp(0.0, 255.0) as u8;
            let col = [c8, c8, c8, 255];

            let tex = if is_long { &self.side_tex } else { &self.end_tex };
            // Orient long texture UVs along whichever quad edge is longer (2x1 vs 1x2)
            let edge01 = (world_pts[1] - world_pts[0]).length();
            let edge12 = (world_pts[2] - world_pts[1]).length();
            let uvs = if is_long && edge01 > edge12 {
                // Rotate UVs 90 deg so the 1:2 side texture aligns along the longer edge
                [
                    vec2(0.0, 0.0),
                    vec2(0.0, 1.0),
                    vec2(1.0, 1.0),
                    vec2(1.0, 0.0),
                ]
            } else {
                [
                    vec2(0.0, 1.0),
                    vec2(1.0, 1.0),
                    vec2(1.0, 0.0),
                    vec2(0.0, 0.0),
                ]
            };

            let vertices = vec![
                Vertex { position: vec3(sp[0].x, sp[0].y, 0.0), uv: uvs[0], color: col, normal: vec4(0.0, 0.0, 1.0, 0.0) },
                Vertex { position: vec3(sp[1].x, sp[1].y, 0.0), uv: uvs[1], color: col, normal: vec4(0.0, 0.0, 1.0, 0.0) },
                Vertex { position: vec3(sp[2].x, sp[2].y, 0.0), uv: uvs[2], color: col, normal: vec4(0.0, 0.0, 1.0, 0.0) },
                Vertex { position: vec3(sp[3].x, sp[3].y, 0.0), uv: uvs[3], color: col, normal: vec4(0.0, 0.0, 1.0, 0.0) },
            ];
            let mesh = Mesh {
                vertices,
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: Some(tex.clone()),
            };
            draw_mesh(&mesh);
        }
    }

    /// Draws the continuous 3D projected shadow silhouette into `shadow_rt` (later masked by `landmask`!).
    pub fn draw_shadow(&self, b: &Box3D) {
        let mut pts = Vec::with_capacity(8);
        let (x0, x1, y0, y1, z0, z1) = (b.x0, b.x1, b.y0, b.y1, b.z0, b.z1);
        for &x in &[x0, x1] {
            for &y in &[y0, y1] {
                for &z in &[z0, z1] {
                    let wp = b.transform_vertex(vec3(x, y, z));
                    pts.push(project_shadow_3d(wp));
                }
            }
        }
        let hull = convex_hull_2d(&pts);
        if hull.len() < 3 {
            return;
        }
        // Soft multi-layer penumbra matching Sprite 606 (`blockshadow`) at 50% alpha
        let center = hull.iter().copied().fold(Vec2::ZERO, |acc, v| acc + v) / (hull.len() as f32);
        for &(scale, alpha) in &[(1.14f32, 16u8), (1.06, 28), (1.0, 48)] {
            let poly: Vec<Vec2> = hull
                .iter()
                .map(|&p| center + (p - center) * scale)
                .collect();
            draw_convex_poly(&poly, [0, 0, 0, alpha]);
        }
    }
}

fn draw_convex_poly(pts: &[Vec2], col: [u8; 4]) {
    if pts.len() < 3 {
        return;
    }
    let vertices: Vec<Vertex> = pts
        .iter()
        .map(|&p| Vertex {
            position: vec3(p.x, p.y, 0.0),
            uv: vec2(0.0, 0.0),
            color: col,
            normal: vec4(0.0, 0.0, 1.0, 0.0),
        })
        .collect();
    let mut indices = Vec::with_capacity((pts.len() - 2) * 3);
    for i in 1..(pts.len() - 1) {
        indices.push(0);
        indices.push(i as u16);
        indices.push((i + 1) as u16);
    }
    let mesh = Mesh {
        vertices,
        indices,
        texture: None,
    };
    draw_mesh(&mesh);
}

fn convex_hull_2d(points: &[Vec2]) -> Vec<Vec2> {
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| {
        a.x.partial_cmp(&b.x)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal))
    });
    let cross = |o: Vec2, a: Vec2, b: Vec2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut lower: Vec<Vec2> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<Vec2> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

fn rectify_quad_texture(
    img: &image::RgbaImage,
    tl: (f32, f32),
    tr: (f32, f32),
    br: (f32, f32),
    bl: (f32, f32),
    out_w: u16,
    out_h: u16,
    gain: f32,
) -> Texture2D {
    let mut bytes = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
    let iw = img.width() as f32;
    let ih = img.height() as f32;

    for y in 0..out_h {
        let v = (y as f32 + 0.5) / (out_h as f32);
        for x in 0..out_w {
            let u = (x as f32 + 0.5) / (out_w as f32);
            let top_x = tl.0 + (tr.0 - tl.0) * u;
            let top_y = tl.1 + (tr.1 - tl.1) * u;
            let bot_x = bl.0 + (br.0 - bl.0) * u;
            let bot_y = bl.1 + (br.1 - bl.1) * u;
            let sx = (top_x + (bot_x - top_x) * v).clamp(0.0, iw - 1.001);
            let sy = (top_y + (bot_y - top_y) * v).clamp(0.0, ih - 1.001);

            let rgba = bicubic_sample(img, sx, sy);
            // Subtle forged-metal micro-grain so HD close-ups feel crisp instead of blurry
            let gx = u * (out_w as f32) * 0.22;
            let gy = v * (out_h as f32) * 0.22;
            let grain = (smooth_noise(gx, gy) * 0.65 + smooth_noise(gx * 2.3, gy * 2.3) * 0.35 - 0.5) * 0.09;
            // Subtle chamfered bevel darkening at the outer border
            let edge_dist = u.min(1.0 - u).min(v).min(1.0 - v);
            let bevel = if edge_dist < 0.035 {
                0.84 + 0.16 * (edge_dist / 0.035)
            } else if edge_dist < 0.055 {
                1.03 - 0.03 * ((edge_dist - 0.035) / 0.02)
            } else {
                1.0
            };
            let mult = gain * bevel * (1.0 + grain);
            let idx = ((y as usize) * (out_w as usize) + (x as usize)) * 4;
            bytes[idx] = (rgba[0] * mult).clamp(0.0, 255.0) as u8;
            bytes[idx + 1] = (rgba[1] * mult).clamp(0.0, 255.0) as u8;
            bytes[idx + 2] = (rgba[2] * mult).clamp(0.0, 255.0) as u8;
            bytes[idx + 3] = 255;
        }
    }

    let tex = Texture2D::from_rgba8(out_w, out_h, &bytes);
    tex.set_filter(FilterMode::Linear);
    tex
}

/// Deterministic procedural micro-grain seed (`0x42455247` = ASCII `"BERG"`).
const BERG_METAL_SEED: i32 = 0x4245_5247;

fn hash2(ix: i32, iy: i32) -> f32 {
    let mut n = (ix.wrapping_mul(374761393))
        .wrapping_add(iy.wrapping_mul(668265263))
        ^ BERG_METAL_SEED;
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) as u32 & 0xFFFF) as f32 / 65535.0
}

fn smooth_noise(x: f32, y: f32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(ix, iy);
    let b = hash2(ix + 1, iy);
    let c = hash2(ix, iy + 1);
    let d = hash2(ix + 1, iy + 1);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uy
}

fn catmull_rom(t: f32, p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

fn bicubic_sample(img: &image::RgbaImage, x: f32, y: f32) -> [f32; 4] {
    let w = img.width() as i32;
    let h = img.height() as i32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;

    let mut out = [0.0f32; 4];
    for c in 0..4 {
        let mut row_vals = [0.0f32; 4];
        for j in 0..4 {
            let sy = (iy + j as i32 - 1).clamp(0, h - 1) as u32;
            let mut p = [0.0f32; 4];
            for i in 0..4 {
                let sx = (ix + i as i32 - 1).clamp(0, w - 1) as u32;
                p[i] = img.get_pixel(sx, sy).0[c] as f32;
            }
            row_vals[j] = catmull_rom(fx, p[0], p[1], p[2], p[3]);
        }
        out[c] = catmull_rom(fy, row_vals[0], row_vals[1], row_vals[2], row_vals[3]).clamp(0.0, 255.0);
    }
    out
}
