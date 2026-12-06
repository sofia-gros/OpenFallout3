//! フラグビットの読み取り・設定と、親方向への辿り処理。
//! 各関数は正典本文の計算順序（読み取り、シフト、マスク、返却）をそのまま写す。

/// オフセット 0x4c に 1 バイトのフラグ集合を持つワールド空間レコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WorldSpaceFlagRecord {
    /// オフセット 0x4c のフラグバイト。
    pub flags_at_0x4c: u8,
}

impl WorldSpaceFlagRecord {
    /// フラグバイトのビット 1 を返す。
    pub fn flag_bit_1(&self) -> u8 {
        let mut value = self.flags_at_0x4c;
        value >>= 1;
        value &= 1;
        value
    }
    /// フラグバイトのビット 3 を返す。
    pub fn flag_bit_3(&self) -> u8 {
        let mut value = self.flags_at_0x4c;
        value >>= 3;
        value &= 1;
        value
    }
    /// フラグバイトのビット 4 を返す。
    pub fn flag_bit_4(&self) -> u8 {
        let mut value = self.flags_at_0x4c;
        value >>= 4;
        value &= 1;
        value
    }
    /// フラグバイトのビット 5 を返す。
    pub fn flag_bit_5(&self) -> u8 {
        let mut value = self.flags_at_0x4c;
        value >>= 5;
        value &= 1;
        value
    }
    /// フラグバイトのビット 6 を反転して返す。
    pub fn flag_bit_6_inverted(&self) -> u8 {
        let mut value = self.flags_at_0x4c;
        value >>= 6;
        value = !value;
        value &= 1;
        value
    }
    /// 有効ならフラグバイトのビット 3 を立て、無効なら落とす。
    pub fn set_flag_bit_3(&mut self, enabled: bool) {
        if enabled {
            self.flags_at_0x4c |= 8;
        } else {
            self.flags_at_0x4c &= !8;
        }
    }
}

/// オフセット 0x08 に 32 ビットのフラグ語を持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WordFlagRecord {
    /// オフセット 0x08 のフラグ語。
    pub flags_at_0x08: u32,
}

impl WordFlagRecord {
    /// フラグ語のビット 19 を返す。
    pub fn flag_bit_19(&self) -> u8 {
        let mut value = (self.flags_at_0x08 >> 19) as u8;
        value &= 1;
        value
    }
}

/// オフセット 0x4e に親フラグバイト、0x70 に親へのリンクを持つノード。
#[derive(Debug, Clone, Copy, Default)]
pub struct ParentLinkedNode<'a> {
    /// オフセット 0x4e の親フラグバイト。
    pub parent_flags_at_0x4e: u8,
    /// オフセット 0x70 の親ノード（なしは空）。
    pub parent: Option<&'a ParentLinkedNode<'a>>,
    /// オフセット 0x40 の値。
    pub value_at_0x40: usize,
    /// オフセット 0x3c の値。
    pub value_at_0x3c: usize,
    /// オフセット 0x80 の原点座標ペア。
    pub origin_at_0x80: [f32; 2],
}

impl<'a> ParentLinkedNode<'a> {
    /// 種別が 5 以下なら親フラグの該当ビットを、6 以上なら常に真を返す。
    pub fn has_parent_flag(&self, kind: u32) -> bool {
        if kind <= 5 {
            let bit = 1u8 << (kind as u8);
            return (self.parent_flags_at_0x4e & bit) != 0;
        }
        true
    }
    /// 親フラグで許可された場合だけ親を返す（種別 5 以下で判定）。
    pub fn parent_for_kind(&self, kind: u32) -> Option<&'a ParentLinkedNode<'a>> {
        let parent = self.parent;
        if parent.is_some() && kind <= 5 {
            let bit = 1u8 << (kind as u8);
            if (self.parent_flags_at_0x4e & bit) == 0 {
                return None;
            }
        }
        parent
    }
    /// 別経路の親取得。マスクは 1 バイトに切り詰められるため、
    /// 種別 7 以下では親フラグバイトとの照合と一致する。
    pub fn other_parent_for_kind(&self, kind: u32) -> Option<&'a ParentLinkedNode<'a>> {
        let mut parent = self.parent;
        if parent.is_some() {
            let bit = (1u16 << kind) as u8;
            if (self.parent_flags_at_0x4e & bit) == 0 {
                parent = None;
            }
        }
        parent
    }
    /// 種別 2 の親を辿り切り、到達ノードの原点への参照を返す。
    pub fn origin_at_top(&self) -> &[f32; 2] {
        let mut node = self;
        while node.parent_for_kind(2).is_some() {
            if node.parent.is_none() {
                break;
            }
            node = node.other_parent_for_kind(2).unwrap();
        }
        &node.origin_at_0x80
    }
    /// 種別 4 の親を辿り切り、到達ノードのオフセット 0x40 の値を返す。
    pub fn value_at_0x40_at_top(&self) -> usize {
        let mut node = self;
        while node.parent_for_kind(4).is_some() {
            if node.parent.is_none() {
                break;
            }
            node = node.other_parent_for_kind(4).unwrap();
        }
        node.value_at_0x40
    }
    /// 種別 1 の親を辿り切り、到達ノードのオフセット 0x3c の値を返す。
    pub fn value_at_0x3c_at_top(&self) -> usize {
        let mut node = self;
        while node.parent_for_kind(1).is_some() {
            if node.parent.is_none() {
                break;
            }
            node = node.other_parent_for_kind(1).unwrap();
        }
        node.value_at_0x3c
    }
}

