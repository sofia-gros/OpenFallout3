//! B009 バンドル（ステージング／未分類まわり）の下書き移植。
//!
//! 追加データリストの取り出し、効果設定の転送、回転・尺度つき
//! 点列変換、大きな状態構造体の代入、接触対象の活性判定、
//! マップ基底のストリーム書き出しを収める。

/// 追加データリストの状態。
#[derive(Clone, Debug, Default)]
pub struct ExtraDataListState<T> {
    /// 先頭の追加データ。
    pub extra: Option<T>,
    /// 取り出し時に 0 へ戻される欄（+6）。
    pub field_6: u16,
    /// 取り出し時に 0 へ戻される欄（+4）。
    pub field_4: u16,
}

/// 追加データリストから先頭を取り出す。
///
/// 先頭があれば共有表による解決を通し、リスト側の先頭と 2 つの
/// 欄を 0 に戻してから取り出した値を返す。解決処理は未モデル化
/// のため継ぎ目として受け取る。
pub fn extra_data_list_take<T>(
    state: &mut ExtraDataListState<T>,
    resolve: impl FnOnce(T) -> T,
) -> Option<T> {
    let mut taken = state.extra.take();
    if let Some(value) = taken {
        taken = Some(resolve(value));
    }
    state.extra = None;
    state.field_6 = 0;
    state.field_4 = 0;
    taken
}

/// 効果設定の子への転送。子に引数を渡して処理させ、引数をそのまま返す。
/// 子の処理は継ぎ目として受け取る。
pub fn effect_setting_forward<C>(
    child: &mut C,
    argument: usize,
    forward: impl FnOnce(&mut C, usize),
) -> usize {
    forward(child, argument);
    argument
}

/// 回転・尺度・平行移動つき変換。
#[derive(Clone, Copy, Debug)]
pub struct RotationScaleTransform {
    /// 回転行列（行優先）。
    pub matrix: [[f32; 3]; 3],
    /// 一様尺度。
    pub scale: f32,
    /// 平行移動。
    pub translation: [f32; 3],
}

/// 点列へ回転・尺度・平行移動を適用する。
///
/// 各点は 回転×点 を尺度倍して平行移動を足す。成分の計算順序は
/// 原典どおり x 成分の項から並べる。
pub fn transform_points_rotation_scale(
    transform: &RotationScaleTransform,
    input: &[[f32; 3]],
    output: &mut [[f32; 3]],
) {
    let m = &transform.matrix;
    for (point_in, point_out) in input.iter().zip(output.iter_mut()) {
        point_out[0] = (m[0][0] * point_in[0] + point_in[1] * m[0][1] + point_in[2] * m[0][2])
            * transform.scale
            + transform.translation[0];
        point_out[1] = (m[1][0] * point_in[0] + point_in[1] * m[1][1] + point_in[2] * m[1][2])
            * transform.scale
            + transform.translation[1];
        point_out[2] = (m[2][0] * point_in[0] + point_in[1] * m[2][1] + point_in[2] * m[2][2])
            * transform.scale
            + transform.translation[2];
    }
}

/// 点列へ回転行列だけを適用する（平行移動なし）。
pub fn transform_points_matrix(
    matrix: &[[f32; 3]; 3],
    input: &[[f32; 3]],
    output: &mut [[f32; 3]],
) {
    for (point_in, point_out) in input.iter().zip(output.iter_mut()) {
        point_out[0] = matrix[0][0] * point_in[0] + point_in[1] * matrix[0][1] + point_in[2] * matrix[0][2];
        point_out[1] = matrix[1][0] * point_in[0] + point_in[1] * matrix[1][1] + point_in[2] * matrix[1][2];
        point_out[2] = matrix[2][0] * point_in[0] + point_in[1] * matrix[2][1] + point_in[2] * matrix[2][2];
    }
}

/// 回転・尺度つき変換を、尺度を織り込んだ行列経由の点列変換へ渡す。
///
/// 行列の各成分へ尺度を掛けた複製を作り、平行移動と一緒に
/// 点列変換へ渡す。点列変換自体は継ぎ目として受け取る。
pub fn transform_points_rotation_scale_via_matrix(
    transform: &RotationScaleTransform,
    input: &[[f32; 3]],
    output: &mut [[f32; 3]],
    transform_points: impl FnOnce(&[[f32; 3]], &mut [[f32; 3]], &[[f32; 3]; 3], [f32; 3]),
) {
    let scale = transform.scale;
    let mut scaled = [[0.0f32; 3]; 3];
    for row in 0..3 {
        for column in 0..3 {
            scaled[row][column] = transform.matrix[row][column] * scale;
        }
    }
    transform_points(input, output, &scaled, transform.translation);
}

