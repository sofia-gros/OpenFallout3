//! # Gene Projector 画面ピッキング (窓ピクセル→原典キャンバス)
//!
//! 装置提示は全面テクスチャ合成なので、クリックゾーンの座標空間
//! (原典キャンバス 1280×1050) と実窓ピクセルは一致しない。
//! 本モジュールは提示と同一の変換 (原典カメラ + ルート変換) を
//! 逆向きに辿り、窓ピクセルのレイを画面ジオメトリ `Screen:0`
//! (原典 `RaceSexPreview::FUN_0069c6f0` が `GetObjectByName
//! ("Screen")` の第 1 子にメニューテクスチャを割り当てる対象)
//! と交差させ、交点の UV からキャンバス座標を復元する。
//! 三角形のワールド変換はシーン構築 (`fo3_render` の traversal)
//! と同じ `NiTransform::compose` / `to_core_transform` を使う。

use fo3_gamebryo_core::NiTransform;
use fo3_nif::{NifBlock, NifFile};
use fo3_render::OrbitCamera;
use glam::{Mat4, Vec3};

use super::projector::{MENU_CANVAS_H, MENU_CANVAS_W};

/// 1 三角形 (NIF ルート空間座標 3 点と対応 UV 3 点)。
pub type ScreenTri = ([Vec3; 3], [[f32; 2]; 3]);

/// NIF 階層を走査し、`target` 名のジオメトリの三角形を
/// NIF ルート空間座標 + UV で抽出する。
pub fn extract_geometry_tris(nif: &NifFile, target: &str) -> Vec<ScreenTri> {
    let mut out = Vec::new();
    for (i, block) in nif.blocks.iter().enumerate() {
        let is_root = matches!(block, NifBlock::NiNode(_));
        if is_root {
            walk(nif, i as i32, &NiTransform::default(), target, &mut out);
        }
    }
    out
}

fn walk(
    nif: &NifFile,
    idx: i32,
    parent: &NiTransform,
    target: &str,
    out: &mut Vec<ScreenTri>,
) {
    if idx < 0 {
        return;
    }
    let Some(block) = nif.blocks.get(idx as usize) else {
        return;
    };
    let (av, children): (&fo3_nif::NiAVObject, Vec<i32>) = match block {
        NifBlock::NiNode(n) => (&n.av, n.children.clone()),
        NifBlock::BSFadeNode(n) => (&n.node.av, n.node.children.clone()),
        NifBlock::NiTriShape(g) => (&g.geom.av, Vec::new()),
        NifBlock::NiTriStrips(g) => (&g.geom.av, Vec::new()),
        _ => return,
    };
    let world = parent.compose(&fo3_render::scene::mesh::to_core_transform(av));
    let name = nif.get_string(av.net.name_index).unwrap_or("");
    if name == target {
        if let Some(data_idx) = match block {
            NifBlock::NiTriShape(g) => Some(g.geom.data),
            NifBlock::NiTriStrips(g) => Some(g.geom.data),
            _ => None,
        } {
            collect(nif, data_idx, &world.to_mat4(), out);
        }
    }
    for child in children {
        walk(nif, child, &world, target, out);
    }
}

fn collect(nif: &NifFile, data_idx: i32, world: &Mat4, out: &mut Vec<ScreenTri>) {
    if data_idx < 0 {
        return;
    }
    let Some(block) = nif.blocks.get(data_idx as usize) else {
        return;
    };
    let (common, index_tris): (&fo3_nif::NiGeometryDataCommon, Vec<[u16; 3]>) = match block {
        NifBlock::NiTriShapeData(d) => (
            &d.common,
            d.triangles.iter().map(|t| [t.v1, t.v2, t.v3]).collect(),
        ),
        NifBlock::NiTriStripsData(d) => {
            let mut tris = Vec::new();
            for strip in &d.strips {
                for w in 1..strip.len().saturating_sub(1) {
                    tris.push([strip[w - 1], strip[w], strip[w + 1]]);
                }
            }
            (&d.common, tris)
        }
        _ => return,
    };
    let Some(uv_set) = common.uv_sets.first() else {
        return;
    };
    for tri in index_tris {
        let mut pos = [Vec3::ZERO; 3];
        let mut uv = [[0.0f32; 2]; 3];
        let mut ok = true;
        for (k, &vi) in tri.iter().enumerate() {
            let Some(v) = common.vertices.get(vi as usize) else {
                ok = false;
                break;
            };
            let Some(t) = uv_set.get(vi as usize) else {
                ok = false;
                break;
            };
            pos[k] = world.transform_point3(Vec3::new(v.x, v.y, v.z));
            uv[k] = [t.u, t.v];
        }
        if ok {
            out.push((pos, uv));
        }
    }
}

/// 窓ピクセル (x, y) のレイを `root` 変換後の画面三角形と交差させ、
/// 交点 UV を原典キャンバス座標へ写す。画面外は None。
/// `camera` は提示側と同一の原典カメラでなければならない。
pub fn pick_canvas(
    tris: &[ScreenTri],
    camera: &OrbitCamera,
    root: Mat4,
    x: f32,
    y: f32,
    screen_w: f32,
    screen_h: f32,
) -> Option<(f32, f32)> {
    if tris.is_empty() || screen_w < 1.0 || screen_h < 1.0 {
        return None;
    }
    let inv_vp = camera.view_proj_matrix().inverse();
    let ndc = glam::Vec2::new(2.0 * x / screen_w - 1.0, 1.0 - 2.0 * y / screen_h);
    let p_near4 = inv_vp * glam::Vec4::new(ndc.x, ndc.y, 0.0, 1.0);
    let p_far4 = inv_vp * glam::Vec4::new(ndc.x, ndc.y, 1.0, 1.0);
    if p_near4.w == 0.0 || p_far4.w == 0.0 {
        return None;
    }
    let origin = p_near4.truncate() / p_near4.w;
    let dir = (p_far4.truncate() / p_far4.w - origin).normalize_or_zero();
    if dir == Vec3::ZERO {
        return None;
    }
    let mut best: Option<(f32, [f32; 2])> = None;
    for (pos, uv) in tris {
        let v = [
            root.transform_point3(pos[0]),
            root.transform_point3(pos[1]),
            root.transform_point3(pos[2]),
        ];
        let Some((t, bu, bv)) = ray_triangle(origin, dir, v) else {
            continue;
        };
        if best.is_some_and(|(bt, _)| t >= bt) {
            continue;
        }
        let bw = 1.0 - bu - bv;
        let u = bw * uv[0][0] + bu * uv[1][0] + bv * uv[2][0];
        let vv = bw * uv[0][1] + bu * uv[1][1] + bv * uv[2][1];
        best = Some((t, [u, vv]));
    }
    best.map(|(_, [u, v])| (u * MENU_CANVAS_W, v * MENU_CANVAS_H))
}

/// Möller–Trumbore 交差判定 (両面)。戻り値は
/// (レイ係数 t, 重心座標 u, 重心座標 v)。
fn ray_triangle(origin: Vec3, dir: Vec3, v: [Vec3; 3]) -> Option<(f32, f32, f32)> {
    let e1 = v[1] - v[0];
    let e2 = v[2] - v[0];
    let p = dir.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-8 {
        return None;
    }
    let inv_det = 1.0 / det;
    let tvec = origin - v[0];
    let u = tvec.dot(p) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = tvec.cross(e1);
    let vv = dir.dot(q) * inv_det;
    if vv < 0.0 || u + vv > 1.0 {
        return None;
    }
    let t = e2.dot(q) * inv_det;
    if t <= 0.0 {
        return None;
    }
    Some((t, u, vv))
}
