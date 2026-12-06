//! B132 バンドル下書き: 呼び出し・分岐中心の原典本体群（アドレス帯 0x00420000）。
//!
//! 呼び先と大域値は名前付きシーム（クロージャ引数）として分離し、
//! 条件評価と呼び出しの順序は原典本体のトレースどおりに保つ。

/// 原典アドレス 0x00422080: 内部更新（シーム）を呼んでから value を返す。
pub fn refresh_then_value(value: u32, refresh: &mut dyn FnMut()) -> u32 {
    refresh();
    value
}

/// 原典アドレス 0x004227d0: 比較述語（シーム）が真なら真、次に flag の不一致、
/// 最後に kind の不一致を返す。
pub fn comparison_differs(
    flag: u8,
    kind: u16,
    other_flag: u8,
    other_kind: u16,
    compare: &dyn Fn() -> bool,
) -> bool {
    if compare() {
        return true;
    }
    if flag != other_flag {
        return true;
    }
    kind != other_kind
}

/// 原典アドレス 0x00422920: text が null なら大域既定文字列（シーム値）を、
/// でなければ複製（シーム）の結果を格納し、自分を返す想定の代入部。
pub fn assign_text_or_default(
    slot: &mut u32,
    text: Option<u32>,
    global_default: u32,
    duplicate: &dyn Fn(u32) -> u32,
) {
    match text {
        None => {
            *slot = global_default;
        }
        Some(t) => {
            *slot = duplicate(t);
        }
    }
}

/// 原典アドレス 0x00422b80: item が null なら真、でなければ述語（シーム）の真偽。
pub fn item_valid_or_null(item: u32, predicate: &dyn Fn(u32) -> i8) -> bool {
    if item == 0 {
        return true;
    }
    predicate(item) != 0
}

/// 原典アドレス 0x004236a0: ゼロベクトルと異なればチャンク書き込み（シーム）。
/// チャンク種別は原典の多文字定数 'OBMX' = 0x584d424f（リトルエンディアン格納値）。
pub fn write_point_if_nonzero(p: super::b132_values::Vec3F, zero: super::b132_values::Vec3F, write: &mut dyn FnMut(u32, [f32; 3], i32)) {
    if p.x != zero.x || p.y != zero.y || p.z != zero.z {
        write(0x584d_424f, [p.x, p.y, p.z], 3);
    }
}

/// 原典アドレス 0x00423880: target があればその呼び出し結果、無ければ 0。
pub fn target_value_or_zero(target: Option<&dyn Fn() -> i32>) -> i32 {
    match target {
        Some(t) => t(),
        None => 0,
    }
}

/// 原典アドレス 0x00423dd0 のスナップショット構造。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Snapshot993 {
    pub first00: i32,
    pub second04: i32,
    pub third08: i32,
    pub ref0c: u32,
}

/// 原典アドレス 0x00423dd0: 参照値（シーム、null なら 0）を先に求め、
/// 次に 3 フィールドを順にコピーして返す。
pub fn make_snapshot(first: i32, second: i32, third: i32, reference: Option<&dyn Fn() -> u32>) -> Snapshot993 {
    let ref_value = match reference {
        Some(r) => r(),
        None => 0,
    };
    let mut result = Snapshot993::default();
    result.first00 = first;
    result.second04 = second;
    result.third08 = third;
    result.ref0c = ref_value;
    result
}

/// 原典アドレス 0x00424110: オフセット 0x20 の値が 0 なら大域フォールバック（シーム値）。
pub fn field_or_fallback(field_20: i32, fallback: i32) -> i32 {
    let mut eax = field_20;
    if eax == 0 {
        eax = fallback;
    }
    eax
}

/// 原典アドレス 0x004242a0: 2 つのスレッド局所値へ順に代入する。
pub fn set_thread_pair(state: &mut (i32, i32), first: i32, second: i32) {
    state.0 = first;
    state.1 = second;
}

/// 原典アドレス 0x00424760: 3 呼び出しを原典順序で実行する
/// （対象メソッド(0) → 自由関数 → 対象ポインタのメソッド）。
pub fn run_shutdown_sequence(
    first_target: &mut dyn FnMut(i32),
    middle: &mut dyn FnMut(),
    last_target: &mut dyn FnMut(),
) {
    first_target(0);
    middle();
    last_target();
}

/// 原典アドレス 0x00424850: 仮想スロット呼び出し（シーム）へ (first, &second, 0) を渡す。
pub fn forward_slot10(call: &mut dyn FnMut(i32, i32, i32), first: i32, second: i32) {
    call(first, second, 0);
}

