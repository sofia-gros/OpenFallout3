//! m07: 初期化・ストレージ確認・ペア取得・参照結合などの小規模本体群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m07.rs

#[cfg(test)]
#[path = "m07_tests.rs"]
mod tests;

// ================= 0x00425e60 =================

/// 疑似コンストラクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ObjInit {
    /// 仮想テーブルタグ。
    pub vtable_tag: u32,
    /// アイテム id。
    pub item: u32,
    /// +0x34。
    pub value34: i32,
    /// +0x38。
    pub value38: i32,
    /// フラグ。
    pub flag: bool,
    /// +0x0C。
    pub field_0c: i32,
}

/// オブジェクト初期化（0x00425e60）。
///
/// トレース: 値設定（シーム）を呼び、仮想テーブル（タグは定数シーム）、
/// item=0、+0x34=0、+0x38=0、フラグ=false を書く。次に item の交換:
/// old（この時点では 0）を取り、replacement と異なれば old の参照数を
/// 減らし（シーム、old が非 null のとき）、item=replacement にして
/// replacement の参照数を増やす（シーム、非 null のとき）。最後に
/// +0x0C へ 5 を書く。
pub fn obj_init(
    obj: &mut ObjInit,
    replacement: u32,
    value: u32,
    vtable_tag: u32,
    event: &mut dyn FnMut(&'static str, u32),
) {
    event("set_from", value);
    obj.vtable_tag = vtable_tag;
    obj.item = 0;
    obj.value34 = 0;
    obj.value38 = 0;
    obj.flag = false;
    let old = obj.item;
    if old != replacement {
        if old != 0 {
            event("dec", old);
        }
        obj.item = replacement;
        if replacement != 0 {
            event("inc", replacement);
        }
    }
    obj.field_0c = 5;
}

// ================= 0x00425ec0 / 0x00426440 =================

/// ストレージ所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StorageOwner {
    /// ストレージ id（0 = なし）。
    pub storage: u32,
    /// +0x0C。
    pub field_0c: i32,
    /// フラグ群。
    pub flags: u32,
}

