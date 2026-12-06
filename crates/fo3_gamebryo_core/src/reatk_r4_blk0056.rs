//! 原典ファイル f3blk_00560000_o2.cpp の11行。
//! 大域値は GLOBALS-SPEC の表現形で着地: 定数50.0、ゼロ初期化状態、TLS 索引、
//! vtable 表識別子、TLS int (初期値59)。

use std::cell::Cell;

/// 浮動小数定数。 // origin 0x00dcf7dc
pub const PLACEABLE_SCALE: f32 = 50.0;
/// 副表識別子。 // origin 0x00db3440
pub const SECONDARY_TABLE: u32 = 0x00db_3440;
/// 基底表識別子。 // origin 0x00de6874
pub const BASE_TABLE: u32 = 0x00de_6874;
/// 副部表識別子。 // origin 0x00de685c
pub const SECONDARY_PART_TABLE: u32 = 0x00de_685c;
/// 後片付け表識別子。 // origin 0x00de6dec
pub const CLEANUP_TABLE: u32 = 0x00de_6dec;
/// アイテム表識別子。 // origin 0x00de7184
pub const ITEM_TABLE: u32 = 0x00de_7184;
/// TLS 索引のゼロ初期化状態。 // origin 0x010f3170
#[derive(Clone, Copy, Debug, Default)]
pub struct TlsIndex(pub u32);
/// フォールバック浮動小数状態 (ゼロ初期化)。 // origin 0x01092a50
#[derive(Clone, Copy, Debug, Default)]
pub struct FallbackFloat(pub f32);
/// 型照合の基準となる型情報識別子。 // origin 0x01176338
pub const TARGET_RTTI: u32 = 0x0117_6338;

thread_local! {
    /// スレッドローカル int (テンプレート初期値59)。 // origin 0x0117c298
    pub static SCOPED_TLS_INT: Cell<i32> = const { Cell::new(59) };
}

// ---- 005650b0: 二重基底を持つ所有者 ----
/// 所有者オブジェクト (基底+副部)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DualBaseOwner {
    /// 基底表識別子。
    pub base_table: u32,
    /// 副部表識別子。
    pub secondary_table: u32,
    /// 種別バイト。
    pub type_byte: u8,
    /// フラグ生値 (下位バイトが有効フラグ)。
    pub flags_raw: u16,
    /// 値 (定数50.0で初期化)。
    pub value: f32,
    /// 件数。
    pub count: u32,
    /// リンク対 (ゼロ初期化)。
    pub links: (u32, u32),
    /// テキスト (長さ/容量)。
    pub text_len: u16,
    /// テキスト容量。
    pub text_cap: u16,
}
/// 005650b0 の構築。
pub fn construct_dual_base_owner(enabled: bool, base_ctor: impl FnOnce()) -> DualBaseOwner {
    base_ctor();
    let mut o = DualBaseOwner { secondary_table: SECONDARY_TABLE, ..Default::default() };
    o.base_table = BASE_TABLE;
    o.secondary_table = SECONDARY_PART_TABLE;
    o.flags_raw = 0;
    o.value = PLACEABLE_SCALE;
    o.count = 0;
    o.flags_raw = (o.flags_raw & 0xff00) | (enabled as u16);
    o.type_byte = 0x45;
    o
}

// ---- 00567db0: 後片付け所有者 ----
/// 後片付け所有者。
#[derive(Clone, Debug, Default)]
pub struct CleanupOwner {
    /// 表識別子。
    pub table: u32,
}
/// 00567db0: 基底の一時オブジェクトが表を設定し、部材処理の後に所有者後片付けが走る。
pub fn run_cleanup(owner: &mut CleanupOwner, member: impl FnOnce(), finish: impl FnOnce()) {
    owner.table = CLEANUP_TABLE;
    member();
    finish();
}

// ---- 00568670: 保持者 ----
/// 子を持つ保持者。子があれば子の値を、無ければ大域フォールバックを返す。
pub fn resolve_float<'a>(child: Option<&'a f32>, fallback: &'a f32) -> &'a f32 {
    match child {
        Some(v) => v,
        None => fallback,
    }
}

