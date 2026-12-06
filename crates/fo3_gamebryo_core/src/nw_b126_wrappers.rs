//! シーム呼び出しを伴うラッパー・順序付き処理の下書き群。

/// 0056bde0: ログシームを (タグ 4, a) で呼ぶ。
pub fn log_bde0(a: i32, log: &mut dyn FnMut(i32, i32)) {
    log(4, a);
}

/// 0056bd50 / 0056bdb0 共通形: ログシームを (種別, テーブルシーム, d, e, a, c) の順で呼ぶ。
/// b は原典でも未使用。種別は bd50 が 0、bdb0 が 2。
pub fn log_reorder(kind: i32, a: i32, _b: i32, c: i32, d: i32, e: i32, table: usize, log: &mut dyn FnMut(i32, usize, i32, i32, i32, i32) -> i32) -> i32 {
    log(kind, table, d, e, a, c)
}

/// 00563f60: index が count 以上なら成長シームを (index + growth) で呼び、その後設定シームを
/// (index, value) で呼んで index を返す。
pub struct Growable3f60 {
    pub count: u32,
    pub growth: u32,
}
pub fn insert_3f60(
    o: &Growable3f60,
    index: u32,
    value: usize,
    grow: &mut dyn FnMut(u32),
    set: &mut dyn FnMut(u32, usize),
) -> u32 {
    if index >= o.count {
        grow(index + o.growth);
    }
    set(index, value);
    index
}

/// 00565b80 系の共通形を個別に表す（順序: 本体シーム呼び出し→最上位ビット検査→状態代入）。
pub struct FlagItem {
    pub state: u8,
}
/// 00565b80: 本体を呼んだ後、value の最上位ビットが立っていれば state=1。
pub fn set_then_flag_b80(item: &mut FlagItem, value: u32, other: i32, body: &mut dyn FnMut(u32, i32)) {
    body(value, other);
    if value & 0x8000_0000 != 0 {
        item.state = 1;
    }
}
/// 00565ba0: 本体を呼んだ後、value の最上位ビットが立っていれば state=0。
pub fn set_then_clear_ba0(item: &mut FlagItem, value: i32, body: &mut dyn FnMut(i32)) {
    body(value);
    if (value as u32) & 0x8000_0000 != 0 {
        item.state = 0;
    }
}
/// 00565be0: 本体を呼んだ後、入力 flags の最上位ビットが立っていれば state=0。
pub fn set_then_clear_be0(item: &mut FlagItem, flags: u32, body: &mut dyn FnMut()) {
    body();
    if flags & 0x8000_0000 != 0 {
        item.state = 0;
    }
}

/// 00569c20: kind 0 なら (0x27, 0x26636, 0)、kind 1 なら (0x27, 0x20000100, 0) を
/// シームへ渡し、それ以外は何もしない。
pub fn dispatch_9c20(kind: u32, sink: &mut dyn FnMut(u32, u32, u32)) {
    match kind {
        0 => sink(0x27, 0x26636, 0),
        1 => sink(0x27, 0x2000_0100, 0),
        _ => {}
    }
}

/// 0056b620: remove が真なら除去シーム、偽なら挿入シーム (key, 1) を呼ぶ。
pub fn hash_update_b620(key: u32, remove: bool, erase: &mut dyn FnMut(u32), insert: &mut dyn FnMut(u32, i32)) {
    if remove {
        erase(key);
    } else {
        insert(key, 1);
    }
}

/// 0056be30: *out = (検索シーム (key, 0) の結果 == 0) とし、out を返す。
pub fn hash_absent_be30(key: u32, find: &mut dyn FnMut(u32, i32) -> i32) -> bool {
    find(key, 0) == 0
}

/// 0056b540: *out = target があればその真理値、無ければ false とし、out 相当を返す。
pub fn target_bool_b540(target: Option<bool>) -> bool {
    target.unwrap_or(false)
}

