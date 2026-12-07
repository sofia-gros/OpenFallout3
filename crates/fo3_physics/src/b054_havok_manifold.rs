//! B054: GSK マニフォールドの特徴変換と接触点化 (台帳 G031)。
//! 一致基準は計算トレース。変換関数そのものは別 VA のためシームで受ける。

use glam::{Vec3, Vec4};

use crate::b054_havok_gsk::{GskState, GskStatus};

/// 特徴の次元ペアから変換種別を選ぶ (G031-00a36e30)。戻り値は変換結果コード。
pub fn gsk_manifold_convert_feature(dim_a: i32, dim_b: i32, mut convert: impl FnMut(u8) -> i32) -> i32 {
    match dim_a * 4 + dim_b {
        0 => 1,
        5 => convert(0),
        6 => convert(1),
        7 => convert(2),
        9 => convert(3),
        10 => convert(4),
        13 => convert(5),
        _ => 1,
    }
}

/// マニフォールドの特徴 1 件 (次元ペア・識別子・頂点識別子 4 件)。
pub struct ManifoldFeature { pub dim_a: i32, pub dim_b: i32, pub id: u16, pub verts: [u8; 4] }
/// 変換済み特徴 (法線・A-B ベクトル・A 上の点)。
pub struct ConvertedFeature { pub normal: Vec4, pub a_minus_b: Vec4, pub point_on_a: Vec4 }
/// マニフォールドの頂点識別子ストレージ (接触点列の後方に置かれる正典レイアウトの分離モデル)。
#[derive(Default)]
pub struct ManifoldVertexStore {
    pub vertex_ids: Vec<u16>,
    pub num_verts_a: u8,
    pub num_verts_b: u8,
}

impl ManifoldVertexStore {
    /// 正典ローカル関数 garbageCollect の逐語移植: 未使用頂点を詰め、旧→新の対応表を返す
    /// (呼び出し側は対応表で特徴の頂点番号を振り直す)。
    pub fn garbage_collect(&mut self, features: &[ManifoldFeature]) -> [u32; 64] {
        let mut used = [false; 64];
        for f in features {
            let dim = f.dim_a + f.dim_b;
            used[(f.verts[0] >> 4) as usize] = true;
            used[(f.verts[1] >> 4) as usize] = true;
            if dim >= 3 { used[(f.verts[2] >> 4) as usize] = true; }
            if dim == 4 { used[(f.verts[3] >> 4) as usize] = true; }
        }
        let num_verts = ((self.num_verts_a + self.num_verts_b) as usize).min(64).min(self.vertex_ids.len());
        let mut old_to_new = [0u32; 64];
        let mut d = 0usize;
        let mut d16 = 0u32;
        for s in 0..num_verts {
            old_to_new[s] = d16;
            if used[s] {
                self.vertex_ids[d] = self.vertex_ids[s];
                d += 1;
                d16 += 16;
            }
        }
        self.num_verts_a = (old_to_new[self.num_verts_a as usize] >> 4) as u8;
        self.num_verts_b = (d - self.num_verts_a as usize) as u8;
        old_to_new
    }
}

/// マニフォールドの特徴を接触点列へ変換する (G031-00a38200)。
/// 変換に失敗した特徴は末尾と入れ替えて除去し、識別子があれば接触管理へ削除を通知する。
/// 点が減った場合は頂点識別子の回収 (garbageCollect) を正典通り行う。
/// 頂点識別子配列の物理的移動 (moveVertexIds) は、移植側では配列を分離保持するため
/// 同一内容が保たれることで吸収される (要素記録参照)。
#[allow(clippy::too_many_arguments)]
pub fn gsk_manifold_to_contact_points(
    features: &mut Vec<ManifoldFeature>,
    first_point_index: usize,
    radius_a: f32, radius_b: f32, keep_contact: f32,
    vertex_store: &mut ManifoldVertexStore,
    mut convert: impl FnMut(&ManifoldFeature) -> Option<ConvertedFeature>,
    mut remove_contact: impl FnMut(u16),
    mut commit_point: impl FnMut(Vec4, Vec4, f32, u16),
) -> usize {
    let old_num = features.len();
    let mut num_points = old_num;
    let mut i = first_point_index;
    while i < num_points {
        let converted = convert(&features[i]);
        let mut kept = false;
        if let Some(c) = converted {
            let mut dist = c.normal.truncate().dot(c.a_minus_b.truncate());
            let dist_a = radius_b - dist;
            dist -= radius_a + radius_b;
            if dist < keep_contact {
                let position = c.point_on_a + c.normal * dist_a;
                commit_point(position, c.normal, dist, features[i].id);
                kept = true;
            }
        }
        if kept { i += 1; continue; }
        if features[i].id != 0xffff { remove_contact(features[i].id); }
        num_points -= 1;
        features.swap(i, num_points);
    }
    features.truncate(num_points);
    if old_num > num_points {
        let map = vertex_store.garbage_collect(features);
        for f in features.iter_mut() {
            for k in 0..4 {
                f.verts[k] = map[(f.verts[k] >> 4) as usize] as u8;
            }
        }
    }
    num_points
}


