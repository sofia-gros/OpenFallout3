//! スクリプトコマンドの引数抽出 (原典 Script::ParseParameters) の下書き。
//!
//! 根拠:
//! - 本体: f3_decomp `src/f3staging/f3blk_00500000_o2.cpp` 内の当該関数定義
//!   (台帳トレースは喪失していたため本体が正典)。
//! - パラメータ型テーブル: Fallout3.exe の .data 実バイト解析で回収した
//!   62 エントリ (stride 8: 型 id / +4 フラグ / +5 isReference)。
//! - エラー書式文字列: .rdata 実バイト
//!   "DEFAULT: Param type '%d' (referenced object) unimplemented in Script::ParseParameters."
//!
//! 計算トレース (条件評価・反復・代入・呼び出しの順序、副作用、定数) を
//! 原典に一致させる。構文の形は Rust 自然な形にしてよい範囲で変えている。
//! 同定できなかった依存は名前付き seam (トレイト) の背後に置き、捏造しない。

/// コマンド引数の定義 (原典のパラメータ定義構造体)。
/// レイアウト: 名前ポインタ +0 / 型コード +4 / 省略可能フラグ +8。
/// 本体が読むのは型コードのみ。
#[derive(Clone, Copy, Debug)]
pub struct ParamDef {
    pub type_code: u32,
}

/// 参照解決で得られるオブジェクト (原典の参照オブジェクト構造体)。
/// レイアウト: +0 不明 / +4 フォーム ID / +8 フォームポインタ。
pub struct ReferencedObject {
    pub form: Option<ScriptForm>,
}

/// 本体が触るフォームの姿。実エンジンのフォーム型の seam。
#[derive(Clone, Debug)]
pub struct ScriptForm {
    /// フォームを指す不透明ハンドル (原典のフォームポインタ相当)。
    pub handle: usize,
    /// フォーム型 ID (原典の型 ID バイト)。
    pub form_type: u8,
    /// 仮想関数 IsReference() の結果。
    pub is_reference_form: bool,
    /// 動的キャスト (呪文アイテム) の結果。RTTI seam。
    pub spell_cast: Option<usize>,
    /// 動的キャスト (魔法アイテム) の結果。RTTI seam。
    pub magic_cast: Option<usize>,
    /// 動的キャスト (エフェクト設定) の結果。RTTI seam。
    pub effect_cast: Option<usize>,
    /// 本 (フォーム型 25) の付与検索結果。付与があればそのハンドル。
    pub book_enchantment: Option<usize>,
}

/// スクリプトのローカル変数表。不透明 (本体は参照解決へ素通しするだけ)。
pub struct ScriptLocals;

/// 呼び出し側参照・格納側参照の不透明ハンドル。
/// 本体では数値抽出 callee への素通しのみに使う。
#[derive(Clone, Copy, Default)]
pub struct CallContext {
    pub reference_handle: usize,
    pub container_handle: usize,
}