// ---- 00568800 / 0056b600 / 0056b650 / 0056c1e0: TLS マネージャ経由の確保・解放 ----
/// 容量ワード: 下位30ビットが割当件数、最上位ビットが外部フラグ。
pub fn release_owner_storage(
    data: u64,
    capacity_word: u32,
    tls: TlsIndex,
    get_manager: impl FnOnce(u32) -> u32,
    free: impl FnOnce(u64, u32, u32),
) {
    let count = capacity_word;
    if count & 0x8000_0000 == 0 {
        let allocated = count & 0x3fff_ffff;
        let _manager = get_manager(tls.0);
        free(data, allocated * 64, 0x17);
    }
}
/// 0056b600: アイテム解放 (種別 0x1a)。
pub fn release_item(item: u64, size: u16, tls: TlsIndex, get_manager: impl FnOnce(u32) -> u32, free: impl FnOnce(u64, u32, u32)) {
    let _manager = get_manager(tls.0);
    free(item, size as u32, 0x1a);
}
/// 確保されるアイテム。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AllocatedItem {
    /// サイズ。
    pub size: u16,
    /// 参照数。
    pub refs: u16,
    /// 表識別子。
    pub table: u32,
    /// 有効フラグ。
    pub enabled: bool,
}
/// 0056b650: アイテム確保と初期化 (代入順序どおり)。
pub fn allocate_item(tls: TlsIndex, get_manager: impl FnOnce(u32) -> u32, alloc: impl FnOnce(u32, u32) -> AllocatedItem) -> AllocatedItem {
    let _manager = get_manager(tls.0);
    let mut p = alloc(16, 0x1a);
    p.size = 16;
    p.refs = 1;
    p.table = ITEM_TABLE;
    p.enabled = true;
    p
}
/// 0056c1e0: 基底処理の後、フラグ bit0 の時だけ解放する破棄。
pub fn destroy_with_flag(size: u16, flags: u32, base: impl FnOnce(), tls: TlsIndex, get_manager: impl FnOnce(u32) -> u32, free: impl FnOnce(u32, u32)) {
    base();
    if flags & 1 != 0 {
        let _manager = get_manager(tls.0);
        free(size as u32, 21);
    }
}

// ---- 00569cc0: レコード経由の値取得 ----
/// レコード (対象オブジェクトへの参照を持つ)。
#[derive(Clone, Debug, Default)]
pub struct Record69 {
    /// 対象があるか。
    pub has_object: bool,
}
/// 00569cc0: 対象が無ければ0、検索結果のノードが無ければ0、有ればその値。
pub fn query_record_value(records: &[Record69], index: usize, lookup: impl FnOnce() -> Option<i32>) -> i32 {
    let rec = &records[index];
    if !rec.has_object {
        return 0;
    }
    match lookup() {
        Some(v) => v,
        None => 0,
    }
}

// ---- 0056c060: 名前+値で要素を除去 ----
/// パスからファイル名部と拡張子部を取り出す (原典のパス分割に対応)。
pub fn split_name_extension(path: &str) -> (String, String) {
    let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
    match file.rfind('.') {
        Some(pos) if pos > 0 => (file[..pos].to_string(), file[pos..].to_string()),
        _ => (file.to_string(), String::new()),
    }
}
/// 名前付き要素表。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedEntries {
    /// (保存名, 値) の列。
    pub entries: Vec<(String, i32)>,
}
/// 0056c060: 結合名と値が一致する最初の要素を解放し、末尾要素で穴を埋める。
pub fn remove_named_entry(
    table: &mut NamedEntries,
    path: &str,
    value: i32,
    compare: impl Fn(&str, &str) -> i32,
    tls: TlsIndex,
    get_allocator: impl FnOnce(u32) -> u32,
    free_name: impl FnOnce(&str),
) {
    let (name, ext) = split_name_extension(path);
    let combined = format!("{name}{ext}");
    let mut i = 0;
    while i < table.entries.len() {
        let (stored_name, stored_value) = table.entries[i].clone();
        if compare(&combined, &stored_name) == 0 && value == stored_value {
            let _alloc = get_allocator(tls.0);
            free_name(&stored_name);
            let last = table.entries.pop().expect("entry exists");
            if i < table.entries.len() {
                table.entries[i] = last;
            }
            break;
        }
        i += 1;
    }
}

// ---- 00574200: TLS スコープ付き転送 ----
/// TLS int のスコープ (入る時に16へ、抜ける時に旧値へ)。
pub fn with_scoped_tls_int<R>(body: impl FnOnce() -> R) -> R {
    let old = SCOPED_TLS_INT.with(|v| {
        let o = v.get();
        v.set(16);
        o
    });
    let r = body();
    SCOPED_TLS_INT.with(|v| v.set(old));
    r
}
/// 00574200: 対象がある時だけ設定し、引数対象がある時だけコード付きで転送する。
pub fn forward_with_scope(
    has_object: bool,
    has_target: bool,
    set: impl FnOnce(),
    code: impl FnOnce(i32, i32, i32, i32) -> u32,
    call: impl FnOnce(u32),
) {
    with_scoped_tls_int(|| {
        if has_object {
            set();
            if has_target {
                let c = code(0x58, 0xad, 0x56, 0x19);
                call(c);
            }
        }
    });
}

