//! 滞留ブロックのSIMD計算群の下書き。
//!
//! 4成分ベクトルのコピー構築、行列スケール、軸ロック、
//! 広域フェーズ木の再帰構築、回転によるインパルス蓄積を表す。

/// 4成分ベクトル。
pub type Vec4 = [f32; 4];

/// 単位ベクトル（ゼロベクトル）。
pub const ZERO4: Vec4 = [0.0, 0.0, 0.0, 0.0];

/// クエリ結果を取り出す。ハンドルをゼロ初期化し、クエリを構築して結果を返す。
pub fn query_result(query: &mut dyn FnMut() -> i32) -> i32 {
    query()
}

/// 基底種別5を持つ3ベクトル形状の構築結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TripleVecShape {
    /// 基底種別（5）。
    pub base_type: u32,
    /// 第1ベクトル。
    pub a: Vec4,
    /// 第2ベクトル。
    pub b: Vec4,
    /// 第3ベクトル。
    pub c: Vec4,
    /// 浮動小数フィールド1。
    pub f90: f32,
    /// 浮動小数フィールド2。
    pub f94: f32,
    /// 浮動小数フィールド3。
    pub f98: f32,
    /// 整数フィールド。
    pub i9c: i32,
}

/// 3ベクトルと3つの浮動小数、1つの整数から構築する（代入順は A, B, C, f90, f94, f98, i9c）。
pub fn construct_triple_vec_shape(c: Vec4, a: Vec4, b: Vec4, f1: f32, f2: f32, f3: f32, i1: i32) -> TripleVecShape {
    TripleVecShape { base_type: 5, a, b, c, f90: f1, f94: f2, f98: f3, i9c: i1 }
}

/// CPUオブジェクトへ2入力の先頭フィールドを写す。
pub fn cpu_object_copy_fields(field60: &mut Vec4, field70: &mut Vec4, input0_first: Vec4, input1_first: Vec4) {
    *field60 = input0_first;
    *field70 = input1_first;
}

/// 範囲形状の構築結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundsShape {
    /// 最小範囲。
    pub min: Vec4,
    /// 最大範囲。
    pub max: Vec4,
    /// 基底種別（0）。
    pub shape_type: u32,
    /// ユーザ種別（3）。
    pub user_type: u32,
    /// 回転行列（単位行列）。
    pub rotation: [Vec4; 3],
    /// 平行移動（ゼロ）。
    pub translation: Vec4,
    /// 参照カウント（1）。
    pub ref_count: u32,
}

/// 最小・最大から範囲形状を構築する。回転は単位行列、平行移動はゼロ、参照カウントは1。
pub fn construct_bounds_shape(min: Vec4, max: Vec4) -> BoundsShape {
    BoundsShape {
        min,
        max,
        shape_type: 0,
        user_type: 3,
        rotation: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
        translation: ZERO4,
        ref_count: 1,
    }
}

/// 配列コピーの対象。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrayCopyTarget {
    /// 第1入力の先頭要素の受け先。
    pub unk60: Vec4,
    /// 第2入力の要素0の受け先。
    pub unk10: Vec4,
    /// 第2入力の要素1の受け先。
    pub unk20: Vec4,
    /// 第2入力の要素2の受け先。
    pub unk30: Vec4,
    /// 第2入力の要素3の受け先。
    pub unk40: Vec4,
}

/// 第1入力の先頭と第2入力の先頭4要素を写す。
pub fn copy_vec_arrays(arg0: &[Vec4], arg1: &[Vec4]) -> ArrayCopyTarget {
    ArrayCopyTarget { unk60: arg0[0], unk10: arg1[0], unk20: arg1[1], unk30: arg1[2], unk40: arg1[3] }
}

/// 目標設定の対象。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetupTargetFields {
    /// ベクトル80。
    pub vec80: Vec4,
    /// ベクトル60。
    pub vec60: Vec4,
    /// ベクトル70。
    pub vec70: Vec4,
    /// 浮動小数90。
    pub float90: f32,
    /// 浮動小数94。
    pub float94: f32,
    /// 整数9c。
    pub int9c: i32,
    /// 浮動小数98。
    pub float98: f32,
}

/// 目標を設定する（代入順は vec80, vec60, vec70, float90, float94, int9c, float98）。
pub fn setup_target(f98: f32, f90: f32, f94: f32, i9c: i32, v80: Vec4, v60: Vec4, v70: Vec4) -> SetupTargetFields {
    SetupTargetFields { vec80: v80, vec60: v60, vec70: v70, float90: f90, float94: f94, int9c: i9c, float98: f98 }
}

/// 2ベクトルと2つの浮動小数、1つの整数を持つ対象。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoVecFields {
    /// 浮動小数84。
    pub f84: f32,
    /// ベクトル60（第2ポインタ先）。
    pub v60: Vec4,
    /// ベクトル70（第1ポインタ先）。
    pub v70: Vec4,
    /// 浮動小数88。
    pub f88: f32,
    /// 整数80。
    pub i80: i32,
    /// 基底のユーザデータ（対象外の構築では0）。
    pub user_data: u64,
    /// 基底種別（対象外の構築では4）。
    pub base_type: u32,
}

