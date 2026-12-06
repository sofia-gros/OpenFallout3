//! ワールドメモリユーティリティのタスク実行本体: 状態確認と
//! 値チェックを通過したタスクだけを、計測ストリームへ開始・
//! 終了のタイムスタンプを刻んでから実行する。
//!
//! 順序は固定である: (1) 対象 +8 の状態オブジェクトのテーブル
//! +0x18 の入口で状態を問い合わせ、局所へ保存する。状態が 0 で
//! なければそのまま返す。(2) 対象 +0x50 のタスクが無ければ 0 を
//! 返す。(3) グローバルなチェッカーのテーブル +0x60 の入口を、
//! 値バイトへのポインタとタスク +8 の値で呼ぶ。戻りポインタの
//! 指すバイトが 0 でなければ 0 を返す。(4) 計測ストリームへ
//! 開始名ポインタと時刻カウンタ下位 32 ビットを刻む (カーソルが
//! 終端未満のときだけ、1 記録 12 バイト)。(5) タスクのテーブル
//! +0x0c の入口を対象つきで実行する。(6) 終了名でもう一度刻む。
//! (7) 保存した状態 (この経路では 0) を返す。
//!
//! 状態問い合わせ・チェッカー・ストリーム取得・時刻カウンタ・
//! タスク実行はシーム (名前つきフック) として外に出し、刻印の
//! 書き込みと分岐順序は本体の中核計算としてここに置く。

/// 開始刻印に書く名前ポインタ。
pub const TASK_BEGIN_STAMP_NAME: usize = 0xe34ba0;
/// 終了刻印に書く名前ポインタ。
pub const TASK_END_STAMP_NAME: usize = 0xe32798;
/// 刻印 1 記録のバイト数 (名前 4 + 時刻 4 + 未使用 4)。
pub const STAMP_RECORD_SIZE: usize = 0xc;

/// タスク実行本体が使うシーム。
pub struct WorldMemoryUtilHooks {
    /// 状態オブジェクトのテーブル +0x18 入口: 状態値を返す。
    pub query_status: fn(*mut u8) -> i32,
    /// チェッカーのテーブル +0x60 入口: (チェッカー, 値バイト
    /// へのポインタ, タスク +8 の値) を受け、値バイトへの
    /// ポインタを返す。
    pub check_value: fn(*mut u8, *mut u8, u32) -> *mut u8,
    /// スレッド局所スロットから計測ストリームを取り出す。
    /// ストリームの +4 がカーソル、+0xc が終端 (どちらも
    /// ポインタ値)。
    pub current_stream: fn() -> *mut u8,
    /// 時刻カウンタ (下位 32 ビットだけが刻印に使われる)。
    pub timestamp_counter: fn() -> u64,
    /// タスクのテーブル +0x0c 入口: (タスク, 対象)。
    pub execute_task: fn(*mut u8, *mut u8),
}

/// 計測ストリームへ 1 記録刻む。カーソルが終端以上なら何もしない。
unsafe fn stamp_stream(stream: *mut u8, name: usize, hooks: &WorldMemoryUtilHooks) {
    let cursor = (stream.add(4) as *const usize).read_unaligned() as *mut u8;
    let end = (stream.add(0xc) as *const usize).read_unaligned() as *mut u8;
    if cursor < end {
        (cursor as *mut u32).write_unaligned(name as u32);
        let low = (hooks.timestamp_counter)() as u32;
        (cursor.add(4) as *mut u32).write_unaligned(low);
        let advanced = cursor.add(STAMP_RECORD_SIZE);
        (stream.add(4) as *mut usize).write_unaligned(advanced as usize);
    }
}

