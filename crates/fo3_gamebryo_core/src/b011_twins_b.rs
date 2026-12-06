//! B011 ドラフト: 小規模ファイル群 (f3twins) の要素処理その2。
//!
//! 根拠はステップ1監査台帳の要素トレース。未モデル化の呼び出し先は
//! クロージャ/トレイトとして受ける。

/// オブジェクト取得その2 (台帳 G042:15)。
/// 対象が null なら 0。カテゴリフラグが特殊値 (0x40000) でなければ
/// 直接経路と間接経路を試し、特殊値なら引数1でフォールバックする。
/// 取得できたら結果のフラグ設定 (0x8000) を行う。
#[allow(clippy::too_many_arguments)]
pub fn acquire_object_b(
    has_target: bool,
    category_flags: u32,
    has_sub: bool,
    sub_present: bool,
    direct_create: &mut dyn FnMut() -> u32,
    indirect_check: &mut dyn FnMut() -> Option<u32>,
    fallback: &mut dyn FnMut(i32) -> u32,
    fallback_arg: i32,
    cleanup: &mut dyn FnMut(),
    set_result_flag: &mut dyn FnMut(u32),
) -> u32 {
    let mut result = 0u32;
    if has_target {
        if (category_flags & 0xf_0000) != 0x4_0000 {
            if has_sub && sub_present {
                result = direct_create();
            } else {
                let indirect = indirect_check();
                if let Some(found) = indirect {
                    result = found;
                }
                if result == 0 {
                    result = fallback(fallback_arg);
                    if indirect.is_some() {
                        cleanup();
                    }
                }
            }
        } else {
            result = fallback(1);
        }
        if result != 0 {
            set_result_flag(result);
        }
    }
    result
}

/// 状態の転送その1 (台帳 G042:303)。
/// フラグの bit5 が立てば固定値を設定する。そうでなく、チェックが真で
/// 対象が無いか対象の判定が偽なら戻る。その後、対象があれば問い合わせて転送する。
pub struct ForwardStateA {
    /// フラグ
    pub flags: u32,
    /// 転送値フィールド
    pub value_field: f32,
    /// 対象が存在するか
    pub has_target: bool,
    /// 対象の判定結果
    pub target_check: bool,
    /// 問い合わせ対象が存在するか
    pub has_query: bool,
}

/// 転送処理。固定値・チェック・問い合わせ・転送はクロージャで受ける。
pub fn forward_value_a(
    state: &mut ForwardStateA,
    fixed_value: f32,
    check_fn: &mut dyn FnMut(f32) -> bool,
    query_fn: &mut dyn FnMut(f32) -> Option<u32>,
    apply_fn: &mut dyn FnMut(u32),
    input: f32,
) {
    if (state.flags >> 5) as u8 & 1 != 0 {
        state.value_field = fixed_value;
    } else if check_fn(input) && (!state.has_target || !state.target_check) {
        return;
    }
    if state.has_query {
        // 原典のローカル変数を経由して転送する。
        if let Some(local) = query_fn(state.value_field) {
            apply_fn(local);
        }
    }
}

/// 状態の転送その2 (台帳 G042:304)。
/// 値フィールドが非0なら2つの仮想呼び出しを行い、最後に基底処理を呼ぶ。
pub fn forward_value_b(
    value_present: bool,
    call_first: &mut dyn FnMut(),
    call_second: &mut dyn FnMut(),
    call_base: &mut dyn FnMut(),
) {
    if value_present {
        call_first();
        call_second();
    }
    call_base();
}

/// スロット列への一括呼び出し (台帳 G042:305)。3スロットを順に呼ぶ。
pub fn call_three_slots(call_slot: &mut dyn FnMut(usize)) {
    for i in 0..3 {
        call_slot(i);
    }
}

/// 複合状態の更新 (台帳 G042:315)。
/// 値があれば7要素の2列へ仮想呼び出しを行い、次に3要素の2列へ
/// 別種の仮想呼び出しを行い、最後に基底処理を呼ぶ。
pub fn composite_update(
    value_present: bool,
    first_group: &[Option<u32>; 7],
    second_group: &[Option<u32>; 7],
    third_group: &[Option<u32>; 3],
    fourth_group: &[Option<u32>; 3],
    call_a: &mut dyn FnMut(u32),
    call_b: &mut dyn FnMut(u32),
    call_base: &mut dyn FnMut(),
) {
    if value_present {
        for item in first_group.iter().flatten() {
            call_a(*item);
        }
        for item in second_group.iter().flatten() {
            call_a(*item);
        }
    }
    for i in 0..3 {
        if let Some(item) = third_group[i] {
            call_b(item);
        }
        if let Some(item) = fourth_group[i] {
            call_b(item);
        }
    }
    call_base();
}

