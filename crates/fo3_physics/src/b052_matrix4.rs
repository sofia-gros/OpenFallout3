//! 4x4 行列の基本演算の下書き。
//!
//! 列・行の複写、転置、加減算、スカラー倍、行列積の素過程、
//! 第4列の同次判定などを、要素配列に対する計算として表す。

/// 4x4 行列（16 要素、行優先の平坦配列）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix4 {
    /// 要素群。
    pub data: [f32; 16],
}

impl Matrix4 {
    /// ゼロ行列を作る。
    pub fn zero() -> Self { Self { data: [0.0; 16] } }
}

/// 宛先オブジェクトへ自身の要素を渡す変換を行う（宛先側処理はシーム）。
pub fn convert_to(matrix: &Matrix4, sink: &mut dyn FnMut(&[f32; 16])) {
    sink(&matrix.data);
}

/// スカラー対を書く。第1要素はそのまま、第2要素は符号付き整数化→
/// 符号なし化→10 で整数除算→整数化した値を浮動小数へ戻す。
pub fn scalar_pair(s: f32) -> (f32, f32) {
    let u = (s as i32) as u32;
    (s, ((u / 10) as i32) as f32)
}

/// スカラー対を 2 要素セルへ書く。
pub fn apply_scalar_pair(cell: &mut [f32; 2], s: f32) {
    let (a, b) = scalar_pair(s);
    cell[0] = a;
    cell[1] = b;
}

/// 4 行を複写してから先頭行の先頭 2 要素へスカラー対を適用する。
pub fn copy_rows_and_apply(rows: &[[f32; 4]; 4], value: f32, out: &mut [[f32; 4]; 4]) {
    *out = *rows;
    let mut cell = [out[0][0], out[0][1]];
    apply_scalar_pair(&mut cell, value);
    out[0][0] = cell[0];
    out[0][1] = cell[1];
}

/// 他行列を要素ごとに加え、加算相手をそのまま返す意味で相手の写しを返す。
pub fn add_assign(matrix: &mut Matrix4, other: &Matrix4) -> Matrix4 {
    for i in 0..16 { matrix.data[i] += other.data[i]; }
    *other
}

/// 他行列を要素ごとに引き、減算相手をそのまま返す意味で相手の写しを返す。
pub fn subtract_assign(matrix: &mut Matrix4, other: &Matrix4) -> Matrix4 {
    for i in 0..16 { matrix.data[i] -= other.data[i]; }
    *other
}

/// ベクトルの第1成分を全行へ掛ける（各行とも同じ成分の複写で拡大する）。
/// 入力ベクトルへの参照をそのまま返す。
pub fn scale_rows_by_first<'a>(matrix: &mut Matrix4, vector: &'a [f32; 4]) -> &'a [f32; 4] {
    for row in 0..4 {
        let v = vector[0];
        for col in 0..4 { matrix.data[row * 4 + col] *= v; }
    }
    vector
}

/// 4 成分ドット積。加算の結合順は (p0+p2)+(p1+p3)
/// （積の前半同士・後半同士を先に足してから合計する順序）。
pub fn dot4(a: &[f32], b: &[f32]) -> f32 {
    (a[0] * b[0] + a[2] * b[2]) + (a[1] * b[1] + a[3] * b[3])
}

/// 欄交換済みの左行列（シーム）と右行列の積を宛先へ書く。
/// 各宛先要素は、右の行と交換済み左の列とのドット積である。
pub fn multiply_with_swapped_columns(swapped_left: &Matrix4, right: &[f32; 16], out: &mut [f32; 16]) {
    let cols = &swapped_left.data;
    for row in 0..4 {
        for column in 0..4 {
            out[row * 4 + column] = dot4(&right[row * 4..row * 4 + 4], &cols[column * 4..column * 4 + 4]);
        }
    }
}

/// 左行列と右行列の積を宛先へ書く。左行列の欄交換（転置）は
/// 左の写しに対して関数内部で行い、交換済みの列と右の行との
/// ドット積を各宛先要素とする。
pub fn multiply(left: &Matrix4, right: &[f32; 16], out: &mut [f32; 16]) {
    let mut swapped = Matrix4::zero();
    transpose_to(left, &mut swapped.data);
    multiply_with_swapped_columns(&swapped, right, out);
}

