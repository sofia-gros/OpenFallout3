//! 直列化データの版上げ変換（互換変換）の下書き。
//!
//! 中核の条件評価・代入順序は台帳トレース通りに実装し、メンバー探索や
//! 列挙値の解決は名前つきシームとして分離する。

use crate::b072_math::{Rotation, Transform, Vec4};

/// 符号なしバイト列の各要素を符号なしショートへ広げる変換。
pub fn widen_bytes_to_shorts(source: &[u8], destination: &mut [u16]) {
    for i in 0..destination.len() {
        destination[i] = source[i] as u16;
    }
}

/// 一度だけ行う角度変換の対象オブジェクト（存在しないメンバーは None）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OneTimeAngleObject {
    /// 変換済みフラグのメンバー。
    pub stored_flag: Option<bool>,
    /// 円錐角のメンバー。
    pub cone_angle: Option<f32>,
    /// 平面の最大角のメンバー。
    pub plane_max_angle: Option<f32>,
    /// 平面の最小角のメンバー。
    pub plane_min_angle: Option<f32>,
}

/// 一度だけ行う角度変換：フラグが存在して偽のときだけ、フラグを立てて
/// 円錐角を逆余弦シームで、平面角を平面変換シームで書き換える。
pub fn convert_angles_once(
    obj: &mut OneTimeAngleObject,
    cone_convert: impl Fn(f32) -> f32,
    plane_convert: impl Fn(f32) -> f32,
) {
    if let Some(flag) = obj.stored_flag {
        if !flag
            && obj.cone_angle.is_some()
            && obj.plane_max_angle.is_some()
            && obj.plane_min_angle.is_some()
        {
            obj.stored_flag = Some(true);
            obj.cone_angle = Some(cone_convert(obj.cone_angle.unwrap()));
            obj.plane_max_angle = Some(plane_convert(obj.plane_max_angle.unwrap()));
            obj.plane_min_angle = Some(plane_convert(obj.plane_min_angle.unwrap()));
        }
    }
}

/// 量指定データの総サイズ計算：ビット幅を写し、保持分と詰め込み分から総量を出す。
/// 必須メンバーが欠ける場合は何もしない。
#[allow(clippy::too_many_arguments)]
pub fn compute_total_size(
    source_format_present: bool,
    destination_format_present: bool,
    total: &mut Option<i32>,
    bit_width: Option<i8>,
    max_bit_width: &mut Option<i8>,
    block_count: Option<i32>,
    preserved: Option<i8>,
    offset_multiplier: i32,
) {
    if !(source_format_present && destination_format_present && total.is_some()) {
        return;
    }
    if let (Some(w), Some(m)) = (bit_width, max_bit_width.as_mut()) {
        *m = w;
    }
    let kept = preserved.unwrap_or(0) as i32;
    let width = kept * 4;
    let rest = block_count.unwrap_or(0) - kept;
    let max_bw = max_bit_width.unwrap_or(0) as i32;
    let packed = (max_bw * rest + 7) / 8 + width;
    *total = Some(offset_multiplier * packed);
}

/// 旧形式の変換行列から平行移動と回転を取り出す：回転は転置して列に置き、
/// 四元数化は名前つきシームで行う。
pub fn extract_translation_rotation(
    transform: &Transform,
    quat_from_rotation: impl Fn(&Rotation) -> Vec4,
) -> (Vec4, Vec4) {
    let t = &transform.rotation;
    let r = Rotation {
        col0: Vec4::new(t.col0.x, t.col1.x, t.col2.x, 0.0),
        col1: Vec4::new(t.col0.y, t.col1.y, t.col2.y, 0.0),
        col2: Vec4::new(t.col0.z, t.col1.z, t.col2.z, 0.0),
    };
    let q = quat_from_rotation(&r);
    (transform.translation, q)
}

/// 内部ブロックの値を引いた残りを引数配列へ書き戻す処理。
/// 内部値の取得は名前つきシーム、対象が無い場合は引数をそのまま返す。
pub fn subtract_inner_offset(
    param: &mut [f32; 4],
    inner: Option<Vec4>,
    init_seam: impl Fn(&mut [f32; 4]),
) {
    init_seam(param);
    if let Some(tmp) = inner {
        param[0] -= tmp.x;
        param[1] -= tmp.y;
        param[2] -= tmp.z;
        param[3] -= tmp.w;
    }
}

/// 配列メンバーの要素ごとの写し：識別子を写し、指定時はフラグに 0x800 を立てる。
pub fn copy_array_member_flags(source: &[u32], destination: &mut [u32], set_flag: bool) {
    for i in 0..source.len() {
        destination[i] = source[i];
        if set_flag {
            destination[i] |= 0x800;
        }
    }
}

