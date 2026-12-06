//! B070 下書き: 解析幾何オブジェクトの初期化・生成・メッシュ面積前処理。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。未知の大域定数や
//! 被呼び出しは名前つきシーム (引数/クロージャ) として明示する。
//! 検証は後段フェーズ。

/// 3成分ベクトル。
pub type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

// ---------------------------------------------------------------------------
// G352:244 / 245 / 249 / 250 / 255 生成・初期化の各形式
// ---------------------------------------------------------------------------

/// 基底初期化の引数 (3つの浮動小数と1つの整数)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BaseInitParams {
    /// 第1浮動小数。
    pub a: f32,
    /// 第2浮動小数。
    pub b: f32,
    /// 第3浮動小数。
    pub c: f32,
    /// 整数。
    pub d: i32,
}

/// パラメータから初期化される幾何オブジェクト (G352:244 形式)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParamInitObject {
    /// 基底パラメータ。
    pub base: BaseInitParams,
    /// 対象 A の識別子 (オフセット 0x38)。
    pub target_a: u64,
    /// 対象 B の識別子 (オフセット 0x3c)。
    pub target_b: u64,
    /// 合計の二乗の逆数 (オフセット 0x40)。
    pub inv_square: f32,
    /// 大域定数から来る値 (オフセット 0x44)。
    pub const44: f32,
}

/// G352:244: 基底初期化の後、2対象を保存し、対象Aの値 (オフセット0x38) と
/// 対象Bの値 (オフセット0x10) の合計の二乗の逆数を計算する。
///
/// 対象の実値読み取りと大域定数は引数で受ける (部分着地)。
pub fn init_from_params(
    base: BaseInitParams,
    target_a: u64,
    target_b: u64,
    a_value_at_38: f32,
    b_value_at_10: f32,
    const44: f32,
) -> ParamInitObject {
    let s = a_value_at_38 + b_value_at_10;
    ParamInitObject {
        base,
        target_a,
        target_b,
        inv_square: 1.0 / (s * s),
        const44,
    }
}

/// G352:245 形式: 両対象ともオフセット 0x38 の値を読み、定数を2箇所へ書く。
pub fn init_from_params_both38(
    base: BaseInitParams,
    target_a: u64,
    target_b: u64,
    a_value_at_38: f32,
    b_value_at_38: f32,
    const_value: f32,
) -> (ParamInitObject, f32) {
    let s = a_value_at_38 + b_value_at_38;
    (
        ParamInitObject {
            base,
            target_a,
            target_b,
            inv_square: 1.0 / (s * s),
            const44: const_value,
        },
        const_value,
    )
}

/// 三角形スポーン型オブジェクト (G352:249 / 255 形式)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TriangleSpawnObject {
    /// 基底パラメータ。
    pub base: BaseInitParams,
    /// 元データの識別子 (オフセット 0x38)。
    pub source_id: u64,
    /// 始点 (オフセット 0x3c)。
    pub origin: V3,
    /// 辺1 (始点からの差分、オフセット 0x48)。
    pub edge1: V3,
    /// 辺2 (始点からの差分、オフセット 0x54)。
    pub edge2: V3,
    /// 逆二乗値 (オフセット 0x60)。
    pub inv_square: f32,
    /// 上限値その1 (オフセット 0x64)。
    pub max_a: f32,
    /// 上限値その2 (オフセット 0x68)。
    pub max_b: f32,
}

/// G352:249: 浮動小数列の添字14の値の二乗の逆数を使い、2辺を差分で作る。
/// 上限値は f32 の最大値 (大域定数の実体) を使う。
pub fn init_triangle_spawn(
    base: BaseInitParams,
    source_id: u64,
    floats14: f32,
    origin: V3,
    point1: V3,
    point2: V3,
) -> TriangleSpawnObject {
    TriangleSpawnObject {
        base,
        source_id,
        origin,
        edge1: sub(point1, origin),
        edge2: sub(point2, origin),
        inv_square: 1.0 / (floats14 * floats14),
        max_a: f32::MAX,
        max_b: f32::MAX,
    }
}

