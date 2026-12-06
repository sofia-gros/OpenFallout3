//! 変換補間器の時刻範囲・更新・複製系 (G062 後半)。
use crate::b065_interp_a::{TransformDataModel, TransformInterpolatorModel, INVALID_FLOAT};
use crate::b065_common::{EventLog, Vec3};

/// キー列の抽象 (時刻取得シームを持つ)。
#[derive(Clone, Debug, Default)]
pub struct KeySeries {
    /// キー数
    pub count: u32,
    /// キー種別
    pub key_type: i32,
    /// 要素サイズ
    pub size: u8,
    /// 先頭キーの時刻
    pub first_time: f32,
    /// 末尾キーの時刻
    pub last_time: f32,
    /// オイラー軸別キー列 (種別 4 の回転用): (キー数, 先頭時刻, 末尾時刻)
    pub euler_axes: Vec<(u32, f32, f32)>,
}

fn fold_series(series: &KeySeries, begin: &mut f32, end: &mut f32, has: &mut bool) {
    if series.count > 0 {
        if series.first_time < *begin {
            *begin = series.first_time;
        }
        if series.last_time > *end {
            *end = series.last_time;
        }
        *has = true;
    }
}

/// キー時刻範囲: 位置→回転 (種別4は軸別)→スケールの順に先頭/末尾時刻で拡げる。
/// キーが1つもなければ両端を 0 にする。初期値は (+FLT_MAX, -FLT_MAX)。
pub fn key_time_range(pos: &KeySeries, rot: &KeySeries, scale: &KeySeries) -> (f32, f32) {
    let mut begin = crate::b065_interp_a::BEGIN_TIME_INIT;
    let mut end = INVALID_FLOAT;
    let mut has = false;
    fold_series(pos, &mut begin, &mut end, &mut has);
    if rot.count > 0 {
        if rot.key_type == 4 {
            for axis in &rot.euler_axes {
                let s = KeySeries { count: axis.0, first_time: axis.1, last_time: axis.2, ..Default::default() };
                fold_series(&s, &mut begin, &mut end, &mut has);
            }
        } else {
            fold_series(rot, &mut begin, &mut end, &mut has);
        }
    }
    fold_series(scale, &mut begin, &mut end, &mut has);
    if !has {
        begin = 0.0;
        end = 0.0;
    }
    (begin, end)
}

/// 補間結果の変換モデル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QuatTransformModel {
    /// 平行移動
    pub translate: Vec3,
    /// 回転 y 成分 (代表値)
    pub rotate_y: f32,
    /// スケール
    pub scale: f32,
}

/// 更新処理: ポーズ有効なら既定を返し時刻だけ更新する。同時刻なら既定を返し
/// 有効性で成否を決める。それ以外は位置→回転→スケールの順に補間シームを呼び、
/// 最終索引は位置補間が回転索引へ、回転補間が位置索引へ入る原典の対応で書き戻す。
#[allow(clippy::too_many_arguments)]
pub fn update_interpolator(
    m: &mut TransformInterpolatorModel,
    last_time: &mut f32,
    time: f32,
    default_tf: QuatTransformModel,
    valid: bool,
    pos: &KeySeries,
    rot: &KeySeries,
    scale: &KeySeries,
    interp: &dyn Fn(&KeySeries, u16) -> (Vec3, f32, f32, u32),
) -> (bool, QuatTransformModel) {
    if m.pose_valid {
        *last_time = time;
        return (true, default_tf);
    }
    if *last_time == time {
        return (valid, default_tf);
    }
    let mut tf = default_tf;
    if pos.count > 0 {
        let last = m.last_rotation_key_index;
        let (t, _, _, used) = interp(pos, last);
        tf.translate = t;
        m.last_rotation_key_index = used as u16;
    }
    if rot.count > 0 {
        let last = m.last_position_key_index;
        let (_, r, _, used) = interp(rot, last);
        tf.rotate_y = r;
        m.last_position_key_index = used as u16;
    }
    if scale.count > 0 {
        let last = m.last_scale_key_index;
        let (_, _, s, used) = interp(scale, last);
        tf.scale = s;
        m.last_scale_key_index = used as u16;
    }
    if !valid {
        return (false, tf);
    }
    *last_time = time;
    (true, tf)
}

