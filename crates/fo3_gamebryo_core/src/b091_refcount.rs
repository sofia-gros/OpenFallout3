//! 参照カウント差し替え・複製・破棄系の下書き。

use crate::b091_refcore::{release_ref, replace_ref_slot, RefObjCore};

/// 参照スロット保持体（ledger-G345:219）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefObjectHolder {
    /// 保持中の参照（アリーナ ID）。
    pub held: Option<usize>,
}

impl RefObjectHolder {
    /// 旧値と異なれば旧値を解放し、新値を保持して参照を増やす。
    pub fn set_ref_object(&mut self, arena: &mut [RefObjCore], obj: Option<usize>) {
        replace_ref_slot(arena, &mut self.held, obj);
    }
}

/// 2 つの参照を複製する保持体（ledger-G345:241）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClonePairHolder {
    /// 複製元 1 つ目。
    pub first: Option<usize>,
    /// 複製元 2 つ目。
    pub second: Option<usize>,
}

impl ClonePairHolder {
    /// まず頂点バッファ集合生成シームを呼び、次に first、second の順に
    /// 宛先へ参照カウント付きで複製する。
    pub fn copy_ref_counted_pointers(
        &self,
        arena: &mut [RefObjCore],
        destination: &mut ClonePairHolder,
        mut create_vertex_buffer_set: impl FnMut(&mut ClonePairHolder),
    ) {
        create_vertex_buffer_set(destination);
        replace_ref_slot(arena, &mut destination.first, self.first);
        replace_ref_slot(arena, &mut destination.second, self.second);
    }
}

/// 3 つの参照フィールドを持つ破棄対象（ledger-G345:226）。
/// トレースは m_b8、m_bc、m_b8 の順に読み直す（2 回目の m_b8 読みは
/// 1 回目で 0 クリア済みのため通常は何もしない）点まで再現する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TripleRefHolder {
    /// フィールド A。
    pub field_b8: Option<usize>,
    /// フィールド B。
    pub field_bc: Option<usize>,
    /// 破棄時に vtable トークンが書き換えられたか。
    pub vtable_replaced: bool,
}

impl TripleRefHolder {
    /// vtable を差し替え、A を解放してクリアし、B を解放（クリアしない）、
    /// A を再読して解放し、サブオブジェクト cleanup と基底 teardown を呼ぶ。
    pub fn teardown(
        &mut self,
        arena: &mut [RefObjCore],
        mut cleanup_sub: impl FnMut(),
        mut base_teardown: impl FnMut(),
    ) {
        self.vtable_replaced = true;
        let first = self.field_b8;
        if first.is_some() {
            release_ref(arena, first);
            self.field_b8 = None;
        }
        let second = self.field_bc;
        if second.is_some() {
            release_ref(arena, second);
        }
        let third = self.field_b8;
        if third.is_some() {
            release_ref(arena, third);
        }
        cleanup_sub();
        base_teardown();
    }
}

/// 単一参照を解放して基底 teardown する保持体（ledger-G345:270）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SingleRefTeardown {
    /// 保持中の参照。
    pub held: Option<usize>,
    /// 破棄時に vtable トークンが書き換えられたか。
    pub vtable_replaced: bool,
}

impl SingleRefTeardown {
    /// vtable を差し替え、参照を解放し、基底 teardown を呼ぶ。
    pub fn teardown(&mut self, arena: &mut [RefObjCore], mut base_teardown: impl FnMut()) {
        self.vtable_replaced = true;
        let p = self.held;
        if p.is_some() {
            release_ref(arena, p);
        }
        base_teardown();
    }
}

/// スロット配列への参照格納（ledger-G345:283）。
/// キー値との一致数カウンタを、添字が範囲外か否かで分岐して更新してから
/// スロットを参照カウント付きで差し替える。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyedSlotArray {
    /// スロット列。
    pub slots: Vec<Option<usize>>,
    /// 上限として記録される最大添字 +1 相当（u16）。
    pub limit: u16,
    /// キーと一致するスロット数のカウンタ。
    pub match_count: i32,
}

impl KeyedSlotArray {
    /// トレースどおりの順序でカウンタを更新し、スロットを差し替える。
    pub fn assign_slot(
        &mut self,
        arena: &mut [RefObjCore],
        idx: usize,
        new_ref: Option<usize>,
        key_value: usize,
    ) {
        let new_key = new_ref.map(|i| arena[i].key_value).unwrap_or(0);
        if idx >= self.limit as usize {
            self.limit = (idx + 1) as u16;
            if new_key != key_value {
                self.match_count += 1;
            }
        } else {
            let cur_key = self
                .slots
                .get(idx)
                .copied()
                .flatten()
                .map(|i| arena[i].key_value)
                .unwrap_or(0);
            if new_key != key_value {
                if cur_key == key_value {
                    self.match_count += 1;
                }
            } else if cur_key != key_value {
                self.match_count -= 1;
            }
        }
        if self.slots.len() <= idx {
            self.slots.resize(idx + 1, None);
        }
        replace_ref_slot(arena, &mut self.slots[idx], new_ref);
    }
}