/// 8要素データの構築 (台帳 G042:317)。
/// フラグを 0 にし、8つの float を 0.0 にし、個数フィールドへ 8 を入れる。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EightFloatData {
    /// フラグ
    pub flag: u32,
    /// 個数
    pub count: u32,
    /// 値列
    pub values: [f32; 8],
}

impl Default for EightFloatData {
    fn default() -> Self {
        Self::new()
    }
}

impl EightFloatData {
    /// 構築。
    pub fn new() -> Self {
        let mut data = EightFloatData { flag: 0, count: 0, values: [0.0; 8] };
        for v in data.values.iter_mut() {
            *v = 0.0;
        }
        data.count = 8;
        data
    }
    /// 引数付き構築 (台帳 G042:318)。基底構築の後に個数を 5 へ変える。
    pub fn new_with_arg(_arg: i32) -> Self {
        let mut data = EightFloatData { flag: 0, count: 0, values: [0.0; 8] };
        data.count = 5;
        data
    }
}

/// 派生オブジェクトの破棄 (台帳 G042:324)。
/// 保持ポインタがあれば削除し、一時値を 0 にしてリストへ設定する。
/// 管理対象の判定が真なら、グローバル経由で登録解除して後処理する。
pub fn derived_destroy(
    held: &mut Option<u32>,
    list_set: &mut dyn FnMut(u32),
    manager_check: &mut dyn FnMut() -> bool,
    manager_id: &mut dyn FnMut() -> u32,
    global_unregister: &mut dyn FnMut(u32),
    manager_cleanup: &mut dyn FnMut(),
    delete_held: &mut dyn FnMut(u32),
) {
    if let Some(h) = *held {
        delete_held(h);
        let tmp = 0u32;
        list_set(tmp);
        *held = None;
    }
    if manager_check() {
        let id = manager_id();
        global_unregister(id);
        manager_cleanup();
    }
}

/// 呼び出し転送その1 (台帳 G042:326)。
/// 条件が真で対象があれば、コード 0x14 + (第4引数 != 0) で呼び出し、常に 0 を返す。
pub fn forward_call_a(
    condition: bool,
    has_target: bool,
    call: &mut dyn FnMut(i32, i32, i32),
    a: i32,
    d: bool,
) -> i32 {
    if condition && has_target {
        call(a, 0x14 + (d as i32), 0);
    }
    0
}

/// 呼び出し転送その2 (台帳 G042:327)。
/// 第2引数が真ならコード8、そうでなければ 6 + (第3引数 != 0) で呼び出し、結果を返す。
pub fn forward_call_b(
    call: &mut dyn FnMut(i32, i32, i32) -> i32,
    a: i32,
    b: bool,
    c: bool,
) -> i32 {
    if b {
        call(a, 8, 1)
    } else {
        call(a, 6 + (c as i32), 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_call_b_code_selection() {
        // 独立リテラル: b が真なら 8、偽なら 6 + (c != 0)。
        let mut codes = Vec::new();
        let r = forward_call_b(
            &mut |_a, code, _flag| {
                codes.push(code);
                77
            },
            5,
            false,
            true,
        );
        assert_eq!(r, 77);
        assert_eq!(codes, [7]);
    }

    #[test]
    fn forward_call_a_always_returns_zero() {
        let mut called = false;
        let r = forward_call_a(true, true, &mut |_, _, _| called = true, 1, true);
        assert_eq!(r, 0);
        assert!(called);
    }

    #[test]
    fn eight_float_data_defaults() {
        let d = EightFloatData::new();
        assert_eq!(d.count, 8);
        assert_eq!(d.values, [0.0; 8]);
        let d2 = EightFloatData::new_with_arg(3);
        assert_eq!(d2.count, 5);
    }

    #[test]
    fn call_three_slots_visits_zero_to_two() {
        let mut seen = Vec::new();
        call_three_slots(&mut |i| seen.push(i));
        assert_eq!(seen, [0, 1, 2]);
    }
}
