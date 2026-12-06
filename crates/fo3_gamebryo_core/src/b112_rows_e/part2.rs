//! B112 行グループ E（台帳 G019、残りの短い行）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

use crate::b112_seams::{global_free, Events, InterlockedCounter};

// ---- G019:149 — リセット系スロット群、バッファ解放、リスト要素の解放と
// 全要素ドレイン、最後に list6c クリア。
pub fn row149_reset(
    buf64: Option<usize>,
    item68: Option<usize>,
    list_items: Vec<usize>,
    flags30: u32,
    events: &mut Events,
) -> u32 {
    events.record0("Reset118(0)");
    let flags = flags30 & !0x40;
    events.record0("Reset4e4(0)");
    events.record0("Reset12c(0)");
    if let Some(b) = buf64 {
        global_free(events, &format!("buf:{b}"));
    }
    if let Some(it) = item68 {
        events.record(format!("list5c.remove:{it}"));
        global_free(events, &format!("item:{it}"));
    }
    for item in list_items {
        global_free(events, &format!("item:{item}"));
        events.record(format!("list5c.remove:{item}"));
    }
    events.record0("list6c.clear");
    flags
}

// ---- G019:187 — オブジェクト取得後、スロット208があればスロット214、
// なければスロット234。obj があれば経過日数シームの count と比較し
// スロット27c以上ならスロット280(count-1)。
pub fn row187_day_gate(
    obj: Option<i32>, // GetDaysPassed の結果シーム
    slot208: bool,
    slot27c: i32,
    count_of: &mut dyn FnMut(i32) -> i32,
    events: &mut Events,
) {
    if slot208 {
        events.record0("slot214(arg)");
    } else {
        events.record0("slot234(arg)");
    }
    if let Some(days) = obj {
        let count = count_of(days);
        if slot27c >= count {
            events.record(format!("slot280:{}", count - 1));
        }
    }
}

// ---- G019:193 — パッケージから other/target を引き、actor が target なら
// target=other。タイマーが正なら減算、準備完了なら双方リセット＋完了解除、
// そうでなければパッケージシーム(0)。
pub fn row193_combat_package(
    actor: usize,
    other: usize,
    target: usize,
    timer: f32,
    ready: bool,
    same_team: bool,
    events: &mut Events,
) -> (usize, f32) {
    let mut target = target;
    if actor == target {
        target = other;
    }
    if timer > 0.0 {
        events.record0("package.timer-=elapsed"); // 経過量はグローバルシーム
    } else if ready {
        events.record0("actor.ResetCombat");
        if same_team {
            events.record0("target.ResetCombat");
        }
        events.record0("MarkDone(false)");
    } else {
        events.record0("package.signal(0)");
    }
    (target, timer)
}

// ---- G019:212 — actor のスロット1d0が偽なら face=0 で 0 を返す。
// face が無ければ取得シームで作って返す（partial: face 保持先はシーム）。
pub fn row212_face(
    slot1d0: bool,
    face: Option<usize>,
    make_face: &mut dyn FnMut() -> usize,
) -> usize {
    if !slot1d0 {
        return 0;
    }
    match face {
        Some(f) => f,
        None => make_face(),
    }
}

// ---- G019:249 — obj の解決シームが null なら false。解決先の field_00 が
// あればその値を取り、登録シーム群を呼ぶ。最後は false（トレース確定分）。
pub fn row249_resolve(
    resolved: Option<(Option<i32>, usize, usize)>, // (field_00 value, field_08, obj id)
    events: &mut Events,
) -> bool {
    if let Some((field00, field08, obj)) = resolved {
        if let Some(v) = field00 {
            events.record(format!("obj.register:{field08},{v},1"));
            events.record(format!("slot284:{obj},1"));
        }
    }
    false
}