/// シェル破棄（ledger-G345:288）: 参照を 2 回読み直して解放し、
/// 確保メモリがあれば解放して各カウンタを 0 に戻し、最後に基底破棄を呼ぶ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShellTeardown {
    /// 保持中の参照。
    pub reference: Option<usize>,
    /// 確保メモリがあるか。
    pub has_allocation: bool,
    /// 増分カウンタ。
    pub increment: i32,
    /// 長さ。
    pub length: i32,
    /// 容量。
    pub capacity: i32,
    /// vtable トークン（0 = 初期、1 = 中間、2 = 最終）。
    pub vtable_stage: u8,
}

impl ShellTeardown {
    /// トレース順: vtable 中間化 → 参照解放＋クリア → メモリ解放＋各値 0 化
    /// → 参照再読・解放 → vtable 最終化 → 基底破棄シーム。
    pub fn teardown(
        &mut self,
        arena: &mut [RefObjCore],
        mut free_allocation: impl FnMut(),
        mut base_destroy: impl FnMut(),
    ) {
        self.vtable_stage = 1;
        let old = self.reference;
        if old.is_some() {
            release_ref(arena, old);
            self.reference = None;
        }
        if self.has_allocation {
            free_allocation();
            self.increment = 0;
            self.length = 0;
            self.capacity = 0;
            self.has_allocation = false;
        }
        let last = self.reference;
        if last.is_some() {
            release_ref(arena, last);
        }
        self.vtable_stage = 2;
        base_destroy();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(count: i32) -> RefObjCore {
        RefObjCore { ref_count: count, delete_calls: 0, key_value: 0 }
    }

    #[test]
    fn set_ref_object_swaps_and_counts() {
        let mut arena = vec![obj(1), obj(0)];
        let mut h = RefObjectHolder { held: Some(0) };
        h.set_ref_object(&mut arena, Some(1));
        assert_eq!(arena[0].delete_calls, 1);
        assert_eq!(arena[1].ref_count, 1);
        assert_eq!(h.held, Some(1));
        // 同じ値なら何もしない
        h.set_ref_object(&mut arena, Some(1));
        assert_eq!(arena[1].ref_count, 1);
    }

    #[test]
    fn triple_teardown_reads_first_field_twice() {
        let mut arena = vec![obj(1), obj(2)];
        let mut h = TripleRefHolder { field_b8: Some(0), field_bc: Some(1), vtable_replaced: false };
        let order = std::cell::RefCell::new(Vec::new());
        h.teardown(&mut arena, || order.borrow_mut().push("cleanup"), || order.borrow_mut().push("base"));
        assert_eq!(arena[0].delete_calls, 1);
        assert_eq!(arena[1].ref_count, 1);
        assert_eq!(h.field_b8, None);
        assert_eq!(*order.borrow(), vec!["cleanup", "base"]);
    }

    #[test]
    fn keyed_slot_counts() {
        let mut arena = vec![
            RefObjCore { ref_count: 0, delete_calls: 0, key_value: 7 },
            RefObjCore { ref_count: 0, delete_calls: 0, key_value: 9 },
        ];
        let mut arr = KeyedSlotArray::default();
        arr.assign_slot(&mut arena, 0, Some(1), 7);
        assert_eq!(arr.limit, 1);
        assert_eq!(arr.match_count, 1);
        assert_eq!(arena[1].ref_count, 1);
        arr.assign_slot(&mut arena, 0, Some(0), 7);
        assert_eq!(arr.match_count, 0);
        assert_eq!(arena[1].delete_calls, 1);
    }

    #[test]
    fn shell_teardown_order() {
        let mut arena = vec![obj(1)];
        let mut s = ShellTeardown {
            reference: Some(0), has_allocation: true, increment: 3, length: 4,
            capacity: 5, vtable_stage: 0,
        };
        let mut freed = false;
        let mut based = false;
        s.teardown(&mut arena, || freed = true, || based = true);
        assert_eq!(arena[0].delete_calls, 1);
        assert!(freed && based);
        assert_eq!((s.increment, s.length, s.capacity), (0, 0, 0));
        assert_eq!(s.vtable_stage, 2);
    }
}
