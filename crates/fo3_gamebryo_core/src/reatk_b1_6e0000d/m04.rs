//! m04: スケール付き値計算（2変種）・メンバ値取得・int値変更（別変種）。

/// 0x006fb2e0: allow = !check()。値が -1.0 のときだけ補充し、
/// 計算 seam へ (値, allow, query218, check2, query358) を渡し、
/// scale があればその係数（dc 相当）を結果へ掛けて返す。
#[allow(clippy::too_many_arguments)]
pub fn compute_value_scaled_a(
    value: &mut f32,
    check: &mut dyn FnMut() -> bool,
    fetch_inventory_value: &mut dyn FnMut() -> f32,
    compute: &mut dyn FnMut(f32, bool, u32, bool, bool) -> f32,
    query218: &mut dyn FnMut() -> u32,
    check2: &mut dyn FnMut() -> bool,
    query358: &mut dyn FnMut() -> bool,
    scale_factor: &mut dyn FnMut() -> Option<f32>,
) -> f32 {
    let allow = !check();
    if *value == -1.0 {
        *value = fetch_inventory_value();
    }
    let v = *value;
    let mut result = compute(v, allow, query218(), check2(), query358());
    if let Some(factor) = scale_factor() {
        result *= factor;
    }
    result
}

/// 0x006fb200: first = check2() を最初に取り、allow = !check()。
/// 値が -1.0 のときだけ補充し、計算 seam へ (値, first, allow, query218, query358) を渡し、
/// scale があればその係数（d8 相当）を結果へ掛けて返す。
#[allow(clippy::too_many_arguments)]
pub fn compute_value_scaled_b(
    value: &mut f32,
    check2: &mut dyn FnMut() -> bool,
    check: &mut dyn FnMut() -> bool,
    fetch_inventory_value: &mut dyn FnMut() -> f32,
    compute: &mut dyn FnMut(f32, bool, bool, u32, bool) -> f32,
    query218: &mut dyn FnMut() -> u32,
    query358: &mut dyn FnMut() -> bool,
    scale_factor: &mut dyn FnMut() -> Option<f32>,
) -> f32 {
    let first = check2();
    let allow = !check();
    if *value == -1.0 {
        *value = fetch_inventory_value();
    }
    let v = *value;
    let mut result = compute(v, first, allow, query218(), query358());
    if let Some(factor) = scale_factor() {
        result *= factor;
    }
    result
}

/// 0x006f39a0: other が無ければ自分の input を使い、その先頭要素の item を取り、
/// キャストして型付きメンバの値を返す（原典はそのポインタを返す）。
pub fn member_value(
    other: Option<u32>,
    own_input: u32,
    get_item: &mut dyn FnMut(u32, i32) -> u32,
    cast_item: &mut dyn FnMut(u32) -> u32,
    read_member: &mut dyn FnMut(u32) -> i32,
) -> i32 {
    let input = other.unwrap_or(own_input);
    let item = get_item(input, 0);
    let casted = cast_item(item);
    read_member(casted)
}

/// 0x006fad30: int 値変更の別変種。key=22 で負 delta かつ許可述語が偽なら即帰り、
/// 定義の disabled でも即帰る。delta を調整し、旧値を取り、
/// receiver があれば変更通知し、key=16 で負なら damage を受け、
/// modified 0x200000 を立て、最後に (key, 旧値, delta, source) を通知する。
/// ※ receiver 通知は receiver 存在時のみ（seam 側で存在を表す）。
#[allow(clippy::too_many_arguments)]
pub fn modify_actor_value_int_alt(
    key: u32,
    delta: i32,
    source: Option<u32>,
    definition_flags: u32,
    allowed: &mut dyn FnMut() -> bool,
    adjust_delta: &mut dyn FnMut(u32, i32, Option<u32>) -> i32,
    has_base: &mut dyn FnMut(u32) -> bool,
    base_value: &mut dyn FnMut(u32) -> f32,
    receiver_change: &mut dyn FnMut(u32, i32),
    on_damage: &mut dyn FnMut(Option<u32>, f32),
    mark_modified: &mut dyn FnMut(u32),
    notify_final: &mut dyn FnMut(u32, f32, f32, Option<u32>),
) {
    if key == 22 && delta < 0 && !allowed() {
        return;
    }
    if ((definition_flags >> 8) as u8) & 1 == 1 {
        return;
    }
    let delta = adjust_delta(key, delta, source);
    let previous = if has_base(key) { base_value(key) } else { 0.0 };
    receiver_change(key, delta);
    if key == 16 && delta < 0 {
        on_damage(source, delta as f32);
    }
    mark_modified(0x200000);
    notify_final(key, previous, delta as f32, source);
}

