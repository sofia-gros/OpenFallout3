//! バッチ8: セル入場、プロセス選択、タイマー更新、ステップ実行など。

/// VA 00774e90: セルへの入場。セルがあり管理者の確認が立てば戻る。
/// 対象セル（無ければ代替）で入場し、参照ハンドラ、情報経由の通知、状態初期化と
/// 管理者呼び出し、2 つの仕上げ呼び出しを順に行う。
#[allow(clippy::too_many_arguments)]
pub fn enter_cell(
    cell: Option<usize>,
    fallback: usize,
    mut manager_check: impl FnMut(usize, i32) -> bool,
    mut manager_enter: impl FnMut(i32, usize),
    player_handler: Option<usize>,
    mut handler_call: impl FnMut(usize),
    source: Option<usize>,
    mut source_info: impl FnMut(usize) -> Option<Option<usize>>,
    mut notify_target: impl FnMut(usize, usize),
    mut init_state: impl FnMut(i32, i32),
    mut manager_call: impl FnMut(i32, i32),
    mut finish_a: impl FnMut(),
    mut finish_b: impl FnMut(),
) {
    let target;
    if let Some(c) = cell {
        if manager_check(c, 0) {
            return;
        }
        target = c;
    } else {
        target = fallback;
    }
    manager_enter(1, target);
    if let Some(h) = player_handler {
        handler_call(h);
    }
    if let Some(s) = source {
        if let Some(info_target) = source_info(s) {
            if let Some(t) = info_target {
                notify_target(t, s);
            }
        }
    }
    init_state(0, 1);
    manager_call(0, 1);
    finish_a();
    finish_b();
}

/// VA 00761550 のエントリ。
#[derive(Debug, PartialEq)]
pub struct TimedEntry {
    pub time: f32,
    pub value: i32,
    pub first: Option<usize>,
    pub second: Option<usize>,
    pub flag: bool,
}

/// VA 00761550: 時刻 0・値・フラグを持つエントリを作り、2 つの参照を設定してリストへ入れる。
/// 参照設定はスマートポインタ代入（旧参照の解放と新参照の取得）としてシームで表す。
pub fn push_timed_entry(
    value: i32,
    first: Option<usize>,
    second: Option<usize>,
    flag: bool,
    mut inc_ref: impl FnMut(usize),
    mut dec_ref: impl FnMut(usize),
    mut push_entry: impl FnMut(TimedEntry),
) {
    let mut entry = TimedEntry { time: 0.0, value: 0, first: None, second: None, flag: false };
    entry.time = 0.0;
    entry.flag = flag;
    entry.value = value;
    // 第 1 参照の設定（旧は無し）
    entry.first = first;
    if let Some(p) = first {
        inc_ref(p);
    }
    // 第 2 参照の代入（旧は無し）
    let old = entry.second;
    if old != second {
        if let Some(o) = old {
            dec_ref(o);
        }
        entry.second = second;
        if let Some(p) = second {
            inc_ref(p);
        }
    }
    push_entry(entry);
}

/// VA 00765110 のプロセス状態。
#[derive(Default)]
pub struct ProcessSelection {
    pub process: Option<i32>, // プロセスのレベル値
}

/// VA 00765110: プロセスの選択。レベル -1 なら現在のプロセスを通知して破棄する。
/// そうでなければプロセスを用意（無ければ低レベル生成）し、レベルが変わる場合のみ
/// レベル対応の遷移（0→第1, 1→第3, 2→第2, 3→第4 スロット）を呼ぶ。
pub fn select_process_level(
    state: &mut ProcessSelection,
    level: i32,
    mut notify_level: impl FnMut(i32),
    mut delete_process: impl FnMut(),
    mut create_process: impl FnMut() -> i32,
    mut transition: impl FnMut(i32) -> bool,
) -> bool {
    let mut result = false;
    if level == -1 {
        if let Some(current) = state.process {
            result = true;
            notify_level(current);
            delete_process();
            state.process = None;
        }
    } else {
        if state.process.is_none() {
            state.process = Some(create_process());
        }
        let current = state.process.unwrap_or(-1);
        if current != level {
            match level {
                0 | 1 | 2 | 3 => result = transition(level),
                _ => {}
            }
        }
    }
    result
}

/// VA 00761620 のタイマー。
#[derive(Clone)]
pub struct TimerEntry {
    pub elapsed: f32,
    pub arg: i32,
    pub first_handle: Option<i32>,
    pub second_handle: Option<i32>,
    pub flag: u8,
}

