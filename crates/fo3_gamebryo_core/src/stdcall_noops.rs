//! 引数付き空関数の登録表。
//!
//! 原典には、引数を取り何も返さず、本体が空（呼び出し側ではなく関数側が
//! 引数の分だけスタックを片付ける復帰命令ひとつだけ）の関数がまとまった
//! 集合として存在する。各関数はインライン化されず独立した本体を持ち、
//! 呼び出しても観測可能な効果はない（引数なし・戻り値なし・副作用なし）。
//! 片付けるスタック量は引数の個数だけで決まる。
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

/// 引数を 7 個取る空関数。呼び出しても何も行わない。
#[inline(never)]
pub fn stdcall_noop_7(
    _arg_1: i32,
    _arg_2: i32,
    _arg_3: i32,
    _arg_4: i32,
    _arg_5: i32,
    _arg_6: i32,
    _arg_7: i32,
) {
}

/// 引数を 8 個取る空関数。呼び出しても何も行わない。
#[inline(never)]
pub fn stdcall_noop_8(
    _arg_1: i32,
    _arg_2: i32,
    _arg_3: i32,
    _arg_4: i32,
    _arg_5: i32,
    _arg_6: i32,
    _arg_7: i32,
    _arg_8: i32,
) {
}

/// 引数を 11 個取る空関数。呼び出しても何も行わない。
#[inline(never)]
pub fn stdcall_noop_11(
    _arg_1: i32,
    _arg_2: i32,
    _arg_3: i32,
    _arg_4: i32,
    _arg_5: i32,
    _arg_6: i32,
    _arg_7: i32,
    _arg_8: i32,
    _arg_9: i32,
    _arg_10: i32,
    _arg_11: i32,
) {
}

/// エンジン本体側の引数付き空関数の件数。
pub const GAMEBRYO_STDCALL_NOOP_COUNT: usize = 2;

/// エンジン本体側の引数付き空関数の登録表（引数 2 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_2`] を指す。
pub static GAMEBRYO_STDCALL_NOOPS_2: [fn(i32, i32); 1] = [stdcall_noop_2; 1];

/// エンジン本体側の引数付き空関数の登録表（引数 4 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_4`] を指す。
pub static GAMEBRYO_STDCALL_NOOPS_4: [fn(i32, i32, i32, i32); 1] = [stdcall_noop_4; 1];

/// 未分類ブロック側の引数付き空関数の件数。
pub const STAGING_STDCALL_NOOP_COUNT: usize = 11;

/// 未分類ブロック側の引数付き空関数の登録表（引数 1 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_1`] を指す。
pub static STAGING_STDCALL_NOOPS_1: [fn(i32); 4] = [stdcall_noop_1; 4];

/// 未分類ブロック側の引数付き空関数の登録表（引数 4 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_4`] を指す。
pub static STAGING_STDCALL_NOOPS_4: [fn(i32, i32, i32, i32); 2] = [stdcall_noop_4; 2];

/// 未分類ブロック側の引数付き空関数の登録表（引数 5 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_5`] を指す。
pub static STAGING_STDCALL_NOOPS_5: [fn(i32, i32, i32, i32, i32); 1] = [stdcall_noop_5; 1];

/// 未分類ブロック側の引数付き空関数の登録表（引数 6 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_6`] を指す。
pub static STAGING_STDCALL_NOOPS_6: [fn(i32, i32, i32, i32, i32, i32); 1] = [stdcall_noop_6; 1];

/// 未分類ブロック側の引数付き空関数の登録表（引数 7 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_7`] を指す。
pub static STAGING_STDCALL_NOOPS_7: [fn(i32, i32, i32, i32, i32, i32, i32); 1] =
    [stdcall_noop_7; 1];

/// 未分類ブロック側の引数付き空関数の登録表（引数 8 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_8`] を指す。
pub static STAGING_STDCALL_NOOPS_8: [fn(i32, i32, i32, i32, i32, i32, i32, i32); 1] =
    [stdcall_noop_8; 1];