/// 大きな状態構造体の、代入で写される欄一式。
///
/// 原典の代入は欄を 1 つずつ順に写す。ここでは写される欄だけを
/// 構造体として持ち、代入はその全欄の複写として表す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BigStateFields {
    /// +0x00 の欄。
    pub word_00: i32,
    /// +0x04 の欄。
    pub word_04: i32,
    /// +0x08 の欄。
    pub word_08: i32,
    /// +0x0C の欄。
    pub word_0c: i32,
    /// +0x10 からの 4 成分。
    pub block_10: [f32; 4],
    /// +0x20 からの 4 成分。
    pub block_20: [f32; 4],
    /// +0x30 からの 4 成分。
    pub block_30: [f32; 4],
    /// +0x40 からの 4 成分。
    pub block_40: [f32; 4],
    /// +0x50 の欄。
    pub word_50: i32,
    /// +0x54 の欄。
    pub word_54: i32,
    /// +0x58 の欄。
    pub word_58: i32,
    /// +0x5C の欄。
    pub word_5c: i32,
    /// +0x60 の欄。
    pub word_60: i32,
    /// +0x64 の欄。
    pub word_64: i32,
    /// +0x80 の欄。
    pub word_80: i32,
    /// +0x9C の欄。
    pub word_9c: i32,
    /// +0xB8 の欄。
    pub word_b8: i32,
    /// +0xD4 の欄。
    pub word_d4: i32,
    /// +0xF0 の欄。
    pub word_f0: i32,
    /// +0x10C の欄。
    pub word_10c: i32,
    /// +0x110 の欄。
    pub word_110: i32,
    /// +0x114 の欄。
    pub word_114: i32,
    /// +0x118 の欄。
    pub word_118: i32,
    /// +0x11C の欄。
    pub word_11c: i32,
    /// +0x120 の欄。
    pub word_120: i32,
    /// +0x124 の欄。
    pub word_124: i32,
    /// +0x125 の欄。
    pub byte_125: u8,
    /// +0x126 の欄。
    pub byte_126: u8,
    /// +0x127 の欄。
    pub byte_127: u8,
}

/// 大きな状態構造体の代入。相手の欄をすべて写し、自身を返す想定の
/// 処理を、対象への書き込みとして表す。
pub fn big_state_assign(target: &mut BigStateFields, other: &BigStateFields) {
    *target = *other;
}

/// 接触対象の活性判定に使う値一式。
#[derive(Clone, Copy, Debug, Default)]
pub struct ContactBodyView {
    /// 時間係数の元になる値（1.0 で頭打ち）。
    pub time_value: f32,
    /// 並進速度。
    pub translational_velocity: [f32; 4],
    /// 角速度。
    pub angular_velocity: [f32; 4],
    /// 品質 A（下位 7 ビットを使う）。
    pub quality_a: u8,
    /// 品質 C（下位 7 ビットを使う）。
    pub quality_c: u8,
    /// 品質 A が大きい場合の上限。
    pub limit_a: f32,
    /// それ以外の場合の上限。
    pub limit_c: f32,
}

/// 接触対象がすべて活性条件を満たすかを調べる。
///
/// 対象を格納順に調べる。各対象について、時間係数を 1.0 で
/// 頭打ちにし、角速度の二乗和へ時間係数の二乗を掛けて並進速度の
/// 二乗和を足し、0.25 倍して 0.010000000298023226 を引いた値が
/// 上限を超えたら、その場で偽を返す。上限は品質 A と品質 C の
/// 下位 7 ビットの大小で選ぶ。
pub fn contact_bodies_stay_active(bodies: &[ContactBodyView]) -> bool {
    for body in bodies {
        let time_factor = if 1.0 < body.time_value { 1.0f32 } else { body.time_value };
        let linear = body.translational_velocity[0] * body.translational_velocity[0]
            + body.translational_velocity[1] * body.translational_velocity[1]
            + body.translational_velocity[2] * body.translational_velocity[2];
        let angular = body.angular_velocity[0] * body.angular_velocity[0]
            + body.angular_velocity[1] * body.angular_velocity[1]
            + body.angular_velocity[2] * body.angular_velocity[2];
        let combined = time_factor * time_factor * angular + linear;
        let value = (combined as f64 * 0.25 - 0.010000000298023226) as f32;
        if (body.quality_a & 0x7f) > (body.quality_c & 0x7f) {
            if value > body.limit_a {
                return false;
            }
        } else if value > body.limit_c {
            return false;
        }
    }
    true
}