/// モード値の写し替え：1〜3は1、4〜6は2、7〜8は0、9は3へ写す。
/// その後、別名の元フラグが 1 なら特別値シームを、そうでなければ 0 を書く。
pub fn remap_mode_and_value(
    source_mode: Option<i8>,
    destination_mode: &mut Option<i8>,
    source_flag: Option<i32>,
    destination_value: &mut Option<f32>,
    special_value: f32,
) {
    if let (Some(src), Some(dst)) = (source_mode, destination_mode.as_mut()) {
        *dst = match src {
            1 | 2 | 3 => 1,
            4 | 5 | 6 => 2,
            7 | 8 => 0,
            9 => 3,
            other => other,
        };
    }
    let Some(flag) = source_flag else { return };
    let Some(dst) = destination_value.as_mut() else { return };
    *dst = if flag == 1 { special_value } else { 0.0 };
}

/// 名前で指定した整数メンバーが存在すれば 0 にする。
pub fn zero_named_int_member(member: Option<&mut i32>) {
    if let Some(v) = member {
        *v = 0;
    }
}

/// ストライド付き整数列の抽出写し：各要素の先頭整数だけを相手のストライド位置へ写す。
pub fn strided_int_copy(
    source: &[i32],
    source_stride: usize,
    destination: &mut [i32],
    destination_stride: usize,
    count: usize,
) {
    let mut src = 0usize;
    let mut dst = 0usize;
    for _ in 0..count {
        destination[dst] = source[src];
        src += source_stride;
        dst += destination_stride;
    }
}

/// クラスデータのポインタ再写し：非空のスロットを解決シームの結果で置き換える。
pub fn remap_field_pointers(slots: &mut [Option<u32>], resolve: impl Fn(u32) -> u32) {
    if slots.is_empty() {
        return;
    }
    for slot in slots.iter_mut() {
        if let Some(id) = *slot {
            *slot = Some(resolve(id));
        }
    }
}

/// アニメーション種別の写し：クラス名から列挙名を決め、解決シームで値にする。
pub fn animation_type_for_class(class_name: &str, resolve: impl Fn(&str) -> i32) -> i32 {
    let enum_name = match class_name {
        "hkInterleavedSkeletalAnimation" => "HK_INTERLEAVED_ANIMATION",
        "hkDeltaCompressedSkeletalAnimation" => "HK_DELTA_COMPRESSED_ANIMATION",
        "hkWaveletSkeletalAnimation" => "HK_WAVELET_COMPRESSED_ANIMATION",
        _ => "HK_UNKNOWN_ANIMATION",
    };
    resolve(enum_name)
}

/// 量子化データの最終ブロックサイズ：剰余と次元ごとのビット幅から合計する。
/// 次元ごとのサイズ式は名前つきシーム。
pub fn quantization_last_block_size(
    number_of_poses: i32,
    block_size: i32,
    bit_widths: &[u8],
    preserved: u8,
    mut dimension_size: impl FnMut(i32, u8, u8) -> i32,
) -> i32 {
    let remainder = number_of_poses % block_size;
    let mut last = 0i32;
    for &bw in bit_widths {
        last += dimension_size(remainder, bw, preserved);
    }
    last
}

/// 変換取り出しの呼び出し順：ベクトルを作り、対象ブロックと組み合わせ、引数を返す。
pub fn extract_transform_in_order<T>(
    arg: T,
    make_vector: impl FnOnce(),
    combine: impl FnOnce(&T),
) -> T {
    make_vector();
    combine(&arg);
    arg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widen_bytes() {
        let mut dst = [0u16; 3];
        widen_bytes_to_shorts(&[0, 127, 255], &mut dst);
        assert_eq!(dst, [0, 127, 255]);
    }

    #[test]
    fn mode_remap_table() {
        let mut dst_mode = Some(0i8);
        let mut dst_val = Some(9.0f32);
        remap_mode_and_value(Some(5), &mut dst_mode, Some(1), &mut dst_val, 2.5);
        assert_eq!(dst_mode, Some(2));
        assert_eq!(dst_val, Some(2.5));
        remap_mode_and_value(Some(8), &mut dst_mode, Some(0), &mut dst_val, 2.5);
        assert_eq!(dst_mode, Some(0));
        assert_eq!(dst_val, Some(0.0));
    }

    #[test]
    fn strided_copy_picks_first_of_each() {
        let src = [10, 99, 20, 99, 30, 99];
        let mut dst = [0; 6];
        strided_int_copy(&src, 2, &mut dst, 2, 3);
        assert_eq!(dst, [10, 0, 20, 0, 30, 0]);
    }

    #[test]
    fn animation_type_names() {
        assert_eq!(
            animation_type_for_class("hkWaveletSkeletalAnimation", |n| n.len() as i32),
            "HK_WAVELET_COMPRESSED_ANIMATION".len() as i32
        );
        assert_eq!(
            animation_type_for_class("other", |n| n.len() as i32),
            "HK_UNKNOWN_ANIMATION".len() as i32
        );
    }

    #[test]
    fn angles_convert_only_once() {
        let mut obj = OneTimeAngleObject {
            stored_flag: Some(false),
            cone_angle: Some(0.5),
            plane_max_angle: Some(2.0),
            plane_min_angle: Some(4.0),
        };
        convert_angles_once(&mut obj, |v| v.acos(), |v| v * 10.0);
        assert_eq!(obj.stored_flag, Some(true));
        assert_eq!(obj.plane_max_angle, Some(20.0));
        convert_angles_once(&mut obj, |_| 0.0, |_| 0.0);
        assert_eq!(obj.plane_max_angle, Some(20.0));
    }

    #[test]
    fn total_size_formula() {
        let mut total = Some(0i32);
        let mut max_bw = Some(0i8);
        compute_total_size(true, true, &mut total, Some(16), &mut max_bw, Some(10), Some(2), 3);
        // width=8, rest=8, packed=(16*8+7)/8+8=24, total=72
        assert_eq!(total, Some(72));
        assert_eq!(max_bw, Some(16));
    }
}

