//! B139 バンドル下書き (その1)。原典 f3blk_00600000_o2.cpp の本体に基づく。
//! 同定できない呼び先・大域値は名前付きシーム (クロージャ引数) として分離した。

/// 値保持部の末尾 float (原典 State の value フィールド)。
#[derive(Debug, Default)]
pub struct ValueState {
    pub value: f32,
}

/// VA 006139f0: enabled が非0で state が非 null のときだけ value を書き込む。
pub fn set_value_006139f0(enabled: i32, state: Option<&mut ValueState>, value: f32) {
    if enabled != 0 {
        if let Some(current) = state {
            current.value = value;
        }
    }
}

/// VA 0061dd00 の対象: 29 要素のエントリ表。
#[derive(Debug)]
pub struct Entries0061dd00 {
    pub entries: [u32; 29],
}

/// VA 0061dd00: index <= 28 のとき対象要素の bit0 を落とし bit1 を立て true。
pub fn entries_mark_0061dd00(owner: &mut Entries0061dd00, index: u32) -> bool {
    if index <= 28 {
        let i = index as usize;
        owner.entries[i] = (owner.entries[i] & !1u32) | 2u32;
        return true;
    }
    false
}

/// VA 00602020 の初期化結果フィールド群。
#[derive(Debug, PartialEq)]
pub struct OwnerInit {
    pub value: u8,
    pub at_least: bool,
    pub greater: bool,
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub zero: bool,
}

/// VA 00602020: value は u8 へ切り詰め、比較結果と引数をそのまま格納し zero=false。
pub fn owner_init_00602020(v: u16, low: u16, high: u16, x: u8, y: u8, z: u8) -> OwnerInit {
    OwnerInit {
        value: v as u8,
        at_least: v >= low,
        greater: v > high,
        a: x,
        b: y,
        c: z,
        zero: false,
    }
}

/// VA 00602d70 の対象 (逃走リクエスト)。
#[derive(Debug, PartialEq)]
pub struct FleeRequest {
    pub unk_b0: f32,
}

/// VA 00602d70: コンストラクタは unk_b0 に 128.0 を入れる。
pub fn flee_request_new_00602d70() -> FleeRequest {
    FleeRequest { unk_b0: 128.0 }
}

/// VA 006035b0 のコピー元末尾 4 float。
#[derive(Debug)]
pub struct TailSource {
    pub b0: f32,
    pub b4: f32,
    pub b8: f32,
    pub bc: f32,
}

/// VA 006035b0 のコピー先。
#[derive(Debug)]
pub struct TailDest {
    pub b0: f32,
    pub b4: f32,
    pub b8: f32,
    pub bc: f32,
    pub base_marker: i32,
}

/// VA 006035b0: 先に基底コピー (シーム) を呼び、その後に末尾 4 float をコピーする。
pub fn copy_tail_006035b0(
    src: &TailSource,
    dest: &mut TailDest,
    base_copy: impl FnOnce(&mut TailDest),
) {
    base_copy(dest);
    dest.b0 = src.b0;
    dest.b4 = src.b4;
    dest.b8 = src.b8;
    dest.bc = src.bc;
}

/// VA 00605c60: ヒープ確保シームへ count*48 バイトを依頼する。
pub fn alloc48_00605c60(count: u32, alloc: impl FnOnce(u32) -> usize) -> usize {
    alloc(count.wrapping_mul(48))
}

/// VA 00605ca0: ヒープ確保シームへ count*60 バイトを依頼する。
pub fn alloc60_00605ca0(count: u32, alloc: impl FnOnce(u32) -> usize) -> usize {
    alloc(count.wrapping_mul(60))
}

/// VA 00605c80: 再確保シームへ count*48 バイトを依頼する。
pub fn realloc48_00605c80(ptr: usize, count: u32, realloc: impl FnOnce(usize, u32) -> usize) -> usize {
    realloc(ptr, count.wrapping_mul(48))
}

/// VA 00605cc0: 再確保シームへ count*60 バイトを依頼する。
pub fn realloc60_00605cc0(ptr: usize, count: u32, realloc: impl FnOnce(usize, u32) -> usize) -> usize {
    realloc(ptr, count.wrapping_mul(60))
}

/// VA 006193a0 が読む大域状態 (シームとして渡す)。
#[derive(Debug)]
pub struct QueryState {
    pub enabled: bool,
    pub value: bool,
}

/// VA 006193a0: 大域が存在し enabled のとき value を返し、それ以外は false。
pub fn query_006193a0(state: Option<&QueryState>) -> bool {
    if let Some(s) = state {
        if s.enabled {
            return s.value;
        }
    }
    false
}