// ---- G019:270 — ref が無ければ return。リストが無い／空なら return。
// ノードを辿り、空ノードで打ち切り、item のセルが ref のセルと違い
// セルがあれば登録シーム2つを呼ぶ。
pub fn row270_register_cell_items(
    ref_cell: Option<usize>,
    list: &[(bool, Option<(usize, Option<usize>)>)], // (is_empty, item(id, cell))
    events: &mut Events,
) {
    let cell = match ref_cell {
        None => return,
        Some(c) => c,
    };
    if list.is_empty() {
        return;
    }
    for (is_empty, item) in list {
        if *is_empty {
            break;
        }
        if let Some((item_id, item_cell)) = item {
            if *item_cell != Some(cell) {
                events.record(format!("cell.register:{item_id}"));
                events.record(format!("global_registry.register:{item_id}"));
            }
        }
    }
}

// ---- G019:275 — モデルが既にある／ローダが無い／キュー未準備なら return。
// base→form が無ければ return。count<=0 なら return。パス引きシームで
// ハンドルを得て、モデルがあれば新モデルを割当シームで差し替える。
pub fn row275_load_model(
    model_present: bool,
    loader_ready: bool,
    form_present: bool,
    count: i32,
    handle_model: Option<usize>,
    events: &mut Events,
) {
    if model_present || !loader_ready {
        return;
    }
    if !form_present {
        return;
    }
    if count <= 0 {
        return;
    }
    events.record0("registry.open(model_path)");
    if let Some(m) = handle_model {
        events.record(format!("model.assign(new:{m},{count})"));
    }
}

// ---- G019:291 — pending で item の query があれば: 述語が真なら完了シーム、
// 偽ならモード適用シームを呼び pending/other を 0 にする。
pub fn row291_pending_item(
    pending: &mut bool,
    other: &mut i32,
    item_query: bool,
    item_pred: bool,
    events: &mut Events,
) {
    if *pending && item_query {
        if item_pred {
            events.record0("item.complete");
        } else {
            events.record0("apply_mode(mode,item.second,item.first,item)");
            *pending = false;
            *other = 0;
        }
    }
}

// ---- G019:45 — TLS ガード後、引数除去シーム、新タスク生成、参照ラッパ、
// 登録シーム、arg のスロット2つを順に呼ぶ。
pub fn row45_enqueue_task(events: &mut Events) {
    events.record0("TlsGuard(0x35)");
    events.record0("remove_arg(arg)");
    events.record0("task.create(this,arg,param)");
    events.record0("task_ptr.wrap");
    events.record0("slot10(arg,&ptr,0)");
    events.record0("arg.field60.slot370(0)");
    events.record0("registry.slot044(task)");
}

// ---- G019:48 — count 個のエントリについて item があれば破棄＋解放し、
// 最後にエントリ配列の解放とイベント解放シーム。
pub fn row48_free_entries(items: &[Option<usize>], events: &mut Events) {
    for it in items {
        if let Some(p) = it {
            events.record(format!("item.destruct:{p}"));
            global_free(events, &format!("item:{p}"));
        }
    }
    global_free(events, "entries");
    events.record0("TlsFree(event)");
}

// ---- G019:55 — デストラクタ: テーブル参照差し替え、基底シーム、
// index と records の解放（records は所有ポインタ経由）。
pub fn row55_destruct(events: &mut Events) {
    events.record0("table=vtable_table");
    events.record0("base_release(1)");
    global_free(events, "index");
    global_free(events, "records");
}

// ---- G019:57 — ガード後、カーソル走査 (do-while): 取得できたら Visit と
// 解放シーム、カーソルのフラグ bit1 が立つまで繰り返す。
pub fn row57_visit_all(
    steps: &[(bool, Option<(usize, usize)>, u8)], // (got, (item, ref value), cursor flags)
    events: &mut Events,
) {
    events.record0("Guard(this)");
    for (got, pair, flags) in steps {
        if *got {
            let (item, ref_value) = pair.unwrap();
            events.record(format!("Visit:{item}"));
            events.record(format!("release_ref:{ref_value},0"));
        }
        if flags & 2 != 0 {
            break;
        }
    }
}

