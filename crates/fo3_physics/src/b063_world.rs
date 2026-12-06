//! 物理ワールド関連の下書きモジュール。
//!
//! 保留操作キューへの振り分け、保留追加の上限処理、エンティティ再割当てなど
//! 計算トレースが明記された処理を着地させる。ワールド本体への実操作は
//! 名前つきシーム（クロージャ）として明示する。

/// スロット保持対象へ破棄指示（引数 2）を送る。対象が無ければ何もしない。
pub fn call_slot_with_two(target: Option<&dyn Fn(i32)>) {
    if let Some(t) = target {
        t(2);
    }
}

/// 索引付き要素（クリア対象）。
#[derive(Debug, Clone)]
pub struct IndexedElement {
    /// 第 3 値への参照があるか。
    pub has_third: bool,
    /// 第 3 値のフラグ（クリア時に 0xef でマスクする）。
    pub third_flags: u32,
}

/// 索引付き値のクリア（部分着地：中核ループ）。
/// 件数を 200 に制限し、各要素について分岐処理と参照解除を行い、最後に配列を 0 埋めして件数を 0 にする。
pub fn clear_indexed_values(
    elements: &mut Vec<Option<IndexedElement>>,
    world_present: bool,
    remove_from_world: &mut dyn FnMut(usize),
    lookup_object: &mut dyn FnMut(usize) -> Option<usize>,
    object_apply: &mut dyn FnMut(usize, [f32; 6]),
    remove_reference: &mut dyn FnMut(usize),
) {
    if elements.is_empty() {
        return;
    }
    if elements.len() >= 200 {
        elements.truncate(200);
    }
    if !world_present {
        return;
    }
    let count = elements.len();
    for i in 0..count {
        match &mut elements[i] {
            Some(e) if e.has_third => {
                e.third_flags &= 0xef;
            }
            _ => remove_from_world(i),
        }
        if elements[i].is_some() {
            if let Some(obj) = lookup_object(i) {
                object_apply(obj, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
            }
        }
        remove_reference(i);
    }
    for e in elements.iter_mut() {
        *e = None;
    }
    elements.clear();
}

/// 保留追加まわりの状態。
#[derive(Debug, Default)]
pub struct PendingAdds {
    /// バッチ深さ。
    pub batch_depth: u32,
    /// 保留件数。
    pub num_pending: usize,
    /// 保留列。
    pub pending: Vec<usize>,
}

/// エンティティ追加。バッチ中は保留列へ積み（3000 件で一括処理シームを呼ぶ）、
/// そうでなければワールド処理シームの結果を返す。対象フラグに 0x30 があれば即座に true。
pub fn add_entity(
    state: &mut PendingAdds,
    world_present: bool,
    entity: usize,
    hk_flags: Option<&mut u32>,
    flush_seam: &mut dyn FnMut(&mut PendingAdds),
    on_add_seam: &mut dyn FnMut(usize),
    process_target: &mut dyn FnMut(usize) -> bool,
) -> bool {
    if !world_present {
        return false;
    }
    #[allow(unused_assignments)]
    let mut result = false;
    if state.batch_depth > 0 {
        match hk_flags {
            None => return true,
            Some(f) if *f & 0x30 != 0 => return true,
            Some(f) => {
                *f |= 0x20;
                if state.num_pending >= 3000 {
                    flush_seam(state);
                }
                on_add_seam(entity);
                state.pending.push(entity);
                state.num_pending += 1;
                result = true;
            }
        }
    } else {
        match hk_flags {
            None => return true,
            Some(f) if *f & 0x30 != 0 => return true,
            Some(_) => {
                result = process_target(entity);
            }
        }
    }
    result
}

/// 末尾転送。保持先の末尾操作へ引数をそのまま渡す。
pub fn forward_tail(arg: i32, tail: &mut dyn FnMut(i32) -> i32) -> i32 {
    tail(arg)
}

/// 呼び出し転送。対象へ引数をそのまま渡す。
pub fn forward_invoke(arg: i32, target: &mut dyn FnMut(i32)) {
    target(arg);
}

/// キュー対象操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuedOp {
    /// 操作種別。
    pub op_type: u8,
    /// 対象値。
    pub p: i32,
    /// 点 A（16 ビット）。
    pub point_a: i16,
    /// 点 B（8 ビット）。
    pub point_b: u8,
}