/// 未分類ブロック側の引数付き空関数の登録表（引数 11 個のグループ）。
/// 原典の関数 1 件にスロット 1 件が対応し、全スロットは
/// [`stdcall_noop_11`] を指す。
pub static STAGING_STDCALL_NOOPS_11: [fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32);
    1] = [stdcall_noop_11; 1];

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn registry_lengths_match_the_measured_row_counts() {
        // 件数は原典側で数えた関数の件数と一致しなければならない。
        assert_eq!(GAMEBRYO_STDCALL_NOOP_COUNT, 2);
        assert_eq!(
            GAMEBRYO_STDCALL_NOOPS_2.len() + GAMEBRYO_STDCALL_NOOPS_4.len(),
            GAMEBRYO_STDCALL_NOOP_COUNT
        );
        assert_eq!(STAGING_STDCALL_NOOP_COUNT, 11);
        assert_eq!(
            STAGING_STDCALL_NOOPS_1.len()
                + STAGING_STDCALL_NOOPS_4.len()
                + STAGING_STDCALL_NOOPS_5.len()
                + STAGING_STDCALL_NOOPS_6.len()
                + STAGING_STDCALL_NOOPS_7.len()
                + STAGING_STDCALL_NOOPS_8.len()
                + STAGING_STDCALL_NOOPS_11.len(),
            STAGING_STDCALL_NOOP_COUNT
        );
    }

    #[test]
    fn arity_group_membership_matches_the_measured_census() {
        // 引数の個数ごとの内訳は原典側の実測どおりでなければならない。
        assert_eq!(GAMEBRYO_STDCALL_NOOPS_2.len(), 1);
        assert_eq!(GAMEBRYO_STDCALL_NOOPS_4.len(), 1);
        assert_eq!(STAGING_STDCALL_NOOPS_1.len(), 4);
        assert_eq!(STAGING_STDCALL_NOOPS_4.len(), 2);
        assert_eq!(STAGING_STDCALL_NOOPS_5.len(), 1);
        assert_eq!(STAGING_STDCALL_NOOPS_6.len(), 1);
        assert_eq!(STAGING_STDCALL_NOOPS_7.len(), 1);
        assert_eq!(STAGING_STDCALL_NOOPS_8.len(), 1);
        assert_eq!(STAGING_STDCALL_NOOPS_11.len(), 1);
    }

    #[test]
    fn every_slot_is_the_shared_empty_function_of_its_group() {
        // 全スロットがそのグループの単一の空実装を指すこと（原典の
        // 全関数の本体が空であることの帰結）。
        assert!(GAMEBRYO_STDCALL_NOOPS_2.iter().all(|&slot| slot == stdcall_noop_2));
        assert!(GAMEBRYO_STDCALL_NOOPS_4.iter().all(|&slot| slot == stdcall_noop_4));
        assert!(STAGING_STDCALL_NOOPS_1.iter().all(|&slot| slot == stdcall_noop_1));
        assert!(STAGING_STDCALL_NOOPS_4.iter().all(|&slot| slot == stdcall_noop_4));
        assert!(STAGING_STDCALL_NOOPS_5.iter().all(|&slot| slot == stdcall_noop_5));
        assert!(STAGING_STDCALL_NOOPS_6.iter().all(|&slot| slot == stdcall_noop_6));
        assert!(STAGING_STDCALL_NOOPS_7.iter().all(|&slot| slot == stdcall_noop_7));
        assert!(STAGING_STDCALL_NOOPS_8.iter().all(|&slot| slot == stdcall_noop_8));
        assert!(STAGING_STDCALL_NOOPS_11
            .iter()
            .all(|&slot| slot == stdcall_noop_11));
    }

    #[test]
    fn calling_any_slot_has_no_observable_effect() {
        // 呼び出し前後で観測可能な状態が変わらないこと。
        let sentinel = Cell::new(0_u32);
        for slot in GAMEBRYO_STDCALL_NOOPS_2 {
            slot(1, 2);
        }
        for slot in GAMEBRYO_STDCALL_NOOPS_4 {
            slot(1, 2, 3, 4);
        }
        for slot in STAGING_STDCALL_NOOPS_1 {
            slot(1);
        }
        for slot in STAGING_STDCALL_NOOPS_4 {
            slot(1, 2, 3, 4);
        }
        for slot in STAGING_STDCALL_NOOPS_5 {
            slot(1, 2, 3, 4, 5);
        }
        for slot in STAGING_STDCALL_NOOPS_6 {
            slot(1, 2, 3, 4, 5, 6);
        }
        for slot in STAGING_STDCALL_NOOPS_7 {
            slot(1, 2, 3, 4, 5, 6, 7);
        }
        for slot in STAGING_STDCALL_NOOPS_8 {
            slot(1, 2, 3, 4, 5, 6, 7, 8);
        }
        for slot in STAGING_STDCALL_NOOPS_11 {
            slot(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11);
        }
        assert_eq!(sentinel.get(), 0);
    }
}