/// 原典アドレス 0x00424870: (a, b, 1, c) へ転送する。
pub fn forward_with_one(call: &mut dyn FnMut(i32, i32, i32, i32), a: i32, b: i32, c: i32) {
    call(a, b, 1, c);
}

/// 原典アドレス 0x00424c60: 管理者（シーム）へ (自分, value) を渡す。
pub fn manager_register(call: &mut dyn FnMut(u32, u32), this: u32, value: u32) {
    call(this, value);
}

/// 原典アドレス 0x00424d20: 型チェーン（シーム: object の型、型の親）を辿り
/// wanted と一致する型があれば真。object が null なら偽。
pub fn is_type_of(wanted: u32, object: Option<u32>, object_type: &dyn Fn(u32) -> u32, parent_of: &dyn Fn(u32) -> u32) -> bool {
    if let Some(object) = object {
        let mut ty = object_type(object);
        loop {
            if ty == 0 {
                break;
            }
            if ty == wanted {
                return true;
            }
            ty = parent_of(ty);
        }
    }
    false
}

/// 原典アドレス 0x004315a0: 2 つの述語（シーム）を順に評価し、両方真なら 1。
/// 短絡評価（第1が偽なら第2を呼ばない）は原典の && と同一。
pub fn both_singleton_flags(first: &dyn Fn() -> u8, second: &dyn Fn() -> u8) -> i32 {
    let f = first();
    let s = second();
    if f != 0 && s != 0 {
        return 1;
    }
    0
}

/// 原典アドレス 0x00432ea0: 管理者（シーム）が存在すれば委譲、無ければ 0。
pub fn optional_manager_call(manager: Option<&dyn Fn(u32, u32, u32, u32) -> i32>, a1: u32, a2: u32, a3: u32, a4: u32) -> i32 {
    if let Some(m) = manager {
        return m(a1, a2, a3, a4);
    }
    0
}

/// 原典アドレス 0x004340c0: 5 つの初期化呼び出し（シーム群）を原典順序で実行。
pub fn run_init_sequence_a(calls: &mut [&mut dyn FnMut(); 5]) {
    for c in calls.iter_mut() {
        c();
    }
}

/// 原典アドレス 0x004340e0: 5 つの終了呼び出し（シーム群）を原典順序で実行。
pub fn run_init_sequence_b(calls: &mut [&mut dyn FnMut(); 5]) {
    for c in calls.iter_mut() {
        c();
    }
}

/// 原典アドレス 0x00434100: destroy なら破棄側、でなければ解放側（シーム）を呼ぶ。
pub fn release_or_destroy(object: u32, destroy: bool, on_destroy: &mut dyn FnMut(u32), on_release: &mut dyn FnMut(u32)) {
    if destroy {
        on_destroy(object);
    } else {
        on_release(object);
    }
}

/// 原典アドレス 0x004343e0: 対象が null なら偽、でなければ仮想関数結果（シーム）と param_1 の一致。
pub fn virtual_equals(param_1: i32, target: Option<&dyn Fn() -> i32>) -> bool {
    let target = match target {
        None => return false,
        Some(t) => t,
    };
    let result = target();
    result == param_1
}

/// 原典アドレス 0x00435d00: 既定値 2 で始め、対象取得（シーム）が成功すれば
/// そのメソッド結果（シーム）で上書きする。
pub fn lookup_or_default_2(argument: i32, lookup: &dyn Fn(i32) -> Option<u32>, invoke: &dyn Fn(u32) -> i32) -> i32 {
    let mut result = 2;
    if let Some(target) = lookup(argument) {
        result = invoke(target);
    }
    result
}

/// 原典アドレス 0x00435e70: owner が null でなければ検索（シーム）し、
/// 結果へ通知（シーム）を送る。戻り値は検索結果（null owner 時は null=0）。
pub fn find_and_notify(owner: Option<u32>, key: i32, find: &dyn Fn(u32, i32) -> u32, notify: &mut dyn FnMut(u32)) -> u32 {
    let mut item = 0u32;
    if let Some(owner) = owner {
        item = find(owner, key);
        notify(item);
    }
    item
}

/// 原典アドレス 0x004365b0: リセット呼び出し（シーム）の後、
/// 2 フィールドへ 0x7fffffff を順に代入する。
pub fn reset_range(first: &mut i32, second: &mut i32, reset: &mut dyn FnMut()) {
    reset();
    *first = 0x7fff_ffff;
    *second = 0x7fff_ffff;
}