/// マップ基底のストリーム書き出し。
///
/// 基底側の書き出しを行ってから、保持している名前への
/// リンクをストリームへ書く。どちらの書き出しも継ぎ目として
/// 受け取り、この関数は順序だけを固定する。
pub fn map_base_write_links(
    link_name: Option<&str>,
    write_base_object: impl FnOnce(),
    write_stream_link: impl FnOnce(Option<&str>),
) {
    write_base_object();
    write_stream_link(link_name);
}

/// テクスチャマップの状態。
#[derive(Clone, Debug, Default)]
pub struct TextureMapState {
    /// テクスチャのパス（なければ取得しない）。
    pub path: Option<String>,
    /// 取得したテクスチャの控え番号。
    pub texture: Option<usize>,
}

/// テクスチャマップのストリーム書き出し。
///
/// 基底側の書き出しを行い、パスがあればテクスチャを取得して
/// 保持する。取得は継ぎ目として受け取る（引数は原典どおり
/// パス、真、真、偽の順）。
pub fn texture_map_write_links(
    state: &mut TextureMapState,
    write_base_object: impl FnOnce(&mut TextureMapState),
    get_texture: impl FnOnce(&str, bool, bool, bool) -> Option<usize>,
) {
    write_base_object(state);
    if let Some(path) = state.path.clone() {
        state.texture = get_texture(&path, true, true, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_list_take_resolves_and_clears() {
        let mut state = ExtraDataListState { extra: Some(5), field_6: 9, field_4: 8 };
        let taken = extra_data_list_take(&mut state, |value| value + 1);
        assert_eq!(taken, Some(6));
        assert_eq!(state.extra, None);
        assert_eq!((state.field_6, state.field_4), (0, 0));
    }

    #[test]
    fn transform_points_applies_scale_and_translation() {
        let transform = RotationScaleTransform {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            scale: 2.0,
            translation: [1.0, 2.0, 3.0],
        };
        let input = [[1.0, 0.0, 0.0]];
        let mut output = [[0.0; 3]];
        transform_points_rotation_scale(&transform, &input, &mut output);
        assert_eq!(output[0], [3.0, 2.0, 3.0]);
    }

    #[test]
    fn big_state_assign_copies_all_fields() {
        let other = BigStateFields { word_00: 7, block_10: [1.0, 2.0, 3.0, 4.0], byte_127: 3, ..Default::default() };
        let mut target = BigStateFields::default();
        big_state_assign(&mut target, &other);
        assert_eq!(target, other);
    }

    #[test]
    fn contact_body_over_limit_is_inactive() {
        // 並進速度 (2,0,0) → 二乗和 4、*0.25 - 0.01 ≒ 0.99。
        let body = ContactBodyView {
            time_value: 0.5,
            translational_velocity: [2.0, 0.0, 0.0, 0.0],
            angular_velocity: [0.0; 4],
            quality_a: 1,
            quality_c: 0,
            limit_a: 0.5,
            limit_c: 99.0,
        };
        assert!(!contact_bodies_stay_active(&[body]));
        let calm = ContactBodyView { limit_a: 2.0, ..body };
        assert!(contact_bodies_stay_active(&[calm]));
    }

    #[test]
    fn texture_map_fetches_only_with_path() {
        let mut state = TextureMapState { path: Some("a.dds".to_string()), texture: None };
        texture_map_write_links(&mut state, |_state| {}, |_path, _a, _b, _c| Some(42));
        assert_eq!(state.texture, Some(42));
        let mut empty = TextureMapState::default();
        texture_map_write_links(&mut empty, |_state| {}, |_path, _a, _b, _c| Some(1));
        assert_eq!(empty.texture, None);
    }
}