/// VA 00761620: タイマー列の更新。各タイマーについて失効判定（第 1 ハンドルが無い、
/// その値が 1 以下、または第 2 ハンドルの値が 1 以下）を行い、経過へ delta を加える。
/// 失効か上限超過なら、失効でない場合に限り 2 つの通知を行い、タイマーを破棄して取り除く。
/// 上限はモード 4 かどうかで 2 つの大域値から選ばれる。
pub fn update_timers(
    timers: &mut Vec<TimerEntry>,
    delta: f32,
    mode_is_four: bool,
    limit_when_four: f32,
    limit_otherwise: f32,
    mut notify_first: impl FnMut(Option<i32>, i32),
    mut notify_second: impl FnMut(i32, Option<i32>, Option<i32>, u8),
    mut destroy_timer: impl FnMut(usize),
) {
    let limit = if mode_is_four { limit_when_four } else { limit_otherwise };
    let mut i = 0;
    while i < timers.len() {
        let item = timers[i].clone();
        let mut expired = false;
        if item.first_handle.is_none()
            || item.first_handle.unwrap() <= 1
            || (item.second_handle.is_some() && item.second_handle.unwrap() <= 1)
        {
            expired = true;
        }
        let elapsed = item.elapsed + delta;
        timers[i].elapsed = elapsed;
        let mut removed = false;
        if expired || limit < elapsed {
            if !expired {
                notify_first(item.first_handle, 0);
                notify_second(item.arg, item.first_handle, item.second_handle, item.flag);
            }
            destroy_timer(i);
            timers.remove(i);
            removed = true;
        }
        if !removed {
            i += 1;
        }
    }
}

/// VA 00763890 の現在対象ビュー。
#[derive(Clone, Copy)]
pub struct CurrentView {
    pub flag_11: bool,
    pub flag_5: bool,
    pub blocked: bool,
    pub process_kind: Option<i32>,
}

/// VA 00763890: 対象プロセスのステップ実行。
/// 回数は (大域倍率 * 2.0) の切り捨て。対象のフラグと阻止状態を確認し、
/// 種別 2 のプロセスがあれば、相手の阻止で止まるまで相手と対象を交互に進め、
/// 変化があれば仕上げを呼ぶ。プロセスが種別 2 でなければ通知する。
/// 対象が不適格なら相手をリセットする。
#[allow(clippy::too_many_arguments)]
pub fn step_process_pair(
    count_scale: f32,
    target_present: bool,
    mut cast_current: impl FnMut() -> Option<CurrentView>,
    mut actor_blocked: impl FnMut(i32) -> bool,
    mut actor_step: impl FnMut(),
    mut actor_reset: impl FnMut(i32),
    mut actor_other: impl FnMut(i32),
    mut current_step: impl FnMut(),
    mut current_finish: impl FnMut(),
    mut notify: impl FnMut(i32, i32, i32),
) {
    let mut count = (count_scale * 2.0) as i32;
    let mut current = cast_current();
    let mut changed = false;
    let eligible = target_present
        && current.is_some()
        && !current.unwrap().flag_11
        && !current.unwrap().flag_5
        && !current.unwrap().blocked;
    if eligible {
        let cur = current.unwrap();
        if cur.process_kind.is_some() && cur.process_kind == Some(2) {
            if count != 0 {
                loop {
                    if actor_blocked(0) {
                        break;
                    }
                    actor_step();
                    current = cast_current();
                    if let Some(c) = current {
                        if !c.blocked && c.process_kind == Some(2) {
                            current_step();
                            changed = true;
                        }
                    }
                    count -= 1;
                    if count == 0 {
                        break;
                    }
                }
                if changed && current.is_some() {
                    current_finish();
                }
            }
        } else {
            notify(1, 0x101, 0);
        }
    } else {
        actor_reset(0);
        actor_other(0);
    }
}

/// VA 0076b140 の読み込み先状態（種別付き時刻ノード版）。
#[derive(Default)]
pub struct TimedLoadState {
    pub current_item: Option<(u8, f32)>,
    pub pushed_front: Vec<(u8, f32)>,
}

