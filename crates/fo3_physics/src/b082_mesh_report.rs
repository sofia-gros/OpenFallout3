//! Havok メッシュのエラー報告まわり（バンドル B082）。
//!
//! 報告ストリームの組み立て・送信・破棄は名前つきシームで表し、
//! 呼び出し順序と定数（種別 3、識別子、行番号）は本文通りに残す。

/// エラー状態の照会と報告。
///
/// 照会シームへ引数 1 を渡してエラー値を得る。報告フラグが真でエラーが
/// 0 でない場合だけ、メッセージを組み立てて報告シームへ
/// （識別子 0x4c5c2afa、エラー値、行番号 0xb29）を渡す。報告シームが
/// 真を返したらブレークシームを呼び、最後に破棄シームを呼ぶ。
/// 戻り値は「エラーなし（エラー値 == 0）」。
pub fn check_error(
    query: &dyn Fn(i32) -> i32,
    report: bool,
    report_sink: &mut dyn FnMut(u32, i32, i32) -> bool,
    break_sink: &mut dyn FnMut(),
    destroy_sink: &mut dyn FnMut(),
) -> bool {
    let error = query(1);
    if report && error != 0 {
        if report_sink(0x4c5c_2afa, error, 0xb29) {
            break_sink();
        }
        destroy_sink();
    }
    error == 0
}

/// 未実装報告: 固定文面を報告シームへ（識別子 0xcfa7dfcc、行番号 0x118）
/// 渡し、真が返ればブレークシームを呼び、破棄シームを呼んで 0 を返す。
pub fn report_not_implemented(
    message_sink: &mut dyn FnMut(&str, u32, i32) -> bool,
    break_sink: &mut dyn FnMut(),
    destroy_sink: &mut dyn FnMut(),
) -> i32 {
    if message_sink("Not implemented", 0xcfa7_dfcc, 0x118) {
        break_sink();
    }
    destroy_sink();
    0
}

/// エラーメッセージ出力: 文面シームの文字列をストリームへ書き、
/// 報告シームへ（識別子 0x50cc4da8、行番号 0x2c）を渡し、真が返れば
/// ブレークシームを呼び、最後に完了シームを呼ぶ。
pub fn error_message(
    text: &str,
    message_sink: &mut dyn FnMut(&str, u32, i32) -> bool,
    break_sink: &mut dyn FnMut(),
    finish_sink: &mut dyn FnMut(),
) {
    if message_sink(text, 0x50cc_4da8, 0x2c) {
        break_sink();
    }
    finish_sink();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_error_semantics() {
        // エラー 0: 報告なし、戻り値 true。照会へは 1 が渡る。
        let arg = std::cell::Cell::new(0);
        assert!(check_error(&|a| { arg.set(a); 0 }, true, &mut |_, _, _| panic!("報告されないはず"), &mut || {}, &mut || {}));
        assert_eq!(arg.get(), 1);
        // エラー 5: 報告 → ブレーク（報告が真）→ 破棄の順。戻り値 false。
        let order = std::cell::RefCell::new(Vec::new());
        let ok = check_error(
            &|_| 5,
            true,
            &mut |id, e, line| { order.borrow_mut().push(("report", id, e, line)); true },
            &mut || order.borrow_mut().push(("break", 0, 0, 0)),
            &mut || order.borrow_mut().push(("destroy", 0, 0, 0)),
        );
        assert!(!ok);
        assert_eq!(*order.borrow(), vec![("report", 0x4c5c_2afa, 5, 0xb29), ("break", 0, 0, 0), ("destroy", 0, 0, 0)]);
        // 報告フラグ偽: エラーがあっても報告しない。
        assert!(!check_error(&|_| 5, false, &mut |_, _, _| panic!("報告されないはず"), &mut || {}, &mut || {}));
    }

    #[test]
    fn report_and_error_message_order() {
        let order = std::cell::RefCell::new(Vec::new());
        let r = report_not_implemented(
            &mut |text, id, line| { order.borrow_mut().push((text.to_string(), id, line)); false },
            &mut || panic!("ブレークされないはず"),
            &mut || order.borrow_mut().push(("destroy".to_string(), 0, 0)),
        );
        assert_eq!(r, 0);
        assert_eq!(*order.borrow(), vec![("Not implemented".to_string(), 0xcfa7_dfcc, 0x118), ("destroy".to_string(), 0, 0)]);
        let order2 = std::cell::RefCell::new(Vec::new());
        error_message(
            "msg",
            &mut |text, id, line| { order2.borrow_mut().push((text.to_string(), id, line)); true },
            &mut || order2.borrow_mut().push(("break".to_string(), 0, 0)),
            &mut || order2.borrow_mut().push(("finish".to_string(), 0, 0)),
        );
        assert_eq!(*order2.borrow(), vec![("msg".to_string(), 0x50cc_4da8, 0x2c), ("break".to_string(), 0, 0), ("finish".to_string(), 0, 0)]);
    }
}
