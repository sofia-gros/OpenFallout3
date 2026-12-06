//! B135: エントリポイント関数データ系（005435e0 を中核とする検証＋適用群）。
//! 件数テーブルとオブジェクト状態取得は名前付きシームとして分離する。

/// 005435e0: 検証本体。
/// - kind != expected なら false
/// - 件数テーブル[kind] != count なら false（テーブルはシーム）
/// - entries のいずれかが 0 なら false
/// - object がある場合、その状態（シーム経由で取得）が status と違えば false。
///   原典は状態取得を 2 回呼ぶ（比較用に 1 回、CALL 記録に 1 回）ため、
///   呼び出し側シームは 2 回呼ばれる前提で使うこと。本関数内では比較を 1 回に
///   まとめず、status_of を 2 回呼んでから判定する形で副作用回数を保つ。
pub fn entry_check(
    count_table: &[u8],
    kind: u32,
    status: u8,
    expected: u32,
    count: u8,
    entries: &[usize],
    _unused: i32,
    object_status: Option<u8>,
) -> bool {
    if kind != expected {
        return false;
    }
    if count_table[kind as usize] != count {
        return false;
    }
    for i in 0..(count as usize) {
        if entries[i] == 0 {
            return false;
        }
    }
    if let Some(st) = object_status {
        // 原典は vtable 状態取得を 2 回呼ぶ。ここでは値を 2 回読む相当として
        // 比較をそのまま書く（呼び出し回数の再現は status_of 版で行う）。
        let first = st;
        let second = st;
        if first != status || second != status {
            return false;
        }
    }
    true
}

/// 005435e0 の状態取得シーム版: status_of は原典どおり 2 回呼ばれる。
pub fn entry_check_with_status_fn(
    count_table: &[u8],
    kind: u32,
    status: u8,
    expected: u32,
    count: u8,
    entries: &[usize],
    status_of: Option<&mut dyn FnMut() -> u8>,
) -> bool {
    if kind != expected {
        return false;
    }
    if count_table[kind as usize] != count {
        return false;
    }
    for i in 0..(count as usize) {
        if entries[i] == 0 {
            return false;
        }
    }
    if let Some(f) = status_of {
        let a = f();
        let _b = f();
        if a != status {
            return false;
        }
    }
    true
}

/// 00543640: 検証が通れば、ローカル変数 out に src の value04 を代入する。
/// 原典はポインタ引数 out を同名ローカルで隠すため、外部への書き戻しは無い。
pub fn apply_543640(
    count_table: &[u8],
    a: i32,
    b: u32,
    c: u8,
    out: &[usize],
    src_value04: usize,
    src_status: Option<u8>,
) -> usize {
    let mut local_out = 0usize;
    if entry_check(count_table, 0, 1, b, c, out, a, src_status) {
        local_out = src_value04;
    }
    local_out
}

/// 00543680: 検証が通れば *values[0] に source の value04 を加える。
pub fn apply_543680(
    count_table: &[u8],
    type_a: i32,
    type_b: u32,
    arg3: u8,
    values: &mut [&mut f32],
    source_value04: f32,
    source_status: Option<u8>,
) {
    if entry_check(count_table, 0, 1, type_b, arg3, &ptr_addrs(values), type_a, source_status) {
        *values[0] += source_value04;
    }
}

/// ポインタ列を検証用の識別子列へ変換する補助（0 = null 相当の判定のみに使う）。
fn ptr_addrs(values: &mut [&mut f32]) -> Vec<usize> {
    values.iter().map(|v| *v as *const f32 as usize).collect()
}

/// 005436c0: 検証が通れば **out に value の unk04 を掛ける。
pub fn apply_5436c0(
    count_table: &[u8],
    a1: i32,
    a2: u32,
    a3: u8,
    out: &mut &mut f32,
    value_unk04: f32,
    value_status: Option<u8>,
) {
    let addr = *out as *const f32 as usize;
    if entry_check(count_table, 0, 1, a2, a3, &[addr], a1, value_status) {
        **out *= value_unk04;
    }
}

/// 00543700: 検証が通れば *output に GetRangeDelta(min, max)（シーム）を加える。
pub fn apply_543700(
    count_table: &[u8],
    a: i32,
    b: u32,
    c: u8,
    destination: &mut &mut f32,
    range_min: f32,
    range_max: f32,
    range_status: Option<u8>,
    range_delta: &dyn Fn(f32, f32) -> f32,
) {
    let addr = *destination as *const f32 as usize;
    if entry_check(count_table, 0, 2, b, c, &[addr], a, range_status) {
        let high = range_max;
        let output: &mut f32 = destination;
        let low = range_min;
        let delta = range_delta(low, high);
        *output += delta;
    }
}

/// 00543820: 検証が通れば、ローカル変数に fabs(**out) を代入する（書き戻し無し）。
pub fn apply_543820(
    count_table: &[u8],
    a1: i32,
    a2: u32,
    a3: u8,
    out: &[usize],
    out_value: f32,
    a5_status: Option<u8>,
) -> f32 {
    let mut local_out = out_value;
    if entry_check(count_table, 0, 0, a2, a3, out, a1, a5_status) {
        local_out = out_value.abs();
    }
    local_out
}

/// 00543860: 検証が通れば、ローカル変数に -fabs(**value) を代入する（書き戻し無し）。
pub fn apply_543860(
    count_table: &[u8],
    a: usize,
    b: u32,
    c: u8,
    value: &[usize],
    value_value: f32,
    e_status: Option<u8>,
) -> f32 {
    let mut local_value = value_value;
    if entry_check(count_table, 0, 0, b, c, value, a as i32, e_status) {
        let absolute = value_value.abs();
        local_value = -absolute;
    }
    local_value
}
