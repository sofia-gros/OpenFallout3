//! float キー補間の下書き。
//!
//! 補間の中核: 件数 1 または時刻が無効センチネルなら先頭キーの値。前回
//! インデックスから開始し、時刻が前回キーより前なら先頭へ戻し、線形に
//! 走査して区間を見つけ、型別補間ディスパッチで値を得る。区間がなければ
//! 最後のキーの値。時刻範囲の外側は端のキー値でクランプする。

use crate::b027_anim_common::INVALID_FLOAT;

/// 時刻つき float キー（時刻・値）。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FloatKey {
    /// キー時刻。
    pub time: f32,
    /// キー値。
    pub value: f32,
    /// 追加フィールド 1（等値比較の対象）。
    pub field_08: f32,
    /// 追加フィールド 2（等値比較の対象）。
    pub field_0c: f32,
}

/// キー補間の中核トレース。
///
/// `interp_dispatch` は型別補間関数のシームで、区間パラメータ t と
/// 両端キーを受けて補間値を返す。戻り値は補間結果で、`last_index` は
/// 見つかった区間の開始インデックスへ更新される。
pub fn interpolate_key(
    time: f32,
    keys: &[FloatKey],
    last_index: &mut u32,
    interp_dispatch: &mut dyn FnMut(f32, &FloatKey, &FloatKey) -> f32,
) -> f32 {
    let count = keys.len() as u32;
    if count == 1 || time == INVALID_FLOAT {
        return keys[0].value;
    }
    let end = count - 1;
    let mut last = *last_index;
    let mut last_time = keys[last as usize].time;
    if time < last_time {
        last = 0;
        last_time = keys[0].time;
    }
    let mut next_time = 0.0f32;
    let mut next = last + 1;
    while next <= end {
        next_time = keys[next as usize].time;
        if time <= next_time {
            break;
        }
        last_time = next_time;
        last += 1;
        next += 1;
    }
    let result = if next < count {
        let t = (time - last_time) / (next_time - last_time);
        interp_dispatch(t, &keys[last as usize], &keys[next as usize])
    } else {
        keys[last as usize].value
    };
    *last_index = last;
    result
}

/// 時刻での値取得トレース: キーがなければ既定値センチネル、最初のキー
/// より前なら最初の値、最後のキーより後なら最後の値、それ以外は補間。
pub fn get_value_at_time(
    time: f32,
    keys: &[FloatKey],
    interp_dispatch: &mut dyn FnMut(f32, &FloatKey, &FloatKey) -> f32,
) -> f32 {
    if !keys.is_empty() {
        if time < keys[0].time {
            return keys[0].value;
        }
        let last = &keys[keys.len() - 1];
        if time > last.time {
            return last.value;
        }
        let mut last_idx = 0u32;
        return interpolate_key(time, keys, &mut last_idx, interp_dispatch);
    }
    INVALID_FLOAT
}

/// キー等値比較トレース: 基底レコード等値シームが真で、追加 2 フィールドが
/// どちらも一致するときだけ真。
pub fn float_keys_equal(a: &FloatKey, b: &FloatKey, records_equal: &mut dyn FnMut(&FloatKey, &FloatKey) -> bool) -> bool {
    if !records_equal(a, b) {
        return false;
    }
    a.field_08 == b.field_08 && a.field_0c == b.field_0c
}

