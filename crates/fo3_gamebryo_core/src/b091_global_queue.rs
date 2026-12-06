//! グローバル単一オブジェクトと引数処理系の下書き。

/// キュー状態のモデル（ledger-G345:228–231 のグローバル対象）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QueueState {
    /// 破棄済みか（delete 後に 0 化されるポインタのモデル）。
    pub alive: bool,
    /// フラグフィールド（0x1b0 相当）。
    pub flag_1b0: i32,
    /// 処理対象フィールド（0x19c 相当のアドレスモデル）。
    pub field_19c: usize,
    /// 集合 0 の件数。
    pub count_r0: usize,
    /// 集合 1 の件数。
    pub count_r1: usize,
    /// probe(2) の結果。
    pub probe2: i32,
    /// probe(3) の結果。
    pub probe3: i32,
}

/// グローバル破棄（ledger-G345:228）: 存在すれば仮想呼び出しシーム、
/// 再確認して delete シーム、ポインタを 0 にする。
pub fn destroy_global_queue(
    state: &mut Option<QueueState>,
    mut call_v39: impl FnMut(&mut QueueState),
    mut delete_obj: impl FnMut(&mut QueueState),
) {
    if let Some(s) = state.as_mut() {
        call_v39(s);
    }
    if state.is_some() {
        let mut s = state.take().unwrap();
        delete_obj(&mut s);
    }
}

/// グローバル有効化（ledger-G345:229）: 存在すればフラグへ 1 を書き、
/// セッション終了シームを -1 で呼ぶ。
pub fn enable_global_queue(
    state: &mut Option<QueueState>,
    flag_slot: &mut i32,
    mut end_session: impl FnMut(i32),
) {
    if state.is_some() {
        *flag_slot = 1;
        end_session(-1);
    }
}

/// キュー排出（ledger-G345:231）: 存在しなければ何もしない。
/// どちらかの集合が空でなく probe が非 0 なら処理シーム、
/// そうでなければ終了シームを呼び、最後にフラグを 0 にする。
pub fn drain_global_queue(
    state: &mut Option<QueueState>,
    mut process: impl FnMut(&mut QueueState, i32, usize, i32, i32),
    mut finish: impl FnMut(),
) {
    let s = match state.as_mut() {
        None => return,
        Some(s) => s,
    };
    if s.count_r0 != 0 || s.count_r1 != 0 || s.probe2 != 0 || s.probe3 != 0 {
        let target = s.field_19c;
        process(s, 1, target, 0, 0);
    } else {
        finish();
    }
    if let Some(s) = state.as_mut() {
        s.flag_1b0 = 0;
    }
}

/// ペア配列の破棄（ledger-G345:301）:
/// 2 つの配列を順に、末尾から先頭へ走査して空トークンでない値を解放シームへ
/// 渡し、配列自体を解放シームへ渡し、対応するグローバルを 0 にする。
/// 配列先頭の -1 位置にある件数が走査回数を決める。
pub fn destroy_pair_arrays(
    first: &mut Option<Vec<usize>>,
    second: &mut Option<Vec<usize>>,
    empty_token: usize,
    mut free_value: impl FnMut(usize),
    mut free_array: impl FnMut(),
) {
    if let Some(arr) = first.take() {
        for value in arr.iter().rev() {
            if *value != empty_token {
                free_value(*value);
            }
        }
        free_array();
    }
    if let Some(arr) = second.take() {
        for value in arr.iter().rev() {
            if *value != empty_token {
                free_value(*value);
            }
        }
        free_array();
    }
}

/// 引数とオブジェクトの処理（ledger-G345:302）:
/// どちらかが null なら 0。子の 2 フィールドを条件付きで読み、
/// 仮想呼び出しシーム (x, 0x20, 8) の結果と他フィールドを最終シームへ渡す。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProcessArg {
    /// フィールド 08。
    pub field_08: i32,
    /// フィールド 0c。
    pub field_0c: i32,
    /// 子オブジェクト（(フィールド 0c, フィールド 10) の組）。
    pub child: Option<(i32, i32)>,
}

/// 引数処理本体。`call_v37` と `finish` が名前つきシーム。
pub fn process_arg_with_obj(
    arg: Option<&ProcessArg>,
    obj_present: bool,
    mut call_v37: impl FnMut(i32, i32, i32) -> i32,
    mut finish: impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    let a = match (arg, obj_present) {
        (Some(a), true) => a,
        _ => return 0,
    };
    let x = a.child.map(|c| c.0).unwrap_or(0);
    let r = call_v37(x, 0x20, 8);
    let y = a.child.map(|c| c.1).unwrap_or(0);
    let w = a.field_0c;
    let u = a.field_08;
    finish(u, w, r, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> QueueState {
        QueueState { alive: true, flag_1b0: 9, field_19c: 77, count_r0: 0, count_r1: 0, probe2: 0, probe3: 0 }
    }

    #[test]
    fn drain_branches() {
        let mut s = Some(state());
        let mut processed = false;
        drain_global_queue(&mut s, |_, _, _, _, _| processed = true, || {});
        assert!(!processed);
        assert_eq!(s.unwrap().flag_1b0, 0);
        let mut s = Some(QueueState { count_r1: 3, ..state() });
        drain_global_queue(&mut s, |_, a, t, _, _| {
            assert_eq!((a, t), (1, 77));
            processed = true;
        }, || {});
        assert!(processed);
        let mut none: Option<QueueState> = None;
        drain_global_queue(&mut none, |_, _, _, _, _| panic!(), || panic!());
    }

    #[test]
    fn destroy_and_enable() {
        let mut s = Some(state());
        let calls = std::cell::RefCell::new(Vec::new());
        destroy_global_queue(&mut s, |_| calls.borrow_mut().push(1), |_| calls.borrow_mut().push(2));
        assert_eq!(*calls.borrow(), vec![1, 2]);
        assert!(s.is_none());
        let mut flag = 0;
        let mut arg = 0;
        let mut s2 = Some(state());
        enable_global_queue(&mut s2, &mut flag, |v| arg = v);
        assert_eq!((flag, arg), (1, -1));
    }

    #[test]
    fn destroy_arrays_reverse_order() {
        let mut freed = Vec::new();
        let mut arrays = 0;
        let mut first = Some(vec![10usize, 99, 30]);
        let mut second: Option<Vec<usize>> = None;
        destroy_pair_arrays(&mut first, &mut second, 99, |v| freed.push(v), || arrays += 1);
        assert_eq!(freed, vec![30, 10]);
        assert_eq!(arrays, 1);
        assert!(first.is_none());
    }

    #[test]
    fn process_arg_cases() {
        assert_eq!(process_arg_with_obj(None, true, |_, _, _| 5, |_, _, _, _| 6), 0);
        let a = ProcessArg { field_08: 1, field_0c: 2, child: Some((3, 4)) };
        let r = process_arg_with_obj(Some(&a), true, |x, m, n| {
            assert_eq!((x, m, n), (3, 0x20, 8));
            50
        }, |u, w, r, y| u + w + r + y);
        assert_eq!(r, 57);
        let b = ProcessArg { field_08: 1, field_0c: 2, child: None };
        let r2 = process_arg_with_obj(Some(&b), true, |x, _, _| x, |u, w, r, y| u + w + r + y);
        assert_eq!(r2, 3);
    }
}
