//! 移動・所有・再表示系の下書き群 (0x004f17xx-0x004f41xx)。
use super::Log;

#[derive(Clone, Copy)]
pub struct R1750 {
    pub present: bool,
    pub vptr_match: bool,
    pub kind: u8,
    pub cell_match: bool,
    pub loaded: bool,
    pub default_result: bool,
}

/// 0x004f1750: 参照の種別 8/9 ではセル一致と読み込み状態で判定し、
/// それ以外は対象の判定 (seam) を返す。
pub fn ref_check(r: &R1750) -> bool {
    if r.present && r.vptr_match {
        match r.kind {
            8 | 9 => {
                if r.cell_match && r.loaded && r.kind == 9 {
                    return true;
                }
                return false;
            }
            _ => return r.default_result,
        }
    }
    false
}

#[derive(Clone, Copy)]
pub struct E1810 {
    pub present: bool,
    pub type_match: bool,
    pub kind: u8,
    pub target_ok: bool,
    pub loaded: bool,
    pub default_result: bool,
    pub a: bool,
    pub b: bool,
}

/// 0x004f1810: イベント種別ごとの判定。6 は a がなければ false、
/// あれば 8/9 と合流する。
pub fn event_check(e: &E1810) -> bool {
    if !(e.present && e.type_match) {
        return false;
    }
    match e.kind {
        6 => {
            if !e.a {
                return false;
            }
            if e.target_ok {
                return true;
            }
            false
        }
        8 | 9 => {
            if e.target_ok {
                if !e.b || e.kind == 6 {
                    return true;
                } else if e.loaded {
                    if e.kind == 8 {
                        return true;
                    }
                } else if e.kind == 9 {
                    return true;
                }
            }
            false
        }
        _ => {
            if e.a {
                e.default_result
            } else {
                false
            }
        }
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct DataRec {
    pub unk00: u16,
    pub unk02: u16,
    pub unk04: u16,
    pub unk08: u32,
    pub unk0c: u32,
    pub unk10: u32,
}

/// 0x004f1e90: 衝突数レポートのサイズ計算。走査 (seam) が unk02/unk04 を埋める。
pub fn report_size(
    obj_present: bool,
    data: Option<&mut DataRec>,
    poly: u32,
    this_id: u32,
    obj_id: u32,
    visit: &mut dyn FnMut(&mut DataRec),
) -> (u16, DataRec) {
    if !obj_present {
        return (0, DataRec::default());
    }
    let mut local = DataRec::default();
    let d = match data {
        Some(d) => d,
        None => &mut local,
    };
    let mut result: u16 = 0;
    result = result.wrapping_add(1);
    result = result.wrapping_add(2);
    d.unk08 = this_id;
    d.unk0c = obj_id;
    d.unk10 = poly;
    visit(d);
    let total = d.unk02.wrapping_add(d.unk04);
    if d.unk02 != 0 && d.unk04 != 0 {
        d.unk00 |= 4;
        result = result.wrapping_add(total);
    } else if d.unk02 != 0 {
        d.unk00 |= 1;
    }
    if d.unk02 != 0 {
        result = result.wrapping_add(d.unk02.wrapping_mul(0x18));
    }
    let mut adjusted = total;
    if d.unk00 & 2 != 0 {
        adjusted = adjusted.wrapping_sub(1);
    }
    result = result.wrapping_add(adjusted.wrapping_mul(0x1c));
    (result, *d)
}

/// 0x004f1fa0: ルートがあればデータと件数 (unk4+unk2) を追加し走査する。
pub fn append_report(root_present: bool, unk2: u16, unk4: u16, log: &mut Log) {
    if root_present {
        log.push("append_data");
        let count = unk4.wrapping_add(unk2);
        if count == 5 {
            log.push("append_count5");
        } else {
            log.push("append_count");
        }
        log.push("traverse");
    }
}

#[derive(Clone, Copy)]
pub struct Tp {
    pub dest_ok: bool,
    pub resolved_cell: Option<u32>,
    pub world_present: bool,
    pub world_cell: Option<u32>,
    pub loaded: bool,
    pub match_ok: bool,
}

/// 0x004f2040: 移動先が取れたときだけ、セル解決→位置/回転設定→セル入りを行う。
/// セル値 (seam) は flags24 の値そのもの。
pub fn teleport(t: &Tp, log: &mut Log) -> bool {
    if !t.dest_ok {
        return false;
    }
    log.push("get_dest");
    let cell = if t.world_present { t.world_cell } else { t.resolved_cell };
    log.push("resolve");
    if !t.loaded && (cell.is_none() || !t.match_ok) {
        return false;
    }
    log.push("set_pos");
    log.push("set_rot");
    match cell {
        Some(flags) if flags & 1 != 0 => log.push("enter_cell"),
        _ => log.push("enter_world"),
    }
    log.push("root_write");
    true
}

pub struct Report {
    pub unk10: u32,
    pub unk14: u32,
    pub unk18: u32,
    pub flags: u32,
}

/// 0x004f21d0: 対象があればレポートへ ID 類を入れ、走査 (seam) 後の
/// カウンタでフラグを立てる。
pub fn fill_report(
    obj_present: bool,
    poly: u32,
    this_id: u32,
    obj_id: u32,
    counters: (u32, u32, u32),
    _log: &mut Log,
) -> Option<Report> {
    if !obj_present {
        return None;
    }
    let mut flags = 0u32;
    if counters.0 != 0 && counters.1 != 0 {
        flags |= 4;
    } else if counters.0 != 0 {
        flags |= 1;
    }
    if counters.2 != 0 {
        flags |= 4;
    }
    Some(Report { unk10: this_id, unk14: obj_id, unk18: poly, flags })
}

/// 0x004f27c0: ロックレベルの探索チェーン。-1 は「なし」。
pub fn lock_level(extra: i32, inner: Option<i32>, p: Option<(bool, i32)>, unk3c: Option<i32>) -> i32 {
    if extra != -1 {
        return extra;
    }
    if let Some(v) = inner {
        if v != -1 {
            return v;
        }
    }
    if let Some((is_global, v)) = p {
        if !is_global && v != -1 {
            return v;
        }
    }
    if let Some(v) = unk3c {
        if v != -1 {
            return v;
        }
    }
    0
}

pub struct QNode {
    pub visited: bool,
    pub head: Option<Box<QNode>>,
    pub items: Vec<(bool, QNode)>,
}

/// 0x004f2840: 訪問済みなら戻り、そうでなければ登録して
/// 先頭要素と後続アイテムを再帰する。各戻りでローカルマップを消去する。
pub fn traverse(q: &QNode, log: &mut Log) {
    if q.visited {
        log.push("cleanup");
        return;
    }
    log.push("insert");
    if let Some(h) = &q.head {
        log.push("self_call");
        traverse(h, log);
    }
    for (cont, item) in &q.items {
        if !cont {
            break;
        }
        log.push("item_call");
        traverse(item, log);
    }
    log.push("cleanup");
}

pub struct N2970 {
    pub has_next: bool,
    pub data: Option<(f32, u32)>,
}

/// 0x004f2970: 大域値 (seam) に差分を加えた上限でリストを走査し、
/// 期限内要素を呼び、超過要素があれば found。なければフラグを立て 0 を格納。
pub fn scan_list(global: f32, delta: f32, nodes: &[N2970], log: &mut Log) -> (bool, f32) {
    let mut found = false;
    let mut value = global + delta;
    for n in nodes {
        if !n.has_next && n.data.is_none() {
            break;
        }
        if let Some((u04, _id)) = n.data {
            if u04 > delta {
                if u04 <= value {
                    log.push("call_elem");
                } else {
                    found = true;
                }
            }
        }
    }
    if !found {
        log.push("set_flag");
        value = 0.0;
    }
    log.push("store");
    (found, value)
}

pub struct X3090 {
    pub abc_owner: Option<u32>,
    pub self_owner: u32,
    pub target: Option<Vec<bool>>,
}

/// 0x004f3090: 追加データの所有が自身なら消去し、対象リストの
/// 各要素へ自身/0 を設定してリストを片付ける。最後に必ず末尾呼び出し。
pub fn cleanup_refs(x: Option<X3090>, _a: i32, _c: i32, log: &mut Log) {
    if let Some(x) = x {
        if let Some(owner) = x.abc_owner {
            if owner == x.self_owner {
                log.push("clear_extra");
            }
        }
        if let Some(items) = x.target {
            for ok in items {
                log.push(if ok { "item_set_self" } else { "item_set_zero" });
            }
            log.push("list_cleanup");
        }
    }
    log.push("tail_call");
}

/// 0x004f3150: エントリのフラグで段を選ぶ (1 なら source、0 なら大域)。
/// 段のホルダがあれば 3 つの呼び出しを行う。入力は (flags, source有, global有)。
pub fn stage_notify(entry: Option<(u8, bool, bool)>, log: &mut Log) {
    if let Some((flags, source, global)) = entry {
        let holder = if flags & 1 != 0 { source } else { global };
        if holder {
            log.push("holder_call1");
            log.push("holder_call2");
            log.push("holder_call3");
        }
    }
}

