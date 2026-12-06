//! リスナ所有者から登録リスナ群へイベントを配送する処理。
//!
//! リスナ列のコピーを取り、末尾から先頭へ逆順に辿る。空きスロットは
//! 読み飛ばし、各配送の前後に計時書き込み（シーム）を挟む。走査後に
//! 元のリスナ列を解放処理（シーム）へ渡す。

/// 配送イベント。観測元への参照を持つ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListenerEvent {
    /// 観測元（所有者）の番号。
    pub observed_source: usize,
}

/// リスナ所有者。リスナ番号の列（空きは None）を持つ。
#[derive(Clone, Debug, Default)]
pub struct ListenerOwner {
    /// 登録リスナ列。
    pub listeners: Vec<Option<usize>>,
}

/// 計時書き込みのシーム。開始・終了の 2 回が 1 配送を挟む。
pub trait ListenerProfiler {
    /// 配送開始の計時書き込み。
    fn write_begin(&mut self);
    /// 配送終了の計時書き込み。
    fn write_end(&mut self);
}

/// イベントを所有者の全リスナへ逆順に配送する。
///
/// 手順: イベントの観測元へ所有者番号を設定し、リスナ列の複製を
/// 末尾から辿る。空きでない要素ごとに、計時開始 → コールバック →
/// 計時終了の順で処理する。最後に元のリスナ列を解放シームへ渡す。
pub fn dispatch_listener_event(
    owner_id: usize,
    owner: &ListenerOwner,
    event: &mut ListenerEvent,
    profiler: &mut dyn ListenerProfiler,
    mut callback: impl FnMut(usize, &ListenerEvent),
    mut release_listeners: impl FnMut(&[Option<usize>]),
) {
    let snapshot = owner.listeners.clone();
    event.observed_source = owner_id;
    let mut i = snapshot.len() as i64 - 1;
    while i >= 0 {
        if let Some(listener) = snapshot[i as usize] {
            profiler.write_begin();
            callback(listener, event);
            profiler.write_end();
        }
        i -= 1;
    }
    release_listeners(&owner.listeners);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct CountProfiler {
        begins: usize,
        ends: usize,
    }
    impl ListenerProfiler for CountProfiler {
        fn write_begin(&mut self) {
            self.begins += 1;
        }
        fn write_end(&mut self) {
            self.ends += 1;
        }
    }

    #[test]
    fn dispatches_in_reverse_skipping_empty_slots() {
        let owner = ListenerOwner {
            listeners: vec![Some(10), None, Some(30)],
        };
        let mut event = ListenerEvent { observed_source: 0 };
        let mut profiler = CountProfiler::default();
        let mut seen = Vec::new();
        let mut released = false;
        dispatch_listener_event(
            7,
            &owner,
            &mut event,
            &mut profiler,
            |id, ev| seen.push((id, ev.observed_source)),
            |_| released = true,
        );
        assert_eq!(seen, vec![(30, 7), (10, 7)]);
        assert_eq!((profiler.begins, profiler.ends), (2, 2));
        assert!(released);
    }
}
