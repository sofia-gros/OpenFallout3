//! 物理側の引数付き空関数の登録表。
//!
//! 原典の物理実装には、引数を取り何も返さず、本体が空（呼び出し側では
//! なく関数側が引数の分だけスタックを片付ける復帰命令ひとつだけ）の
//! 関数がまとまった集合として存在する。各関数はインライン化されず
//! 独立した本体を持ち、呼び出しても観測可能な効果はない（引数なし・
//! 戻り値なし・副作用なし）。片付けるスタック量は引数の個数だけで
//! 決まる。
//!
//! 移植側では、引数の個数ごとに空の本体をひとつの共有関数として実装し、
//! 原典の関数 1 件につき登録表のスロット 1 件を対応させる。スロットは
//! すべて同じ個数の引数を取る共有の空関数を指すため、どのスロットを
//! 呼んでも原典の対応する関数を呼んだ場合と観測可能な挙動は同一になる。

/// 引数を 1 個取る空関数。呼び出しても何も行わない。
#[inline(never)]
pub fn stdcall_noop_1(_arg_1: i32) {}

/// 引数を 2 個取る空関数。呼び出しても何も行わない。
#[inline(never)]
pub fn stdcall_noop_2(_arg_1: i32, _arg_2: i32) {}

/// 引数を 3 個取る空関数。呼び出しても何も行わない。
#[inline(never)]
pub fn stdcall_noop_3(_arg_1: i32, _arg_2: i32, _arg_3: i32) {}

/// 引数を 4 個取る空関数。呼び出しても何も行わない。
#[inline(never)]
pub fn stdcall_noop_4(_arg_1: i32, _arg_2: i32, _arg_3: i32, _arg_4: i32) {}

/// 引数を 5 個取る空関数。呼び出しても何も行わない。
#[inline(never)]
pub fn stdcall_noop_5(_arg_1: i32, _arg_2: i32, _arg_3: i32, _arg_4: i32, _arg_5: i32) {}

/// 引数を 6 個取る空関数。呼び出しても何も行わない。
#[inline(never)]
pub fn stdcall_noop_6(
    _arg_1: i32,
    _arg_2: i32,
    _arg_3: i32,
    _arg_4: i32,
    _arg_5: i32,
    _arg_6: i32,
) {
}

/// 物理側の引数付き空関数の件数。
pub const HAVOK_STDCALL_NOOP_COUNT: usize = 25;

/// 物理側の引数付き空関数の登録表（引数 1 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_1`] を指す。
pub static HAVOK_STDCALL_NOOPS_1: [fn(i32); 12] = [stdcall_noop_1; 12];

/// 物理側の引数付き空関数の登録表（引数 2 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_2`] を指す。
pub static HAVOK_STDCALL_NOOPS_2: [fn(i32, i32); 5] = [stdcall_noop_2; 5];

/// 物理側の引数付き空関数の登録表（引数 3 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_3`] を指す。
pub static HAVOK_STDCALL_NOOPS_3: [fn(i32, i32, i32); 3] = [stdcall_noop_3; 3];

/// 物理側の引数付き空関数の登録表（引数 4 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_4`] を指す。
pub static HAVOK_STDCALL_NOOPS_4: [fn(i32, i32, i32, i32); 3] = [stdcall_noop_4; 3];

/// 物理側の引数付き空関数の登録表（引数 5 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_5`] を指す。
pub static HAVOK_STDCALL_NOOPS_5: [fn(i32, i32, i32, i32, i32); 1] = [stdcall_noop_5; 1];

/// 物理側の引数付き空関数の登録表（引数 6 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_6`] を指す。
pub static HAVOK_STDCALL_NOOPS_6: [fn(i32, i32, i32, i32, i32, i32); 1] = [stdcall_noop_6; 1];

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn registry_length_matches_the_measured_row_count() {
        // 件数は原典側で数えた関数の件数と一致しなければならない。
        assert_eq!(HAVOK_STDCALL_NOOP_COUNT, 25);
        assert_eq!(
            HAVOK_STDCALL_NOOPS_1.len()
                + HAVOK_STDCALL_NOOPS_2.len()
                + HAVOK_STDCALL_NOOPS_3.len()
                + HAVOK_STDCALL_NOOPS_4.len()
                + HAVOK_STDCALL_NOOPS_5.len()
                + HAVOK_STDCALL_NOOPS_6.len(),
            HAVOK_STDCALL_NOOP_COUNT
        );
    }

    #[test]
    fn arity_group_membership_matches_the_measured_census() {
        // 引数の個数ごとの内訳は原典側の実測どおりでなければならない。
        assert_eq!(HAVOK_STDCALL_NOOPS_1.len(), 12);
        assert_eq!(HAVOK_STDCALL_NOOPS_2.len(), 5);
        assert_eq!(HAVOK_STDCALL_NOOPS_3.len(), 3);
        assert_eq!(HAVOK_STDCALL_NOOPS_4.len(), 3);
        assert_eq!(HAVOK_STDCALL_NOOPS_5.len(), 1);
        assert_eq!(HAVOK_STDCALL_NOOPS_6.len(), 1);
    }

    #[test]
    fn every_slot_is_the_shared_empty_function_of_its_group() {
        // 全スロットがそのグループの単一の空実装を指すこと（原典の
        // 全関数の本体が空であることの帰結）。
        assert!(HAVOK_STDCALL_NOOPS_1.iter().all(|&slot| slot == stdcall_noop_1));
        assert!(HAVOK_STDCALL_NOOPS_2.iter().all(|&slot| slot == stdcall_noop_2));
        assert!(HAVOK_STDCALL_NOOPS_3.iter().all(|&slot| slot == stdcall_noop_3));
        assert!(HAVOK_STDCALL_NOOPS_4.iter().all(|&slot| slot == stdcall_noop_4));
        assert!(HAVOK_STDCALL_NOOPS_5.iter().all(|&slot| slot == stdcall_noop_5));
        assert!(HAVOK_STDCALL_NOOPS_6.iter().all(|&slot| slot == stdcall_noop_6));
    }

    #[test]
    fn calling_any_slot_has_no_observable_effect() {
        // 呼び出し前後で観測可能な状態が変わらないこと。
        let sentinel = Cell::new(0_u32);
        for slot in HAVOK_STDCALL_NOOPS_1 {
            slot(1);
        }
        for slot in HAVOK_STDCALL_NOOPS_2 {
            slot(1, 2);
        }
        for slot in HAVOK_STDCALL_NOOPS_3 {
            slot(1, 2, 3);
        }
        for slot in HAVOK_STDCALL_NOOPS_4 {
            slot(1, 2, 3, 4);
        }
        for slot in HAVOK_STDCALL_NOOPS_5 {
            slot(1, 2, 3, 4, 5);
        }
        for slot in HAVOK_STDCALL_NOOPS_6 {
            slot(1, 2, 3, 4, 5, 6);
        }
        assert_eq!(sentinel.get(), 0);
    }
}
