//! 画像空間モディファイア集合 (要素数 4) の比較の下書き。
//! モディファイアはポインタ同一性で比較されるため、その同一性を表す値で保持する。

/// 要素数 4 の画像空間モディファイア集合。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageSpaceModifierSet {
    /// 各モディファイアの同一性 (0 はなし)。
    pub modifiers: [usize; 4],
}

impl ImageSpaceModifierSet {
    /// 相手と異なるかどうかを返す。
    ///
    /// 評価順序: まず相手を同種の集合として解釈できるかを確認し、できない場合は
    /// true (異なる) を返す。次に添字 0 から 3 まで順に比較し、最初に異なる要素を
    /// 見つけた時点で true を返す。全て一致した場合だけ false を返す。
    pub fn differs_from(&self, other: Option<&ImageSpaceModifierSet>) -> bool {
        let rhs = match other {
            None => return true,
            Some(rhs) => rhs,
        };
        for i in 0..4 {
            if self.modifiers[i] != rhs.modifiers[i] {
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
    fn different_kind_counts_as_different() {
        let set = ImageSpaceModifierSet { modifiers: [1, 2, 3, 4] };
        assert!(set.differs_from(None));
    }

    #[test]
    fn identical_sets_do_not_differ() {
        let set = ImageSpaceModifierSet { modifiers: [10, 0, 30, 40] };
        let same = ImageSpaceModifierSet { modifiers: [10, 0, 30, 40] };
        assert!(!set.differs_from(Some(&same)));
    }

    #[test]
    fn any_single_mismatch_differs() {
        let set = ImageSpaceModifierSet { modifiers: [1, 2, 3, 4] };
        for i in 0..4 {
            let mut other = ImageSpaceModifierSet { modifiers: [1, 2, 3, 4] };
            other.modifiers[i] = 99;
            assert!(set.differs_from(Some(&other)), "mismatch at index {i}");
        }
    }
}
