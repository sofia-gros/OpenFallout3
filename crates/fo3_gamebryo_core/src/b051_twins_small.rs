//! 小さな双子ファイル群の下書き。
//!
//! グローバルへの書き込み、小さな構築子、転送呼び出し、文字列比較、
//! 関数表の初期化などを表す。

/// グローバル対へ書く。x は外部定数との積、y はそのまま。
pub fn write_scaled_pair(x: f32, y: f32, scale_constant: f32) -> (f32, f32) {
    (scale_constant * x, y)
}

/// 構築子Aの結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConstructA {
    /// フィールド c（0）。
    pub fc: u32,
    /// フィールド 10（0）。
    pub f10: u32,
    /// フィールド 4（1）。
    pub f4: u32,
    /// フラグ 8（1）。
    pub b8: u8,
    /// 仮想表マーカー。
    pub vtable: u32,
}

/// 構築子A。仮想表マーカーは名前つきシームとして値で受ける。
pub fn construct_a(vtable: u32) -> ConstructA {
    ConstructA { fc: 0, f10: 0, f4: 1, b8: 1, vtable }
}

/// 構築子Bの結果（フィールド8のみ 0）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConstructB {
    /// フィールド8（0）。
    pub f8: u32,
}

/// 構築子B。
pub fn construct_b() -> ConstructB {
    ConstructB { f8: 0 }
}

/// 仮想表を差し替えて基底初期化シームを 0 で呼ぶ。
pub fn replace_vtable_and_init(vtable: &mut u32, new_vtable: u32, init: &mut dyn FnMut(u32)) {
    *vtable = new_vtable;
    init(0);
}

/// 保持対象へ転送する。
pub fn forward_float(value: f32, target: &mut dyn FnMut(f32) -> i32) -> i32 {
    target(value)
}

/// バイト列を C 文字列として比較する（終端 0 までの符号なし比較）。
pub fn string_compare(a: &[u8], b: &[u8]) -> i32 {
    let mut i = 0usize;
    loop {
        let ca = a.get(i).copied().unwrap_or(0);
        let cb = b.get(i).copied().unwrap_or(0);
        if ca != cb {
            return ca as i32 - cb as i32;
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
}

/// 構築子Cの結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConstructC {
    /// フィールド c（0）。
    pub c: u32,
    /// フィールド d（0）。
    pub d: u32,
    /// フィールド a（0）。
    pub a: u32,
    /// フィールド b（1）。
    pub b: u32,
    /// 仮想表マーカー。
    pub vtable: u32,
}

/// 構築子C。
pub fn construct_c(vtable: u32) -> ConstructC {
    ConstructC { c: 0, d: 0, a: 0, b: 1, vtable }
}

/// 仮想スロット経由の文字列取得シームを呼んだ後、2引数の処理シームを呼ぶ。
pub fn virtual_then_process(fetch: &mut dyn FnMut() -> Vec<u8>, process: &mut dyn FnMut(i32, i32), a: i32, b: i32) -> Vec<u8> {
    let local = fetch();
    process(a, b);
    local
}

/// ストリームから件数分読み、各要素へ登録シームを呼ぶ。
pub fn load_stream_elements(count: u32, read_one: &mut dyn FnMut() -> Option<u32>, register: &mut dyn FnMut(u32)) {
    for _ in 0..count {
        if let Some(obj) = read_one() {
            register(obj);
        }
    }
}

/// 定数を返す（20）。
pub fn const_twenty() -> i32 {
    0x14
}

/// 定数を返す（4）。
pub fn const_four() -> i32 {
    4
}

/// フィールド設定の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldAndHandler {
    /// フィールド8。
    pub f8: i32,
    /// ハンドラマーカー。
    pub handler: u32,
}

/// 引数をフィールドへ置き、ハンドラマーカーを設定する。
pub fn set_field_and_handler(a: i32, handler: u32) -> FieldAndHandler {
    FieldAndHandler { f8: a, handler }
}

/// インポート呼び出しシームへ保持値を渡す。
pub fn call_import(value: u32, import: &mut dyn FnMut(u32) -> i32) -> i32 {
    import(value)
}

/// グローバルバイトをポインタ先へ書く。
pub fn write_global_byte(target: &mut u8, global_value: u8) {
    *target = global_value;
}

/// 関数表A（バイトオフセット順の関数識別子と末尾フラグ）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionTableA {
    /// オフセット 0x00。
    pub at_00: u32,
    /// オフセット 0x04。
    pub at_04: u32,
    /// オフセット 0x08。
    pub at_08: u32,
    /// オフセット 0x0c。
    pub at_0c: u32,
    /// オフセット 0x10。
    pub at_10: u32,
    /// オフセット 0x14。
    pub at_14: u32,
    /// オフセット 0x18。
    pub at_18: u32,
    /// オフセット 0x1c。
    pub at_1c: u32,
    /// オフセット 0x20。
    pub at_20: u32,
    /// オフセット 0x24。
    pub at_24: u32,
    /// オフセット 0x28。
    pub at_28: u32,
    /// オフセット 0x2c。
    pub at_2c: u32,
    /// 末尾バイト（1）。
    pub tail: u8,
}

/// 関数表Aを初期化する。識別子は書き込み順と異なる配置順で置かれる。
pub fn init_function_table_a(ids: [u32; 12]) -> FunctionTableA {
    FunctionTableA {
        at_00: ids[0],
        at_2c: ids[1],
        at_28: ids[2],
        at_08: ids[3],
        at_0c: ids[4],
        at_10: ids[5],
        at_14: ids[6],
        at_18: ids[7],
        at_1c: ids[8],
        at_20: ids[9],
        at_24: ids[10],
        at_04: ids[11],
        tail: 1,
    }
}

/// 関数表B（先頭4関数と2つのゼロバイト）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionTableB {
    /// 関数列。
    pub funcs: [u32; 4],
    /// バイト16（0）。
    pub byte16: u8,
    /// バイト17（0）。
    pub byte17: u8,
}

/// 関数表Bを初期化する。
pub fn init_function_table_b(funcs: [u32; 4]) -> FunctionTableB {
    FunctionTableB { funcs, byte16: 0, byte17: 0 }
}

#[cfg(test)]
#[path = "b051_twins_small_tests.rs"]
mod tests;
