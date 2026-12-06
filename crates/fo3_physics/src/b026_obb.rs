//! B026 ドラフト: OBB 構築の中核フロー (候補 2 案の体積比較と選択)。
//!
//! 数値計算本体は名前つきシーム、選択ロジックは台帳トレース通り。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// OBB 構築のシーム群 (ジオメトリ化・範囲計算・共分散・固有分解・改良)。
pub struct ObbSeams<'a> {
    /// 形状から三角形頂点列 (面ごとに 3 頂点) を得る。
    pub build_vertices: &'a mut dyn FnMut() -> Vec<Vec4>,
    /// 頂点列と回転軸から (半extent, 中心) を得る。成功なら true。
    pub quick_fit: &'a mut dyn FnMut(&[Vec4], &mut Vec4, &mut [Vec4; 3], &mut Vec4) -> bool,
    /// 任意回転での (半extent, 中心) 計算。
    pub extents: &'a mut dyn FnMut(&[Vec4], &[Vec4; 3]) -> (Vec4, Vec4),
    /// 共分散行列 (3 軸) と中心を得る。
    pub covariance: &'a mut dyn FnMut(&[Vec4]) -> ([Vec4; 3], Vec4),
    /// 共分散から回転軸 3 本を得る。
    pub eigen_axes: &'a mut dyn FnMut(&[Vec4; 3]) -> [Vec4; 3],
    /// モード 2 の改良で体積を返す。
    pub refine_volume: &'a mut dyn FnMut(&[Vec4], &[Vec4; 3]) -> f32,
}

/// 変換 (回転軸 3 本と平行移動)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    /// 回転の列ベクトル 3 本。
    pub rotation_columns: [Vec4; 3],
    /// 平行移動。
    pub translation: Vec4,
}

/// OBB の半extent と変換を構築する中核フロー (部分着地: 候補 2 案の
/// 体積比較と選択はトレース通り、数値計算本体はシーム)。
///
/// 順序: 頂点列を構築し、クイックフィットが成功すれば即終了する。
/// 失敗時は単位回転での範囲 (体積0) と共分散経由の回転での範囲
/// (体積1) を求め、モード 2 では両案を改良して体積を取り直す。
/// 体積の小さい案を選び、その回転と中心を出力へ書く。
pub fn build_obb(
    mode: i32,
    half_extents_out: &mut Vec4,
    transform_out: &mut Transform,
    seams: &mut ObbSeams<'_>,
) {
    let verts = (seams.build_vertices)();
    let identity: [Vec4; 3] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];
    let mut quick_rot = identity;
    if (seams.quick_fit)(&verts, half_extents_out, &mut quick_rot, &mut transform_out.translation) {
        transform_out.rotation_columns = quick_rot;
        return;
    }
    let (ext0, ctr0) = (seams.extents)(&verts, &identity);
    let mut rot0 = identity;
    let mut vol0 = ext0[0] * ext0[1] * ext0[2];
    let (cov, ctr1) = (seams.covariance)(&verts);
    let rot1 = (seams.eigen_axes)(&cov);
    let (ext1, ctr1b) = (seams.extents)(&verts, &rot1);
    let mut vol1 = ext1[0] * ext1[1] * ext1[2];
    let (mut ext0, mut ctr0v) = (ext0, ctr0);
    let (mut ext1, mut ctr1v) = (ext1, ctr1b);
    let _ = ctr1;
    if mode == 2 {
        vol0 = (seams.refine_volume)(&verts, &rot0);
        let (e, c) = (seams.extents)(&verts, &rot0);
        ext0 = e;
        ctr0v = c;
        vol1 = (seams.refine_volume)(&verts, &rot1);
        let (e, c) = (seams.extents)(&verts, &rot1);
        ext1 = e;
        ctr1v = c;
    }
    let _ = &mut rot0;
    if vol0 < vol1 {
        *half_extents_out = ext0;
        transform_out.rotation_columns = rot0;
        transform_out.translation = ctr0v;
    } else {
        *half_extents_out = ext1;
        transform_out.rotation_columns = rot1;
        transform_out.translation = ctr1v;
    }
}

/// 変換形状へのレイキャスト入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformRayInput {
    /// 始点。
    pub from: Vec4,
    /// 終点。
    pub to: Vec4,
}

/// 変換形状へのレイキャスト出力。
#[derive(Debug, Clone, PartialEq)]
pub struct TransformRayOutput {
    /// 法線。
    pub normal: Vec4,
    /// キー列。
    pub keys: Vec<i32>,
    /// 現在のキーインデックス。
    pub key_index: usize,
}

/// 変換形状へのレイキャスト: 計測開始マーカーを記録し、入力を逆変換
/// シームで子空間へ移し、キーインデックスを増やして子のレイキャストを
/// 呼び、戻ったら減らす。ヒット時は法線を回転シームで戻し、現在の
/// キー位置へ 0 を書く。最後に終了マーカーを記録する。
pub fn cast_ray_transform_shape(
    monitor_available: bool,
    monitor_log: &mut Vec<&'static str>,
    input: &TransformRayInput,
    output: &mut TransformRayOutput,
    mut to_local: impl FnMut(Vec4) -> Vec4,
    mut child_cast_ray: impl FnMut(&TransformRayInput, &mut TransformRayOutput) -> bool,
    mut rotate_normal: impl FnMut(Vec4) -> Vec4,
) -> bool {
    if monitor_available {
        monitor_log.push("TtTransformShape");
    }
    let local = TransformRayInput { from: to_local(input.from), to: to_local(input.to) };
    output.key_index += 1;
    let hit = child_cast_ray(&local, output);
    output.key_index -= 1;
    if hit {
        output.normal = rotate_normal(output.normal);
        let idx = output.key_index;
        output.keys[idx] = 0;
    }
    if monitor_available {
        monitor_log.push("Et");
    }
    hit
}