/// モーター添字の組み立て：列挙解決シームで得た添字位置へ各モーター値を置く。
pub fn assemble_motor_indices(
    twist_index: usize,
    plane_index: usize,
    cone_index: usize,
    twist_motor: i32,
    plane_motor: i32,
    cone_motor: i32,
) -> [i32; 3] {
    let mut motors = [0i32; 3];
    motors[twist_index] = twist_motor;
    motors[plane_index] = plane_motor;
    motors[cone_index] = cone_motor;
    motors
}

/// 配列への要素追加：容量不足なら拡張シームを呼び、末尾へ写して要素数を増やす。
pub fn append_entry<T: Clone>(
    data: &mut Vec<T>,
    capacity_flags: u32,
    entry: T,
    mut grow: impl FnMut(u32),
) {
    if data.len() as u32 == (capacity_flags & 0x3fff_ffff) {
        grow(64);
    }
    data.push(entry);
}

/// 本体生成の分岐：引数が無ければ新規、引数の印が 0 なら引数自身、
/// それ以外は新規に生成して引数側の初期化シームを通す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodySource {
    /// 引数なしで新規生成。
    NewWithoutArg,
    /// 引数自身を使う。
    ArgItself,
    /// 新規生成して引数で初期化。
    NewInitializedByArg,
}

/// 本体生成の分岐判定。
pub fn body_source(arg_present: bool, arg_flag_zero: bool) -> BodySource {
    if !arg_present {
        BodySource::NewWithoutArg
    } else if arg_flag_zero {
        BodySource::ArgItself
    } else {
        BodySource::NewInitializedByArg
    }
}

/// 四元数による点の変換の中核：保存四元数と入力から中間ベクトルを2段で作る。
/// 最終の合成呼び出しは名前つきシーム。
pub fn quaternion_point_core(stored: Vec4, input: Vec4, out: Vec4) -> (Vec4, Vec4) {
    let w = input.w;
    let t = w * w - 0.5;
    let mut a = Vec4::new(stored.x * t, stored.y * t, stored.z * t, stored.w * t);
    let dot = stored.x * input.x + stored.y * input.y + stored.z * input.z;
    a.x += input.x * dot;
    a.y += input.y * dot;
    a.z += input.z * dot;
    a.w += input.w * dot;
    let cross = input.cross(&stored);
    a.x += w * cross.x;
    a.y += w * cross.y;
    a.z += w * cross.z;
    a.w += w * 0.0;
    let b = Vec4::new(a.x + a.x + out.x, a.y + a.y + out.y, a.z + a.z + out.z, a.w + a.w + out.w);
    (a, b)
}

/// 運動種別変更の分岐：対象フラグがあり相手フラグが無い場合は付け替え準備、
/// 現在の種別と一致するか動的指定なら維持、それ以外は作り直し。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionChangePath {
    /// 付け替え準備経路。
    PrepareSwap,
    /// 維持経路。
    Keep,
    /// 作り直し経路。
    Rebuild,
}

/// 運動種別変更の分岐判定。動的種別の値は名前つきシーム引数。
pub fn motion_change_path(flag_a: bool, flag_b: bool, current_type: i32, mode: i32, dynamic_mode: i32) -> MotionChangePath {
    if flag_a && !flag_b {
        return MotionChangePath::PrepareSwap;
    }
    if current_type == mode || mode == dynamic_mode {
        MotionChangePath::Keep
    } else {
        MotionChangePath::Rebuild
    }
}

/// 色の尺度計算：参照先がある場合だけ、尺度と内部値を掛けた色を加える。
/// 係数2つは未解決定数のシーム引数。
pub fn scaled_color(color: Vec4, reference: Option<(f32, f32)>, coef_a: f32, coef_b: f32) -> Vec4 {
    let mut v = color;
    if let Some((child_scale, inner_value)) = reference {
        let s = coef_a * child_scale;
        v.x *= s;
        v.y *= s;
        v.z *= s;
        v.w *= s;
        let o = inner_value * coef_b;
        v.x += color.x * o;
        v.y += color.y * o;
        v.z += color.z * o;
        v.w += color.w * o;
    }
    v
}
