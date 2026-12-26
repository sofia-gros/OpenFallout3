//! # Gene Projector 入力ピッキング (窓ピクセル→`Screen:0` UV→タイル空間)
//!
//! `ProjectorPresenter` は `RaceSexInterface01.NIF` 内の `Screen:0`
//! ジオメトリに `1280×960` の `screen_rtt` を直接貼って描画する。
//! したがって窓ピクセル `(x, y)` のクリック位置は `device_camera` の
//! 射影行列で `Screen:0` の三角形を 2D NDC へ射影し、重心座標から
//! UV を逆引きしてタイル空間 `(u * 1280, v * 960)` へ写す。

use fo3_nif::{NifBlock, NifFile};
use glam::{Mat4, Vec2, Vec3, Vec4};

use super::projector::{MENU_CANVAS_H, MENU_CANVAS_W};

/// `Screen:0` ジオメトリの 1 三角形 (NIF 構築時ワールド空間 + UV)。
#[derive(Clone, Copy, Debug)]
pub struct ScreenTri {
    pub v: [Vec3; 3],
    pub uv: [[f32; 2]; 3],
}

/// `RaceSexInterface01.NIF` から `"screen"` メッシュの三角形と UV を抽出する。
pub fn extract_screen_triangles(nif: &NifFile, screen_base_world: Mat4) -> Vec<ScreenTri> {
    let mut out = Vec::new();
    for block in &nif.blocks {
        let (name_idx, data_idx) = match block {
            NifBlock::NiTriShape(s) => (s.geom.av.net.name_index, s.geom.data),
            NifBlock::NiTriStrips(s) => (s.geom.av.net.name_index, s.geom.data),
            _ => continue,
        };
        let Some(name) = nif.get_string(name_idx as u32) else {
            continue;
        };
        if !name.to_ascii_lowercase().contains("screen") {
            continue;
        }
        if data_idx < 0 || (data_idx as usize) >= nif.blocks.len() {
            continue;
        }
        match &nif.blocks[data_idx as usize] {
            NifBlock::NiTriShapeData(data) => {
                let uvs = data.common.uv_sets.first();
                for tri in &data.triangles {
                    push_tri(
                        &mut out,
                        &data.common.vertices,
                        uvs,
                        screen_base_world,
                        tri.v1 as usize,
                        tri.v2 as usize,
                        tri.v3 as usize,
                    );
                }
            }
            NifBlock::NiTriStripsData(data) => {
                let uvs = data.common.uv_sets.first();
                for strip in &data.strips {
                    if strip.len() < 3 {
                        continue;
                    }
                    for i in 0..strip.len() - 2 {
                        let (a, b, c) = if i % 2 == 0 {
                            (strip[i], strip[i + 1], strip[i + 2])
                        } else {
                            (strip[i], strip[i + 2], strip[i + 1])
                        };
                        if a == b || b == c || a == c {
                            continue;
                        }
                        push_tri(
                            &mut out,
                            &data.common.vertices,
                            uvs,
                            screen_base_world,
                            a as usize,
                            b as usize,
                            c as usize,
                        );
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn push_tri(
    out: &mut Vec<ScreenTri>,
    verts: &[fo3_nif::Vector3],
    uvs: Option<&Vec<fo3_nif::TexCoord>>,
    base_world: Mat4,
    i0: usize,
    i1: usize,
    i2: usize,
) {
    let (Some(p0), Some(p1), Some(p2)) = (verts.get(i0), verts.get(i1), verts.get(i2)) else {
        return;
    };
    let get_uv = |idx: usize| -> [f32; 2] {
        uvs.and_then(|u| u.get(idx))
            .map(|t| [t.u, t.v])
            .unwrap_or([0.0, 0.0])
    };
    out.push(ScreenTri {
        v: [
            base_world.transform_point3(Vec3::new(p0.x, p0.y, p0.z)),
            base_world.transform_point3(Vec3::new(p1.x, p1.y, p1.z)),
            base_world.transform_point3(Vec3::new(p2.x, p2.y, p2.z)),
        ],
        uv: [get_uv(i0), get_uv(i1), get_uv(i2)],
    });
}

/// 窓ピクセル `(x, y)` を `Screen:0` の射影 UV 経由でタイル空間へ逆投影する。
pub fn pick_screen_uv(
    tris: &[ScreenTri],
    root: Mat4,
    view_proj: Mat4,
    x: f32,
    y: f32,
    screen_w: f32,
    screen_h: f32,
) -> Option<(f32, f32)> {
    if screen_w < 1.0 || screen_h < 1.0 {
        return None;
    }
    let mvp = view_proj * root;
    let pt = Vec2::new((x / screen_w) * 2.0 - 1.0, 1.0 - (y / screen_h) * 2.0);
    let mut best_z = f32::INFINITY;
    let mut best_uv: Option<(f32, f32)> = None;

    for tri in tris {
        let c0 = mvp * Vec4::new(tri.v[0].x, tri.v[0].y, tri.v[0].z, 1.0);
        let c1 = mvp * Vec4::new(tri.v[1].x, tri.v[1].y, tri.v[1].z, 1.0);
        let c2 = mvp * Vec4::new(tri.v[2].x, tri.v[2].y, tri.v[2].z, 1.0);
        if c0.w <= 1e-4 || c1.w <= 1e-4 || c2.w <= 1e-4 {
            continue;
        }
        let p0 = Vec2::new(c0.x / c0.w, c0.y / c0.w);
        let p1 = Vec2::new(c1.x / c1.w, c1.y / c1.w);
        let p2 = Vec2::new(c2.x / c2.w, c2.y / c2.w);
        let denom = (p1.y - p2.y) * (p0.x - p2.x) + (p2.x - p1.x) * (p0.y - p2.y);
        if denom.abs() < 1e-7 {
            continue;
        }
        let w0 = ((p1.y - p2.y) * (pt.x - p2.x) + (p2.x - p1.x) * (pt.y - p2.y)) / denom;
        let w1 = ((p2.y - p0.y) * (pt.x - p2.x) + (p0.x - p2.x) * (pt.y - p2.y)) / denom;
        let w2 = 1.0 - w0 - w1;
        if w0 >= -1e-4 && w1 >= -1e-4 && w2 >= -1e-4 {
            let z = (c0.z / c0.w) * w0 + (c1.z / c1.w) * w1 + (c2.z / c2.w) * w2;
            if z < best_z {
                best_z = z;
                let u = tri.uv[0][0] * w0 + tri.uv[1][0] * w1 + tri.uv[2][0] * w2;
                let v = tri.uv[0][1] * w0 + tri.uv[1][1] * w1 + tri.uv[2][1] * w2;
                best_uv = Some((u * MENU_CANVAS_W, v * MENU_CANVAS_H));
            }
        }
    }
    best_uv
}

/// フォールバック: `Screen:0` 三角形が未抽出の場合の線形スケール変換。
pub fn pick_canvas(x: f32, y: f32, screen_w: f32, screen_h: f32) -> (f32, f32) {
    (
        x * MENU_CANVAS_W / screen_w,
        y * MENU_CANVAS_H / screen_h,
    )
}
