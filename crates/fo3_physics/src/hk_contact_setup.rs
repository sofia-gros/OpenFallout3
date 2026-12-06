//! 接触マネージャ工場の登録 (VA 00902620) と参照カウントの下書き。
//!
//! 根拠: 台帳 G025 行 35 のトレースと正典本体 (Havok 5.5 の
//! ワールド構築時セットアップ)。工場の生成そのものは確保シームに
//! 分離し、登録の順序・応答種別の対応・解放の順序を写す。

/// 応答種別 (正典の列挙値の順序どおり)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseType {
    Invalid = 0,
    SimpleContact = 1,
    Reporting = 2,
    None = 3,
    MaxId = 4,
}

/// 参照カウント付きオブジェクトのモデル (memSizeAndFlags と参照数)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefCounted {
    pub mem_size_and_flags: u16,
    pub reference_count: i16,
}

impl RefCounted {
    /// 生成直後: 参照数は 1。
    pub fn new(mem_size_and_flags: u16) -> RefCounted {
        RefCounted { mem_size_and_flags, reference_count: 1 }
    }

    /// removeReference: memSizeAndFlags が 0 でなければ参照数を減らし、
    /// 0 になったら破棄される (true を返す)。0 の場合は何もしない。
    pub fn remove_reference(&mut self) -> bool {
        if self.mem_size_and_flags != 0 {
            self.reference_count -= 1;
            if self.reference_count == 0 {
                return true;
            }
        }
        false
    }
}

/// 工場の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactoryKind {
    SimpleConstraint,
    Report,
    Null,
}

/// VA 00902620 本体: simple・report・none の順に工場を作り、
/// それぞれ SimpleContact・Reporting・None で全登録し、
/// simple・report・none の順に removeReference する。
/// register は (工場種別, 応答種別) の記録シーム、生成は種別列で表す。
pub fn va_00902620_setup_factories(
    register: impl Fn(FactoryKind, ResponseType),
    remove_ref: impl Fn(FactoryKind),
) {
    let simple = FactoryKind::SimpleConstraint;
    let rep = FactoryKind::Report;
    let none = FactoryKind::Null;
    register(simple, ResponseType::SimpleContact);
    register(rep, ResponseType::Reporting);
    register(none, ResponseType::None);
    remove_ref(simple);
    remove_ref(rep);
    remove_ref(none);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn setup_order() {
        let log = RefCell::new(Vec::new());
        va_00902620_setup_factories(
            |k, r| log.borrow_mut().push(format!("reg {:?} {:?}", k, r)),
            |k| log.borrow_mut().push(format!("rem {:?}", k)),
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "reg SimpleConstraint SimpleContact",
                "reg Report Reporting",
                "reg Null None",
                "rem SimpleConstraint",
                "rem Report",
                "rem Null",
            ]
        );
    }

    #[test]
    fn remove_reference_semantics() {
        let mut o = RefCounted::new(0);
        assert!(!o.remove_reference());
        assert_eq!(o.reference_count, 1);
        let mut o = RefCounted::new(16);
        o.reference_count = 2;
        assert!(!o.remove_reference());
        assert_eq!(o.reference_count, 1);
        assert!(o.remove_reference());
        assert_eq!(o.reference_count, 0);
    }

    #[test]
    fn response_values() {
        assert_eq!(ResponseType::SimpleContact as i32, 1);
        assert_eq!(ResponseType::Reporting as i32, 2);
        assert_eq!(ResponseType::None as i32, 3);
    }
}