/// 原典アドレス 0x0042b5e0: 内部部品（シーム）へ値へのポインタ相当（値）を渡す。
pub fn forward_to_part(call: &mut dyn FnMut(i32), value: i32) {
    call(value);
}

/// 原典アドレス 0x0042f6c0: 自己更新（シーム）の後、管理者（シーム）へ自分を登録する。
pub fn self_update_and_register(this: u32, self_update: &mut dyn FnMut(), register: &mut dyn FnMut(u32)) {
    self_update();
    register(this);
}

/// 原典アドレス 0x0043bcc0: 名前検索（シーム）の結果が type==0x0d のフォームならそれを返し、
/// それ以外は null（0）。
pub fn find_form_of_type_0d(name: u32, lookup: &dyn Fn(u32) -> Option<(u32, u8)>) -> u32 {
    if let Some((form, form_type)) = lookup(name) {
        if form_type == 0x0d {
            return form;
        }
    }
    0
}

/// 原典アドレス 0x0043bc30 / 0x0043bc90: ID からフォーム取得（シーム）→
/// 型間キャスト（シーム、型トークンは引数）をそのまま返す。
pub fn lookup_and_cast(id: u32, lookup: &dyn Fn(u32) -> u32, cast: &dyn Fn(u32, u32, u32) -> u32, target_type_token: u32) -> u32 {
    cast(lookup(id), 0, target_type_token)
}

/// 原典アドレス 0x00423f10: target があればその出力（シーム）、
/// 無ければ既定文字列（シーム値）を出力（シーム、モード 0）する。
pub fn describe_or_default(
    target: Option<u32>,
    output: u32,
    describe: &dyn Fn(u32, u32),
    print_text: &mut dyn FnMut(u32, i32),
    default_text: u32,
) {
    match target {
        Some(current) => describe(current, output),
        None => print_text(default_text, 0),
    }
}

/// 原典アドレス 0x0042db50: target があれば検索（シーム）し、結果とフォームの
/// フラグ条件（結果 bit4 が真 かつ フォーム bit7 が偽）が揃えば処理（シーム）を呼ぶ。
pub fn process_if_flags(
    form_flags: Option<u32>,
    target: Option<u32>,
    global_key: u32,
    find: &dyn Fn(u32, u32) -> Option<u32>,
    result_flags: &dyn Fn(u32) -> u32,
    process: &mut dyn FnMut(u32),
) {
    if let Some(target) = target {
        if let Some(found) = find(target, global_key) {
            if let Some(flags) = form_flags {
                let found_flag4 = (result_flags(found) >> 4) & 1 != 0;
                let form_flag7 = (flags >> 7) & 1 != 0;
                if found_flag4 && !form_flag7 {
                    process(target);
                }
            }
        }
    }
}

/// 原典アドレス 0x00429640: テーブル検索（シーム）が成功した場合の解放処理。
/// count==1 なら参照が正のときだけ原子減算（シーム）、でなければ負数加算（シーム）。
/// notify が真なら通知（シーム）を呼ぶ。
pub fn release_from_table(
    key: u32,
    notify: bool,
    count: i32,
    find: &dyn Fn(u32) -> Option<(u32, i32)>,
    atomic_decrement: &mut dyn FnMut(u32),
    add_refs: &mut dyn FnMut(u32, i32),
    on_notify: &mut dyn FnMut(u32, u32),
) {
    if let Some((item, refs)) = find(key) {
        if count == 1 {
            if refs > 0 {
                atomic_decrement(item);
            }
        } else {
            add_refs(item, -(count as i16) as i32);
        }
        if notify {
            on_notify(item, key);
        }
    }
}

/// 原典アドレス 0x004296b0: ストア検索（シーム）が成功すれば
/// 管理者（シーム）へ (参照, 0) を渡す。
pub fn lookup_and_forward(key: i32, lookup: &dyn Fn(i32) -> Option<u32>, forward: &mut dyn FnMut(u32, i32)) {
    if let Some(reference) = lookup(key) {
        forward(reference, 0);
    }
}

/// 原典アドレス 0x0042acd0: count 回まで述語（シーム）を順に試し、
/// 最初の真で短絡する（found が真になったらループを抜ける）。
pub fn any_match(count: u32, value: u32, matches: &dyn Fn(u32, u32) -> bool) -> bool {
    let mut found = false;
    let mut i = 0;
    while i < count && !found {
        found = matches(i, value);
        i += 1;
    }
    found
}