/// 0056b4f0: child があればシームを (a, b) で呼んで結果 0、無ければ結果 1。
pub fn child_call_b4f0(has_child: bool, a: u32, b: u32, call: &mut dyn FnMut(u32, u32)) -> i32 {
    let mut result = 1;
    if has_child {
        call(a, b);
        result = 0;
    }
    result
}

/// 0056b3d0: obj があればその仮想呼び出しシーム結果、無ければ -1。
pub fn obj_call_b3d0(has_obj: bool, call: &mut dyn FnMut() -> i32) -> i32 {
    if has_obj {
        return call();
    }
    -1
}

/// 0056cc60: enabled なら flags |= mask、偽なら flags &= !mask。
pub fn set_flags_cc60(flags: &mut u32, mask: u32, enabled: bool) {
    if enabled {
        *flags |= mask;
    } else {
        *flags &= !mask;
    }
}

/// 00563590: input が null なら false。form の type が 22、または 42..=43 なら
/// 委譲シーム (form, b, c, d, e) の結果、それ以外は false。
pub fn kind_delegate_3590(
    form_type: Option<u32>,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    delegate: &mut dyn FnMut(i32, i32, i32, i32) -> bool,
) -> bool {
    if let Some(kind) = form_type {
        if kind == 22 || (42..=43).contains(&kind) {
            return delegate(b, c, d, e);
        }
    }
    false
}

/// 00567940: map 除去シームの結果を保存し、結果が真かつ flag が真なら後処理シームを
/// item のフィールドで呼ぶ。除去結果を返す。
pub fn map_remove_7940(
    item_field: usize,
    flag: bool,
    remove: &mut dyn FnMut() -> bool,
    after: &mut dyn FnMut(usize),
) -> bool {
    let result = remove();
    if result && flag {
        after(item_field);
    }
    result
}

/// 00567ef0: コンストラクタ。代入順は first=a, second=b, f04=0, f08=0, vtable=シーム値, f14=0。
#[derive(PartialEq, Debug)]
pub struct Pair7ef0 {
    pub vtable: usize,
    pub f04: u32,
    pub f08: u32,
    pub second: i32,
    pub first: i32,
    pub f14: u32,
}
pub fn pair_new_7ef0(a: i32, b: i32, vtable: usize) -> Pair7ef0 {
    Pair7ef0 { vtable, f04: 0, f08: 0, second: b, first: a, f14: 0 }
}

/// 00568030: 24 バイト割当シームが成功したら pair_new_7ef0 と同じ代入順で初期化して返し、
/// 失敗したら null（None）。
pub fn pair_alloc_8030(a: i32, b: i32, vtable: usize, alloc: &mut dyn FnMut(u32) -> Option<Pair7ef0>) -> Option<Pair7ef0> {
    let mut p = alloc(24)?;
    p.first = a;
    p.second = b;
    p.f04 = 0;
    p.f08 = 0;
    p.vtable = vtable;
    p.f14 = 0;
    Some(p)
}

/// 0056a650: 現在時刻シームを取得し、deadline（31 ビットフィールド）を 0x80000000 で
/// クランプし、now > deadline なら deadline を now+delay に更新して true、それ以外 false。
pub struct TimerA650 {
    pub deadline: u32, // 下位 31 ビットが有効
}
pub fn timer_check_a650(t: &mut TimerA650, delay: u32, now_fn: &dyn Fn() -> u32) -> bool {
    let now = now_fn();
    let mut deadline = t.deadline & 0x7fff_ffff;
    if deadline > 0x8000_0000 {
        deadline = 0x8000_0000;
    }
    if now > deadline {
        t.deadline = now + delay;
        return true;
    }
    false
}

