//! B026 ドラフト: クラス記述子取得・大域値取得・基底フレーム構築の
//! 関数群 (ステージング単位)。
//!
//! オブジェクト構築は名前つきシームとし、記述子のどのワードを返すか、
//! 基底フレームの軸選択と直交化の計算はトレース通り写す。

/// 構築されたオブジェクトの要約 (先頭ワードと vtable ワード)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConstructedObject {
    /// 先頭ワード。
    pub first_word: usize,
    /// vtable ワード。
    pub vtable_word: usize,
}

/// 終了処理中フラグを 0 にして構築シームでオブジェクトを作り、
/// その先頭ワードを返す。
pub fn get_descriptor_first_word(
    mut construct: impl FnMut(bool) -> ConstructedObject,
) -> usize {
    let object = construct(false);
    object.first_word
}

/// 終了処理中フラグを 0 にして構築シームでオブジェクトを作り、
/// その vtable ワードを返す。
pub fn get_descriptor_vtable_word(
    mut construct: impl FnMut(bool) -> ConstructedObject,
) -> usize {
    let object = construct(false);
    object.vtable_word
}

/// ラッパ経由でオブジェクトを構築し、その先頭フィールドを返す。
pub fn get_wrapped_value(
    mut construct: impl FnMut() -> u32,
) -> u32 {
    construct()
}

/// 4 成分ベクトル。
pub type Vector4 = [f32; 4];

/// 方向ベクトルから基底フレームを構築し、6 本の行ベクトルを
/// 行設定シームへ順に渡す。
///
/// 軸選択: 成分の絶対値 ax, ay, az から最小軸を選び、残り 2 軸を
/// first / second とする。直交ベクトルは要素 [first] = d[second]、
/// [second] = -d[first]、他は 0 とし、その二乗長で逆平方根を掛けて
/// 正規化する。外積 cross = d × perpendicular を作り、行 0x20/0x30/0x40
/// へ (first, 方向 / 直交 / 外積)、行 0x50/0x60/0x70 へ (second,
/// 方向 / 直交 / 外積) の順に設定する。
pub fn build_basis_frame(
    first_index: i32,
    second_index: i32,
    direction: &Vector4,
    mut set_row: impl FnMut(usize, i32, &Vector4),
) {
    let d = direction;
    let mut ax = d[0].abs();
    let ay = d[1].abs();
    let az = d[2].abs();
    let mut smaller_axis = 0usize;
    let mut first_axis = smaller_axis + 1;
    let mut second_axis = smaller_axis + 2;
    if ay < ax {
        ax = ay;
        first_axis = 0;
        smaller_axis = 1;
    }
    if az < ax {
        second_axis = smaller_axis;
    }
    let mut perpendicular: Vector4 = [0.0; 4];
    perpendicular[first_axis] = d[second_axis];
    perpendicular[second_axis] = -d[first_axis];
    let length_sq = perpendicular[0] * perpendicular[0]
        + perpendicular[1] * perpendicular[1]
        + perpendicular[2] * perpendicular[2];
    let scale = 1.0 / length_sq.sqrt();
    for c in perpendicular.iter_mut().take(4) {
        *c *= scale;
    }
    let cross: Vector4 = [
        d[1] * perpendicular[2] - d[2] * perpendicular[1],
        d[2] * perpendicular[0] - d[0] * perpendicular[2],
        d[0] * perpendicular[1] - d[1] * perpendicular[0],
        0.0,
    ];
    set_row(0x20, first_index, d);
    set_row(0x30, first_index, &perpendicular);
    set_row(0x40, first_index, &cross);
    set_row(0x50, second_index, d);
    set_row(0x60, second_index, &perpendicular);
    set_row(0x70, second_index, &cross);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptor_words_come_from_constructed_object() {
        let obj = ConstructedObject { first_word: 11, vtable_word: 22 };
        assert_eq!(get_descriptor_first_word(|finishing| {
            assert!(!finishing);
            obj
        }), 11);
        assert_eq!(get_descriptor_vtable_word(|_| obj), 22);
    }

    #[test]
    fn basis_frame_for_x_axis_direction() {
        // 方向 (1,0,0): 最小軸は y(1) 系。perpendicular は unit 長。
        let mut rows: Vec<(usize, i32, Vector4)> = Vec::new();
        build_basis_frame(3, 4, &[1.0, 0.0, 0.0, 0.0], |row, idx, v| {
            rows.push((row, idx, *v));
        });
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[0].0, 0x20);
        assert_eq!(rows[0].1, 3);
        assert_eq!(rows[3].0, 0x50);
        assert_eq!(rows[3].1, 4);
        let perp = rows[1].2;
        let len = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
        assert!((len - 1.0).abs() < 1e-6);
        // cross は方向と直交する。
        let cross = rows[2].2;
        assert!((cross[0]).abs() < 1e-6);
    }

    #[test]
    fn basis_frame_for_diagonal_direction() {
        let mut rows: Vec<(usize, i32, Vector4)> = Vec::new();
        let d = [0.0, 3.0, 4.0, 0.0];
        build_basis_frame(0, 1, &d, |row, idx, v| rows.push((row, idx, *v)));
        let perp = rows[1].2;
        // 直交ベクトルは方向と直交する: d・perp = 0。
        let dot = d[0] * perp[0] + d[1] * perp[1] + d[2] * perp[2];
        assert!(dot.abs() < 1e-5);
    }
}