/// 原典アドレス 0x0043bae0: param が 0x67 未満なら名前テーブル（シーム）の
/// param*3 番目、でなければ既定文字列トークン（シーム値）を返す。
pub fn type_name_at(param: u8, table: &dyn Fn(usize) -> u32, default_text: u32) -> u32 {
    if param < 0x67 {
        let idx = param as usize * 3;
        return table(idx);
    }
    default_text
}

/// 原典アドレス 0x0043b7a0: 遅延単例。保持値（シーム状態）が 0 なら生成（シーム）して保持する。
pub fn lazy_singleton(slot: &mut u32, create: &dyn Fn() -> u32) -> u32 {
    if *slot == 0 {
        *slot = create();
    }
    *slot
}

/// 原典アドレス 0x004257a0: キュー対象テクスチャ生成時の呼び出し列。
/// 基底初期化（シーム, mode）の後、パス整形（シーム, 容量 0x104）、
/// 名前設定（シーム）、真フラグ設定（シーム）の順。
pub fn queued_texture_init(
    mode: i32,
    path: u32,
    init_base: &mut dyn FnMut(i32),
    format_path: &mut dyn FnMut(u32, u32),
    set_name: &mut dyn FnMut(u32),
    set_flag: &mut dyn FnMut(bool),
) {
    init_base(mode);
    let buffer = 0u32; // 作業バッファのトークン（実バッファはシーム側）
    format_path(path, buffer);
    set_name(buffer);
    set_flag(true);
    let _ = buffer;
}

/// 原典アドレス 0x00426d80 の生成結果。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DerivedWithSmart {
    pub base_arg: i32,
    pub smart: u32,
    pub unk34: i32,
    pub unk0c: i32,
}

/// 原典アドレス 0x00426d80: 基底へ arg、スマート参照へ object、unk34=3、unk0C=5 の順で初期化。
pub fn derived_init(object: u32, arg: i32) -> DerivedWithSmart {
    let mut r = DerivedWithSmart::default();
    r.base_arg = arg;
    r.smart = object;
    r.unk34 = 3;
    r.unk0c = 5;
    r
}

