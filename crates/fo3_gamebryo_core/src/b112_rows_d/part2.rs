//! B112 行グループ D（台帳 G019、アドレス 0x0074axxx–0x0075cxxx 帯の残り）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

use crate::b112_seams::{global_free, Events};

// ---- G019:148 — 初期化シーム 2 つの後、フィールド群をゼロ初期化し、
// data のフラグが真なら sub オブジェクトのシームを呼ぶ。
#[derive(Debug, PartialEq)]
pub struct Row148 {
    pub field_58: i32,
    pub field_a4: f32,
    pub field_34: i32,
    pub field_3c: f32,
    pub field_30: i32,
    pub field_a8: f32,
    pub field_ac: f32,
}
pub fn row148_reset(data_flag21: bool, events: &mut Events) -> Row148 {
    events.record0("init_a(data)");
    events.record0("init_b()");
    let r = Row148 {
        field_58: 0,
        field_a4: 0.0,
        field_34: 0,
        field_3c: 0.0,
        field_30: 0,
        field_a8: 0.0,
        field_ac: 0.0,
    };
    events.record0("slot75(0)");
    if data_flag21 {
        events.record0("field94.reset");
    }
    r
}

// ---- G019:146 — ロード系シームの後、loading でなければ field_58=0、
// リストを空まで解放し、フィールド群をリセット、flags&0x200000 で追加シーム。
pub fn row146_reset_after_load(flags: i32, loading: bool, events: &mut Events) -> Row148 {
    events.record0("load(flags,arg2)");
    let mut out = Row148 {
        field_58: 0,
        field_a4: 0.0,
        field_34: 0,
        field_3c: 0.0,
        field_30: 0,
        field_a8: 0.0,
        field_ac: 0.0,
    };
    if !loading {
        out.field_58 = 0;
        events.record0("list5c.drain_free");
        events.record0("list6c.clear");
        events.record0("slot12c(0)");
    }
    if flags & 0x200000 != 0 {
        events.record0("field94.reset");
    }
    out
}

// ---- G019:266 — effect があればモード通知、item が引ければ二段シーム、
// update シーム、item がプレイヤー（シーム値）なら時刻 0 と更新シーム。
pub fn row266_apply_effect(
    effect: Option<usize>,
    mode: i32,
    item: Option<usize>,
    item_query: Option<usize>,
    player: usize,
    events: &mut Events,
) {
    if let Some(e) = effect {
        events.record(format!("effect.mode:{e},{mode},0"));
        if let Some(q) = item_query {
            events.record(format!("item.query.signal:{q},1,0"));
        }
        events.record0("update(item,0,0,127)");
        if item == Some(player) {
            events.record0("player.time=0");
            events.record0("update_self");
        }
    }
}

// ---- G019:88 — object が無ければ return。actor へ変換でき、
// time > 3600.0 なら適用シームと時刻リセットシーム。
pub fn row88_apply_after_hour(
    object: Option<usize>,
    as_actor: Option<usize>,
    time: f32,
    events: &mut Events,
) {
    let object = match object {
        None => return,
        Some(o) => o,
    };
    if as_actor.is_some() {
        if time > 3600.0 {
            events.record(format!("Apply:{object},true"));
            events.record0("actor.ResetTime(0.0)");
        }
    }
}

// ---- G019:103 — 初期化シームの後、target があればフォーム引き→割当シーム、
// target に参照シーム、other があれば同じフォーム引きで置き換える。
pub fn row103_assign_targets(
    target: &mut Option<usize>,
    other: &mut Option<usize>,
    form_of: &mut dyn FnMut(usize) -> usize,
    events: &mut Events,
) {
    events.record0("init(a,b,c)");
    if let Some(t) = *target {
        let form = form_of(t);
        events.record(format!("Assign:{form}"));
    }
    if let Some(t) = *target {
        events.record(format!("target.addref:{t},true"));
    }
    if let Some(o) = *other {
        let form = form_of(o);
        *other = Some(form);
    }
}

// ---- G019:108 — テーブルスロット0xa5へ (this, a, 0, 0x101, 0)。
pub fn row108_slot_a5(a: i32, events: &mut Events) {
    events.record(format!("vtable[0xa5](this,{a},0,257,0)"));
}