/// 引数の出力先 (原典の可変長引数で渡される型別ポインタ群)。
pub enum ParamOutput<'a> {
    /// char* (文字列バッファ)
    Text(&'a mut [u8]),
    /// int*
    Int(&'a mut i32),
    /// float*
    Float(&'a mut f32),
    /// char* (1 バイト出力)
    Byte(&'a mut u8),
    /// フォームポインタ出力 (0 = None)
    Form(&'a mut Option<usize>),
    /// 呪文アイテムポインタ出力
    Spell(&'a mut Option<usize>),
    /// 魔法アイテムポインタ出力
    Magic(&'a mut Option<usize>),
    /// エフェクト設定ポインタ出力
    Effect(&'a mut Option<usize>),
}

/// 本体が依存するスクリプト側・callee 群の seam。
pub trait ScriptAccess {
    /// スクリプトがコンパイル済みか (原典: フラグ bit3)。
    fn is_compiled(&self) -> bool;
    /// 参照オブジェクト解決 callee (本体回収済み・別行)。
    /// 1 始まりの添字で参照リストを引く。0 や範囲外は None。
    fn resolve_reference(&self, index: i16, locals: &ScriptLocals) -> Option<&ReferencedObject>;
    /// 数値式の抽出評価 callee (本体回収済み・別行)。
    /// 成功で Some(値)。本体からは常に evaluate=true で呼ばれる。
    fn extract_number(
        &mut self,
        data: &[u8],
        offset: &mut u32,
        ctx: &CallContext,
        evaluate: bool,
    ) -> Option<f64>;
    /// 未実装パラメータ型のエラー報告 callee (可変長 printf 系)。
    /// 書式は .rdata 実測の上記文字列。
    fn report_unimplemented_param_type(&mut self, type_code: u32);
}

/// パラメータ型テーブルの isReference 列 (バイナリ実測、型 0..=61)。
const PARAM_TYPE_IS_REFERENCE: [bool; 62] = [
    false, false, false, true, true, false, true, true, // 0..=7
    false, true, false, true, true, true, true, true, // 8..=15
    true, true, false, true, true, true, false, false, // 16..=23
    true, true, true, true, false, true, true, true, // 24..=31
    false, true, true, true, true, true, true, true, // 32..=39
    true, false, true, true, true, false, true, true, // 40..=47
    false, true, true, false, false, true, true, false, // 48..=55
    true, true, true, true, true, true, // 56..=61
];

/// 型コードが参照型かどうか (型テーブル +5 列)。
pub fn param_type_is_reference(type_code: u32) -> bool {
    PARAM_TYPE_IS_REFERENCE.get(type_code as usize).copied().unwrap_or(false)
}

/// フォーム型が参照可能型かの述語 callee (本体回収済み・33 バイト)。
/// true になる型: 24,25,26,29,30,31,40,41,46,47,49,50,52。
fn form_type_is_reference_capable(form_type: u8) -> bool {
    matches!(form_type, 24 | 25 | 26 | 29 | 30 | 31 | 40 | 41 | 46 | 47 | 49 | 50 | 52)
}

fn read_i16(data: &[u8], offset: &mut u32) -> i16 {
    let at = *offset as usize;
    let v = i16::from_le_bytes([data[at], data[at + 1]]);
    *offset += 2;
    v
}


/// フォーム出力へ書き、書いた値が有効 (非 0) かを返す小片。
fn write_form_output(outputs: &mut [ParamOutput<'_>], cursor: &mut usize, value: Option<usize>) -> bool {
    let idx = *cursor;
    *cursor += 1;
    match &mut outputs[idx] {
        ParamOutput::Form(slot) | ParamOutput::Spell(slot) | ParamOutput::Magic(slot) | ParamOutput::Effect(slot) => {
            **slot = value;
            value.is_some()
        }
        _ => false,
    }
}

/// 参照型パラメータ 1 個の処理。原典の参照分岐そのまま。
/// 戻り値 false は関数全体の失敗 (即 return false) を意味する。
fn extract_reference_parameter(
    type_code: u32,
    data: &[u8],
    offset: &mut u32,
    script: &mut dyn ScriptAccess,
    locals: &ScriptLocals,
    outputs: &mut [ParamOutput<'_>],
    cursor: &mut usize,
) -> bool {
    // マーカー 'r' を読んでから比較する (原典は後置インクリメントで読む)
    let marker = data[*offset as usize];
    *offset += 1;
    if marker != b'r' {
        return false;
    }
    let ref_index = read_i16(data, offset);
    let referenced = script.resolve_reference(ref_index, locals);
    let form = match (script.is_compiled(), referenced) {
        (true, Some(r)) => match &r.form {
            Some(f) => f.clone(),
            None => return false,
        },
        _ => return false,
    };
    let ft = form.form_type;
    // 型ごとの受理判定。出力ポインタの消費は原典の到達点でのみ起きるが、
    // 失敗時は即座に全体が false を返すため、消費の有無は観測できない。
    match type_code {
        3 => {
            if !form_type_is_reference_capable(ft) {
                return false;
            }
            let v = if form.is_reference_form { Some(form.handle) } else { None };
            write_form_output(outputs, cursor, v)
        }
        50 => {
            if !form_type_is_reference_capable(ft) && ft != 85 {
                return false;
            }
            write_form_output(outputs, cursor, Some(form.handle))
        }
        53 => {
            let v = if form.is_reference_form || ft == 85 { Some(form.handle) } else { None };
            write_form_output(outputs, cursor, v)
        }
        21 => {
            let v = if form.is_reference_form { Some(form.handle) } else { None };
            write_form_output(outputs, cursor, v)
        }
        4 | 24 | 26 => if (58..=64).contains(&ft) { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        6 => if matches!(ft, 59 | 60) { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        25 => if matches!(ft, 42 | 43) { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        35 => if matches!(ft, 42 | 8) { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        56 => if matches!(ft, 42 | 45) { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        57 => if matches!(ft, 43 | 44) { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        20 => if matches!(ft, 39 | 85) { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        9 => if ft == 57 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        27 => if ft == 65 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        12 => if ft == 13 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        54 => if ft == 102 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        13 => if ft == 69 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        14 => if ft == 71 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        15 => if ft == 12 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        47 => if ft == 97 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        16 => if ft == 7 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        17 => if ft == 8 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        19 => if ft == 6 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        29 => if ft == 73 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        30 => if ft == 74 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        33 => if ft == 53 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        42 => if ft == 84 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        43 => if ft == 83 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        34 => if ft == 42 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        36 => if ft == 79 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        37 => if ft == 85 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        38 => if ft == 5 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        39 => if ft == 86 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        40 => if ft == 49 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        49 => if ft == 98 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        58 => if ft == 45 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        59 => if ft == 44 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        60 => if ft == 52 { write_form_output(outputs, cursor, Some(form.handle)) } else { false },
        61 => write_form_output(outputs, cursor, Some(form.handle)),
        7 => {
            // 呪文アイテムへの動的キャスト。失敗したら本 (型25) を
            // 呪文アイテムとして出し、付与の有無で受理を決める。
            if form.spell_cast.is_some() {
                write_form_output(outputs, cursor, form.spell_cast)
            } else {
                let book = if ft == 25 { Some(form.handle) } else { None };
                let valid = book.is_some() && form.book_enchantment.is_some();
                let idx = *cursor;
                *cursor += 1;
                match &mut outputs[idx] {
                    ParamOutput::Spell(slot) | ParamOutput::Form(slot) => **slot = book,
                    _ => {}
                }
                valid
            }
        }
        11 => write_form_output(outputs, cursor, form.magic_cast),
        31 => write_form_output(outputs, cursor, form.effect_cast),
        _ => {
            script.report_unimplemented_param_type(type_code);
            false
        }
    }
}

/// 非参照型パラメータ 1 個の処理。原典の非参照分岐そのまま。
fn extract_value_parameter(
    type_code: u32,
    data: &[u8],
    offset: &mut u32,
    script: &mut dyn ScriptAccess,
    // 原典では数値抽出 callee へ渡るが、本 seam は引数に取らない
    _locals: &ScriptLocals,
    ctx: &CallContext,
    outputs: &mut [ParamOutput<'_>],
    cursor: &mut usize,
) -> bool {
    let compiled = script.is_compiled();
    match type_code {
        0 => {
            let length = read_i16(data, offset);
            if compiled {
                let idx = *cursor;
                *cursor += 1;
                if let ParamOutput::Text(slot) = &mut outputs[idx] {
                    let start = *offset as usize;
                    let len = length as usize;
                    slot[..len].copy_from_slice(&data[start..start + len]);
                    slot[len] = 0;
                }
            }
            *offset = offset.wrapping_add(length as i32 as u32);
            true
        }
        1 | 23 => match script.extract_number(data, offset, ctx, true) {
            Some(value) => {
                if compiled {
                    let idx = *cursor;
                    *cursor += 1;
                    if let ParamOutput::Int(slot) = &mut outputs[idx] {
                        **slot = value as i32;
                    }
                }
                true
            }
            None => false,
        },
        2 => match script.extract_number(data, offset, ctx, true) {
            Some(value) => {
                if compiled {
                    let idx = *cursor;
                    *cursor += 1;
                    if let ParamOutput::Float(slot) = &mut outputs[idx] {
                        **slot = value as f32;
                    }
                }
                true
            }
            None => false,
        },
        8 => {
            if compiled {
                let idx = *cursor;
                *cursor += 1;
                if let ParamOutput::Byte(slot) = &mut outputs[idx] {
                    **slot = data[*offset as usize];
                }
            }
            *offset += 1;
            true
        }
        5 | 41 | 51 | 52 | 55 | 28 | 10 | 18 => {
            let value = read_i16(data, offset);
            if compiled {
                let idx = *cursor;
                *cursor += 1;
                if let ParamOutput::Int(slot) = &mut outputs[idx] {
                    **slot = value as i32;
                }
            }
            true
        }
        32 => {
            let value = read_i16(data, offset);
            if compiled {
                let idx = *cursor;
                *cursor += 1;
                if let ParamOutput::Byte(slot) = &mut outputs[idx] {
                    **slot = value as u8;
                }
            }
            true
        }
        _ => false,
    }
}

/// 引数抽出の本体。原典シグネチャ:
/// (パラメータ定義列, データ, オフセット出力, 呼び出し側参照, 格納側参照,
///  スクリプト, ローカル変数表, 可変長出力群) → bool
///
/// データ先頭の i16 が引数の個数で、可変長出力の消費はこの個数で終わる
/// (終端マーカーは無い)。失敗した時点で即 false を返し、それまでに
/// 書かれた出力はそのまま残る。
pub fn parse_parameters(
    params: Option<&[ParamDef]>,
    data: &[u8],
    offset: &mut u32,
    script: &mut dyn ScriptAccess,
    locals: &ScriptLocals,
    ctx: &CallContext,
    outputs: &mut [ParamOutput<'_>],
) -> bool {
    let params = match params {
        Some(p) => p,
        None => return false,
    };
    let count = read_i16(data, offset);
    let mut cursor = 0usize;
    let mut index = 0i16;
    while index < count {
        let type_code = params[index as usize].type_code;
        let ok = if param_type_is_reference(type_code) {
            extract_reference_parameter(type_code, data, offset, script, locals, outputs, &mut cursor)
        } else {
            extract_value_parameter(type_code, data, offset, script, locals, ctx, outputs, &mut cursor)
        };
        if !ok {
            return false;
        }
        index += 1;
    }
    true
}