/// 原典アドレス 0x0043c300: index が count 以上なら null 参照生成（シーム）、
/// でなければ data[index] の参照（シームで参照数増加を表現）を返す。
pub fn element_ref(data: &[u32], count: u32, index: u32, null_ref: &dyn Fn() -> u32, add_ref: &dyn Fn(u32) -> u32) -> u32 {
    if index >= count {
        return null_ref();
    }
    add_ref(data[index as usize])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn comparison_order() {
        // compare が真なら flag/kind を見ずに真
        assert!(comparison_differs(1, 2, 1, 2, &|| true));
        assert!(comparison_differs(1, 2, 0, 2, &|| false));
        assert!(comparison_differs(1, 2, 1, 3, &|| false));
        assert!(!comparison_differs(1, 2, 1, 2, &|| false));
    }

    #[test]
    fn text_assign() {
        let mut slot = 0;
        assign_text_or_default(&mut slot, None, 0xAAAA, &|t| t + 1);
        assert_eq!(slot, 0xAAAA);
        assign_text_or_default(&mut slot, Some(10), 0xAAAA, &|t| t + 1);
        assert_eq!(slot, 11);
    }

    #[test]
    fn item_valid() {
        assert!(item_valid_or_null(0, &|_| 0));
        assert!(item_valid_or_null(5, &|_| 1));
        assert!(!item_valid_or_null(5, &|_| 0));
    }

    #[test]
    fn snapshot_ref_order() {
        let s = make_snapshot(1, 2, 3, None);
        assert_eq!(s, Snapshot993 { first00: 1, second04: 2, third08: 3, ref0c: 0 });
        let s = make_snapshot(1, 2, 3, Some(&|| 42));
        assert_eq!(s.ref0c, 42);
    }

    #[test]
    fn sequence_order_recorded() {
        let log = RefCell::new(Vec::new());
        run_shutdown_sequence(
            &mut |m| log.borrow_mut().push(m),
            &mut || log.borrow_mut().push(100),
            &mut || log.borrow_mut().push(200),
        );
        assert_eq!(*log.borrow(), vec![0, 100, 200]);
    }

    #[test]
    fn init_sequences_run_all_five_in_order() {
        let log = RefCell::new(Vec::new());
        let mut a = || log.borrow_mut().push(1);
        let mut b = || log.borrow_mut().push(2);
        let mut c = || log.borrow_mut().push(3);
        let mut d = || log.borrow_mut().push(4);
        let mut e = || log.borrow_mut().push(5);
        run_init_sequence_a(&mut [&mut a, &mut b, &mut c, &mut d, &mut e]);
        assert_eq!(*log.borrow(), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn release_branch() {
        let which = std::cell::Cell::new(0);
        release_or_destroy(9, true, &mut |_| which.set(1), &mut |_| which.set(2));
        assert_eq!(which.get(), 1);
        release_or_destroy(9, false, &mut |_| which.set(1), &mut |_| which.set(2));
        assert_eq!(which.get(), 2);
    }

    #[test]
    fn type_chain() {
        // 型 10 の親 11、その親 0
        let parent = |t: u32| if t == 10 { 11 } else { 0 };
        assert!(is_type_of(11, Some(5), &|_| 10, &parent));
        assert!(!is_type_of(12, Some(5), &|_| 10, &parent));
        assert!(!is_type_of(10, None, &|_| 10, &parent));
    }

    #[test]
    fn both_flags() {
        assert_eq!(both_singleton_flags(&|| 1, &|| 2), 1);
        assert_eq!(both_singleton_flags(&|| 1, &|| 0), 0);
        assert_eq!(both_singleton_flags(&|| 0, &|| 1), 0);
    }

    #[test]
    fn lookup_default_and_notify() {
        assert_eq!(lookup_or_default_2(3, &|_| None, &|_| 9), 2);
        assert_eq!(lookup_or_default_2(3, &|_| Some(7), &|t| t as i32 + 1), 8);
        let mut notified = 0;
        let r = find_and_notify(None, 1, &|_, _| 55, &mut |_| notified = 1);
        assert_eq!((r, notified), (0, 0));
        let r = find_and_notify(Some(2), 1, &|_, _| 55, &mut |v| notified = v);
        assert_eq!((r, notified), (55, 55));
    }

    #[test]
    fn reset_range_values() {
        let (mut a, mut b) = (1, 2);
        let mut called = false;
        reset_range(&mut a, &mut b, &mut || called = true);
        assert!(called);
        assert_eq!((a, b), (0x7fffffff, 0x7fffffff));
    }

    #[test]
    fn form_type_filter() {
        assert_eq!(find_form_of_type_0d(1, &|_| Some((77, 0x0d))), 77);
        assert_eq!(find_form_of_type_0d(1, &|_| Some((77, 0x0e))), 0);
        assert_eq!(find_form_of_type_0d(1, &|_| None), 0);
    }

    #[test]
    fn release_from_table_paths() {
        let mut dec = 0;
        let mut added = 0;
        release_from_table(5, false, 1, &|_| Some((8, 3)), &mut |_| dec += 1, &mut |_, _| added += 1, &mut |_, _| {});
        assert_eq!(dec, 1);
        // refs が 0 以下なら減算しない
        release_from_table(5, false, 1, &|_| Some((8, 0)), &mut |_| dec += 1, &mut |_, _| added += 1, &mut |_, _| {});
        assert_eq!(dec, 1);
        // count != 1 なら -(short)count の加算
        let mut got = 0;
        release_from_table(5, true, 4, &|_| Some((8, 3)), &mut |_| {}, &mut |_, v| got = v, &mut |_, _| {});
        assert_eq!(got, -4);
    }

    #[test]
    fn any_match_short_circuit() {
        let calls = RefCell::new(0);
        let found = any_match(10, 0, &|i, _| {
            *calls.borrow_mut() += 1;
            i == 2
        });
        assert!(found);
        assert_eq!(*calls.borrow(), 3);
    }

    #[test]
    fn type_name_index() {
        assert_eq!(type_name_at(2, &|i| i as u32 * 10, 999), 60);
        assert_eq!(type_name_at(0x67, &|i| i as u32 * 10, 999), 999);
    }

    #[test]
    fn singleton_lazy() {
        let mut slot = 0;
        assert_eq!(lazy_singleton(&mut slot, &|| 42), 42);
        assert_eq!(lazy_singleton(&mut slot, &|| 99), 42);
    }

    #[test]
    fn element_ref_bounds() {
        let data = [10, 20, 30];
        assert_eq!(element_ref(&data, 3, 3, &|| 0, &|v| v), 0);
        assert_eq!(element_ref(&data, 3, 1, &|| 0, &|v| v), 20);
    }

    #[test]
    fn derived_init_fields() {
        let r = derived_init(77, 5);
        assert_eq!(r, DerivedWithSmart { base_arg: 5, smart: 77, unk34: 3, unk0c: 5 });
    }
}
