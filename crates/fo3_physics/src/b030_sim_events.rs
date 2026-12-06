//! マルチスレッドシミュレーションのイベント配送・ブロック処理・島選択・
//! 所有者呼出しの下書き。

/// イベントハンドラのシーム。
pub trait EventHandler {
    /// イベントを処理する。
    fn handle(&mut self, event_id: u32, data_offset: usize, source: u64, target: u64, value: u32, argument_is_type7: bool);
}

/// イベントレコード。
pub struct EventRecord {
    /// 配送 ID。
    pub dispatch_id: usize,
    /// 発生元識別値。
    pub source: u64,
    /// 対象識別値。
    pub target: u64,
    /// イベント種別。
    pub kind: u32,
    /// 値。
    pub value: u32,
    /// 発生元の種別バイト（7 判定用）。
    pub source_kind: u8,
}

/// イベント配送。レコードを順に走査し、ハンドラ表（配送 ID 単位）に
/// ハンドラがあるものだけを呼ぶ。データオフセットは種別 4 なら 0x30、
/// そうでなければ 0x20。
pub fn dispatch_events(
    records: &[EventRecord],
    handlers: &mut [Option<&mut dyn EventHandler>],
) {
    for rec in records {
        if let Some(Some(h)) = handlers.get_mut(rec.dispatch_id) {
            let data_offset = if rec.kind == 4 { 0x30 } else { 0x20 };
            h.handle(
                rec.dispatch_id as u32,
                data_offset,
                rec.source,
                rec.target,
                rec.value,
                rec.source_kind == 7,
            );
        }
    }
}

/// ブロック内レコード走査のシーム。
pub trait SlotCallback {
    /// レコードを処理する。
    fn on_record(&mut self, record_id: u64, a2: f32, a3: f32, a4: i32);
}

/// 処理ブロック群。
pub struct BlockSet<'a> {
    /// 各ブロックの (レコード列, 末尾ブロックの有効長)。通常ブロックの
    /// 走査長は 0x200 単位としてレコード列全体を使う。
    pub blocks: &'a [Vec<u64>],
    /// 末尾ブロックの有効レコード数。
    pub last_len: usize,
}

/// ブロック群を順に処理する。各ブロックのレコードを先頭から辿り、
/// コールバックを呼ぶ。末尾ブロックは有効長までで止まる。
pub fn process_blocks(set: &BlockSet, cb: &mut dyn SlotCallback, a2: f32, a3: f32, a4: i32) {
    let count = set.blocks.len();
    if count == 0 {
        return;
    }
    for (i, block) in set.blocks.iter().enumerate() {
        let end = if i == count - 1 { set.last_len } else { block.len() };
        for &rec in &block[..end.min(block.len())] {
            cb.on_record(rec, a2, a3, a4);
        }
    }
}

/// 島のチェック印付けシーム。
pub trait IslandMark {
    /// チェック対象として印を付ける。
    fn mark_for_check(&mut self);
}

/// エージェントの島割当て結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentIslandChoice {
    /// 両島が同一。
    Same,
    /// 第 1 の島（第 2 のモーション種別が 7）。
    First,
    /// 第 2 の島（第 1 のモーション種別が 7）。
    Second,
    /// 値による選択を行った。
    ByValue,
}

/// エージェントの島選択順序。同一島ならその島のみ印付け。種別 7 の側を
/// 避け、どちらでもなければ値で選び、両島へ印付けする。
pub fn choose_agent_island(
    same_island: bool,
    a_motion: u8,
    b_motion: u8,
) -> AgentIslandChoice {
    if same_island {
        AgentIslandChoice::Same
    } else if a_motion == 7 {
        AgentIslandChoice::Second
    } else if b_motion == 7 {
        AgentIslandChoice::First
    } else {
        AgentIslandChoice::ByValue
    }
}

/// 所有者インターフェース呼出しのシーム。
pub trait OwnerInterface {
    /// 所有者を引数に呼ぶ。
    fn invoke(&mut self, owner: u64);
}

/// 所有者の基底レコードからエントリを引き、保持者のインターフェースを
/// 呼び、その後所有者自身の後処理シームを呼ぶ順序の写し。
pub fn invoke_owner_interface(
    entry_interface: &mut dyn OwnerInterface,
    owner: u64,
    post: &mut dyn FnMut(u64),
) {
    entry_interface.invoke(owner);
    post(owner);
}

#[cfg(test)]
mod tests {
    use crate::b030_sim_pairs::{
        compare_object_keys, pick_island_by_value, quick_sort_pairs, selector_offset, CompareObject, Island,
        SelectorTarget, SortPair,
    };

    #[test]
    fn quick_sort_orders_pairs() {
        let mut v: Vec<SortPair> = [5, 1, 4, 2, 3].iter().map(|&x| SortPair { first: x, second: 0 }).collect();
        quick_sort_pairs(&mut v, 0, 4, &|a, b| a.first < b.first);
        let got: Vec<u32> = v.iter().map(|p| p.first).collect();
        assert_eq!(got, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn pick_island_cases() {
        let a = Island { values: vec![0, 0x200] };
        let b = Island { values: vec![0x100] };
        // 少ない側は b（1 件）。b に 0x150 を含む要素あり → 発見。
        // found(true) XOR less(false) = true → 第 2 = b
        assert!(std::ptr::eq(pick_island_by_value(0x150, &a, &b), &b));
        // b に含まれない値 → found=false, XOR less(false)=false → 第 1 = a
        assert!(std::ptr::eq(pick_island_by_value(0x900, &a, &b), &a));
    }

    #[test]
    fn compare_and_selector() {
        let mut r = true;
        compare_object_keys(&mut r, &CompareObject { key_c0: 3 }, &CompareObject { key_c0: 9 });
        assert!(r);
        compare_object_keys(&mut r, &CompareObject { key_c0: 9 }, &CompareObject { key_c0: 3 });
        assert!(!r);
        assert_eq!(selector_offset(&SelectorTarget { kind: 4 }), 0x30);
        assert_eq!(selector_offset(&SelectorTarget { kind: 1 }), 0x20);
    }
}