/// 定数キー畳み込みの1チャンネル分: キーなし→既定が無効でなければ採用し
/// リセットシームを呼ぶ。全キー同値→その値を採用。違えば既定が有効な場合のみ採用。
pub fn collapse_channel<T: PartialEq + Copy>(
    values: &[T],
    key_type: i32,
    default_value: T,
    default_is_valid: bool,
    log: &mut EventLog,
    reset_event: &'static str,
) -> Option<T> {
    if values.is_empty() {
        log.push(reset_event);
        if default_is_valid {
            return Some(default_value);
        }
        return None;
    }
    let first = values[0];
    let mut constant = values.len() == 1 || key_type == 1 || key_type == 5;
    if !(values.len() == 1 || key_type == 1 || key_type == 5) {
        constant = false;
    }
    if !constant && (key_type == 1 || key_type == 5) {
        constant = true;
    }
    // 全同値走査は「定数候補」のときだけ意味を持つが、原典は種別 1/5 でも走査する。
    let mut all_same = true;
    for v in values.iter().skip(1) {
        if *v != first {
            all_same = false;
        }
    }
    let is_constant = if values.len() == 1 {
        true
    } else if key_type == 1 || key_type == 5 {
        all_same
    } else {
        false
    };
    let _ = constant;
    if is_constant {
        log.push(reset_event);
        return Some(first);
    }
    if default_is_valid {
        return Some(default_value);
    }
    None
}

/// 補間器の複製: 基底複製シーム→32バイト領域コピー→各フィールドを順にコピーする。
pub fn copy_interpolator(
    src: &TransformInterpolatorModel,
    dst: &mut TransformInterpolatorModel,
    block32: &mut [u8; 32],
    src_block32: &[u8; 32],
    log: &mut EventLog,
) {
    log.push("base.clone_object");
    *block32 = *src_block32;
    dst.data = src.data.clone();
    dst.default_translate = src.default_translate;
    dst.default_rotate_y = src.default_rotate_y;
    dst.default_scale = src.default_scale;
    dst.last_rotation_key_index = src.last_rotation_key_index;
    dst.last_position_key_index = src.last_position_key_index;
    dst.last_scale_key_index = src.last_scale_key_index;
}

/// 生成シーム結果を使うファクトリ: 確保できればデータなし補間器を返す。
pub fn create_interpolator(allocated: bool) -> Option<TransformInterpolatorModel> {
    if allocated {
        return Some(TransformInterpolatorModel::new_without_data());
    }
    None
}

/// 破棄: データの参照を減らし、基底破棄シーム、フラグ bit0 があれば解放シーム、自身を返す。
pub fn destroy_interpolator(
    m: &mut TransformInterpolatorModel,
    flags: u32,
    log: &mut EventLog,
) {
    if m.data.is_some() {
        log.push("data.dec_ref");
        m.data = None;
    }
    log.push("base.destroy");
    if flags & 1 != 0 {
        log.push("free_object");
    }
}

/// 複製生成: 新規補間器を作り複製して返す (確保シームは呼び出し側)。
pub fn clone_interpolator(
    src: &TransformInterpolatorModel,
    log: &mut EventLog,
) -> TransformInterpolatorModel {
    let mut dst = TransformInterpolatorModel::new_without_data();
    let mut b = [0u8; 32];
    copy_interpolator(src, &mut dst, &mut b, &[0u8; 32], log);
    dst
}