// ---- G019:110 — 前回時刻との差の絶対値が 0.1 以上ならスロット0xa1＋
// フラグ設定、そうでなければ param へ通知シーム。
pub fn row110_time_delta_dispatch(
    prev: f64,
    now: f64,
    events: &mut Events,
) {
    let delta = now - prev;
    let mag = delta.abs();
    if mag >= 0.1 {
        events.record0("vtable[0xa1](this,param,1)");
        events.record0("field04.SetFlag(1)");
    } else {
        events.record0("param.Notify");
    }
}

// ---- G019:120 — context があれば target へ適用シーム、option があれば
// テーブルスロット168で適用、actor があれば更新シーム。
pub fn row120_apply_context(
    context: Option<(usize, Option<usize>)>, // (target, option)
    actor: Option<usize>,
    events: &mut Events,
) {
    if let Some((target, option)) = context {
        events.record(format!("target.apply:{target}"));
        if let Some(opt) = option {
            events.record(format!("methods[168](this,actor,{opt},0,0,true,0)"));
        }
    }
    if actor.is_some() {
        events.record0("actor.update");
    }
}

// ---- G019:121 — src があり effect の field_30 か field_2c があれば
// 適用シーム、src.other があればテーブル適用シーム。
pub fn row121_apply_source(
    src: Option<(bool, Option<usize>)>, // (effect has field30|field2c, other)
    events: &mut Events,
) {
    if let Some((effect_active, other)) = src {
        if effect_active {
            events.record0("effect.apply(target,n)");
            if let Some(o) = other {
                events.record(format!("table.apply(this,target,{o},0,0,1,0)"));
            }
        }
    }
}

// ---- G019:122 — data があり handler があれば適用シーム、
// extra があればテーブル適用シーム。
pub fn row122_apply_data(
    data: Option<(usize, Option<usize>)>, // (handler, extra)
    events: &mut Events,
) {
    if let Some((handler, extra)) = data {
        events.record(format!("handler.apply:{handler}"));
        if let Some(e) = extra {
            events.record(format!("table.apply(this,target,{e},0,0,1,0)"));
        }
    }
}

// ---- G019:39 — arg 述語が真でリスト先頭チェーンがあれば新配列を作り、
// 先頭 item のコピーを結果の末尾位置へ入れて返す。
pub fn row39_copy_first_item(
    arg_ok: bool,
    chain: Option<i32>, // 先頭 item の値（チェーンが空なら None）
    events: &mut Events,
) -> Option<Vec<i32>> {
    let mut result = None;
    if arg_ok {
        if let Some(item) = chain {
            events.record0("array.create");
            let mut arr = vec![item];
            arr.push(item); // result->data[result->count()] = *src の形
            result = Some(arr);
        }
    }
    result
}

// ---- G019:158 — first シーム、attached があれば Apply、second シーム、
// recipient があれば Apply の順。
pub fn row158_fanout(attached: Option<usize>, recipient: Option<usize>, events: &mut Events) {
    events.record0("first.apply(context)");
    if let Some(a) = attached {
        events.record(format!("attached.Apply:{a}"));
    }
    events.record0("second.apply(context)");
    if let Some(r) = recipient {
        events.record(format!("recipient.Apply:{r}"));
    }
}

// ---- G019:179 — 保持チェーンの各段が揃い、値の field_05 が 0 で、
// field_40 と別物ならスロット12cへ値を渡す。途中で欠ければ return。
pub fn row179_chain_pass(
    holder: Option<usize>,
    holder_field30: Option<usize>,
    resolved: Option<(usize, i32)>, // (value, field_05)
    field_40: Option<usize>,
    events: &mut Events,
) {
    if holder.is_none() {
        return;
    }
    if holder_field30.is_none() {
        return;
    }
    let (v, f05) = match resolved {
        None => return,
        Some(r) => r,
    };
    let b = f05 != 0;
    if b {
        return;
    }
    if field_40.is_none() {
        return;
    }
    if Some(v) == field_40 {
        return;
    }
    events.record(format!("slot12c:{v}"));
}