fn storage_check_core(
    owner: &StorageOwner,
    event: &mut dyn FnMut(&'static str),
    is_empty: &mut dyn FnMut(u32) -> bool,
) {
    let empty = if owner.storage != 0 { is_empty(owner.storage) } else { true };
    if empty {
        if owner.field_0c == 0 {
            event("slot44");
        } else {
            event("base");
        }
    }
}

/// ストレージ確認（0x00425ec0、フラグ付き）。
///
/// トレース: フラグ 4 が無ければ基本処理（シーム）を呼んで戻る。
/// ストレージがある場合はその空判定（シーム）、無い場合は空扱いで、
/// 空なら +0x0C が 0 のとき slot44（シーム）、そうでなければ基本処理。
pub fn storage_check_flagged(
    owner: &StorageOwner,
    event: &mut dyn FnMut(&'static str),
    is_empty: &mut dyn FnMut(u32) -> bool,
) {
    if owner.flags & 4 == 0 {
        event("base");
        return;
    }
    storage_check_core(owner, event, is_empty);
}

/// ストレージ確認（0x00426440、フラグなし）。トレースは 0x00425ec0 の後半と同一。
pub fn storage_check_plain(
    owner: &StorageOwner,
    event: &mut dyn FnMut(&'static str),
    is_empty: &mut dyn FnMut(u32) -> bool,
) {
    storage_check_core(owner, event, is_empty);
}

// ================= 0x00425f80 =================

/// TLS 経由の参照適用（0x00425f80）。
///
/// トレース: ガード（シーム）を張り、管理者へ照会（シーム、m40 と
/// m44）して結果を得て、管理者へ適用（シーム、m40 と結果）を呼ぶ。
pub fn tls_lookup(m40: i32, m44: i32, event: &mut dyn FnMut(&'static str, i32, i32) -> i32) {
    event("guard_enter", 0, 0);
    let r = event("query", m40, m44);
    event("apply", m40, r);
    event("guard_exit", 0, 0);
}

// ================= 0x00426050 =================

/// ペアコンストラクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairCtor {
    /// 基底へ渡した引数 b。
    pub base_arg: i32,
    /// 仮想テーブル登録が行われたか。
    pub vt_registered: bool,
}

impl PairCtor {
    /// コンストラクタ（0x00426050）。
    ///
    /// トレース: 基底を b で初期化し、仮想テーブル登録（自身）を行う。
    /// 本文で引数設定（シーム、a）、リセット（シーム、0）の順に呼ぶ。
    pub fn new(a: i32, b: i32, event: &mut dyn FnMut(&'static str, i32)) -> Self {
        let obj = PairCtor { base_arg: b, vt_registered: true };
        event("set_arg", a);
        event("reset", 0);
        obj
    }
}

// ================= 0x004260f0 =================

/// 文字列保持コンストラクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StringHolderCtor {
    /// 基底へ渡した引数 a。
    pub base_arg: i32,
    /// +0x30 の文字列バッファ id。
    pub field_30: u32,
    /// +0x34。
    pub field_34: i32,
    /// +0x0C。
    pub field_0c: i32,
}

impl StringHolderCtor {
    /// コンストラクタ（0x004260f0）。
    ///
    /// トレース: 基底を a で初期化。+0x30=0、+0x34=0 とした後、old
    /// （=0）を取り、b と異なれば old の解放（シーム、old+0xC、
    /// old が非 null のとき）、+0x30=b、b の取得（シーム、b+0xC、
    /// b が非 null のとき）を行う。最後に +0x0C へ 5。
    pub fn new(buffer: u32, a: i32, event: &mut dyn FnMut(&'static str, u32)) -> Self {
        let mut obj = StringHolderCtor { base_arg: a, field_30: 0, field_34: 0, field_0c: 0 };
        let old = obj.field_30;
        if old != buffer {
            if old != 0 {
                event("release", old + 0xC);
            }
            obj.field_30 = buffer;
            if buffer != 0 {
                event("acquire", buffer + 0xC);
            }
        }
        obj.field_0c = 5;
        obj
    }
}

// ================= 0x00426150 =================

/// 検証付き参照。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ValidatedRef {
    /// 参照先 id。
    pub ptr: u32,
    /// +0x28 の id。
    pub id28: u32,
    /// +0x34 のフラグ群。
    pub flags: u32,
}

/// 参照の再解決（0x00426150）。
///
/// トレース: 参照がありフラグ 1 が無ければ、有効性検査（シーム）を
/// 行い、無効なら解決（シーム、管理者と id28）した結果で参照を設定
/// （シーム）する。最後に仮想スロット（シーム）を呼ぶ。
pub fn resolve_if_invalid(
    obj: &mut ValidatedRef,
    event: &mut dyn FnMut(&'static str, u32),
    is_valid: &mut dyn FnMut(u32, u32) -> bool,
    resolve: &mut dyn FnMut(u32, u32) -> u32,
) {
    if obj.ptr != 0 && obj.flags & 1 == 0 {
        if !is_valid(obj.ptr, obj.id28) {
            let resolved = resolve(0, obj.id28);
            obj.ptr = resolved;
            event("set", resolved);
        }
    }
    event("v28", 0);
}

// ================= 0x004262f0 =================

/// 計数通知対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CountedNotify {
    /// 計数。
    pub count: i32,
    /// 状態。
    pub state: i32,
    /// 期待計数。
    pub expected: i32,
    /// 通知先 id。
    pub target: u32,
}

/// 計数して条件が揃えば通知する（0x004262f0）。
///
/// トレース: 計数を 1 増やす。状態が 4 未満なら戻る。ローダがある
/// 場合はその完了（シーム）、無い場合は完了扱いで、未完了なら戻る。
/// 期待計数と一致しなければ戻る。一致すれば通知（シーム）する。
pub fn counted_notify(obj: &mut CountedNotify, loader_finished: Option<bool>, notify: &mut dyn FnMut(u32)) {
    obj.count += 1;
    if obj.state < 4 {
        return;
    }
    if !loader_finished.unwrap_or(true) {
        return;
    }
    if obj.expected != obj.count {
        return;
    }
    notify(obj.target);
}

// ================= 0x00426410 =================

/// データとバイトで転送して完了する（0x00426410）。
///
/// トレース: 転送（シーム、データ・+0x10 のバイト・自身）を呼び、
/// 完了処理（シーム）を呼ぶ。
pub fn forward_with_byte(data: u32, byte_at_10: u8, call: &mut dyn FnMut(u32, u8), finish: &mut dyn FnMut()) {
    call(data, byte_at_10);
    finish();
}

// ================= 0x00426480 =================

/// ペア所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairOwner {
    /// ソース id。
    pub source: u32,
    /// ソースの種別。
    pub source_type: i32,
    /// 第 1 要素 id。
    pub first: u32,
    /// 第 2 要素 id。
    pub second: u32,
}

/// ペアの取得（0x00426480）。
///
/// トレース: 前処理（シーム）、タグ 0x37 のガード（シーム）を張り、
/// ソースからペアを取得（シーム）して first/second へ書く。ソースの
/// 種別が 7 ならその処理（シーム）を呼ぶ。後処理（シーム）を呼び、
/// ガードを解く。
pub fn fetch_pair(owner: &mut PairOwner, event: &mut dyn FnMut(&'static str, &mut u32, &mut u32)) {
    let mut a = 0u32;
    let mut b = 0u32;
    event("pre", &mut a, &mut b);
    event("guard_enter", &mut a, &mut b);
    event("get_pair", &mut a, &mut b);
    owner.first = a;
    owner.second = b;
    if owner.source_type == 7 {
        event("process", &mut a, &mut b);
    }
    event("post", &mut a, &mut b);
    event("guard_exit", &mut a, &mut b);
}

// ================= 0x004265a0 =================

/// 参照オブジェクト（owner を持つ）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefObj {
    /// 所有者（参照 id）。
    pub owner: u32,
}

/// 参照の結合（0x004265a0）。
///
/// トレース: 文脈（シーム、タグ 0x37）を作り、受け手へ転送（シーム、
/// 参照・引数・first・second）を呼ぶ。参照がプレイヤー本人（定数
/// シーム）でなければ、first へ通知（シーム、参照のフォーム id）、
/// second があれば second へも通知する。second の owner、first の
/// owner の順に参照を設定する。
#[allow(clippy::too_many_arguments)]
pub fn bind_reference(
    refs: &mut Vec<RefObj>,
    first: u32,
    second: u32,
    reference: u32,
    argument: i32,
    reference_form_id: u32,
    player_id: u32,
    event: &mut dyn FnMut(&'static str, u32, u32),
) {
    event("context_enter", 0x37, 0);
    event("receive", reference, argument as u32);
    if reference != player_id {
        event("notify", first, reference_form_id);
        if second != 0 {
            event("notify", second, reference_form_id);
        }
    }
    if second != 0 {
        refs[(second - 1) as usize].owner = reference;
    }
    if first != 0 {
        refs[(first - 1) as usize].owner = reference;
    }
}

// ================= 0x00426670 =================

/// 名前の整形呼び出し（0x00426670）。
///
/// トレース: データ（+0x28）の名前（シームで得た文字列）を、書式
/// 定数（シーム）と共に整形関数（シーム）へ渡し、常に true を返す。
pub fn format_name(
    first: i32,
    second: i32,
    format_tag: u32,
    text: &str,
    call: &mut dyn FnMut(i32, i32, u32, &str),
) -> bool {
    call(first, second, format_tag, text);
    true
}
