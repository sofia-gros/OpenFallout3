//! 四元数補間器の下書き。
//!
//! 回転キー列を保持し、時刻における四元数を返す本体群。キー列が
//! 全て同じ値なら値へ畳み込み、時刻が前回と同じなら保持値を
//! そのまま返す。

use crate::b035_transform_controller::Quat4;

/// 無効な四元数を表すセンチネル（データ表由来の名前つきシーム）。
pub const INVALID_QUATERNION: Quat4 = [f32::MAX, f32::MAX, f32::MAX, f32::MAX];

/// 四元数補間器の状態。
#[derive(Clone, Debug, PartialEq)]
pub struct QuaternionInterpolatorState {
    /// キーデータがあるかどうか。
    pub has_key_data: bool,
    /// 保持する四元数値。
    pub quaternion_value: Quat4,
    /// 前回評価した時刻。
    pub last_time: f32,
    /// 前回のキーインデックス。
    pub last_key_index: u32,
}

impl Default for QuaternionInterpolatorState {
    fn default() -> Self {
        Self {
            has_key_data: false,
            quaternion_value: INVALID_QUATERNION,
            last_time: 0.0,
            last_key_index: 0,
        }
    }
}

/// 既定値判定本体。キーデータがある場合は false。無い場合は
/// バウンドが既定と異なるかどうかのフック結果を返す。
pub fn quaternion_is_default(
    state: &QuaternionInterpolatorState,
    bound_differs_from_default: &mut dyn FnMut() -> bool,
) -> bool {
    if state.has_key_data {
        return false;
    }
    bound_differs_from_default()
}

/// キー列の畳み込み本体。キーデータが無い場合は何もしない。
/// キー数が 0 ならデータを破棄し値を無効値にする。キー数が
/// 1 でないか種別 4 の場合は、種別が 1 か 5 のときだけ全キー
/// 等値を確認し、全て等しい場合に限りデータを破棄して値を
/// 先頭キー値にする。
pub fn collapse_quaternion_interpolator(
    state: &mut QuaternionInterpolatorState,
    keys: Option<(Vec<Quat4>, u8)>,
) {
    let (keys, key_type) = match keys {
        None => return,
        Some(k) => k,
    };
    let num = keys.len();
    if num == 0 {
        state.has_key_data = false;
        state.quaternion_value = INVALID_QUATERNION;
        return;
    }
    let value = keys[0];
    if num != 1 || key_type == 4 {
        if key_type != 1 && key_type != 5 {
            return;
        }
        let mut all_equal = true;
        let mut i = 1;
        while all_equal && i < num {
            if keys[i] != value {
                all_equal = false;
            }
            i += 1;
        }
        if !all_equal {
            return;
        }
    }
    state.has_key_data = false;
    state.quaternion_value = value;
}

/// 有効時刻範囲の設定本体。回転データがあるときだけ設定フック
/// を開始時刻と最大距離で呼ぶ。
pub fn quaternion_set_active_time_range(
    has_rot_data: bool,
    start_time: f32,
    max_distance: f32,
    apply: &mut dyn FnMut(f32, f32),
) {
    if has_rot_data {
        apply(start_time, max_distance);
    }
}

/// ストリーム保存本体。基底保存フック、四元数保存フック、
/// リンク保存フックの順に呼ぶ。
pub fn quaternion_save_to_stream(
    base_save: &mut dyn FnMut(),
    quat_save: &mut dyn FnMut(),
    save_link: &mut dyn FnMut(),
) {
    base_save();
    quat_save();
    save_link();
}

/// キー範囲の取得本体。データが無い場合は (0, 0)。種別 4 の
/// 場合は 3 トラック全ての先頭・末尾時刻から最小・最大を取る。
/// それ以外は単一トラックの先頭・末尾時刻を返す。
pub fn quaternion_get_key_range(
    single_track: Option<&[f32]>,
    three_tracks: Option<[&[f32]; 3]>,
    key_type: u8,
) -> (f32, f32) {
    if key_type == 4 {
        if let Some(tracks) = three_tracks {
            let mut lo = f32::MAX;
            let mut hi = -f32::MAX;
            for track in tracks.iter() {
                if track.is_empty() {
                    continue;
                }
                let first = track[0];
                if first < lo {
                    lo = first;
                }
                let last = track[track.len() - 1];
                if last > hi {
                    hi = last;
                }
            }
            return (lo, hi);
        }
        return (0.0, 0.0);
    }
    match single_track {
        Some(times) if !times.is_empty() => (times[0], times[times.len() - 1]),
        _ => (0.0, 0.0),
    }
}