/// 操作ディスパッチ。キュー有効時は種別 0x16 の操作を積んで戻り、
/// そうでなければシミュレーション呼び出しシームへ (第1, 第2, 自身, 第3) の順で渡す。
pub fn dispatch_op(queued_enabled: bool, a0: i32, a1: i32, a2: i32, self_id: usize, enqueue: &mut dyn FnMut(&QueuedOp), sim_invoke: &mut dyn FnMut(i32, i32, usize, i32)) {
    if queued_enabled {
        let op = QueuedOp { op_type: 0x16, p: a0, point_a: a1 as i16, point_b: a2 as u8 };
        enqueue(&op);
        return;
    }
    sim_invoke(a0, a1, self_id, a2);
}

/// エントリ除去。位置シームで求めた場所を 0 にする。
pub fn remove_entry(data: &mut [usize], entry: usize, index_of: &dyn Fn(usize) -> usize) {
    let idx = index_of(entry);
    data[idx] = 0;
}

/// リスナ追加時のアイランド移行判定の結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandAction {
    /// 何もしない（早期終了）。
    None,
    /// 既定アイランドへ移す。
    MoveToDefault,
    /// 衝突処理シームを呼ぶ。
    ProcessPairs,
}

/// リスナ追加（部分着地：エントリ追加とアイランド分岐の中核）。
/// 容量不足なら拡張シームを呼び、エントリを追加してからアイランド分岐を判定する。
pub fn listener_add(
    entries: &mut Vec<usize>,
    capacity: usize,
    entity: usize,
    island_storage_index: u16,
    world_mode_byte: u8,
    island_is_world_default: bool,
    grow: &mut dyn FnMut(usize),
) -> IslandAction {
    if entries.len() == capacity {
        grow(std::mem::size_of::<usize>());
    }
    entries.push(entity);
    if island_storage_index == 0xffff {
        if world_mode_byte != 7 {
            return IslandAction::MoveToDefault;
        }
    }
    if island_is_world_default {
        return IslandAction::None;
    }
    if world_mode_byte == 7 {
        return IslandAction::None;
    }
    IslandAction::ProcessPairs
}

/// ファントム更新（部分着地：ロック中は種別 0x13 の保留操作を積み、
/// そうでなければ重なり同期ループと接触処理を行う）。
pub fn update_phantom(
    lock_count: &mut i32,
    phantom: usize,
    process_contacts: bool,
    own_handle: usize,
    enqueue: &mut dyn FnMut(&QueuedOp),
    query: &mut dyn FnMut() -> Vec<usize>,
    sync_overlap: &mut dyn FnMut(usize, usize),
    contact_seam: &mut dyn FnMut(usize),
    finish_seam: &mut dyn FnMut(&mut i32),
) {
    if *lock_count != 0 {
        let op = QueuedOp { op_type: 0x13, p: phantom as i32, point_a: 0, point_b: process_contacts as u8 };
        enqueue(&op);
        return;
    }
    *lock_count = 1;
    let handles = query();
    for h in handles {
        if h != own_handle {
            sync_overlap(phantom, h);
        }
    }
    if process_contacts {
        contact_seam(phantom);
    }
    finish_seam(lock_count);
}

/// 姿勢を構築して内部処理へ渡す転送。
pub fn forward_with_pose(a1: i32, rest: [i32; 4], make_pose: &dyn Fn(i32) -> i32, inner: &mut dyn FnMut(i32, i32, i32, i32, i32)) {
    let pose = make_pose(a1);
    inner(pose, rest[0], rest[1], rest[2], rest[3]);
}