// ---- 00576050: 参照オブジェクト群の再構築 ----
/// 参照オブジェクト (型チェーンで対象判定する)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefObject {
    /// 型チェーン (型情報識別子列)。
    pub type_chain: Vec<u32>,
    /// フィールド (対象時に 0.0 へ)。
    pub field_84: f32,
    /// 記録された呼び出し引数。
    pub calls: Vec<i32>,
}
impl RefObject {
    /// 型チェーンに基準型情報が含まれるか。
    pub fn is_target(&self) -> bool {
        self.type_chain.contains(&TARGET_RTTI)
    }
}
/// 00576050: 件数分ループし、先に出力を空にし、対象の時だけ処理する。
pub fn rebuild_outputs(count: u16, sources: Vec<Option<RefObject>>, outputs: &mut [Option<RefObject>]) {
    let mut sources = sources.into_iter();
    for i in 0..(count as usize) {
        outputs[i] = None;
        if let Some(Some(object)) = sources.next() {
            if object.is_target() {
                let mut target = object;
                target.calls.push(0);
                target.field_84 = 0.0;
                outputs[i] = Some(target);
            }
        }
    }
}
/// 参照カウント減少 (IAT 経由)。 // origin 0x00d9b064 は KERNEL32 InterlockedDecrement
pub fn decrement_ref(count: &mut i64, interlocked: impl FnOnce(&mut i64) -> i64, delete: impl FnOnce()) {
    if interlocked(count) == 0 {
        delete();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    #[test]
    fn dual_base() {
        let o = construct_dual_base_owner(true, || {});
        assert_eq!(o.value, 50.0);
        assert_eq!(o.flags_raw & 0xff, 1);
        assert_eq!(o.type_byte, 0x45);
        assert_eq!(o.secondary_table, SECONDARY_PART_TABLE);
    }
    #[test]
    fn cleanup_order() {
        let log = RefCell::new(Vec::new());
        let mut o = CleanupOwner::default();
        run_cleanup(&mut o, || log.borrow_mut().push("member"), || log.borrow_mut().push("finish"));
        assert_eq!(o.table, CLEANUP_TABLE);
        assert_eq!(*log.borrow(), vec!["member", "finish"]);
    }
    #[test]
    fn release_owner() {
        let got = RefCell::new(0u32);
        release_owner_storage(7, 3, TlsIndex(0), |_| 1, |_, bytes, kind| {
            *got.borrow_mut() = bytes + kind;
        });
        assert_eq!(*got.borrow(), 3 * 64 + 0x17);
        release_owner_storage(7, 0x8000_0003, TlsIndex(0), |_| 1, |_, _, _| panic!("must not free"));
    }
    #[test]
    fn allocate_item_trace() {
        let p = allocate_item(TlsIndex(0), |_| 1, |bytes, kind| {
            assert_eq!((bytes, kind), (16, 0x1a));
            AllocatedItem::default()
        });
        assert_eq!((p.size, p.refs, p.table, p.enabled), (16, 1, ITEM_TABLE, true));
    }
    #[test]
    fn named_remove() {
        let mut t = NamedEntries { entries: vec![("a.txt".into(), 1), ("b.bin".into(), 2), ("c.dat".into(), 3)] };
        remove_named_entry(&mut t, "x/y/b.bin", 2, |a, b| if a == b { 0 } else { 1 }, TlsIndex(0), |_| 1, |_| {});
        assert_eq!(t.entries, vec![("a.txt".into(), 1), ("c.dat".into(), 3)]);
    }
    #[test]
    fn scoped_forward() {
        let seen = RefCell::new(0i32);
        forward_with_scope(true, true, || {}, |a, b, c, d| {
            *seen.borrow_mut() = SCOPED_TLS_INT.with(|v| v.get());
            (a + b + c + d) as u32
        }, |_| {});
        assert_eq!(*seen.borrow(), 16);
        assert_eq!(SCOPED_TLS_INT.with(|v| v.get()), 59);
    }
    #[test]
    fn rebuild() {
        let src = vec![Some(RefObject { type_chain: vec![TARGET_RTTI], field_84: 9.0, calls: vec![] }), Some(RefObject::default())];
        let mut out: [Option<RefObject>; 2] = [Some(RefObject::default()), Some(RefObject::default())];
        rebuild_outputs(2, src, &mut out);
        assert_eq!(out[0].as_ref().unwrap().field_84, 0.0);
        assert!(out[1].is_none());
    }
}