/// オフセット 0x28 にフラグバイトを持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LowFlagRecord {
    /// オフセット 0x28 のフラグバイト。
    pub flags_at_0x28: u8,
}

impl LowFlagRecord {
    fn flag_0(&self) -> u8 {
        self.flags_at_0x28 & 1
    }
    fn flag_1(&self) -> u8 {
        let mut value = self.flags_at_0x28;
        value >>= 1;
        value &= 1;
        value
    }
    /// フラグバイトのビット 1 を返す。
    pub fn flag_bit_1(&self) -> u8 {
        self.flag_1()
    }
    /// ビット 0 とビット 1 が両方とも落ちていれば真を返す。
    pub fn both_low_flags_clear(&self) -> bool {
        if self.flag_0() == 0 {
            if self.flag_1() == 0 {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_bits_follow_shift_and_mask_order() {
        let r = WorldSpaceFlagRecord { flags_at_0x4c: 0b0101_1010 };
        assert_eq!(r.flag_bit_1(), 1);
        assert_eq!(r.flag_bit_3(), 1);
        assert_eq!(r.flag_bit_4(), 1);
        assert_eq!(r.flag_bit_5(), 0);
        assert_eq!(r.flag_bit_6_inverted(), 0);
        let r2 = WorldSpaceFlagRecord { flags_at_0x4c: 0 };
        assert_eq!(r2.flag_bit_6_inverted(), 1);
    }

    #[test]
    fn flag_bit_19_reads_word() {
        let r = WordFlagRecord { flags_at_0x08: 1 << 19 };
        assert_eq!(r.flag_bit_19(), 1);
        let r = WordFlagRecord { flags_at_0x08: 0 };
        assert_eq!(r.flag_bit_19(), 0);
    }

    #[test]
    fn set_flag_bit_3_sets_and_clears_only_bit_3() {
        let mut r = WorldSpaceFlagRecord { flags_at_0x4c: 0x70 };
        r.set_flag_bit_3(true);
        assert_eq!(r.flags_at_0x4c, 0x78);
        r.set_flag_bit_3(false);
        assert_eq!(r.flags_at_0x4c, 0x70);
    }

    #[test]
    fn parent_flag_rules() {
        let top = ParentLinkedNode { parent_flags_at_0x4e: 0, parent: None, value_at_0x40: 7, value_at_0x3c: 9, origin_at_0x80: [3.0, 4.0] };
        let mid = ParentLinkedNode { parent_flags_at_0x4e: 0b0001_0110, parent: Some(&top), value_at_0x40: 5, value_at_0x3c: 6, origin_at_0x80: [1.0, 2.0] };
        assert!(mid.has_parent_flag(6));
        assert!(mid.has_parent_flag(2));
        assert!(!mid.has_parent_flag(0));
        assert!(mid.parent_for_kind(1).is_some());
        assert!(mid.parent_for_kind(0).is_none());
        assert_eq!(mid.origin_at_top(), &[3.0, 4.0]);
        assert_eq!(mid.value_at_0x40_at_top(), 7);
        // 種別1は mid で許可されるが top には親がないため mid 自身で止まる経路と、
        // top到達経路の両方を確認する: ここでは mid の親フラグ bit1=1 で top へ進む。
        assert_eq!(mid.value_at_0x3c_at_top(), 9);
    }

    #[test]
    fn low_flag_record_checks() {
        assert!(LowFlagRecord { flags_at_0x28: 0b100 }.both_low_flags_clear());
        assert!(!LowFlagRecord { flags_at_0x28: 0b010 }.both_low_flags_clear());
        assert!(!LowFlagRecord { flags_at_0x28: 0b001 }.both_low_flags_clear());
        assert_eq!(LowFlagRecord { flags_at_0x28: 0b110 }.flag_bit_1(), 1);
    }
}
