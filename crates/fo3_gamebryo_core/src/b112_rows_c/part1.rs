//! B112 行グループ C（台帳 G019、アドレス 0x0074dxxx–0x00753xxx 帯）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

use crate::b112_seams::Events;


// ---- G019:130 — コンストラクタ初期値: m20=-1.0、m28=3、残りは 0 系、
// m_x リセットシームと m38s 基底初期化を含む。
#[derive(Debug, PartialEq)]
pub struct Row130 {
    pub m20: f32,
    pub m1c: f32,
    pub m24: i32,
    pub ma8: f32,
    pub m64: i32,
    pub mac: f32,
    pub m68: i32,
    pub m44: i32,
    pub m84: i32,
    pub m88: i32,
    pub m8c: i32,
    pub m34: i32,
    pub m58: i32,
    pub m54: i32,
    pub m30: i32,
    pub m48: i32,
    pub m4c: i32,
    pub m90: i32,
    pub mb0: i32,
    pub m28: i32,
}
pub fn row130_construct(events: &mut Events) -> Row130 {
    events.record0("base:m38s");
    events.record0("m_x.Reset");
    Row130 {
        m20: -1.0,
        m1c: 0.0,
        m24: 0,
        ma8: 0.0,
        m64: 0,
        mac: 0.0,
        m68: 0,
        m44: 0,
        m84: 0,
        m88: 0,
        m8c: 0,
        m34: 0,
        m58: 0,
        m54: 0,
        m30: 0,
        m48: 0,
        m4c: 0,
        m90: 0,
        mb0: 0,
        m28: 3,
    }
}

// ---- G019:37 — キュー先頭の取り出し: output へ書き込みシーム、head 前進、
// value があれば Release シームとプール返却シーム。成功で true。
pub struct QueueNode {
    pub value: Option<usize>,
    pub id: usize,
}
pub struct SimpleQueue {
    pub nodes: Vec<QueueNode>,
}
pub fn row37_dequeue(
    q: &mut SimpleQueue,
    events: &mut Events,
    write_output: &mut dyn FnMut(usize),
) -> bool {
    if q.nodes.is_empty() {
        return false;
    }
    let current = q.nodes.remove(0);
    write_output(current.id);
    if let Some(v) = current.value {
        events.record(format!("value.Release:{v}"));
        events.record(format!("pool.free_node:{}", current.id));
        return true;
    }
    false
}

// ---- G019:60 — 属性値: 直接参照テーブルが真なら actor 値そのまま。
// そうでなければ actor の補正値シームを 2 回加える形
// （subtotal = Get + extra、return subtotal + modifiers(key)）。
pub fn row60_actor_value(
    direct: bool,
    get_value: &mut dyn FnMut() -> f32,
    modifier: &mut dyn FnMut() -> f32,
    actor_present: bool,
) -> f32 {
    if direct {
        return get_value();
    }
    let mut extra = 0.0f32;
    if actor_present {
        extra = modifier();
        let subtotal = get_value() + extra;
        return subtotal + modifier();
    }
    // トレースでは actor が無い場合の return が明示されないため、
    // ここは partial: 計算済みの subtotal 経路のみ確定。
    get_value() + extra
}

// ---- G019:61 — G019:60 の別エントリ（BaseOnly 判定版）。計算は同形:
// sum = Get + extra、result = sum + modifiers(index) を返す。
pub fn row61_actor_value(
    base_only: bool,
    get_value: &mut dyn FnMut() -> f32,
    modifier: &mut dyn FnMut() -> f32,
    actor_present: bool,
) -> f32 {
    if base_only {
        return get_value();
    }
    let mut extra = 0.0f32;
    if actor_present {
        extra = modifier();
        let sum = get_value() + extra;
        let result = sum + modifier();
        return result;
    }
    get_value() + extra
}

// ---- G019:59 — 経過時間による設定値の換算:
// now < start なら now += wrap（定数シーム）、elapsed = now - start、
// return (rate_constant / setting_value) * elapsed。
// rate 定数そのものはバイナリ側定数なので引数シーム。
pub fn row59_scaled_elapsed(
    setting_value: f32,
    now: f32,
    start: f32,
    wrap: f32,
    rate_constant: f32,
) -> f32 {
    let mut now = now;
    if now < start {
        now += wrap;
    }
    let elapsed = now - start;
    (rate_constant / setting_value) * elapsed
}

// ---- G019:206 — Location が無ければ 0。Resolve の結果を
// alternate でなければ first、そうでなければ second へ入れ、結果を返す。
pub struct LocationCache {
    pub first: Option<usize>,
    pub second: Option<usize>,
}
pub fn row206_resolve_location(
    cache: &mut LocationCache,
    location: Option<usize>,
    resolve: &mut dyn FnMut(usize) -> usize,
    alternate: bool,
) -> usize {
    let location = match location {
        None => return 0,
        Some(l) => l,
    };
    let result = resolve(location);
    if !alternate {
        cache.first = Some(result);
    } else {
        cache.second = Some(result);
    }
    result
}

// ---- G019:165 — target/index の保存と input の 5 フィールドコピー、
// object があり無効化されていなければスロット( slot, 1 ) シーム。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Input165 {
    pub flag: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub kind: i32,
}
#[derive(Debug, PartialEq)]
pub struct Row165 {
    pub target: Option<usize>,
    pub index: u8,
    pub data: Input165,
}
pub fn row165_store(
    obj: &mut Row165,
    object: Option<usize>,
    slot: u8,
    input: Option<&Input165>,
    disabled: bool,
    events: &mut Events,
) {
    obj.target = object;
    obj.index = slot;
    if let Some(input) = input {
        obj.data.flag = input.flag;
        obj.data.x = input.x;
        obj.data.y = input.y;
        obj.data.z = input.z;
        obj.data.kind = input.kind;
        if object.is_some() && !disabled {
            events.record(format!("object.slot_set:{slot},1"));
        }
    }
}

// ---- G019:235 — actor 値の現在/基準比較で 3 つのフラグビットを設定する行。
pub fn row235_update_flags(
    current16: f32,
    base16: f32,
    current22: f32,
    base22: f32,
    extra_flag: bool,
    set: &mut dyn FnMut(u32, bool),
) {
    let first = current16 < base16;
    let second = current22 < base22;
    set(0x2000_0000, first);
    set(0x4000_0000, second);
    set(0x1000_0000, extra_flag);
}

// ---- G019:218 — スロットで選んだ側の時刻との差の絶対値が閾値（定数シーム）
// 以上なら通知シーム＋所有者シーム、未満なら arg の解放シーム。
pub fn row218_time_gate(
    _slot_b: bool,
    slot_time: f64,
    now: f64,
    threshold: f32,
    events: &mut Events,
) {
    let diff = now - slot_time;
    let mag = diff.abs() as f32;
    if mag >= threshold {
        events.record0("slot.notify(arg,1)");
        events.record0("slotA.owner.signal(1)");
    } else {
        events.record0("arg.release");
    }
}

// ---- G019:195 — ref があれば 2 つの述語シームのどちらかが真のとき、
// 判定シームの結果 > 0 を result とする。既定は false。
pub fn row195_predicate(
    ref_present: bool,
    pred_a: &mut dyn FnMut() -> bool,
    pred_b: &mut dyn FnMut() -> bool,
    judge: &mut dyn FnMut() -> i32,
) -> bool {
    let mut result = false;
    if ref_present {
        let first = pred_a();
        let second = pred_b();
        if first || second {
            result = judge() > 0;
        }
    }
    result
}