/// G352:255: 元オブジェクトのオフセット 0x10 の値の二乗の逆数を使う形式。
pub fn init_triangle_spawn_from_object(
    base: BaseInitParams,
    source_id: u64,
    object_value_at_10: f32,
    origin: V3,
    point1: V3,
    point2: V3,
) -> TriangleSpawnObject {
    TriangleSpawnObject {
        base,
        source_id,
        origin,
        edge1: sub(point1, origin),
        edge2: sub(point2, origin),
        inv_square: 1.0 / (object_value_at_10 * object_value_at_10),
        max_a: f32::MAX,
        max_b: f32::MAX,
    }
}

/// 領域オブジェクト (G352:250 形式)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RegionObject {
    /// 基底パラメータ。
    pub base: BaseInitParams,
    /// 所有者の識別子 (オフセット 0x38)。
    pub owner: u64,
    /// 範囲データの識別子 (オフセット 0x3c)。
    pub bounds_id: u64,
    /// 範囲の広がり (オフセット 0x10) の二乗の逆数 (オフセット 0x40)。
    pub inv_square: f32,
    /// 軸パラメータその1 (オフセット 0x44)。
    pub axis44: V3,
    /// 軸パラメータその2 (オフセット 0x48)。
    pub axis48: V3,
    /// 軸パラメータその3 (オフセット 0x4c)。
    pub axis4c: V3,
}

/// G352:250: 領域を初期化する。3つの軸には既定値 (引数) が入る (部分着地)。
pub fn init_region(
    base: BaseInitParams,
    owner: u64,
    bounds_id: u64,
    bounds_extent_at_10: f32,
    default_axis: V3,
) -> RegionObject {
    RegionObject {
        base,
        owner,
        bounds_id,
        inv_square: 1.0 / (bounds_extent_at_10 * bounds_extent_at_10),
        axis44: default_axis,
        axis48: default_axis,
        axis4c: default_axis,
    }
}

// ---------------------------------------------------------------------------
// G352:256 種別による生成の振り分け
// ---------------------------------------------------------------------------

/// 種別ファクトリの保持値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KindFactoryObject {
    /// 生成された内部オブジェクトの識別子 (オフセット 0x08)。
    pub object: u64,
    /// ゼロ化される値 (オフセット 0x04)。
    pub unk04: f32,
    /// 既定ベクトル (オフセット 0x10..0x18)。
    pub default_vec: V3,
    /// ゼロ化される値 (オフセット 0x0c)。
    pub unk0c: u32,
    /// ゼロ化される値 (オフセット 0x50)。
    pub unk50: u32,
}

/// 種別が 1 より大きければ大きい形式 (確保 0x8c)、そうでなければ
/// 小さい形式 (確保 0x98) を生成シームへ依頼し、共通の初期値を書く。
///
/// 確保と各形式の構築はシームとして受け取る (部分着地)。
pub fn init_from_kind(
    kind: u16,
    args: [i32; 4],
    default_vec: V3,
    build_large: &dyn Fn(u16, [i32; 4]) -> u64,
    build_small: &dyn Fn([i32; 4]) -> u64,
) -> KindFactoryObject {
    let object = if kind > 1 {
        build_large(kind, args)
    } else {
        build_small([args[0], args[1], args[2], 0])
    };
    KindFactoryObject {
        object,
        unk04: 0.0,
        default_vec,
        unk0c: 0,
        unk50: 0,
    }
}

// ---------------------------------------------------------------------------
// G352:260 メッシュ構築の前処理 (三角形の面積と中心)
// ---------------------------------------------------------------------------

/// メッシュ前処理の結果。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshPreprocess {
    /// 三角形ごとの面積。
    pub areas: Vec<f32>,
    /// 三角形ごとの中心。
    pub centers: Vec<V3>,
    /// 初期順序 (恒等)。
    pub order: Vec<i32>,
}