/// ポインタ先2ベクトルから構築する（代入順は f84, v60=第2, v70=第1, f88, i80）。
pub fn construct_two_vec_fields(f1: f32, f2: f32, i1: i32, p1: &Vec4, p2: &Vec4) -> TwoVecFields {
    TwoVecFields { f84: f1, v60: *p2, v70: *p1, f88: f2, i80: i1, user_data: 0, base_type: 0 }
}

/// 基底（ユーザデータ0、種別4、単位モーション変換）付きで構築する。
pub fn construct_two_vec_fields_with_base(f1: f32, f2: f32, i1: i32, p1: &Vec4, p2: &Vec4) -> TwoVecFields {
    let mut fields = construct_two_vec_fields(f1, f2, i1, p1, p2);
    fields.user_data = 0;
    fields.base_type = 4;
    fields
}

/// 行列の全行へスカラの第0成分を掛ける。
///
/// 各行は (s0, s0, s0, s0) と行の成分ごとの積になる。
pub fn scale_matrix_rows(scalar: &Vec4, matrix: &mut [Vec4; 4]) {
    let s = scalar[0];
    for row in matrix.iter_mut() {
        for component in row.iter_mut() {
            *component *= s;
        }
    }
}

/// 軸ロックで速度をゼロにする対象（軸ごと3組）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionVelocities {
    /// 並進速度（3組）。
    pub translational: [Vec4; 3],
    /// 角速度（3組）。
    pub angular: [Vec4; 3],
}

/// ロック軸バイトに従い速度をゼロにする。
///
/// バイトが0なら何もしない。各軸 i について (バイト >> (i*2)) & 3 が非0なら
/// 並進速度と角速度の第 i 組をゼロにする。
pub fn zero_locked_axis_velocities(locked_axes: u8, motion: &mut MotionVelocities) {
    if locked_axes == 0 {
        return;
    }
    for i in 0..3 {
        if (locked_axes >> (i * 2)) & 3 != 0 {
            motion.translational[i] = ZERO4;
            motion.angular[i] = ZERO4;
        }
    }
}

/// 広域フェーズ木のエントリ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TreeEntry {
    /// 空エントリ（フィルタ0、キー最大値）。
    Empty { filter: u32, key: i32 },
    /// 葉エントリ（マスク済み添字と状態1、点の写し）。
    Leaf { index: u32, state: u32, point: Vec4 },
    /// 平面エントリ（フラグと境界値）。
    Plane { flags: u32, lo: i16, hi: i16 },
}

/// エントリを空（フィルタ0、キー 0x7fffffff）で初期化する。
pub fn init_tree_entry() -> TreeEntry {
    TreeEntry::Empty { filter: 0, key: 0x7fff_ffff }
}

/// 葉エントリを書き、点の写しを出力へ置く。
///
/// メタ側は添字を 0x7fffffff でマスクし状態1とし、出力側は元の添字位置へ点を写す。
pub fn write_leaf_entry(entries: &mut Vec<TreeEntry>, meta_index: usize, points: &[Vec4], dst: &mut [Vec4], index: usize) {
    let point = points[index];
    if entries.len() <= meta_index {
        entries.resize(meta_index + 1, init_tree_entry());
    }
    entries[meta_index] = TreeEntry::Leaf { index: (index as u32) & 0x7fff_ffff, state: 1, point };
    dst[index] = point;
}

/// 分割結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitResult {
    /// 分割軸。
    pub axis: usize,
    /// 中間添字。
    pub mid: usize,
    /// 下側境界。
    pub lo: i16,
    /// 上側境界。
    pub hi: i16,
    /// 分割キー。
    pub key: u64,
}

/// 広域フェーズ木のノード。
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    /// 点列。
    pub points: Vec<Vec4>,
    /// 開始添字。
    pub start: usize,
    /// 終了添字。
    pub end: usize,
    /// 出力エントリの添字。
    pub out_index: usize,
    /// 書き込み位置。
    pub writer: usize,
    /// 境界マスク。
    pub mask: Vec4,
    /// 平面境界の短整数列。
    pub plane_shorts: [i16; 8],
}

