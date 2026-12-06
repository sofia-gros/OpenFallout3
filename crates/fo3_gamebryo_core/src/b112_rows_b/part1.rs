//! B112 行グループ B（台帳 G019、アドレス 0x0074axxx–0x0074dxxx 帯）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

use crate::b112_seams::Events;


// ---- G019:119 — actor がいてメソッド0xd7が真なら total へ amount を加算。
pub struct AmountTotal {
    pub total: f32,
}
pub fn row119_add_amount(
    obj: &mut AmountTotal,
    actor_present: bool,
    method_d7: &mut dyn FnMut() -> bool,
    amount: f32,
) {
    if actor_present && method_d7() {
        obj.total += amount;
    }
}

// ---- G019:112 — テーブル更新後、out に value=0.0 / type=2 を書いて返す。
#[derive(Debug, PartialEq)]
pub struct ResultOut {
    pub value: f32,
    pub type_: i32,
}
pub fn row112_make_result(events: &mut Events, out: &mut ResultOut) {
    events.record0("table.update(this)");
    out.value = 0.0;
    out.type_ = 2;
}

// ---- G019:216 — 条件が揃えば field_1d4 = 1.0 / f134、さもなくば 0.0。
pub struct RateHolder {
    pub field_1d4: f32,
}
pub struct Inner114 {
    pub flags: u32,
    pub field_134: f32,
}
pub fn row216_rate(
    obj: &mut RateHolder,
    inner: Option<&Inner114>,
    slot118: bool,
    b: bool,
) {
    if let Some(p) = inner {
        if slot118 && (p.flags & 2) != 0 && b {
            obj.field_1d4 = 1.0 / p.field_134;
            return;
        }
    }
    obj.field_1d4 = 0.0;
}

// ---- G019:226 — 配列スロットへ node を入れ、limb 1 なら field_218=0、
// limb 0 なら field_21c=0（トレースでは入れ子 IF のため両方は同時に起きない
// 形で書かれているが、文順どおり逐次評価する）。
pub struct LimbNodes {
    pub arr: Vec<Option<usize>>,
    pub field_218: i32,
    pub field_21c: i32,
}
pub fn row226_set_limb(obj: &mut LimbNodes, limb: usize, node: Option<usize>) {
    if obj.arr.len() <= limb {
        obj.arr.resize(limb + 1, None);
    }
    obj.arr[limb] = node;
    if limb == 1 {
        obj.field_218 = 0;
    }
    if limb == 0 {
        obj.field_21c = 0;
    }
}

// ---- G019:20 — プール取得が成功したらエントリ登録シームを呼び true。
pub fn row20_pool_acquire(
    acquire: &mut dyn FnMut() -> Option<usize>,
    register: &mut dyn FnMut(usize),
) -> bool {
    if let Some(target) = acquire() {
        register(target);
        return true;
    }
    false
}

// ---- G019:40 — コンストラクタ: 基底(0)、f30=b、f34=0、f38=a、
// 名前登録シーム、モード設定シーム(4) の順。
#[derive(Debug, PartialEq)]
pub struct Row40 {
    pub base_arg: i32,
    pub f30: i32,
    pub f34: i32,
    pub f38: i32,
}
pub fn row40_construct(a: i32, b: i32, name: &str, events: &mut Events) -> Row40 {
    let r = Row40 { base_arg: 0, f30: b, f34: 0, f38: a };
    events.record(format!("set_name:{name}"));
    events.record0("set_mode:4");
    r
}

// ---- G019:213 — slots[idx]=item、item があれば alpha を idx==0 で切替。
pub struct MenuSlots {
    pub slots: Vec<Option<MenuItem>>,
}
#[derive(Debug, PartialEq)]
pub struct MenuItem {
    pub alpha: f32,
}
pub fn row213_set_slot(menu: &mut MenuSlots, idx: usize, item: Option<MenuItem>) {
    if menu.slots.len() <= idx {
        menu.slots.resize_with(idx + 1, || None);
    }
    let mut item = item;
    if let Some(it) = &mut item {
        it.alpha = if idx == 0 { 1.0 } else { 0.0 };
    }
    menu.slots[idx] = item;
}

// ---- G019:230 — 要素が無ければ true。あれば結合テーブル[idx][n]==0x35。
pub fn row230_lookup(
    elem: Option<(usize, usize)>,
    table: &dyn Fn(usize, usize) -> u8,
) -> bool {
    match elem {
        None => true,
        Some((idx, n)) => table(idx, n) == 0x35,
    }
}

// ---- G019:89 — テーブル行列を引き、セル値が 1 なら true、それ以外 false。
pub fn row89_cell_is_one(
    entry: Option<(usize, usize)>,
    table: &dyn Fn(usize, usize) -> u8,
) -> bool {
    if let Some((row, column)) = entry {
        if table(row, column) == 1 {
            return true;
        }
    }
    false
}

// ---- G019:118 — エントリが無ければ true、あれば行列マッチシームの結果。
pub fn row118_entry_match(
    entry: Option<(usize, usize)>,
    is_match: &mut dyn FnMut(usize, usize) -> bool,
) -> bool {
    match entry {
        None => true,
        Some((row, column)) => is_match(row, column),
    }
}

// ---- G019:232 — data が無ければ新規作成し、other で初期化シームを呼ぶ。
pub struct DataHolder {
    pub data: Option<Row232Data>,
}
pub struct Row232Data {
    pub initialised_from_other: bool,
}
pub fn row232_ensure_data(obj: &mut DataHolder) {
    if obj.data.is_none() {
        obj.data = Some(Row232Data { initialised_from_other: true });
    }
}

// ---- G019:185 — Query()!=0 を active とし、member 初期化シームの後、
// active なら Finish シーム。
pub fn row185_finish_if_active(events: &mut Events, query: &mut dyn FnMut() -> i32) {
    let active = query() != 0;
    events.record0("member.reset");
    if active {
        events.record0("Finish");
    }
}

// ---- G019:159 — フィールド初期化とスロット呼び出しの固定並び。
pub fn row159_reset_sequence(events: &mut Events) -> (i32, i32, u32) {
    let field_034 = 0;
    let state_22a = 2;
    events.record0("slot4dc(0)");
    events.record0("slot118(0)");
    events.record0("slot4e4(0)");
    let flags30: u32 = 0; // flags30 &= ~0x40 は呼び出し側の現在値に対して行う
    events.record0("slot5a0(0)");
    events.record0("slot12c(0)");
    events.record0("slot32c()");
    events.record0("reset_sub()");
    (field_034, state_22a, flags30)
}

