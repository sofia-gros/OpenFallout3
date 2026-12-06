//! 予測型円柱エージェントのスロット・フラグ処理（B013 残り分）。

/// スロット状態。
#[derive(Debug, Clone, PartialEq)]
pub struct SlotState {
    /// スロット識別子列。
    pub slot_ids: [u16; 4],
    /// 辺インデックス。
    pub edge_index: u8,
    /// 要素数。
    pub item_count: u8,
}

/// マスク側の有無情報。
pub struct SlotMask {
    /// 先頭ノードがあるか。
    pub has_head_node: bool,
    /// 第二整数が非ゼロか。
    pub has_second_integer: bool,
}

/// ビット 7 の反転を 16 へ移した値を返す補助。
fn flipped_slot(value: u16) -> u16 {
    (1 - ((value >> 7) & 1)) << 4
}

/// スロット識別子のマスク更新。
///
/// 先頭ノードがある場合に第一スロットを更新し、辺インデックスが 1 を
/// 超える場合は固定値化と、3 のときの辺インデックス書き戻しと第三・
/// 第四スロットの移し替えを行う。続いて第二整数がある場合に辺位置の
/// スロットを更新し、要素数が 1 を超える場合の固定値化等を行う。
pub fn update_slot_ids(state: &mut SlotState, mask: &SlotMask) {
    if mask.has_head_node {
        state.slot_ids[0] = flipped_slot(state.slot_ids[0]);
        let idx = state.edge_index;
        if idx > 1 {
            state.slot_ids[0] = 0x10;
            state.slot_ids[1] = 0;
            if idx == 3 {
                state.edge_index = 2;
                state.slot_ids[2] = state.slot_ids[3];
            }
        }
    }
    if mask.has_second_integer {
        let at = state.edge_index as usize;
        state.slot_ids[at] = flipped_slot(state.slot_ids[at]);
        if state.item_count > 1 {
            state.slot_ids[at] = 0x10;
            state.slot_ids[at + 1] = 0;
            if state.item_count == 3 {
                state.item_count = 2;
            }
        }
    }
}

/// フラグ結果。
#[derive(Debug, Clone, PartialEq)]
pub struct PairFlags {
    /// フラグビット。
    pub flags: i32,
}

/// ペア種別を持つレコード対のシーム。
pub trait TypedPair {
    /// 第一要素の種別。
    fn first_type(&self) -> i32;
    /// 第二要素の種別。
    fn second_type(&self) -> i32;
}

/// 基本変換の後に種別 3 の要素へビットを立てる。
///
/// 順序: 基本変換、上位ニブル以外の消去、第一要素が種別 3 なら 5、
/// 第二要素が種別 3 なら 10 を立てる。戻り値は基本変換の結果。
pub fn convert_pair_flags(
    pair: &dyn TypedPair,
    mode: i32,
    base_convert: &mut dyn FnMut(i32) -> i32,
    result: &mut PairFlags,
) -> i32 {
    let converted = base_convert(mode);
    result.flags &= 0xf0;
    if pair.first_type() == 3 {
        result.flags |= 5;
    }
    if pair.second_type() == 3 {
        result.flags |= 10;
    }
    converted
}

/// 拡張レコードのシーム（値と基準値を持つ）。
pub trait ExtendedRecordView {
    /// 基準値。
    fn base_value(&self) -> f32;
    /// 追加値。
    fn extra_value(&self) -> f32;
}

/// 拡張結果計算の割り当てシーム。
pub trait NodeAllocator {
    /// ノード領域を確保し、初期化済み識別値を返す。
    fn allocate_node(&mut self, size: usize, kind: u32, value: f32) -> i32;
}

/// 拡張結果の計算（部分着地）。
///
/// 中核: フラグの下位 2 ビットを要素ごとに評価し、立っている要素だけ
/// 「基準値＋追加値＋0.0020000000949949026」でノードを作って差し替え、
/// 本計算（シーム）を呼んだ後に元の要素へ戻し参照を外す（シーム）。
/// 戻り値は本計算の結果値。
#[allow(clippy::too_many_arguments)]
pub fn compute_extended_result(
    flag_bits: i32,
    records: [&dyn ExtendedRecordView; 2],
    allocator: &mut dyn NodeAllocator,
    run_main: &mut dyn FnMut(&[i32; 2]) -> f32,
    restore_ref: &mut dyn FnMut(usize),
) -> f32 {
    let bits = [flag_bits & 1, flag_bits & 2];
    let mut node_ids = [0i32; 2];
    let mut replaced = [false; 2];
    for i in 0..2 {
        if bits[i] != 0 {
            let value = (records[i].base_value() + records[i].extra_value()) + 0.002_000_000_1_f32;
            node_ids[i] = allocator.allocate_node(0x40, 0x27, value);
            replaced[i] = true;
        }
    }
    let value = run_main(&node_ids);
    for i in 0..2 {
        if replaced[i] {
            restore_ref(i);
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_update_head_branch() {
        let mut s = SlotState { slot_ids: [0x80, 9, 9, 42], edge_index: 3, item_count: 1 };
        update_slot_ids(&mut s, &SlotMask { has_head_node: true, has_second_integer: false });
        assert_eq!(s.slot_ids, [0x10, 0, 42, 42]);
        assert_eq!(s.edge_index, 2);
    }

    #[test]
    fn slot_update_second_branch() {
        let mut s = SlotState { slot_ids: [1, 2, 3, 4], edge_index: 1, item_count: 3 };
        update_slot_ids(&mut s, &SlotMask { has_head_node: false, has_second_integer: true });
        assert_eq!(s.slot_ids[1], 0x10);
        assert_eq!(s.slot_ids[2], 0);
        assert_eq!(s.item_count, 2);
    }

    struct Pair;
    impl TypedPair for Pair {
        fn first_type(&self) -> i32 {
            3
        }
        fn second_type(&self) -> i32 {
            1
        }
    }

    #[test]
    fn convert_flags() {
        let mut flags = PairFlags { flags: 0xff };
        let r = convert_pair_flags(&Pair, 0, &mut |_| 7, &mut flags);
        assert_eq!(r, 7);
        assert_eq!(flags.flags, 0xf0 | 5);
    }

    struct Rec;
    impl ExtendedRecordView for Rec {
        fn base_value(&self) -> f32 {
            1.0
        }
        fn extra_value(&self) -> f32 {
            2.0
        }
    }
    struct Alloc {
        values: Vec<f32>,
    }
    impl NodeAllocator for Alloc {
        fn allocate_node(&mut self, _s: usize, _k: u32, v: f32) -> i32 {
            self.values.push(v);
            5
        }
    }

    #[test]
    fn extended_result_flow() {
        let mut alloc = Alloc { values: vec![] };
        let mut restored = vec![];
        let v = compute_extended_result(
            1,
            [&Rec, &Rec],
            &mut alloc,
            &mut |ids| ids[0] as f32 + 0.5,
            &mut |i| restored.push(i),
        );
        assert_eq!(alloc.values.len(), 1);
        assert!((alloc.values[0] - 3.002).abs() < 0.001);
        assert_eq!(v, 5.5);
        assert_eq!(restored, vec![0]);
    }
}
