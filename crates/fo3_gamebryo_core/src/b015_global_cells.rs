//! 大域セルの読み出し・書き込みと、大域カウンタの操作。
//!
//! いずれも本体は 1〜2 文で、大域セルの現在値をそのまま返す、
//! 引数をそのまま書き込む、引数分だけ減算する、といった計算順序が
//! そのまま仕様になる行群。

/// 大域セル群。4 つの独立した整数セルを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlobalCells {
    /// セル A。
    pub cell_a: i32,
    /// セル B。
    pub cell_b: i32,
    /// セル C。
    pub cell_c: i32,
    /// セル D。
    pub cell_d: i32,
}

impl GlobalCells {
    /// セル A の現在値を返す。
    pub fn read_cell_a(&self) -> i32 {
        self.cell_a
    }
    /// セル B の現在値を返す。
    pub fn read_cell_b(&self) -> i32 {
        self.cell_b
    }
    /// セル C の現在値を返す。
    pub fn read_cell_c(&self) -> i32 {
        self.cell_c
    }
    /// セル D の現在値を返す。
    pub fn read_cell_d(&self) -> i32 {
        self.cell_d
    }
}

/// 残量カウンタ。引数分だけ減算し、その後に通知呼び出しを 1 回行う。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RemainingCounter {
    /// 現在の残量。
    pub remaining: i32,
}

impl RemainingCounter {
    /// `n` を減算してから、通知シームを (0, 0, 0, 0) で 1 回呼ぶ。
    pub fn subtract_and_notify(&mut self, n: i32, mut notify: impl FnMut(i32, i32, i32, i32)) {
        self.remaining -= n;
        notify(0, 0, 0, 0);
    }
}

/// 整数テーブル。インデックス指定で値を書き込む。
#[derive(Clone, Debug, Default)]
pub struct IntTable {
    /// テーブルの要素列。
    pub entries: Vec<i32>,
}

impl IntTable {
    /// `entries[index] = value` を行う。
    pub fn store(&mut self, index: usize, value: i32) {
        self.entries[index] = value;
    }
}

/// 委譲先メソッドのシーム（引数なし）。
pub trait NoArgDelegate {
    /// 委譲先の処理を行う。
    fn invoke(&mut self);
}

/// 対象オブジェクトの委譲メソッドをそのまま呼び出す転送。
pub fn forward_to_delegate(target: &mut dyn NoArgDelegate) {
    target.invoke();
}

/// 後片付け対象のシーム。解放処理とランタイム後片付けの 2 段。
pub trait GuardedCleanup {
    /// 対象の解放処理。
    fn release(&mut self, target: usize);
    /// ランタイムの後片付け処理。
    fn runtime_cleanup(&mut self, target: usize);
}

/// 対象が 0 でない場合のみ、解放 → ランタイム後片付けの順で呼ぶ。
pub fn guarded_cleanup(target: usize, cleanup: &mut dyn GuardedCleanup) {
    if target != 0 {
        cleanup.release(target);
        cleanup.runtime_cleanup(target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_readers_return_stored_values() {
        let cells = GlobalCells {
            cell_a: 11,
            cell_b: -22,
            cell_c: 33,
            cell_d: -44,
        };
        assert_eq!(cells.read_cell_a(), 11);
        assert_eq!(cells.read_cell_b(), -22);
        assert_eq!(cells.read_cell_c(), 33);
        assert_eq!(cells.read_cell_d(), -44);
    }

    #[test]
    fn subtract_happens_before_notify() {
        let mut counter = RemainingCounter { remaining: 100 };
        let mut seen = Vec::new();
        counter.subtract_and_notify(30, |a, b, c, d| seen.push((a, b, c, d)));
        assert_eq!(counter.remaining, 70);
        assert_eq!(seen, vec![(0, 0, 0, 0)]);
    }

    #[test]
    fn table_store_writes_only_the_indexed_slot() {
        let mut table = IntTable {
            entries: vec![1, 2, 3],
        };
        table.store(1, 99);
        assert_eq!(table.entries, vec![1, 99, 3]);
    }

    struct Recorder {
        calls: Vec<&'static str>,
    }
    impl NoArgDelegate for Recorder {
        fn invoke(&mut self) {
            self.calls.push("invoke");
        }
    }
    impl GuardedCleanup for Recorder {
        fn release(&mut self, _t: usize) {
            self.calls.push("release");
        }
        fn runtime_cleanup(&mut self, _t: usize) {
            self.calls.push("cleanup");
        }
    }

    #[test]
    fn cleanup_runs_in_order_only_for_nonzero_target() {
        let mut rec = Recorder { calls: Vec::new() };
        guarded_cleanup(0, &mut rec);
        assert!(rec.calls.is_empty());
        guarded_cleanup(5, &mut rec);
        assert_eq!(rec.calls, vec!["release", "cleanup"]);
    }
}