/// 積を一時行列へ作ってから自身へ代入する（左オペランドは自身）。
pub fn multiply_assign(matrix: &mut Matrix4, right: &[f32; 16]) {
    let left = *matrix;
    let mut t = [0.0f32; 16];
    multiply(&left, right, &mut t);
    matrix.data = t;
}

/// 第4列が基準値に近いかを判定する。基準は先頭3つが第1定数、
/// 4つ目が第2定数（いずれも名前つきシーム）で、許容幅は第1定数。
/// 絶対差が許容幅以下のものが先頭3つ全てそろえば真。
pub fn fourth_column_near(matrix: &Matrix4, first_const: f32, second_const: f32) -> bool {
    let column = [matrix.data[3], matrix.data[7], matrix.data[11], matrix.data[15]];
    let reference = [first_const, first_const, first_const, second_const];
    let mut mask = 0u32;
    for i in 0..4 {
        if (column[i] - reference[i]).abs() <= first_const { mask |= 1 << i; }
    }
    (mask & 7) == 7
}

/// 第4列の上3要素を 0、末尾を 1 にする（書く順序は 11, 7, 3, 15）。
pub fn clear_fourth_column(matrix: &mut Matrix4) {
    matrix.data[11] = 0.0;
    matrix.data[7] = 0.0;
    matrix.data[3] = 0.0;
    matrix.data[15] = 1.0;
}

/// 転置を出力配列へ書く。
pub fn transpose_to(matrix: &Matrix4, out: &mut [f32; 16]) {
    let m = &matrix.data;
    out[0] = m[0]; out[4] = m[1]; out[8] = m[2]; out[12] = m[3];
    out[1] = m[4]; out[5] = m[5]; out[9] = m[6]; out[13] = m[7];
    out[2] = m[8]; out[6] = m[9]; out[10] = m[10]; out[14] = m[11];
    out[3] = m[12]; out[7] = m[13]; out[11] = m[14]; out[15] = m[15];
}

/// 転置した形で元配列から読み込む。
pub fn transpose_from(matrix: &mut Matrix4, src: &[f32; 16]) {
    let m = &mut matrix.data;
    m[0] = src[0]; m[1] = src[4]; m[2] = src[8]; m[3] = src[12];
    m[4] = src[1]; m[5] = src[5]; m[6] = src[9]; m[7] = src[13];
    m[8] = src[2]; m[9] = src[6]; m[10] = src[10]; m[11] = src[14];
    m[12] = src[3]; m[13] = src[7]; m[14] = src[11]; m[15] = src[15];
}

/// 要素をそのまま出力へ複写する。
pub fn copy_to(matrix: &Matrix4, out: &mut [f32; 16]) {
    *out = matrix.data;
}

/// 要素をそのまま元配列から複写する。
pub fn copy_from_floats(matrix: &mut Matrix4, src: &[f32; 16]) {
    matrix.data = *src;
}

/// 4 行を元から複写してから第4列を同次形にする。
pub fn copy_rows_and_clear(matrix: &mut Matrix4, source: &[[f32; 4]; 4]) {
    for r in 0..4 { for c in 0..4 { matrix.data[r * 4 + c] = source[r][c]; } }
    matrix.data[3] = 0.0;
    matrix.data[7] = 0.0;
    matrix.data[11] = 0.0;
    matrix.data[15] = 1.0;
}

/// 行列を一時へ複写し先頭行へ定数（シーム）のスカラー対を適用してから、
/// 宛先への変換シームへ一時行列を渡す合成処理。
pub fn scaled_copy_to_dst(src: &Matrix4, constant: f32, dst: &mut dyn FnMut(&[f32; 16])) {
    let mut tmp = *src;
    let mut cell = [tmp.data[0], tmp.data[1]];
    apply_scalar_pair(&mut cell, constant);
    tmp.data[0] = cell[0];
    tmp.data[1] = cell[1];
    dst(&tmp.data);
}
