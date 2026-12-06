//! B043: ランド・ランタイムオブジェクトと遅延ロード計算（台帳 G012 行群）。
//!
//! 一致基準は計算トレース（条件評価の順序・代入順序・定数）。

use glam::Vec3;

/// ランド・ランタイムのグローバル状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct LandRuntimeGlobals {
    /// 一度だけの初期化が済んだか。
    pub initialised: bool,
    /// 生成されたランドの数。
    pub land_count: u32,
    /// 初期化処理の実行回数（シーム観測用）。
    pub init_calls: u32,
}

/// ランド・ランタイムオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LandRuntimeObject {
    /// フィールド1（初期値 0）。
    pub field_a: u32,
    /// フィールド2（初期値 0）。
    pub field_b: u32,
    /// フラグ（初期値 0x42）。
    pub flags: u32,
    /// フィールド3（初期値 0）。
    pub field_c: u32,
}

impl LandRuntimeObject {
    /// 生成: 未初期化なら一度だけ初期化し、フィールドを初期値に設定して個数を増やす。
    pub fn new(globals: &mut LandRuntimeGlobals) -> Self {
        if !globals.initialised {
            globals.init_calls += 1;
            globals.initialised = true;
            let obj = LandRuntimeObject {
                field_a: 0,
                field_b: 0,
                flags: 0x42,
                field_c: 0,
            };
            globals.land_count += 1;
            return obj;
        }
        LandRuntimeObject::default()
    }
}

/// ランド遅延ロードの判定結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandLoadDecision {
    /// 既にデータを持つ。
    AlreadyLoaded,
    /// ロード不要（成功扱い）。
    NotNeeded,
    /// ソースファイルからロードする。
    LoadFromFile,
    /// ワールドスペースのグリッド検索でロードする。
    LoadFromWorldspace,
    /// ワールドスペース検索に失敗（成功扱いで戻る）。
    WorldspaceLookupFailed,
}

/// ランド遅延ロードの入口判定。
///
/// 順序: HasData → ワールドスペース外ならフラグ 1/2/4 が全て無ければ不要、
/// あればファイルロード。ワールドスペース内ならグリッド検索の成否で分岐する。
pub fn land_load_decision(
    has_data: bool,
    in_worldspace: bool,
    flags: u32,
    worldspace_lookup_ok: bool,
) -> LandLoadDecision {
    if has_data {
        return LandLoadDecision::AlreadyLoaded;
    }
    if !in_worldspace {
        if flags & 1 == 0 && flags & 2 == 0 && flags & 4 == 0 {
            return LandLoadDecision::NotNeeded;
        }
        return LandLoadDecision::LoadFromFile;
    }
    if worldspace_lookup_ok {
        LandLoadDecision::LoadFromWorldspace
    } else {
        LandLoadDecision::WorldspaceLookupFailed
    }
}

/// VHGT チャンク（基準高＋1089個の差分）から高さ配列を再構成する。
///
/// 行の先頭では直前行の先頭高さを基準にし、それ以外は直前の高さを基準にする。
pub fn land_reconstruct_heights(base_height: f32, deltas: &[i8; 1089]) -> [f32; 1089] {
    let mut heights = [0.0f32; 1089];
    let mut row_start = base_height;
    let mut i = 0usize;
    loop {
        heights[i] = deltas[i] as f32 + row_start;
        if (i + 1) % 33 == 0 {
            row_start = heights[i - 32];
        } else {
            row_start = heights[i];
        }
        i += 1;
        if i >= 1089 {
            break;
        }
    }
    heights
}

/// 再構成した高さから4象限×289点のメッシュ点と Z 範囲・Z 中央値を計算する。
///
/// `quad_offsets` は象限ごとの (x, y) オフセット（原典の定数表のシーム）。
/// `initial_bounds` は Z 範囲の初期値（原典の定数シーム）。
/// 戻り値: (点 [象限][点]、z_min、z_max、z_mid)。点の z は中央値で引かれた後。
pub fn land_build_points(
    heights: &[f32; 1089],
    quad_offsets: [(f32, f32); 4],
    initial_bounds: (f32, f32),
) -> ([[Vec3; 289]; 4], f32, f32, f32) {
    let mut points = [[Vec3::ZERO; 289]; 4];
    let (mut z_min, mut z_max) = initial_bounds;
    for i in 0..4 {
        let quad_start = (i / 2 * 16) * 33 + (i % 2 * 16);
        for j in 0..289 {
            let column = j % 17;
            let row = j / 17;
            let grid_index = quad_start + row * 33 + column;
            let z = heights[grid_index] * 8.0;
            points[i][j] = Vec3::new(
                (column * 128) as f32 + quad_offsets[i].0,
                (row * 128) as f32 + quad_offsets[i].1,
                z,
            );
            if z < z_min {
                z_min = z;
            } else if z > z_max {
                z_max = z;
            }
        }
    }
    let z_mid = (z_max + z_min) * 0.5;
    for quad in points.iter_mut() {
        for p in quad.iter_mut() {
            p.z -= z_mid;
        }
    }
    (points, z_min, z_max, z_mid)
}