/// 広域フェーズ木を再帰構築し、深さを返す。
///
/// 要素数が0なら空エントリを書いて1を返す。1なら葉を書いて1を返す。
/// 4以下なら収集シームの戻りを加算して1を返す。分割シームが失敗したら
/// 同様に収集して1を返す。成功したら平面エントリを書き、左右の子を再帰し、
/// 大きい方の深さに1を加えて返す。端に寄った分割では退化マスク表
/// （添字表 [6, 5, 3] 経由）を境界マスクへ適用する。
#[allow(clippy::too_many_arguments)]
pub fn build_tree_recursive(
    node: &TreeNode,
    entries: &mut Vec<TreeEntry>,
    dst: &mut [Vec4],
    counter: &mut i32,
    collected: &mut i32,
    collect: &mut dyn FnMut(&TreeNode) -> i32,
    split: &mut dyn FnMut(&TreeNode) -> Option<SplitResult>,
    degenerate_masks: &[Vec4; 8],
) -> i32 {
    let count = (node.end - node.start) as i32;
    if count == 0 {
        if entries.len() <= node.out_index {
            entries.resize(node.out_index + 1, init_tree_entry());
        }
        entries[node.out_index] = init_tree_entry();
        return 1;
    }
    if count == 1 {
        write_leaf_entry(entries, node.out_index, &node.points, dst, node.start);
        return 1;
    }
    if count <= 4 {
        *collected += collect(node);
        return 1;
    }
    let Some(sp) = split(node) else {
        *collected += collect(node);
        return 1;
    };
    let form = *counter + 1;
    *counter += 2;
    let flags = (((form - node.out_index as i32) << 3) as u32) | (sp.axis as u32 & 3) | 0x8000_0000;
    if entries.len() <= node.out_index {
        entries.resize(node.out_index + 1, init_tree_entry());
    }
    entries[node.out_index] = TreeEntry::Plane { flags, lo: sp.lo, hi: sp.hi };
    let mut left = TreeNode {
        points: node.points.clone(),
        start: node.start,
        end: sp.mid,
        out_index: form as usize,
        writer: node.writer,
        mask: node.mask,
        plane_shorts: node.plane_shorts,
    };
    left.plane_shorts[sp.axis + 4] = sp.hi;
    let mut right = TreeNode {
        points: node.points.clone(),
        start: sp.mid,
        end: node.end,
        out_index: (form + 1) as usize,
        writer: node.writer,
        mask: node.mask,
        plane_shorts: node.plane_shorts,
    };
    right.plane_shorts[sp.axis] = sp.lo;
    if sp.mid == node.end || sp.mid == node.start {
        let table_index = [6usize, 5, 3][sp.axis];
        let mask_table = degenerate_masks[table_index];
        // 原典の退化マスクはビット単位の論理積だが、下書きではシーム値として保持する。
        let applied = [mask_table[0].min(node.mask[0]), mask_table[1].min(node.mask[1]), mask_table[2].min(node.mask[2]), mask_table[3].min(node.mask[3])];
        left.mask = applied;
        right.mask = applied;
    }
    let left_depth = build_tree_recursive(&left, entries, dst, counter, collected, collect, split, degenerate_masks);
    let right_depth = build_tree_recursive(&right, entries, dst, counter, collected, collect, split, degenerate_masks);
    left_depth.max(right_depth) + 1
}

/// 3行でベクトルを回転させる。
///
/// 結果 = (vの第1成分を全成分へ広げたもの * 行1) + (vの第0成分を広げたもの * 行0)
///        + (vの第2成分を広げたもの * 行2) をこの順で加える。
pub fn rotate_by_rows(v: &Vec4, rows: &[Vec4; 3]) -> Vec4 {
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = v[1] * rows[1][i] + v[0] * rows[0][i] + v[2] * rows[2][i];
    }
    out
}

/// 絶対値マスクを適用する（各成分の絶対値）。
fn abs4(v: &mut Vec4) {
    for component in v.iter_mut() {
        *component = component.abs();
    }
}

/// 回転した入力を2つの出力へ符号違いで蓄積する。
///
/// 第1回転はフィールド+16の3行を使い、第6フィールドの第3成分でスケールして
/// 出力Aへ加え、第14フィールドの第3成分でスケールして出力Bから引く。
/// 第2回転はフィールド+3、第3回転はフィールド+11の3行を使い、無スケールで
/// それぞれ出力Aの第2要素へ加え、出力Bの第2要素から引く。
/// 最後に第2要素同士、第1要素同士の順で絶対値マスクを適用する。
pub fn accumulate_rotated(fields: &[Vec4], input: &Vec4, out_a: &mut [Vec4; 2], out_b: &mut [Vec4; 2]) {
    let rows16: [Vec4; 3] = [fields[16], fields[17], fields[18]];
    let rotated = rotate_by_rows(input, &rows16);
    let scale_a = fields[6][3];
    let scale_b = fields[14][3];
    for i in 0..4 {
        out_a[0][i] += scale_a * rotated[i];
        out_b[0][i] -= scale_b * rotated[i];
    }
    let rows3: [Vec4; 3] = [fields[3], fields[4], fields[5]];
    let rotated_a = rotate_by_rows(input, &rows3);
    let rows11: [Vec4; 3] = [fields[11], fields[12], fields[13]];
    let rotated_b = rotate_by_rows(input, &rows11);
    for i in 0..4 {
        out_a[1][i] += rotated_a[i];
        out_b[1][i] -= rotated_b[i];
    }
    abs4(&mut out_a[1]);
    abs4(&mut out_b[1]);
    abs4(&mut out_a[0]);
    abs4(&mut out_b[0]);
}

#[cfg(test)]
#[path = "b049_staging_simd_tests.rs"]
mod tests;
