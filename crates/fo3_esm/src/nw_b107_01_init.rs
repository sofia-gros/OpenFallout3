//! 初期化・構築・後始末系の行。
use crate::{push, Event};

/// 00401110: member の後始末シーム → 本体後始末シームの順に呼ぶ。
pub fn r00401110_cleanup(events: &mut Vec<Event>, member_cleanup: &mut dyn FnMut(), base_cleanup: &mut dyn FnMut()) {
    push(events, "member_cleanup"); member_cleanup();
    push(events, "base_cleanup"); base_cleanup();
}

/// 00401130: 8 つの部分レコードへ順に登録シームを呼ぶ (タグ定数はトレースのもの)。
/// 呼び出し先オフセット順: 0x1c,0x3c,0x48,0x58,0x74,0x7c,0x6c,親方向(-0x30)。
pub fn r00401130_register_parts(mut call: impl FnMut(u8, &[u32])) {
    call(0, &[0x4c444f4d, 0x54444f4d, 0x53444f4d]);
    call(1, &[0x4e4f4349]);
    call(2, &[0x4f43494d]);
    call(3, &[]);
    call(4, &[]);
    call(5, &[]);
    call(6, &[]);
    call(7, &[]);
}

/// 00401190: Deleted (flags>>3 &1) なら即帰る。そうでなければ 4 部分 + 本体初期化、
/// その後 addiction / sound の ID 解決 (0 でないものだけ、解決失敗で警告シーム)。
pub fn r00401190_init_ingestible(
    flags: u32, addiction_id: u32, sound_id: u32,
    parts: &mut dyn FnMut(u8), resolve: &mut dyn FnMut(u32) -> Option<u32>,
    warn: &mut dyn FnMut(u8, u32),
) -> (Option<u32>, Option<u32>) {
    if (flags >> 3) & 1 == 1 { return (None, None); }
    for i in 0..4 { parts(i); }
    let mut out = (None, None);
    if addiction_id != 0 {
        out.0 = resolve(addiction_id);
        if out.0.is_none() { warn(0, addiction_id); }
    }
    if sound_id != 0 {
        out.1 = resolve(sound_id);
        if out.1.is_none() { warn(1, sound_id); }
    }
    out
}

/// 00401b40: MagicItem 既定構築 (本体空)。
pub fn r00401b40_magic_item_new() -> [i32; 0] { [] }

#[derive(Debug, PartialEq)]
pub struct RecordInit { pub unkc4: f32, pub flag04: u32, pub unkb8: i32, pub unkbc: i32, pub unkc0: i32, pub unkc8: i32 }
/// 00401c40: unkc4=0.0, flag04=0x2f, unkb8=-1, unkbc=0, unkc0=0, unkc8=0 の順に代入し、最後に基底初期化シーム。
pub fn r00401c40_record_new(base_init: &mut dyn FnMut()) -> RecordInit {
    let s = RecordInit { unkc4: 0.0, flag04: 0x2f, unkb8: -1, unkbc: 0, unkc0: 0, unkc8: 0 };
    base_init();
    s
}

/// 00401e90: 文字列所有者の破棄。text が 'S' で始まる場合だけ解放シームを呼ぶ。
pub fn r00401e90_destroy_string(text: Option<&str>, free: &mut dyn FnMut()) -> u32 {
    let vtable = 0x00db389cu32; // vtable 差し替え (値はシーム定数として保持)
    if let Some(t) = text { if t.as_bytes().first() == Some(&b'S') { free(); } }
    vtable
}

/// 004029a0: テーブル差し替え後に基底後始末シーム。
pub fn r004029a0_cleanup_owner(base: &mut dyn FnMut()) -> u32 { base(); 0x00db39c0 }

#[derive(Debug, PartialEq)]
pub struct StrMapInit { pub value00: i32, pub length04: u16, pub capacity06: u16 }
/// 004029b0: 3 フィールドを 0 にしてから seed で初期化シームを呼び this を返す相当。
pub fn r004029b0_strmap_new(seed: i32, init: &mut dyn FnMut(i32)) -> StrMapInit {
    let s = StrMapInit { value00: 0, length04: 0, capacity06: 0 };
    init(seed);
    s
}

/// 00402a40 (部分): 先頭 5 フィールド 0,0,0,0,-1 の初期化までを着地。残りはソース複製シーム。
pub fn r00402a40_ctor_partial(copy_rest: &mut dyn FnMut()) -> [i32; 5] {
    let head = [0, 0, 0, 0, -1];
    copy_rest();
    head
}

/// 00403260: first=0, second=0, table 差し替え, third=0 の順。
pub fn r00403260_owner_new() -> (i32, i32, u32, i32) { (0, 0, 0x00db3cdc, 0) }

