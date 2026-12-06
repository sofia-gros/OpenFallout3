//! 小物群その1（4フィールド零初期化コンストラクタ、動的初期化子、
//! 解体子）の下書き。仮想関数表の実体やインポート取得は名前つきシームで表し、
//! 初期化の順序はトレースどおりに再現する。

/// 仮想関数表の区別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VtableKind {
    /// 第1の表。
    First,
    /// 第2の表。
    Second,
}

/// 仮想関数表ポインタと4つの零初期化フィールドを持つオブジェクト。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuadObject {
    /// 仮想関数表の区別。
    pub vtable: VtableKind,
    /// フィールド a（0 初期化）。
    pub a: u32,
    /// フィールド b（0 初期化）。
    pub b: u32,
    /// フィールド c（0 初期化）。
    pub c: u32,
    /// フィールド d（0 初期化）。
    pub d: u32,
}

impl QuadObject {
    /// 第1の表で構築する。フィールドは a, b, c, d の順に 0 で初期化される。
    pub fn new_first() -> Self {
        Self {
            vtable: VtableKind::First,
            a: 0,
            b: 0,
            c: 0,
            d: 0,
        }
    }

    /// 第2の表で構築する。初期化順序は第1と同じ。
    pub fn new_second() -> Self {
        Self {
            vtable: VtableKind::Second,
            a: 0,
            b: 0,
            c: 0,
            d: 0,
        }
    }
}

/// 動的初期化子。インポート取得シームの結果を保持場所へ格納し、
/// 終了時処理の登録シームを呼ぶ。格納した値を返す。
pub fn dynamic_init(
    import: impl FnOnce() -> u64,
    register_exit: impl FnOnce(u32),
    exit_handler_id: u32,
) -> u64 {
    let slot = import();
    register_exit(exit_handler_id);
    slot
}

/// 解体子。対向スロットの値を読み、主スロットへ表タグを格納してから、
/// 読み取った値で破棄シームを呼ぶ。格納後の主スロット値を返す。
pub fn teardown_counterpart(
    counterpart_value: u64,
    table_tag: u32,
    destroy: impl FnOnce(u64),
) -> u32 {
    let p = counterpart_value;
    let main_slot = table_tag;
    destroy(p);
    main_slot
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn quad_zero_init() {
        let q = QuadObject::new_first();
        assert_eq!((q.a, q.b, q.c, q.d), (0, 0, 0, 0));
        assert_eq!(q.vtable, VtableKind::First);
        assert_eq!(QuadObject::new_second().vtable, VtableKind::Second);
    }

    #[test]
    fn dynamic_init_order() {
        let log = RefCell::new(Vec::new());
        let v = dynamic_init(
            || {
                log.borrow_mut().push("import");
                55
            },
            |id| log.borrow_mut().push(if id == 9 { "exit" } else { "?" }),
            9,
        );
        assert_eq!(v, 55);
        assert_eq!(*log.borrow(), vec!["import", "exit"]);
    }

    #[test]
    fn teardown_stores_before_destroy() {
        let seen = RefCell::new(0u64);
        let tag = teardown_counterpart(123, 7, |p| *seen.borrow_mut() = p);
        assert_eq!(tag, 7);
        assert_eq!(*seen.borrow(), 123);
    }
}