/// float キー操作テーブルの登録モデル（スロット 0 のみトレースに現れる）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloatKeyOpsTable {
    /// 登録済みフラグ。
    pub registered: bool,
    /// コピー関数スロット（スロット 0 は空）。
    pub curves_copy: [Option<u32>; 1],
    /// 補間関数スロット 1（スロット 0 は空）。
    pub interp1: [Option<u32>; 1],
    /// 補間関数スロット 2（スロット 0 は空）。
    pub interp2: [Option<u32>; 1],
    /// 3 次補間スロット（スロット 0 は空）。
    pub cubic: [Option<u32>; 1],
    /// 生成関数スロット。
    pub create: [Option<&'static str>; 1],
    /// 削除関数スロット。
    pub delete: [Option<&'static str>; 1],
    /// 等値関数スロット。
    pub equal: [Option<&'static str>; 1],
    /// 保存関数スロット。
    pub save: [Option<&'static str>; 1],
    /// 複写関数スロット。
    pub copy: [Option<&'static str>; 1],
    /// キー要素サイズ（スロット 0 は 8）。
    pub key_size: [u8; 1],
    /// 挿入関数スロット。
    pub insert: [Option<&'static str>; 1],
    /// 補間関数スロット。
    pub interp: [Option<&'static str>; 1],
    /// ポーズ判定スロット。
    pub is_posed: [Option<&'static str>; 1],
}

/// 登録トレース: 未登録なら全スロットをトレース順に設定して 1 を返し、
/// 登録済みなら何もせず 0 を返す。
pub fn register_float_key_ops(table: &mut FloatKeyOpsTable) -> i32 {
    if table.registered {
        return 0;
    }
    table.registered = true;
    table.curves_copy[0] = None;
    table.interp1[0] = None;
    table.interp2[0] = None;
    table.cubic[0] = None;
    table.create[0] = Some("CreateFloatKeys");
    table.delete[0] = Some("DeleteFloatKeys");
    table.equal[0] = Some("EqualFloatKeys");
    table.save[0] = Some("SaveFloatKeys");
    table.copy[0] = Some("CopyFloatKeys");
    table.key_size[0] = 8;
    table.insert[0] = Some("InsertFloatKey");
    table.interp[0] = Some("InterpFloatKey");
    table.is_posed[0] = Some("IsPosedFloatKey");
    1
}

/// ストリーム読み取りトレース: 入力シームで 4 バイトを読み、読み取り
/// バイト数だけ入力位置を進める（読み取り結果を位置へ加算）。
pub fn read_float_from_stream(read: &mut dyn FnMut(&mut [u8; 4]) -> usize, position: &mut usize) -> f32 {
    let mut buf = [0u8; 4];
    let size = read(&mut buf);
    *position += size;
    f32::from_le_bytes(buf)
}

/// ストリーム書き出しトレース: 基底コールバックシーム→出力シームで
/// 4 バイトを書き、書き込みバイト数だけ出力位置を進める。
pub fn write_float_to_stream(
    base_callback: &mut dyn FnMut(),
    write: &mut dyn FnMut(&[u8; 4]) -> usize,
    position: &mut usize,
    value: f32,
) {
    base_callback();
    let buf = value.to_le_bytes();
    let size = write(&buf);
    *position += size;
}

/// 保持オブジェクトの読み込みトレース: 基底シンクシーム→入力から
/// 保持 float を 4 バイト読む。
pub fn holder_load_float(base_sink: &mut dyn FnMut(), read: &mut dyn FnMut(&mut [u8; 4]) -> usize, position: &mut usize) -> f32 {
    base_sink();
    read_float_from_stream(read, position)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys() -> Vec<FloatKey> {
        vec![
            FloatKey { time: 0.0, value: 0.0, ..Default::default() },
            FloatKey { time: 1.0, value: 10.0, ..Default::default() },
            FloatKey { time: 3.0, value: 30.0, ..Default::default() },
        ]
    }

    fn lerp(t: f32, a: &FloatKey, b: &FloatKey) -> f32 {
        a.value + t * (b.value - a.value)
    }

    #[test]
    fn interpolate_mid_segment() {
        let ks = keys();
        let mut idx = 0;
        // 時刻 2.0 は区間 [1,3] の t=0.5 → 20
        let v = interpolate_key(2.0, &ks, &mut idx, &mut lerp);
        assert_eq!(v, 20.0);
        assert_eq!(idx, 1);
    }

    #[test]
    fn interpolate_single_key_and_sentinel() {
        let ks = vec![FloatKey { time: 5.0, value: 7.0, ..Default::default() }];
        let mut idx = 0;
        assert_eq!(interpolate_key(9.0, &ks, &mut idx, &mut lerp), 7.0);
        let ks = keys();
        assert_eq!(interpolate_key(INVALID_FLOAT, &ks, &mut idx, &mut lerp), 0.0);
    }

    #[test]
    fn interpolate_resets_when_time_goes_back() {
        let ks = keys();
        let mut idx = 2;
        let v = interpolate_key(0.5, &ks, &mut idx, &mut lerp);
        assert_eq!(v, 5.0);
        assert_eq!(idx, 0);
    }

    #[test]
    fn get_value_clamps_outside_range() {
        let ks = keys();
        assert_eq!(get_value_at_time(-1.0, &ks, &mut lerp), 0.0);
        assert_eq!(get_value_at_time(99.0, &ks, &mut lerp), 30.0);
        assert_eq!(get_value_at_time(0.0, &[], &mut lerp), INVALID_FLOAT);
    }

    #[test]
    fn register_is_idempotent() {
        let mut table = FloatKeyOpsTable::default();
        assert_eq!(register_float_key_ops(&mut table), 1);
        assert_eq!(table.key_size[0], 8);
        assert_eq!(table.create[0], Some("CreateFloatKeys"));
        assert_eq!(register_float_key_ops(&mut table), 0);
    }

    #[test]
    fn stream_round_trip_advances_position() {
        let mut pos = 0usize;
        let mut store = [0u8; 4];
        write_float_to_stream(&mut || {}, &mut |buf| { store = *buf; 4 }, &mut pos, 2.5);
        assert_eq!(pos, 4);
        let mut pos2 = 0usize;
        let v = read_float_from_stream(&mut |buf| { *buf = store; 4 }, &mut pos2);
        assert_eq!(v, 2.5);
        assert_eq!(pos2, 4);
    }

    #[test]
    fn equal_requires_extra_fields() {
        let a = FloatKey { time: 0.0, value: 1.0, field_08: 2.0, field_0c: 3.0 };
        let mut b = a;
        assert!(float_keys_equal(&a, &b, &mut |_, _| true));
        b.field_0c = 4.0;
        assert!(!float_keys_equal(&a, &b, &mut |_, _| true));
        assert!(!float_keys_equal(&a, &a, &mut |_, _| false));
    }
}