#[derive(Debug, PartialEq)]
pub struct BigFormInit { pub unk3c: u32, pub unk38: u32, pub unk04: i32, pub unk40: i32, pub unk34: i32, pub tables: [u32; 3] }
/// 004059c0: 基底初期化シーム後、mask=0xFFFFFFFF を 2 フィールドへ、表ポインタ 3 件、
/// unk04=0x13, unk40=0, unk34=2。
pub fn r004059c0_form_new(base_init: &mut dyn FnMut()) -> BigFormInit {
    base_init();
    let mask = 0xFFFF_FFFFu32;
    BigFormInit { unk3c: mask, unk38: mask, unk04: 0x13, unk40: 0, unk34: 2, tables: [0x00db452c, 0x00db44e4, 0x00db44cc] }
}

/// 00405ef0: IngredientItem 構築 (formType=0x1d, unk9C=-1, unkA0=false, 基底シーム)。
#[derive(Debug, PartialEq)]
pub struct Ingredient { pub form_type: u8, pub unk9c: i32, pub unka0: bool }
pub fn r00405ef0_ingredient_new() -> Ingredient { Ingredient { form_type: 0x1d, unk9c: -1, unka0: false } }

/// 00409690: 対の構築。first=value, second=0。
pub fn r00409690_pair_new(value: u32) -> (u32, u32) { (value, 0) }

/// 00409cc0: 確保シームが成功したら 5 フィールド 0 の子オブジェクトを置き、失敗したら 0。
pub fn r00409cc0_owner_new(alloc_ok: bool) -> (u32, Option<[i32; 5]>) {
    (0x00db582c, if alloc_ok { Some([0; 5]) } else { None })
}

/// 00416ec0: 基底 (種別 6) + param でリスト初期化シーム。
pub fn r00416ec0_typed_list_new(param: i32, init: &mut dyn FnMut(i32)) -> u8 { init(param); 6 }

/// 0041d730 (部分): 所有者の既定構築。本体は基底構築シーム列として着地。
pub fn r0041d730_owner_new(base: &mut dyn FnMut()) { base(); }

/// 0041eda0: 6 フィールドを 0 にし vtable を差し替えて this 相当を返す。
pub fn r0040eda0_owner_new() -> ([i32; 6], u32) { ([0; 6], 0x00db5c68) }

/// 0041fc20 (部分): 構築。unk04=0x8B, unk08=0, unk0C=0, unk1C=0, unk20=0, unk24=0、
/// グローバル 3 ワードはシームから取り込む。
#[derive(Debug, PartialEq)]
pub struct Obj41fc20 { pub unk04: i32, pub unk08: i32, pub unk10: u32, pub unk14: u32, pub unk18: u32 }
pub fn r0041fc20_obj_new(globals: [u32; 3]) -> Obj41fc20 {
    Obj41fc20 { unk04: 0x8B, unk08: 0, unk10: globals[0], unk14: globals[1], unk18: globals[2] }
}

/// 0041dfc0: 種別 0x41 の追加データ構築 (文字列はシーム保持)。
pub fn r0041dfc0_text_extra_new() -> u8 { 0x41 }

/// 0041e360 (部分): 種別 0x4c の追加データ構築。参照の取り込みはシーム。
pub fn r0041e360_editor_ref_move_new() -> u8 { 0x4c }

/// 0041ec50 (部分): 種別 0x0f の追加データ構築。参照取り込みはシーム。
pub fn r0041ec50_ref_extra_new() -> u8 { 0x0f }

/// 0041e760 (部分): 種別 0x55 の基底で構築。引数取り込みはシーム。
pub fn r0041e760_typed55_new() -> u8 { 0x55 }

/// 00401ae0: 派生オブジェクトを第 2 基底として後始末シームへ委譲する。
pub fn r00401ae0_destroy_derived(call: &mut dyn FnMut()) { call(); }

/// 00405a20: 401130 の別所有者版。部分順: 0x1c(3タグ), 0x3c(ICON), 0x48, 0x64, 0x5c, 親方向。
pub fn r00405a20_register_parts(mut call: impl FnMut(u8, &[u32])) {
    call(0, &[0x4c444f4d, 0x54444f4d, 0x53444f4d]);
    call(1, &[0x4e4f4349]);
    call(2, &[]);
    call(3, &[]);
    call(4, &[]);
    call(5, &[]);
}

/// 00405a70: Deleted でなければ 3 部分 + 本体初期化シームを順に呼ぶ。
pub fn r00405a70_init_parts(flags08: u32, mut call: impl FnMut(u8)) {
    let flags = flags08 >> 3;
    if (flags as u8) & 1 == 0 { for i in 0..4 { call(i); } }
}

/// 0041da40 (部分): ポインタ所有者の破棄。項目があれば通知シーム→管理者分岐シーム。
pub fn r0041da40_destroy(has_item: bool, notify: &mut dyn FnMut(), seam: &mut dyn FnMut()) {
    if has_item { notify(); seam(); }
}