/// 位置を構築して内部処理へ渡す転送。
pub fn forward_with_position(x: i32, y: i32, scalar: f32, a: i32, b: i32, make_position: &dyn Fn(i32, i32) -> (i32, i32), inner: &mut dyn FnMut((i32, i32), f32, i32, i32)) {
    let position = make_position(x, y);
    inner(position, scalar, a, b);
}

/// 訪問コンテキスト。
#[derive(Debug, Default)]
pub struct VisitContext {
    /// 引数。
    pub arg: u32,
    /// 結果（訪問先が書き込む）。
    pub result: i32,
}

/// 要素列を末尾から走査して訪問する。要素が無い場所は飛ばす。
pub fn visit_reverse(elements: &[Option<&dyn Fn(&mut VisitContext)>], arg: u32) -> i32 {
    let mut ctx = VisitContext { arg, result: 0 };
    let mut i = elements.len() as i32 - 1;
    if i >= 0 {
        loop {
            if let Some(elem) = elements[i as usize] {
                elem(&mut ctx);
            }
            i -= 1;
            if i < 0 {
                break;
            }
        }
    }
    ctx.result
}

/// 参照オブジェクト生成時の表引き。対象 08 の表を優先し、無ければ対象 0c の表を使う。
pub fn select_ref_table<'a>(has_self: bool, table08: Option<&'a [u32]>, table0c: Option<&'a [u32]>) -> Option<&'a [u32]> {
    if has_self {
        if let Some(t) = table08 {
            return Some(t);
        }
    }
    if table0c.is_some() {
        return table0c;
    }
    table08
}

/// 表の 44 番要素が非ゼロのときだけ参照先呼び出しシームを呼ぶ。
pub fn maybe_call_ref_slot(table: Option<&[u32]>, param: u32, slot_value: &dyn Fn() -> Option<usize>, call: &mut dyn FnMut(usize, u32)) {
    if let Some(t) = table {
        if t.len() > 44 && t[44] != 0 {
            if let Some(p) = slot_value() {
                if p != 0 {
                    call(p - 1, param);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_op_queue_branch() {
        let mut got = None;
        dispatch_op(true, 7, 0x1234, 0x1ff, 99, &mut |op| got = Some(*op), &mut |_, _, _, _| panic!("呼ばれない"));
        assert_eq!(got, Some(QueuedOp { op_type: 0x16, p: 7, point_a: 0x1234, point_b: 0xff }));
    }

    #[test]
    fn add_entity_pending_cap_flush() {
        let mut st = PendingAdds { batch_depth: 1, num_pending: 3000, pending: Vec::new() };
        let mut flushed = false;
        let r = add_entity(&mut st, true, 5, Some(&mut 0u32), &mut |_| flushed = true, &mut |_| {}, &mut |_| false);
        assert!(r && flushed);
        assert_eq!(st.num_pending, 3001);
        // フラグ 0x30 ありは即 true で保留に積まない
        let mut st2 = PendingAdds { batch_depth: 1, num_pending: 0, pending: Vec::new() };
        let r2 = add_entity(&mut st2, true, 5, Some(&mut 0x10u32), &mut |_| {}, &mut |_| {}, &mut |_| false);
        assert!(r2 && st2.pending.is_empty());
    }

    #[test]
    fn visit_reverse_order() {
        let a = |ctx: &mut VisitContext| ctx.result += 1;
        let b = |ctx: &mut VisitContext| ctx.result += 10;
        let elems: [Option<&dyn Fn(&mut VisitContext)>; 3] = [Some(&a), None, Some(&b)];
        // 末尾から: b(+10) -> a(+1) = 11
        assert_eq!(visit_reverse(&elems, 0), 11);
    }



}