/// 状態確認と値チェックを通過したタスクを実行する本体。
/// `target` は対象オブジェクト、`checker` はグローバルな
/// チェッカーオブジェクト。戻り値は保存した状態値。
pub unsafe fn run_memory_checked_task(
    target: *mut u8,
    checker: *mut u8,
    hooks: &WorldMemoryUtilHooks,
) -> i32 {
    let status_object = (target.add(8) as *const usize).read_unaligned() as *mut u8;
    let status = (hooks.query_status)(status_object);
    if status != 0 {
        return status;
    }
    let task = (target.add(0x50) as *const usize).read_unaligned() as *mut u8;
    if task.is_null() {
        return 0;
    }
    let task_field = (task.add(8) as *const u32).read_unaligned();
    let mut value_byte: u8 = 0;
    let value_ptr = (hooks.check_value)(checker, &mut value_byte, task_field);
    if *value_ptr != 0 {
        return 0;
    }
    let stream = (hooks.current_stream)();
    stamp_stream(stream, TASK_BEGIN_STAMP_NAME, hooks);
    (hooks.execute_task)(task, target);
    let stream = (hooks.current_stream)();
    stamp_stream(stream, TASK_END_STAMP_NAME, hooks);
    status
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
        static STATUS: RefCell<i32> = const { RefCell::new(0) };
        static CHECK_BYTE: RefCell<u8> = const { RefCell::new(0) };
        static STREAM: RefCell<Vec<u8>> = RefCell::new(vec![0u8; 128]);
        static CLOCK: RefCell<u64> = const { RefCell::new(0) };
    }

    fn fake_query_status(_object: *mut u8) -> i32 {
        EVENTS.with(|e| e.borrow_mut().push("status"));
        STATUS.with(|s| *s.borrow())
    }

    fn fake_check_value(_checker: *mut u8, out: *mut u8, field: u32) -> *mut u8 {
        EVENTS.with(|e| e.borrow_mut().push("check"));
        assert_eq!(field, 0x11223344);
        unsafe { *out = CHECK_BYTE.with(|b| *b.borrow()) };
        out
    }

    fn fake_stream() -> *mut u8 {
        EVENTS.with(|e| e.borrow_mut().push("stream"));
        STREAM.with(|s| s.borrow_mut().as_mut_ptr())
    }

    fn fake_clock() -> u64 {
        CLOCK.with(|c| {
            let mut clock = c.borrow_mut();
            *clock += 0x1_0000_00aa;
            *clock
        })
    }

    fn fake_execute(_task: *mut u8, _target: *mut u8) {
        EVENTS.with(|e| e.borrow_mut().push("execute"));
    }

    fn hooks() -> WorldMemoryUtilHooks {
        WorldMemoryUtilHooks {
            query_status: fake_query_status,
            check_value: fake_check_value,
            current_stream: fake_stream,
            timestamp_counter: fake_clock,
            execute_task: fake_execute,
        }
    }

    /// 対象・タスク・ストリームの土台を作る。ストリームのカーソル
    /// は +16 の位置、終端は +16+24 (2 記録分) に置く。
    fn setup(status: i32, check_byte: u8, with_task: bool) -> (Vec<u8>, Vec<u8>) {
        EVENTS.with(|e| e.borrow_mut().clear());
        STATUS.with(|s| *s.borrow_mut() = status);
        CHECK_BYTE.with(|b| *b.borrow_mut() = check_byte);
        CLOCK.with(|c| *c.borrow_mut() = 0);
        let mut task = vec![0u8; 32];
        if with_task {
            task[8..12].copy_from_slice(&0x11223344u32.to_ne_bytes());
        }
        let mut target = vec![0u8; 0x58];
        target[8..16].copy_from_slice(&0x1000usize.to_ne_bytes());
        if with_task {
            let task_ptr = task.as_ptr() as usize;
            target[0x50..0x58].copy_from_slice(&task_ptr.to_ne_bytes());
        }
        STREAM.with(|s| {
            let mut stream = s.borrow_mut();
            stream.iter_mut().for_each(|x| *x = 0);
            let base = stream.as_mut_ptr() as usize;
            stream[4..12].copy_from_slice(&(base + 32).to_ne_bytes());
            stream[0xc..0x14].copy_from_slice(&(base + 32 + 24).to_ne_bytes());
        });
        (target, task)
    }

    fn events() -> Vec<&'static str> {
        EVENTS.with(|e| e.borrow().clone())
    }

    #[test]
    fn nonzero_status_returns_immediately() {
        let (mut target, _task) = setup(7, 0, true);
        let result = unsafe { run_memory_checked_task(target.as_mut_ptr(), std::ptr::null_mut(), &hooks()) };
        assert_eq!(result, 7);
        assert_eq!(events(), vec!["status"]);
    }

    #[test]
    fn missing_task_returns_zero() {
        let (mut target, _task) = setup(0, 0, false);
        let result = unsafe { run_memory_checked_task(target.as_mut_ptr(), std::ptr::null_mut(), &hooks()) };
        assert_eq!(result, 0);
        assert_eq!(events(), vec!["status"]);
    }

    #[test]
    fn nonzero_check_byte_returns_zero_without_stamps() {
        let (mut target, _task) = setup(0, 3, true);
        let result = unsafe { run_memory_checked_task(target.as_mut_ptr(), std::ptr::null_mut(), &hooks()) };
        assert_eq!(result, 0);
        assert_eq!(events(), vec!["status", "check"]);
    }

    #[test]
    fn full_path_stamps_executes_and_returns_zero() {
        let (mut target, _task) = setup(0, 0, true);
        let result = unsafe { run_memory_checked_task(target.as_mut_ptr(), std::ptr::null_mut(), &hooks()) };
        assert_eq!(result, 0);
        assert_eq!(events(), vec!["status", "check", "stream", "execute", "stream"]);
        STREAM.with(|s| {
            let stream = s.borrow();
            let base = stream.as_ptr() as usize;
            let cursor = usize::from_ne_bytes(stream[4..12].try_into().unwrap());
            assert_eq!(cursor, base + 32 + 24);
            let first_name = u32::from_ne_bytes(stream[32..36].try_into().unwrap());
            let first_time = u32::from_ne_bytes(stream[36..40].try_into().unwrap());
            let second_name = u32::from_ne_bytes(stream[44..48].try_into().unwrap());
            let second_time = u32::from_ne_bytes(stream[48..52].try_into().unwrap());
            assert_eq!(first_name, 0xe34ba0);
            assert_eq!(first_time, 0xaa);
            assert_eq!(second_name, 0xe32798);
            assert_eq!(second_time, 0x154);
        });
    }

    #[test]
    fn full_stream_skips_stamps_but_still_executes() {
        let (mut target, _task) = setup(0, 0, true);
        STREAM.with(|s| {
            let mut stream = s.borrow_mut();
            let base = stream.as_mut_ptr() as usize;
            // カーソル = 終端にして満杯にする。
            stream[4..12].copy_from_slice(&(base + 32 + 24).to_ne_bytes());
        });
        let result = unsafe { run_memory_checked_task(target.as_mut_ptr(), std::ptr::null_mut(), &hooks()) };
        assert_eq!(result, 0);
        assert_eq!(events(), vec!["status", "check", "stream", "execute", "stream"]);
        STREAM.with(|s| {
            let stream = s.borrow();
            assert!(stream[32..56].iter().all(|b| *b == 0));
        });
    }
}
