//! 原典ファイル f3blk_005a0000_o2.cpp の1行 (005ba830)。

/// バッファ所有者の表識別子。 // origin 0x00e008c4 (vtable, エントリ数は下限4のみ実測 = named seam)
pub const OWNER_TABLE: u32 = 0x00e0_08c4;

/// バッファ所有者。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BufferOwner {
    /// 表識別子。
    pub table: u32,
    /// バッファ識別子 (0 = 無し)。
    pub buffer: u64,
    /// 件数。
    pub count: u32,
    /// 容量。
    pub capacity: u32,
}

/// 005ba830: 表を設定し、バッファがあれば準備→表スロット2呼び→後片付けの順で処理する。
pub fn clear_buffer_owner(owner: &mut BufferOwner, prepare: impl FnOnce(u64, u32), slot2: impl FnOnce(u64)) {
    owner.table = OWNER_TABLE;
    if owner.buffer != 0 {
        let buffer = owner.buffer;
        let count = owner.count;
        prepare(buffer, count);
        slot2(buffer);
        owner.buffer = 0;
        owner.capacity = 0;
        owner.count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    #[test]
    fn clear_order() {
        let log = RefCell::new(Vec::new());
        let mut o = BufferOwner { buffer: 5, count: 3, capacity: 8, ..Default::default() };
        clear_buffer_owner(&mut o, |_, _| log.borrow_mut().push("prepare"), |_| log.borrow_mut().push("slot2"));
        assert_eq!(*log.borrow(), vec!["prepare", "slot2"]);
        assert_eq!((o.buffer, o.capacity, o.count, o.table), (0, 0, 0, OWNER_TABLE));
        let mut empty = BufferOwner::default();
        clear_buffer_owner(&mut empty, |_, _| panic!("no prepare"), |_| panic!("no slot2"));
        assert_eq!(empty.table, OWNER_TABLE);
    }
}