/// 閲覧用文字列の追加: 基底シーム→型名シーム→追加、続けて既定変換側の追加シーム。
/// 文字列配列が満杯なら Grow 相当の拡張シームを先に呼ぶ。
pub fn append_viewer_strings(count: u16, size: u16, grow_step: u16, log: &mut EventLog) {
    log.push("base.get_viewer_strings");
    log.push("type_name_string");
    if count >= size {
        log.push("strings.set_size_grow");
        let _ = grow_step + count;
    }
    log.push("strings.set_at");
    log.push("default_transform.get_viewer_strings");
    log.push("data.get_viewer_strings_via_vtable24");
}

/// シーケンス補間器生成: 基底生成シームの結果がありデータがあれば、
/// データ複製シーム→差し替え→最終索引3つを 0→新データの参照解放シーム、の順。
pub fn create_sequence_interpolator(
    has_base_result: bool,
    source_has_data: bool,
    new_data: Option<TransformDataModel>,
    log: &mut EventLog,
) -> Option<TransformInterpolatorModel> {
    if !has_base_result {
        return None;
    }
    let mut seq = TransformInterpolatorModel::new_without_data();
    if source_has_data {
        log.push("data.clone_for_time_range");
        seq.set_transform_data(new_data, log);
        seq.last_rotation_key_index = 0;
        seq.last_position_key_index = 0;
        seq.last_scale_key_index = 0;
        if seq.data.is_some() {
            log.push("new_data.dec_ref_destroy_if_zero");
        }
    }
    Some(seq)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_range() {
        let pos = KeySeries { count: 2, first_time: 1.0, last_time: 3.0, ..Default::default() };
        let rot = KeySeries { count: 0, ..Default::default() };
        let scale = KeySeries { count: 1, first_time: 0.5, last_time: 2.0, ..Default::default() };
        assert_eq!(key_time_range(&pos, &rot, &scale), (0.5, 3.0));
        let empty = KeySeries::default();
        assert_eq!(key_time_range(&empty, &empty, &empty), (0.0, 0.0));
        let euler = KeySeries { count: 3, key_type: 4, euler_axes: vec![(1, 2.0, 4.0), (0, 0.0, 0.0), (2, -1.0, 1.0)], ..Default::default() };
        assert_eq!(key_time_range(&empty, &euler, &empty), (-1.0, 4.0));
    }
    #[test]
    fn collapse() {
        let mut log = Vec::new();
        assert_eq!(collapse_channel(&[2.0f32, 2.0], 1, 9.0, true, &mut log, "reset"), Some(2.0));
        let mut log2 = Vec::new();
        assert_eq!(collapse_channel(&[2.0f32, 3.0], 1, 9.0, true, &mut log2, "reset"), Some(9.0));
        let mut log3 = Vec::new();
        assert_eq!(collapse_channel::<f32>(&[], 0, 9.0, false, &mut log3, "reset"), None);
        assert_eq!(log3, vec!["reset"]);
    }
    #[test]
    fn update_pose_and_same_time() {
        let mut m = TransformInterpolatorModel { pose_valid: true, ..Default::default() };
        let mut lt = 0.0f32;
        let tf = QuatTransformModel::default();
        let s = KeySeries::default();
        let interp = |_: &KeySeries, _: u16| (Vec3::default(), 0.0, 0.0, 0);
        let (ok, _) = update_interpolator(&mut m, &mut lt, 5.0, tf, false, &s, &s, &s, &interp);
        assert!(ok && lt == 5.0);
    }
    #[test]
    fn factory_destroy_clone() {
        assert!(create_interpolator(false).is_none());
        let mut m = create_interpolator(true).unwrap();
        let mut log = Vec::new();
        destroy_interpolator(&mut m, 1, &mut log);
        assert_eq!(log, vec!["base.destroy", "free_object"]);
        let src = TransformInterpolatorModel::new_with_transform(Vec3::new(1.0, 2.0, 3.0), 4.0, 5.0);
        let mut log2 = Vec::new();
        let c = clone_interpolator(&src, &mut log2);
        assert_eq!(c.default_translate, Vec3::new(1.0, 2.0, 3.0));
    }
}
