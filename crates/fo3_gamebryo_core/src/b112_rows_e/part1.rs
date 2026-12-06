//! B112 行グループ E（台帳 G019、残りの短い行）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

use crate::b112_seams::{global_free, Events, InterlockedCounter};


// ---- G019:12 — リストの各 item を解放してからリストをクリアし、
// ローカル list を 0 にする（do-while 走査）。
pub struct Node12 {
    pub item: Option<usize>,
    pub next: Option<Box<Node12>>,
}
pub fn row12_free_list(head: Option<Box<Node12>>, events: &mut Events) {
    let mut node = head;
    while let Some(mut n) = node {
        match n.item {
            None => break,
            Some(item) => {
                node = n.next.take();
                global_free(events, &format!("item:{item}"));
            }
        }
    }
    events.record0("list.clear");
}

// ---- G019:21 — 構築: フィールド群へテーブル参照シーム値と 0 を並べ、
// カウンタを増分し、最後に別テーブル参照へ差し替えて this を返す。
// テーブル参照そのものはバイナリ側アドレスなので識別子シームで受ける。
#[derive(Debug, PartialEq)]
pub struct Row21 {
    pub field_0c: i32,
    pub field_04: i32,
    pub table_00: usize,
    pub table_08: usize,
    pub field_10_is_field_0c: bool,
    pub table_14: usize,
    pub field_18: i32,
}
pub fn row21_construct(
    tables_initial: (usize, usize, usize),
    tables_final: (usize, usize),
    counter: &mut InterlockedCounter,
) -> Row21 {
    let zero = 0;
    let mut r = Row21 {
        field_0c: zero,
        field_04: zero,
        table_00: tables_initial.0,
        table_08: tables_initial.1,
        field_10_is_field_0c: true,
        table_14: tables_initial.2,
        field_18: zero,
    };
    counter.increment();
    r.table_00 = tables_final.0;
    r.table_14 = tables_final.1;
    r
}

// ---- G019:22 — 破棄: スロットへテーブル参照シーム値を入れ、カウンタ減分、
// 基底破棄シーム、arg&1 なら解放シーム (size 0x1C)。
pub fn row22_destruct(
    arg: i32,
    counter: &mut InterlockedCounter,
    events: &mut Events,
) {
    events.record0("slot=vtable_table");
    counter.decrement();
    events.record0("base_destruct");
    if arg & 1 != 0 {
        events.record0("free(this,0x1c)");
    }
}

// ---- G019:43 — Find シームが真なら Remove シームと解放シームを呼ぶ。
pub fn row43_find_remove(
    find: &mut dyn FnMut() -> Option<usize>,
    events: &mut Events,
) {
    if let Some(object) = find() {
        events.record0("methods[5].remove(key)");
        events.record(format!("release_object:{object},0"));
    }
}

// ---- G019:52 — マネージャ→ctx→receiver の Dispatch(first, first, second)
// の結果を ctx の後処理シームへ渡す。
pub fn row52_dispatch(
    dispatch: &mut dyn FnMut(usize, usize, usize) -> usize,
    first: usize,
    second: usize,
    events: &mut Events,
) {
    let result = dispatch(first, first, second);
    events.record(format!("ctx.after_dispatch:{result}"));
}

// ---- G019:54 — storage→ctx→target のテーブル評価 (target, argument, argument)
// の結果を ctx の後処理シームへ渡す。
pub fn row54_evaluate(
    evaluate: &mut dyn FnMut(usize, usize) -> usize,
    argument: usize,
    events: &mut Events,
) {
    let result = evaluate(argument, argument);
    events.record(format!("ctx.after_evaluate:{result}"));
}

