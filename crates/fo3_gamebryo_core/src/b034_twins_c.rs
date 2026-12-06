//! 小物群その3（解放と通知、件数取得、条件ディスパッチ、方向の尺度変換、
//! 条件つき挿入、述語）の下書き。外部呼び出しは名前つきシームで表し、
//! 順序はトレースどおりに再現する。

/// 保持ポインタがあれば解放して 0 に戻し、その後に無条件で通知シームを呼ぶ。
pub fn release_and_notify(
    holder: &mut Option<u64>,
    release: impl FnOnce(u64),
    notify: impl FnOnce(),
) {
    if let Some(p) = holder.take() {
        release(p);
    }
    notify();
}

/// 件数の取得。保持ポインタが無ければ 0。取得の成否コードが負なら 0、
/// そうでなければ取得した件数を返す。
pub fn get_count(holder: Option<u64>, get: impl FnOnce(u64) -> (i32, i32)) -> i32 {
    let Some(p) = holder else {
        return 0;
    };
    let (hr, count) = get(p);
    if hr >= 0 {
        count
    } else {
        0
    }
}

/// 既定オブジェクトの生成。
pub fn create_default<T: Default>() -> T {
    T::default()
}

/// 条件ディスパッチ。所有者があり、そのフラグのビット6が立っていれば
/// 子オブジェクト側の呼び出し（子がある場合のみ）、そうでなければ
/// フォールバックへ引数を渡す。
pub fn dispatch_by_flag_bit6(
    owner_flags: Option<u32>,
    has_child: bool,
    arg: i32,
    call_child: impl FnOnce(),
    fallback: impl FnOnce(i32),
) {
    let bit6 = owner_flags.map(|f| (f >> 6) & 1 == 1).unwrap_or(false);
    if owner_flags.is_some() && bit6 {
        if has_child {
            call_child();
        }
    } else {
        fallback(arg);
    }
}

/// 方向ベクトルの尺度変換。対象がある場合はその内部ベクトル（無ければ
/// 内側フォールバック）を 6.999040126800537 倍し、対象が無ければ
/// 外側フォールバックをそのまま返す。
pub fn scaled_direction(
    target: Option<Option<[f32; 3]>>,
    inner_fallback: [f32; 3],
    outer_fallback: [f32; 3],
) -> [f32; 3] {
    match target {
        Some(inner) => {
            let v = inner.unwrap_or(inner_fallback);
            [
                (v[0] as f64 * 6.999040126800537) as f32,
                (v[1] as f64 * 6.999040126800537) as f32,
                (v[2] as f64 * 6.999040126800537) as f32,
            ]
        }
        None => outer_fallback,
    }
}

/// 挿入項目。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsertItem {
    /// 引数 a3。
    pub a: i32,
    /// 保持側ハンドル。
    pub b: u64,
    /// 取得した参照値。
    pub c: u64,
    /// 引数 a5。
    pub d: i32,
    /// 引数 a6。
    pub e: i32,
    /// 引数 a7。
    pub f: i32,
}

/// 条件つき挿入。フラグ 0x20 が立っていなければ、参照値取得シームを呼び、
/// 項目を組み立てて挿入シームへ渡す。立っていれば何もしない。
pub fn insert_unless_flagged(
    flagged: bool,
    holder: u64,
    a3: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    fetch_value: impl FnOnce() -> u64,
    insert: impl FnOnce(InsertItem),
) {
    if !flagged {
        let r = fetch_value();
        insert(InsertItem {
            a: a3,
            b: holder,
            d: a5,
            e: a6,
            c: r,
            f: a7,
        });
    }
}

/// 述語。第3スロットが存在し、その判定シームが真なら 1、そうでなければ 0。
pub fn predicate_slot(slot: Option<u64>, check: impl FnOnce(u64) -> bool) -> i32 {
    if let Some(q) = slot {
        if check(q) {
            return 1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn release_then_notify() {
        let log = RefCell::new(Vec::new());
        let mut holder = Some(9u64);
        release_and_notify(
            &mut holder,
            |p| log.borrow_mut().push(format!("rel{p}")),
            || log.borrow_mut().push("notify".into()),
        );
        assert_eq!(holder, None);
        assert_eq!(*log.borrow(), vec!["rel9", "notify"]);
        // 空でも通知は呼ばれる。
        let mut empty: Option<u64> = None;
        release_and_notify(&mut empty, |_| panic!("no release"), || {
            log.borrow_mut().push("notify2".into())
        });
        assert_eq!(log.borrow().len(), 3);
    }

    #[test]
    fn count_rules() {
        assert_eq!(get_count(None, |_| panic!("no call")), 0);
        assert_eq!(get_count(Some(1), |_| (-1, 5)), 0);
        assert_eq!(get_count(Some(1), |_| (0, 5)), 5);
    }

    #[test]
    fn dispatch_branches() {
        let hits = RefCell::new(Vec::new());
        dispatch_by_flag_bit6(
            Some(0x40),
            true,
            3,
            || hits.borrow_mut().push("child"),
            |_| hits.borrow_mut().push("fallback"),
        );
        dispatch_by_flag_bit6(
            Some(0),
            true,
            3,
            || hits.borrow_mut().push("child"),
            |a| hits.borrow_mut().push(if a == 3 { "fallback" } else { "?" }),
        );
        assert_eq!(*hits.borrow(), vec!["child", "fallback"]);
    }

    #[test]
    fn scaled_direction_paths() {
        let r = scaled_direction(Some(Some([1.0, 0.0, 0.0])), [9.0; 3], [8.0; 3]);
        assert!((r[0] - 6.99904).abs() < 0.001);
        let r2 = scaled_direction(Some(None), [2.0, 0.0, 0.0], [8.0; 3]);
        assert!((r2[0] - 13.998).abs() < 0.01);
        assert_eq!(scaled_direction(None, [9.0; 3], [8.0; 3]), [8.0; 3]);
    }

    #[test]
    fn insert_and_predicate() {
        let got = RefCell::new(None);
        insert_unless_flagged(false, 5, 1, 2, 3, 4, || 77, |item| {
            *got.borrow_mut() = Some(item);
        });
        assert_eq!(got.borrow().unwrap().c, 77);
        insert_unless_flagged(true, 5, 1, 2, 3, 4, || panic!("no fetch"), |_| {
            panic!("no insert")
        });
        assert_eq!(predicate_slot(Some(2), |q| q == 2), 1);
        assert_eq!(predicate_slot(None, |_| true), 0);
    }
}
