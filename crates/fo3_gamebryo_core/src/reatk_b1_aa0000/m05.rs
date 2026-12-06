//! 第一群その5: スロット呼び出し・複製・名前大域初期化・末尾解析・情報行構築。
//! 未同定の呼び先・大域値は seam として受け取る。

/// 0x00aad330: 有効ならモード1、無効ならモード0で、幅4のスロット seam を呼び、
/// 戻り値が 0 のときだけ真を返す。
pub fn slot_call_is_zero(
    value: u32,
    enabled: bool,
    slot: &mut dyn FnMut(u32, u32, i32) -> i32,
) -> bool {
    let mut mode = 0;
    if enabled {
        mode = 1;
    }
    slot(value, 4, mode) == 0
}

/// 0x00ab9e50: 生成 seam の結果をそのまま返す。
pub fn create_object_b(create: &mut dyn FnMut() -> u32) -> u32 {
    create()
}

/// 0x00aab2a0: フラグ bit0 が立っていない場合だけ更新 seam へ転送する。
pub fn flag_clear_forward_b(flags: u32, a: u32, b: u32, forward: &mut dyn FnMut(u32, u32)) {
    if (flags & 1) == 0 {
        forward(a, b);
    }
}

/// 複製元の状態（0x00aad660）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CloneSrc {
    pub field08: i32,
}

/// 複製先の状態（0x00aad660）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CloneDst {
    pub field08: i32,
}

impl CloneSrc {
    /// 0x00aad660: 基底複製 seam を先に呼び、その後に field08 を写す。
    pub fn clone_into(&self, dst: &mut CloneDst, base: &mut dyn FnMut(&mut CloneDst)) {
        base(dst);
        dst.field08 = self.field08;
    }
}

/// 0x00aafc50: 生成 seam の結果をそのまま返す。
pub fn create_object_c(create: &mut dyn FnMut() -> u32) -> u32 {
    create()
}

/// 0x00ab8590: 生成 seam の結果をそのまま返す。
pub fn create_object_d(create: &mut dyn FnMut() -> u32) -> u32 {
    create()
}

/// 0x00ab8ff0: 生成 seam の結果をそのまま返す。
pub fn create_object_e(create: &mut dyn FnMut() -> u32) -> u32 {
    create()
}

/// 名前保持オブジェクト（名前大域初期化群の共通形）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NameHolder {
    pub name: String,
}

fn init_name_global(slot: &mut Option<NameHolder>, text: &str, pool: &mut dyn FnMut(&str) -> String) {
    *slot = Some(NameHolder { name: pool(text) });
}

/// 0x00aa5f20: 大域へ "BSX" の名前保持オブジェクトを生成して代入する。
pub fn init_global_bsx(slot: &mut Option<NameHolder>, pool: &mut dyn FnMut(&str) -> String) {
    init_name_global(slot, "BSX", pool);
}

/// 0x00ab01f0: 大域へ "FRN" の名前保持オブジェクトを生成して代入する。
pub fn init_global_frn(slot: &mut Option<NameHolder>, pool: &mut dyn FnMut(&str) -> String) {
    init_name_global(slot, "FRN", pool);
}

/// 0x00ab7b90: 大域へ "BSW" の名前保持オブジェクトを生成して代入する。
pub fn init_global_bsw(slot: &mut Option<NameHolder>, pool: &mut dyn FnMut(&str) -> String) {
    init_name_global(slot, "BSW", pool);
}

/// 0x00ab7e40: 大域へ "PAP" の名前保持オブジェクトを生成して代入する。
pub fn init_global_pap(slot: &mut Option<NameHolder>, pool: &mut dyn FnMut(&str) -> String) {
    init_name_global(slot, "PAP", pool);
}

/// 0x00aba030: 大域へ "TXD" の名前保持オブジェクトを生成して代入する。
pub fn init_global_txd(slot: &mut Option<NameHolder>, pool: &mut dyn FnMut(&str) -> String) {
    init_name_global(slot, "TXD", pool);
}

/// 0x00aa70e0: 名前末尾の [0-9#@] の並びを数え、その分と直前1文字を除いた
/// 位置から始まる部分文字列を数値変換 seam へ渡す。部分文字列が空でなければ真。
/// 戻り値は (found, seam の戻り値)。
/// 注意: 末尾の並びが名前全体に達する場合、原典は先頭より前を読む未定義動作になる。
/// ここでは走査を先頭で止める（記録のみ・MAPPING 参照）。
pub fn suffix_parse(name: &str, parse: &mut dyn FnMut(&str) -> i64) -> (bool, i64) {
    let bytes = name.as_bytes();
    let length = bytes.len();
    let mut count: usize = 1;
    let mut cursor: isize = length as isize - 1;
    while cursor >= 0 {
        let ch = bytes[cursor as usize];
        let in_set = ch.is_ascii_digit() || ch == b'#' || ch == b'@';
        if !(in_set && count <= length) {
            break;
        }
        count += 1;
        cursor -= 1;
    }
    let new_length = length.wrapping_sub(count);
    let suffix_start = (new_length + 1).min(length);
    let suffix = &name[suffix_start..];
    let found = !suffix.is_empty();
    let value = parse(suffix);
    (found, value)
}

/// 0x00aaa790: 基底行構築 seam を呼び、重複文字列 seam の結果と
/// モード表示行を追加し、保持先と対象の両方がある場合だけ表示 seam を呼ぶ。
/// モード表示は 0→"NORMAL"、1→"ALLPASS"、それ以外→"ALLFAIL"。
pub fn info_lines(
    lines: &mut Vec<String>,
    global_text: &str,
    mode: u32,
    holder_object: Option<Option<u32>>,
    base: &mut dyn FnMut(&mut Vec<String>),
    duplicate: &mut dyn FnMut(&str) -> String,
    view: &mut dyn FnMut(&mut Vec<String>, u32),
) {
    base(lines);
    let dup = duplicate(global_text);
    lines.push(dup);
    let mode_text = if mode == 0 {
        "NORMAL"
    } else if mode == 1 {
        "ALLPASS"
    } else {
        "ALLFAIL"
    };
    lines.push(format!("cull mode {mode_text}"));
    if let Some(Some(object)) = holder_object {
        view(lines, object);
    }
}