// ---- G019:65 — source からのフィールド移し替え: 値コピーと所有権移動
// （source 側を 0 にする）を含む。トレース文順どおり。
#[derive(Debug, Default, PartialEq)]
pub struct Row65 {
    pub value20: i32,
    pub flag30: bool,
    pub field_64: usize,
    pub field_38: i32,
    pub field_3c: i32,
    pub field_34: i32,
    pub extra68: Option<usize>,
    pub field_24: i32,
    pub field_58: i32,
    pub value_a4: f32,
    pub value_a8: f32,
    pub value_ac: f32,
}
pub fn row65_transfer(dst: &mut Row65, src: &mut Row65, events: &mut Events) {
    dst.value20 = src.value20;
    events.record0("part.copy_from(source.part)");
    dst.flag30 = src.flag30;
    dst.field_64 = src.field_64;
    src.field_64 = 0;
    dst.field_38 = src.field_38;
    dst.field_3c = src.field_3c;
    dst.field_34 = src.field_34;
    if let Some(extra) = src.extra68 {
        dst.extra68 = Some(extra);
        src.extra68 = None;
        dst.field_24 = src.field_24;
        events.record0("SetField(source.field40)");
        dst.field_58 = src.field_58;
        events.record0("smallObj.copy_from(source.smallObj)");
        dst.value_a4 = src.value_a4;
        dst.value_a8 = src.value_a8;
        dst.value_ac = src.value_ac;
    }
}

// ---- G019:77 — プロセスがあれば: チェックが偽なら Set284(a,-1) で false、
// フラグ bit2 が立てば Set284(a,1) で false（トレースは後続を省略、partial）。
pub fn row77_process_check(
    process: Option<usize>,
    check: &mut dyn FnMut() -> bool,
    flag_byte: u8,
    events: &mut Events,
) -> Option<bool> {
    if process.is_some() {
        if !check() {
            events.record0("Set284(a,-1)");
            return Some(false);
        }
        if ((flag_byte >> 2) & 1) != 0 {
            events.record0("Set284(a,1)");
            return Some(false);
        }
    }
    None
}

// ---- G019:83 — 結果オブジェクトの取得後、field_40 が 0 ならスロット2つ、
// flag の現在値で value を作り、対象との距離が value より大きければ return、
// field_40 が 0 なら対象スロット13cを呼ぶ（partial: 入れ子の一部は省略記法）。
pub fn row83_target_range(
    field_40: Option<usize>,
    flag_value: Option<i32>,
    distance: &mut dyn FnMut(usize) -> f32,
    events: &mut Events,
) {
    if field_40.is_none() {
        events.record0("slot08c(arg)");
        events.record0("slot090(arg,0)");
    }
    let mut value = 0.0f32;
    if let Some(cur) = flag_value {
        value = cur as f32;
    }
    if let Some(target) = field_40 {
        if distance(target) > value {
            return;
        }
    }
    if field_40.is_none() {
        events.record0("result.slot13c(arg,0,const,0)");
    }
}

// ---- G019:91 — b が無い／マーク済み／a が無い／formType!=0x1c なら false。
// extra があり（音声あり or pack 無し or pack フラグ bit0 なし）なら warn。
// Handle が真で状態があれば Release と extra 再取得・クリア。最後は false。
pub fn row91_handle(
    b: Option<(bool, Option<u32>)>, // (is_marked0, pack flags)
    a: Option<(u8, Option<(bool, bool)>, bool)>, // (form_type, extra(voice, set_done), state)
    events: &mut Events,
) -> bool {
    let (marked, pack_flags) = match b {
        None => return false,
        Some(v) => v,
    };
    if marked {
        return false;
    }
    let (form_type, extra, state) = match a {
        None => return false,
        Some(v) => v,
    };
    if form_type != 0x1c {
        return false;
    }
    let mut warn = false;
    if let Some((voice, _)) = extra {
        if voice || pack_flags.is_none() || (pack_flags.unwrap() & 1) == 0 {
            warn = true;
        }
        events.record(format!("a.Handle(b,{warn})"));
        if state {
            events.record0("a.Release");
            events.record0("extra.Set(a,0)");
        }
    }
    false
}

