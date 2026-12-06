//! アニメーションキーのスロット状態更新と時間窓コピー。

use super::b039_float_data::{FloatKeyData, KEY_TYPE_EULER};

/// スロット状態の再帰更新。
///
/// 型が汎用キー列 (4) の場合は 3 チャンネル分の再帰が原典側の
/// 状態構造に依存するため `callback` シーム側の扱いに委ね、
/// ここでは通常パスのみを行う: 状態が 1 で先頭キーの時刻が
/// `value_a` と一致すれば何もせず、そうでなければコールバックを
/// `value_a`、`value_b` の順に 2 回呼ぶ。
pub fn update_slot_states(
    _slot_group: i32,
    _key_type: i32,
    keys: &mut Option<Vec<u8>>,
    state: &mut i32,
    value_a: f32,
    value_b: f32,
    callback: &mut dyn FnMut(f32, &mut Option<Vec<u8>>, &mut i32),
) {
    if *state == 1 {
        if let Some(bytes) = keys.as_ref() {
            if bytes.len() >= 4 {
                let first = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                if first == value_a {
                    return;
                }
            }
        }
    }
    callback(value_a, keys, state);
    callback(value_b, keys, state);
}

/// 時間窓コピー。`[min, max]` の範囲内にあるキーを切り出す。
///
/// 先頭 f32 が時刻であるキー列を走査し、時刻が `min` 未満のキーを飛ばし、
/// `max` を超えた時点で走査を打ち切る。切り出したキーの時刻は
/// `min` を引いて詰め直す。型が汎用キー列 (4) の場合は
/// `euler_copy` シームへ委ねる。
#[allow(clippy::too_many_arguments)]
pub fn copy_key_window(
    _group: i32,
    key_type: i32,
    keys: Option<&[u8]>,
    count: u32,
    key_data_size: u8,
    min: f32,
    max: f32,
    euler_copy: &mut dyn FnMut(&FloatKeyData, f32, f32) -> (Option<Vec<u8>>, u32),
) -> (Option<Vec<u8>>, u32) {
    if key_type == KEY_TYPE_EULER {
        let probe = FloatKeyData {
            keys: keys.map(|k| k.to_vec()),
            num_keys: count,
            key_type,
            key_data_size,
        };
        return euler_copy(&probe, min, max);
    }
    let stride = key_data_size as usize;
    let source = match keys {
        Some(k) => k,
        None => return (None, 0),
    };
    let read_time = |i: u32| -> f32 {
        let off = stride * i as usize;
        f32::from_le_bytes([
            source[off],
            source[off + 1],
            source[off + 2],
            source[off + 3],
        ])
    };
    let mut out_count = 0u32;
    for i in 0..count {
        let t = read_time(i);
        if !(t < min) {
            if t > max {
                break;
            }
            out_count += 1;
        }
    }
    if out_count != 0 {
        let mut out = Vec::with_capacity(stride * out_count as usize);
        let mut written = 0u32;
        for i in 0..count {
            let off = stride * i as usize;
            let t = read_time(i);
            if !(t < min) {
                if t > max {
                    break;
                }
                out.extend_from_slice(&source[off..off + stride]);
                let dst_off = stride * written as usize;
                out[dst_off..dst_off + 4].copy_from_slice(&(t - min).to_le_bytes());
                written += 1;
            }
        }
        (Some(out), written)
    } else {
        (None, 0)
    }
}