/// 拡張 GSK エージェント入口 (G031-00a35270)。キャッシュ読み・頂点変換・GSK 本体・
/// 出力構築は別 VA / 仮想呼び出しのシーム、法線のワールド変換と距離・接触点の補正は正典通り。
/// 戻り値は (出力, 接触が許容誤差内か)。
#[allow(clippy::too_many_arguments)]
pub fn extended_gsk_process(
    motion_a_cols: [Vec3; 3],
    rel_translation: Vec3,
    rel_cols: [Vec3; 3],
    radius_a: f32,
    radius_b: f32,
    tolerance: f32,
    cache_counts: (usize, usize, u8),
    mut convert_vertices: impl FnMut(&mut GskState),
    mut run_gsk: impl FnMut(&mut GskState) -> (GskStatus, Vec4),
    mut write_cache: impl FnMut(&GskState),
    mut build_output: impl FnMut(&GskState, Vec4) -> ExtendedGskOutput,
) -> (ExtendedGskOutput, bool) {
    let (count_b, count_a, flags) = (cache_counts.0, cache_counts.1, cache_counts.2);
    let mut gsk = GskState { dim_b: count_b, dim_a: count_a, max_dim_a: (flags & 0xf) as usize,
        max_dim_b: (flags >> 4) as usize, feature_change: 0, do_not_handle_penetration: false, ..Default::default() };
    convert_vertices(&mut gsk);
    let (_status, separating_normal) = run_gsk(&mut gsk);
    if gsk.feature_change != 0 { write_cache(&gsk); }
    let mut output = build_output(&gsk, separating_normal);
    let n = output.normal_in_a;
    output.normal_in_world = Vec4::new(
        motion_a_cols[0].x * n.x + motion_a_cols[1].x * n.y + motion_a_cols[2].x * n.z,
        motion_a_cols[0].y * n.x + motion_a_cols[1].y * n.y + motion_a_cols[2].y * n.z,
        motion_a_cols[0].z * n.x + motion_a_cols[1].z * n.y + motion_a_cols[2].z * n.z, 0.0);
    let dist = output.distance - radius_a - radius_b;
    output.distance = dist;
    if dist < tolerance {
        output.point_a_in_a -= output.normal_in_a * radius_a;
        let sep = output.point_a_in_a + output.normal_in_a * (-dist);
        let d = sep.truncate() - rel_translation;
        output.point_b_in_b = Vec4::new(
            rel_cols[0].x * d.x + rel_cols[0].y * d.y + rel_cols[0].z * d.z,
            rel_cols[1].x * d.x + rel_cols[1].y * d.y + rel_cols[1].z * d.z,
            rel_cols[2].x * d.x + rel_cols[2].y * d.y + rel_cols[2].z * d.z, 0.0);
        return (output, true);
    }
    (output, false)
}

/// 拡張 GSK の出力 (法線・距離・接触点)。
pub struct ExtendedGskOutput {
    pub normal_in_a: Vec4,
    pub normal_in_world: Vec4,
    pub distance: f32,
    pub point_a_in_a: Vec4,
    pub point_b_in_b: Vec4,
}