/// 補間器の複製本体。生成フックで結果を作り、キーデータがある
/// ときだけコピーフックで複製先へ写し、参照の付け替えと解放
/// を行う（部分着地：生成とコピーは名前つきシーム）。
pub fn interpolate_quaternion_copy(
    has_key_data: bool,
    create: &mut dyn FnMut() -> QuaternionInterpolatorState,
    copy_to: &mut dyn FnMut(&mut QuaternionInterpolatorState),
) -> QuaternionInterpolatorState {
    let mut result = create();
    if has_key_data {
        copy_to(&mut result);
    }
    result
}

/// 時刻における四元数の取得本体。時刻が前回と同じなら保持値を
/// 出力し、保持値が無効値なら false、有効なら true を返す。
/// 時刻が変わった場合はキー評価フックで保持値を更新し、
/// 無効値なら false、そうでなければ出力へ写して前回時刻を
/// 更新し true を返す。
pub fn get_quaternion_at_time(
    state: &mut QuaternionInterpolatorState,
    time: f32,
    evaluate: &mut dyn FnMut(f32, &mut u32) -> Option<Quat4>,
    out: &mut Quat4,
) -> bool {
    if time == state.last_time {
        *out = state.quaternion_value;
        if state.quaternion_value == INVALID_QUATERNION {
            return false;
        }
        return true;
    }
    if let Some(v) = evaluate(time, &mut state.last_key_index) {
        state.quaternion_value = v;
    }
    if state.quaternion_value == INVALID_QUATERNION {
        return false;
    }
    *out = state.quaternion_value;
    state.last_time = time;
    true
}

/// 生成本体。確保フックが成功したときだけ、値を無効四元数、
/// 追加語を 0 で初期化した状態を返す（部分着地：確保は
/// 名前つきシーム）。
pub fn create_quaternion_interpolator(
    allocated: bool,
) -> Option<QuaternionInterpolatorState> {
    if !allocated {
        return None;
    }
    Some(QuaternionInterpolatorState::default())
}

/// 複製本体。生成フックで複製先を作り、メンバコピーフックへ
/// 複製文脈を渡して複製先を返す。
pub fn clone_quaternion_interpolator<T>(
    create: &mut dyn FnMut() -> T,
    copy_members: &mut dyn FnMut(&mut T),
) -> T {
    let mut clone = create();
    copy_members(&mut clone);
    clone
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapse_zero_keys_invalidates() {
        let mut s = QuaternionInterpolatorState { has_key_data: true, ..Default::default() };
        collapse_quaternion_interpolator(&mut s, Some((vec![], 1)));
        assert!(!s.has_key_data);
        assert_eq!(s.quaternion_value, INVALID_QUATERNION);
    }

    #[test]
    fn collapse_all_equal_type1_folds() {
        let q = [0.0, 0.0, 0.0, 1.0];
        let mut s = QuaternionInterpolatorState { has_key_data: true, ..Default::default() };
        collapse_quaternion_interpolator(&mut s, Some((vec![q, q, q], 1)));
        assert!(!s.has_key_data);
        assert_eq!(s.quaternion_value, q);
        // 種別 2 は畳み込まない。
        let mut s2 = QuaternionInterpolatorState { has_key_data: true, ..Default::default() };
        collapse_quaternion_interpolator(&mut s2, Some((vec![q, q], 2)));
        assert!(s2.has_key_data);
        // 値が異なれば畳み込まない。
        let mut s3 = QuaternionInterpolatorState { has_key_data: true, ..Default::default() };
        collapse_quaternion_interpolator(&mut s3, Some((vec![q, [1.0, 0.0, 0.0, 0.0]], 5)));
        assert!(s3.has_key_data);
    }

    #[test]
    fn key_range_three_tracks_and_single() {
        let a = [1.0f32, 4.0];
        let b = [0.5f32, 3.0];
        let c = [2.0f32, 9.0];
        assert_eq!(quaternion_get_key_range(None, Some([&a, &b, &c]), 4), (0.5, 9.0));
        assert_eq!(quaternion_get_key_range(Some(&a), None, 1), (1.0, 4.0));
        assert_eq!(quaternion_get_key_range(None, None, 1), (0.0, 0.0));
    }

    #[test]
    fn get_at_time_uses_cache_when_time_unchanged() {
        let mut s = QuaternionInterpolatorState {
            quaternion_value: [0.0, 0.0, 0.0, 1.0],
            last_time: 2.0,
            ..Default::default()
        };
        let mut out = [9.0; 4];
        let ok = get_quaternion_at_time(&mut s, 2.0, &mut |_, _| panic!("no eval"), &mut out);
        assert!(ok);
        assert_eq!(out, [0.0, 0.0, 0.0, 1.0]);
        let ok = get_quaternion_at_time(
            &mut s,
            3.0,
            &mut |_, _| Some([1.0, 0.0, 0.0, 0.0]),
            &mut out,
        );
        assert!(ok);
        assert_eq!(s.last_time, 3.0);
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0]);
    }
}