/// インデックス列 (3つ組) と頂点列から面積と中心を計算する。
///
/// ノード構築はシームとして受け取り、前処理の結果を渡す (部分着地)。
/// 末尾フラグ (0x7c / 0x88) は呼び出し側で 0 にされる前提で記録のみ。
pub fn preprocess_mesh_triangles(
    indices: &[u16],
    vertices: &[V3],
) -> MeshPreprocess {
    let count = indices.len() / 3;
    let mut areas = Vec::with_capacity(count);
    let mut centers = Vec::with_capacity(count);
    let mut cursor = 0usize;
    for _ in 0..count {
        let i0 = indices[cursor] as usize;
        cursor += 1;
        let i1 = indices[cursor] as usize;
        cursor += 1;
        let i2 = indices[cursor] as usize;
        cursor += 1;
        let edge0 = sub(vertices[i1], vertices[i0]);
        let edge1 = sub(vertices[i2], vertices[i0]);
        let normal = cross(edge0, edge1);
        let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        areas.push(0.5 * length);
        let sum = add(add(vertices[i0], vertices[i1]), vertices[i2]);
        centers.push(scale(sum, 1.0 / 3.0));
    }
    let order = (0..count as i32).collect();
    MeshPreprocess {
        areas,
        centers,
        order,
    }
}

// ---------------------------------------------------------------------------
// G352:461 境界ボリュームの生成と読み込み
// ---------------------------------------------------------------------------

/// 境界ボリューム生成のパラメータ (大域値の組)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundingVolumeParams {
    /// 第1パラメータ。
    pub p0: u64,
    /// 第2パラメータ。
    pub p1: f32,
    /// 第3パラメータ。
    pub p2: u64,
    /// 第4パラメータ。
    pub p3: u64,
    /// 第5パラメータ。
    pub p4: u64,
}

/// 0x40 バイト確保をシームに依頼し、得たボリュームへ構築パラメータを渡し、
/// バイナリ読み込みシームを呼ぶ (部分着地)。
pub fn create_bounding_volume(
    params: &BoundingVolumeParams,
    allocate: &dyn Fn() -> Option<u64>,
    load_binary: &dyn Fn(u64),
) -> u64 {
    let volume = match allocate() {
        Some(v) => {
            let _ = params;
            v
        }
        None => 0,
    };
    load_binary(volume);
    volume
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inv_square_values() {
        let o = init_from_params(BaseInitParams::default(), 10, 20, 1.5, 2.5, 7.0);
        // 合計 4.0 → 逆二乗は 1/16。
        assert_eq!(o.inv_square, 1.0 / 16.0);
        assert_eq!(o.const44, 7.0);
        let t = init_triangle_spawn(BaseInitParams::default(), 3, 2.0, [0.0; 3], [3.0, 0.0, 0.0], [0.0, 4.0, 0.0]);
        assert_eq!(t.inv_square, 0.25);
        assert_eq!(t.edge1, [3.0, 0.0, 0.0]);
        assert_eq!(t.edge2, [0.0, 4.0, 0.0]);
        assert_eq!(t.max_a, f32::MAX);
    }

    #[test]
    fn mesh_preprocess_right_triangle() {
        // 直角三角形 (脚3,4) の面積は 6、中心は頂点平均。
        let verts = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 4.0, 0.0]];
        let pre = preprocess_mesh_triangles(&[0, 1, 2], &verts);
        assert_eq!(pre.areas, vec![6.0]);
        assert_eq!(pre.centers, vec![[1.0, 4.0 / 3.0, 0.0]]);
        assert_eq!(pre.order, vec![0]);
    }

    #[test]
    fn kind_factory_branches() {
        let large = |_k: u16, _a: [i32; 4]| 111u64;
        let small = |_a: [i32; 4]| 222u64;
        let o1 = init_from_kind(2, [1, 2, 3, 4], [9.0; 3], &large, &small);
        assert_eq!(o1.object, 111);
        let o2 = init_from_kind(1, [1, 2, 3, 4], [9.0; 3], &large, &small);
        assert_eq!(o2.object, 222);
        assert_eq!(o2.default_vec, [9.0; 3]);
    }
}
