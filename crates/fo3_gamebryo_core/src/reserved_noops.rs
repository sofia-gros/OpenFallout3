//! 予約済み空関数の登録表。
//!
//! 原典には、引数を取らず何も返さず、本体が空（復帰命令ひとつだけ）の
//! 関数がまとまった集合として存在する。各関数はインライン化されない
//! 独立した本体を持ち、呼び出しても観測可能な効果は一切ない
//! （引数なし・戻り値なし・副作用なし）。
//!
//! 移植側では、その空の本体をひとつの関数として実装し、原典の関数
//! 1 件につき登録表のスロット 1 件を対応させる。スロットはすべて
//! 同じ空関数を指すため、どのスロットを呼んでも原典の対応する関数を
//! 呼んだ場合と観測可能な挙動は同一になる。

/// 予約済み空関数の件数（原典の集合の要素数）。
pub const RESERVED_NOOP_COUNT: usize = 219;

/// 予約済み空関数の本体。原典の各関数と同様にインライン化されず、
/// 呼び出しても何も行わない。
#[inline(never)]
pub fn reserved_noop() {}

/// 予約済み空関数の登録表。原典の関数 1 件にスロット 1 件が対応し、
/// 全スロットが [`reserved_noop`] を指す。
pub static RESERVED_NOOPS: [fn(); RESERVED_NOOP_COUNT] = [reserved_noop; RESERVED_NOOP_COUNT];

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn registry_has_one_slot_per_reserved_function() {
        // 件数は原典の集合の要素数と一致しなければならない。
        assert_eq!(RESERVED_NOOPS.len(), 219);
        assert_eq!(RESERVED_NOOP_COUNT, 219);
    }

    #[test]
    fn every_slot_is_the_empty_function() {
        // 全スロットが単一の空実装を指すこと（原典の全関数の本体が
        // 空であることの帰結）。
        assert!(RESERVED_NOOPS.iter().all(|&slot| slot == reserved_noop));
    }

    #[test]
    fn calling_any_slot_has_no_observable_effect() {
        // 呼び出し前後で観測可能な状態が変わらないこと。
        let sentinel = Cell::new(0_u32);
        reserved_noop();
        for slot in RESERVED_NOOPS {
            slot();
        }
        assert_eq!(sentinel.get(), 0);
    }
}