/// VNML チャンクを象限レイアウトへ写し、各成分を 127 で割って正規化する。
pub fn land_build_normals(normals_raw: &[[i8; 3]; 1089]) -> [[Vec3; 289]; 4] {
    let mut out = [[Vec3::ZERO; 289]; 4];
    for i in 0..4 {
        let quad_start = (i / 2 * 16) * 33 + (i % 2 * 16);
        for j in 0..289 {
            let grid_index = quad_start + (j / 17) * 33 + j % 17;
            let n = normals_raw[grid_index];
            out[i][j] = Vec3::new(n[0] as f32 / 127.0, n[1] as f32 / 127.0, n[2] as f32 / 127.0)
                .normalize();
        }
    }
    out
}

/// VCLR チャンクを象限レイアウトへ写し、各成分を 255 で割る（α=1）。
pub fn land_build_colors(colors_raw: &[[u8; 3]; 1089]) -> [[[f32; 4]; 289]; 4] {
    let mut out = [[[0.0f32; 4]; 289]; 4];
    for i in 0..4 {
        let quad_start = (i / 2 * 16) * 33 + (i % 2 * 16);
        for j in 0..289 {
            let grid_index = quad_start + (j / 17) * 33 + j % 17;
            let c = colors_raw[grid_index];
            out[i][j] = [
                c[0] as f32 / 255.0,
                c[1] as f32 / 255.0,
                c[2] as f32 / 255.0,
                1.0,
            ];
        }
    }
    out
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn land_ctor_initialises_once() {
        let mut g = LandRuntimeGlobals::default();
        let a = LandRuntimeObject::new(&mut g);
        assert_eq!(a.flags, 0x42);
        assert_eq!(g.land_count, 1);
        let b = LandRuntimeObject::new(&mut g);
        assert_eq!(b.flags, 0);
        assert_eq!(g.land_count, 1);
        assert_eq!(g.init_calls, 1);
    }

    #[test]
    fn land_load_gating() {
        assert_eq!(land_load_decision(true, false, 0, false), LandLoadDecision::AlreadyLoaded);
        assert_eq!(land_load_decision(false, false, 0, false), LandLoadDecision::NotNeeded);
        assert_eq!(land_load_decision(false, false, 2, false), LandLoadDecision::LoadFromFile);
        assert_eq!(land_load_decision(false, true, 0, true), LandLoadDecision::LoadFromWorldspace);
        assert_eq!(
            land_load_decision(false, true, 0, false),
            LandLoadDecision::WorldspaceLookupFailed
        );
    }

    #[test]
    fn heights_reconstruct_rows() {
        let mut deltas = [0i8; 1089];
        deltas[0] = 1;
        deltas[1] = 2;
        deltas[33] = 5;
        let h = land_reconstruct_heights(10.0, &deltas);
        assert_eq!(h[0], 11.0);
        assert_eq!(h[1], 13.0);
        assert_eq!(h[2], 13.0);
        // 行頭(33)は直前行の先頭 h[0]=11 を基準にする
        assert_eq!(h[33], 16.0);
    }

    #[test]
    fn points_z_mid_centering() {
        let mut deltas = [0i8; 1089];
        deltas[0] = 4;
        deltas[1] = -4;
        let h = land_reconstruct_heights(0.0, &deltas);
        let (pts, zmin, zmax, zmid) = land_build_points(&h, [(0.0, 0.0); 4], (f32::MAX, f32::MIN));
        assert_eq!(zmax, 32.0);
        assert_eq!(zmin, 0.0);
        assert_eq!(zmid, 16.0);
        assert_eq!(pts[0][0].z, 16.0);
        assert_eq!(pts[0][1].z, -16.0);
    }

}