/// VA 0076b140: 文脈から件数を読み、その数だけ (種別 1 バイト, 時刻 4 バイト) を読む。
/// 種別情報の第 1 フラグが立てば種別付き追加、そうでなければ現在要素を鎖へ押し退けて
/// 新要素を現在要素にする。件数が 0 なら何もしない。
pub fn load_timed_entries(
    state: &mut TimedLoadState,
    mut read_count: impl FnMut() -> u32,
    mut read_entry: impl FnMut() -> (u8, f32),
    mut lookup_info_flags: impl FnMut(u8) -> Option<u32>,
    mut add_typed: impl FnMut(u8, (u8, f32)),
) {
    let n = read_count();
    if n == 0 {
        return;
    }
    let mut count = n;
    loop {
        let entry = read_entry();
        let val = entry.0;
        let info = lookup_info_flags(val);
        if matches!(info, Some(flags) if flags & 1 != 0) {
            add_typed(val, entry);
        } else {
            if let Some(old) = state.current_item.take() {
                state.pushed_front.insert(0, old);
            }
            state.current_item = Some(entry);
        }
        count -= 1;
        if count == 0 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn enter_cell_early_return() {
        let log = RefCell::new(Vec::new());
        enter_cell(Some(5), 9,
            |_, _| true,
            |_, _| log.borrow_mut().push(1),
            None, |_| {}, None, |_| None, |_, _| {}, |_, _| {}, |_, _| {}, || {}, || {});
        assert!(log.borrow().is_empty());
        enter_cell(None, 9,
            |_, _| false,
            |f, t| log.borrow_mut().push(f + t as i32),
            None, |_| {}, None, |_| None, |_, _| {}, |_, _| {}, |_, _| {}, || {}, || {});
        assert_eq!(*log.borrow(), vec![10]);
    }

    #[test]
    fn timed_entry_refs() {
        let log = RefCell::new(Vec::new());
        push_timed_entry(3, Some(10), Some(20), true,
            |p| log.borrow_mut().push(('i', p)),
            |p| log.borrow_mut().push(('d', p)),
            |e| log.borrow_mut().push(('p', e.value as usize)));
        assert_eq!(*log.borrow(), vec![('i', 10), ('i', 20), ('p', 3)]);
    }

    #[test]
    fn process_selection() {
        let mut st = ProcessSelection::default();
        let r = select_process_level(&mut st, 2, |_| {}, || {}, || 0, |lv| lv == 2);
        assert!(r);
        let r2 = select_process_level(&mut st, -1, |_| {}, || {}, || 0, |_| false);
        assert!(r2);
        assert!(st.process.is_none());
    }

    #[test]
    fn timers_expire() {
        let mut timers = vec![
            TimerEntry { elapsed: 0.0, arg: 1, first_handle: Some(5), second_handle: None, flag: 0 },
            TimerEntry { elapsed: 100.0, arg: 2, first_handle: Some(5), second_handle: None, flag: 0 },
        ];
        let log = RefCell::new(Vec::new());
        update_timers(&mut timers, 1.0, false, 10.0, 50.0,
            |h, f| log.borrow_mut().push(('a', h.unwrap_or(-1), f)),
            |a, _, _, _| log.borrow_mut().push(('b', a, 0)),
            |i| log.borrow_mut().push(('d', i as i32, 0)));
        // 2 番目は上限超過で通知後に破棄、1 番目は残る
        assert_eq!(timers.len(), 1);
        assert_eq!(timers[0].arg, 1);
        assert_eq!(*log.borrow(), vec![('a', 5, 0), ('b', 2, 0), ('d', 1, 0)]);
    }

    #[test]
    fn step_pair_loops() {
        let steps = RefCell::new(0);
        step_process_pair(2.0, true,
            || Some(CurrentView { flag_11: false, flag_5: false, blocked: false, process_kind: Some(2) }),
            |_| false,
            || *steps.borrow_mut() += 1,
            |_| {}, |_| {},
            || *steps.borrow_mut() += 10,
            || *steps.borrow_mut() += 100,
            |_, _, _| {});
        assert_eq!(*steps.borrow(), 4 + 40 + 100);
    }

    #[test]
    fn timed_load() {
        let mut st = TimedLoadState::default();
        let data = RefCell::new(vec![(1u8, 1.0f32), (2, 2.0)]);
        load_timed_entries(&mut st, || 2, || data.borrow_mut().remove(0), |_| Some(0), |_, _| {});
        assert_eq!(st.current_item, Some((2, 2.0)));
        assert_eq!(st.pushed_front, vec![(1, 1.0)]);
    }
}
