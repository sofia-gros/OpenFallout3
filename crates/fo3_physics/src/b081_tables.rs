//! 関数テーブル初期化と単純な振り分け・転送の下書き。
//!
//! 対象: テーブルへ関数スロットを決まった順序で書き込む初期化 2 件、
//! 型番号 0x1d のノードへの二方向ディスパッチ、衝突エージェントへの
//! テーブル登録、イベント記録への転送、破棄転送。

/// テーブルスロットに入る関数の種類（名前つき）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TableSlot {
    /// 空スロット（0 が書かれる）。
    Empty,
    /// オフセット取得つき初期化。
    InitAndGetOffset,
    /// エントリ群リセット。
    ResetEntryAgents,
    /// キーでエントリを削除。
    RemoveEntryByKey,
    /// エントリを探すか確保する。
    FindOrClaimEntry,
    /// 入力レコードのディスパッチ。
    DispatchInputRecord,
    /// ID でエントリを削除。
    RemoveEntryById,
    /// スロット ID を挿入。
    InsertSlotId,
    /// キーでエントリを探す。
    FindEntryByKey,
    /// 対象へ転送。
    ForwardToTarget,
    /// 補助関数 A（名前なし）。
    AuxA,
    /// 補助関数 B（名前なし）。
    AuxB,
    /// 補助関数 C（名前なし）。
    AuxC,
}

/// 12 スロット＋末尾バイト 1 個（バイトオフセット 0x30）を持つテーブル。
#[derive(Clone, PartialEq, Debug)]
pub struct FunctionTable {
    /// 関数スロット群。
    pub slots: [TableSlot; 12],
    /// バイトオフセット 0x30 の末尾バイト。
    pub tail_byte: u8,
}

impl Default for FunctionTable {
    fn default() -> Self {
        Self { slots: [TableSlot::Empty; 12], tail_byte: 0 }
    }
}

/// オブジェクトテーブルを初期化する。
///
/// 代入順序は原典どおり: [0], [11], [10], [2], [3], [4], [5], [6], [1]、
/// 最後に末尾バイトへ 0。
pub fn init_object_table() -> FunctionTable {
    let mut t = FunctionTable::default();
    t.slots[0] = TableSlot::InitAndGetOffset;
    t.slots[11] = TableSlot::AuxA;
    t.slots[10] = TableSlot::Empty;
    t.slots[2] = TableSlot::ResetEntryAgents;
    t.slots[3] = TableSlot::RemoveEntryByKey;
    t.slots[4] = TableSlot::FindOrClaimEntry;
    t.slots[5] = TableSlot::AuxB;
    t.slots[6] = TableSlot::Empty;
    t.slots[1] = TableSlot::AuxC;
    t.tail_byte = 0;
    t
}

/// 入力ディスパッチテーブルを初期化する。
///
/// 代入順序は原典どおり: [0], [11], [10], [2], [3], [4], [5], [1]、
/// 最後に末尾バイト（バイトオフセット 0x30）へ 1。
pub fn init_input_dispatch_table() -> FunctionTable {
    let mut t = FunctionTable::default();
    t.slots[0] = TableSlot::DispatchInputRecord;
    t.slots[11] = TableSlot::AuxA;
    t.slots[10] = TableSlot::AuxB;
    t.slots[2] = TableSlot::AuxC;
    t.slots[3] = TableSlot::RemoveEntryById;
    t.slots[4] = TableSlot::InsertSlotId;
    t.slots[5] = TableSlot::FindEntryByKey;
    t.slots[1] = TableSlot::ForwardToTarget;
    t.tail_byte = 1;
    t
}

/// ディスパッチ対象ノード（名前の型番号と末尾取得・ハンドラを抽象化）。
pub struct DispatchNode<'a> {
    /// 名前が保持する型番号。
    pub name_type_id: u32,
    /// ノードの末尾を返すシーム。
    pub tail_of: &'a dyn Fn(&DispatchNode) -> usize,
    /// 型 0x1d 用ハンドラ（末尾 A, 末尾 B, コード）を受け取るシーム。
    pub handle_type_1d: &'a dyn Fn(usize, usize, i32),
}

/// 型番号 0x1d のノードへ二方向にディスパッチする。常時 0 を返す。
///
/// 先に A 側を判定し（末尾は B→A の順に取る）、次に B 側を判定する
/// （末尾は A→B の順に取る）。呼び出し引数の順序まで原典どおり。
pub fn dispatch_to_type_1d_nodes(a: &DispatchNode, b: &DispatchNode, code: i32) -> i32 {
    if a.name_type_id == 0x1d {
        let tail_b = (b.tail_of)(b);
        let tail_a = (a.tail_of)(a);
        (a.handle_type_1d)(tail_a, tail_b, code);
    }
    if b.name_type_id == 0x1d {
        let tail_a = (a.tail_of)(a);
        let tail_b = (b.tail_of)(b);
        (b.handle_type_1d)(tail_b, tail_a, code);
    }
    0
}

/// 衝突エージェント関数テーブルの内容。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CollisionAgentTable {
    /// 先頭フラグ（0）。
    pub flag0: u8,
    /// 関数スロット 0（処理本体）。
    pub f0: TableSlot,
    /// 関数スロット 1（仮想メソッド呼び出し）。
    pub f1: TableSlot,
    /// 関数スロット 2（補助 A）。
    pub f2: TableSlot,
    /// 関数スロット 3（補助 B）。
    pub f3: TableSlot,
    /// 後続フラグ（1）。
    pub flag1: u8,
}