/// 0057a510: flags の 0x800 が立ち、child があれば大域キャッシュ（シーム参照）を
/// (double)child_byte / divisor で更新し、flags の 0x800 を落とす。最後にキャッシュを返す。
pub struct CacheA510 {
    pub flags: u32,
    pub child_byte: Option<u8>,
}
pub fn cached_float_a510(o: &mut CacheA510, cache: &mut f32, divisor: f64) -> f32 {
    if o.flags & 0x800 != 0 {
        if let Some(b) = o.child_byte {
            *cache = (b as f64 / divisor) as f32;
            o.flags &= !0x800u32;
        }
    }
    *cache
}

/// 00571d70: item があればその value、無ければ 0 をシームへ渡す。
pub fn forward_1d70(item_value: Option<usize>, sink: &mut dyn FnMut(usize)) {
    sink(item_value.unwrap_or(0));
}

/// 0056fbf0: input が null なら 0。解決シーム結果が null でなければ変換シーム結果、
/// そうでなければ 0。
pub fn resolve_chain_fbf0(
    input: Option<usize>,
    resolve: &mut dyn FnMut(usize) -> Option<usize>,
    convert: &mut dyn FnMut(usize) -> usize,
) -> usize {
    let mut result = 0;
    if let Some(i) = input {
        if let Some(r) = resolve(i) {
            result = convert(r);
        }
    }
    result
}

/// 00563bd0: 順序付き 4 手順＋大域代入。呼び出し順をシーム列で表す:
/// 0: 前処理、1: 登録 (定数 0x58444958 と value)、2: 大域へ this を代入、3: 後処理。
pub fn register_3bd0(value: u32, steps: &mut dyn FnMut(u8, u32)) {
    steps(0, 0);
    steps(1, value);
    steps(2, 0x5844_4958);
    steps(3, 0);
}

/// 005742b0: obj が null なら 0。ヘルパーシーム結果が 0 でなければ、その先 0x310 バイトの
/// i32（シームでモデル化）、そうでなければ 0。
pub fn nested_field_42b0(has_obj: bool, helper: &mut dyn FnMut() -> Option<i32>) -> i32 {
    let mut result = 0;
    if has_obj {
        if let Some(v) = helper() {
            result = v;
        }
    }
    result
}

/// 00575df0: 4 要素を順に、非 null なら参照カウント減少シームを呼び、結果が 0 なら
/// 破棄シームを呼び、要素を null にする。
pub fn release4_5df0(
    entries: &mut [Option<usize>; 4],
    decrement: &mut dyn FnMut(usize) -> i32,
    destroy: &mut dyn FnMut(usize),
) {
    for i in 0..4 {
        if let Some(p) = entries[i] {
            if decrement(p) == 0 {
                destroy(p);
            }
            entries[i] = None;
        }
    }
}

/// 0057ffc0: フラグを 1 にし、相手があれば更新シームを呼ぶ。
pub fn set_flag_ffc0(flag: &mut u8, has_partner: bool, update: &mut dyn FnMut()) {
    *flag = 1;
    if has_partner {
        update();
    }
}

/// 0056a290: 大域1があれば破棄シームを呼んで null にし、次に大域2も同様にする（順序固定）。
pub fn dispose_globals_a290(
    g1: &mut Option<usize>,
    g2: &mut Option<usize>,
    dispose: &mut dyn FnMut(usize),
) {
    if let Some(v) = *g1 {
        dispose(v);
    }
    *g1 = None;
    if let Some(v) = *g2 {
        dispose(v);
    }
    *g2 = None;
}

/// 0056be00: 2 回の反復で、区切り文字表シームの i 番目の文字で検索シームを呼び、
/// 結果が非 null なら 1 文字進める。最終位置を返す。
pub fn skip_seps_be00(
    text: usize,
    seps: &[i32; 2],
    find_char: &mut dyn FnMut(usize, i32) -> Option<usize>,
) -> usize {
    let mut t = text;
    for i in 0..2 {
        // 原典: text = find(text, sep); if (text) text++;  — 見つからなければ null になる。
        t = match find_char(t, seps[i]) {
            Some(found) => found + 1,
            None => 0,
        };
    }
    t
}