/// 衝突エージェントへ関数テーブルを 2 通り登録するシーム。
pub trait CollisionAgent {
    /// テーブルを (型, サブ型) の組で登録する。
    fn register_table(&mut self, table: &CollisionAgentTable, kind: i32, sub: i32);
}

/// 衝突エージェント関数テーブルを構築し、(0x1d, -1) と (-1, 0x1d) の
/// 順で登録する。
pub fn register_collision_agent_table(agent: &mut dyn CollisionAgent) {
    let table = CollisionAgentTable {
        flag0: 0,
        f0: TableSlot::AuxA,
        f1: TableSlot::ForwardToTarget,
        f2: TableSlot::AuxB,
        f3: TableSlot::AuxC,
        flag1: 1,
    };
    agent.register_table(&table, 0x1d, -1);
    agent.register_table(&table, -1, 0x1d);
}

/// イベント記録の追加シーム。
pub trait EventRecorder {
    /// 記録を追加する (a, b, c, d)。
    fn append_event_record(&mut self, a: i32, b: i32, c: i32, d: i32);
}

/// イベント記録へ (a, b, 0, 8) を追加する転送。
pub fn append_event(recorder: &mut dyn EventRecorder, a: i32, b: i32) {
    recorder.append_event_record(a, b, 0, 8);
}

/// 破棄可能なオブジェクトのシーム。
pub trait Destroyable {
    /// フラグ付きで破棄する。
    fn destroy(&mut self, flag: i32);
}

/// オブジェクトをフラグ 0 で破棄する転送。
pub fn destroy_object(object: &mut dyn Destroyable) {
    object.destroy(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn object_table_layout() {
        let t = init_object_table();
        assert_eq!(t.slots[0], TableSlot::InitAndGetOffset);
        assert_eq!(t.slots[1], TableSlot::AuxC);
        assert_eq!(t.slots[2], TableSlot::ResetEntryAgents);
        assert_eq!(t.slots[3], TableSlot::RemoveEntryByKey);
        assert_eq!(t.slots[4], TableSlot::FindOrClaimEntry);
        assert_eq!(t.slots[5], TableSlot::AuxB);
        assert_eq!(t.slots[6], TableSlot::Empty);
        assert_eq!(t.slots[10], TableSlot::Empty);
        assert_eq!(t.slots[11], TableSlot::AuxA);
        assert_eq!(t.tail_byte, 0);
    }

    #[test]
    fn input_table_layout() {
        let t = init_input_dispatch_table();
        assert_eq!(t.slots[0], TableSlot::DispatchInputRecord);
        assert_eq!(t.slots[1], TableSlot::ForwardToTarget);
        assert_eq!(t.slots[3], TableSlot::RemoveEntryById);
        assert_eq!(t.slots[4], TableSlot::InsertSlotId);
        assert_eq!(t.slots[5], TableSlot::FindEntryByKey);
        assert_eq!(t.slots[11], TableSlot::AuxA);
        assert_eq!(t.slots[10], TableSlot::AuxB);
        assert_eq!(t.slots[2], TableSlot::AuxC);
        assert_eq!(t.tail_byte, 1);
    }

    #[test]
    fn dispatch_both_sides_in_order() {
        let log = RefCell::new(Vec::new());
        let tail = |n: &DispatchNode| if n.name_type_id == 0x1d { 100usize } else { 200usize };
        let ha = |x: usize, y: usize, c: i32| log.borrow_mut().push(("a", x, y, c));
        let hb = |x: usize, y: usize, c: i32| log.borrow_mut().push(("b", x, y, c));
        let a = DispatchNode { name_type_id: 0x1d, tail_of: &tail, handle_type_1d: &ha };
        let b = DispatchNode { name_type_id: 0x1d, tail_of: &tail, handle_type_1d: &hb };
        assert_eq!(dispatch_to_type_1d_nodes(&a, &b, 7), 0);
        assert_eq!(*log.borrow(), vec![("a", 100, 100, 7), ("b", 100, 100, 7)]);
        let c = DispatchNode { name_type_id: 3, tail_of: &tail, handle_type_1d: &hb };
        assert_eq!(dispatch_to_type_1d_nodes(&c, &c, 1), 0);
        assert_eq!(log.borrow().len(), 2);
    }

    #[test]
    fn collision_registration_order() {
        struct Agent(Vec<(i32, i32, u8, u8)>);
        impl CollisionAgent for Agent {
            fn register_table(&mut self, t: &CollisionAgentTable, k: i32, s: i32) {
                self.0.push((k, s, t.flag0, t.flag1));
            }
        }
        let mut agent = Agent(Vec::new());
        register_collision_agent_table(&mut agent);
        assert_eq!(agent.0, vec![(0x1d, -1, 0, 1), (-1, 0x1d, 0, 1)]);
    }

    #[test]
    fn event_forward_args() {
        struct Rec(Vec<(i32, i32, i32, i32)>);
        impl EventRecorder for Rec {
            fn append_event_record(&mut self, a: i32, b: i32, c: i32, d: i32) {
                self.0.push((a, b, c, d));
            }
        }
        let mut r = Rec(Vec::new());
        append_event(&mut r, 5, 9);
        assert_eq!(r.0, vec![(5, 9, 0, 8)]);
    }

    #[test]
    fn destroy_forward_zero() {
        struct Obj(i32);
        impl Destroyable for Obj {
            fn destroy(&mut self, flag: i32) {
                self.0 = flag;
            }
        }
        let mut o = Obj(-1);
        destroy_object(&mut o);
        assert_eq!(o.0, 0);
    }
}
