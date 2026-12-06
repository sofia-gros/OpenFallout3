//! 保留キューのフラッシュ群（物理アクティベーションキュー）。
//! 各関数は台帳トレースの上限・順序・解放順を保ち、外部呼び出しは seam クロージャで受ける。

/// 汎用アイテム（参照カウントと管理フラグを持つ）。
#[derive(Clone, Copy, Debug, Default)]
pub struct QItem {
    pub present: bool,
    pub managed: bool,
    pub refs: i32,
    pub kind: i32,
    pub has_data: bool,
}

/// VA 008d48d0: 上限 200。owner なしで両リンクが active（または不在）の要素を consumer へ送り、
/// managed で参照が 0 になった要素を破棄し、配列を零化して count=0。
/// blocked (unk38) なら何もしない。戻り値: consumer へ送った数。
pub struct Flush48d0Item {
    pub present: bool,
    pub has_owner: bool,
    pub first: Option<bool>,
    pub second: Option<bool>,
    pub managed: bool,
    pub refs: i32,
    pub destroyed: bool,
}
pub fn f_008d48d0(count: &mut usize, blocked: bool, items: &mut [Flush48d0Item], consume: &mut dyn FnMut(usize)) -> usize {
    let mut sent = 0;
    if *count > 0 && !blocked {
        if *count >= 200 {
            *count = 200;
        }
        let n = *count;
        for i in 0..n {
            if items[i].present {
                let ok_first = items[i].first.map(|a| a).unwrap_or(true);
                let ok_second = items[i].second.map(|a| a).unwrap_or(true);
                if !items[i].has_owner && ok_first && ok_second {
                    consume(i);
                    sent += 1;
                }
            }
            if items[i].present && items[i].managed {
                items[i].refs -= 1;
                if items[i].refs == 0 {
                    items[i].destroyed = true;
                }
            }
        }
        for it in items.iter_mut().take(n) {
            it.present = false;
        }
        *count = 0;
    }
    sent
}

/// VA 008d49b0: 上限 3000。親へ一括引き渡しし、sub フラグ 0x20 を落とし、各要素を解放、配列零化。
pub fn f_008d49b0(count: &mut i32, has_parent: bool, sub_flags: &mut [Option<&mut u32>], handoff: &mut dyn FnMut(i32), release: &mut dyn FnMut(usize)) -> bool {
    if *count <= 0 {
        return false;
    }
    if *count >= 3000 {
        *count = 3000;
    }
    if !has_parent {
        return false;
    }
    handoff(*count);
    let n = *count as usize;
    for i in 0..n {
        if let Some(f) = sub_flags.get_mut(i).and_then(|o| o.as_deref_mut()) {
            *f &= !0x20;
        }
        release(i);
    }
    *count = 0;
    true
}

/// VA 008d4a40: 上限 3000、末尾ウィンドウ (window_size との小さい方) を引き渡し、
/// owner フラグのビット 32 を落として解放。count は開始位置になる。
pub fn f_008d4a40(count: &mut usize, window_size: usize, has_sink: bool, owner_flags: &mut [Option<&mut u32>], handoff: &mut dyn FnMut(usize, usize), release: &mut dyn FnMut(usize)) -> bool {
    if *count == 0 {
        return false;
    }
    if *count >= 3000 {
        *count = 3000;
    }
    let mut n = window_size;
    if *count < n {
        n = *count;
    }
    let start = *count - n;
    if !has_sink {
        return false;
    }
    handoff(start, n);
    for i in start..*count {
        if let Some(f) = owner_flags.get_mut(i).and_then(|o| o.as_deref_mut()) {
            *f &= !32;
        }
        release(i);
    }
    *count = start;
    true
}

/// VA 008d4ad0: 上限 200。handler へ一括引き渡し、flags の 0x20 を落として解放、配列零化。
pub fn f_008d4ad0(count: &mut usize, has_handler: bool, item_flags: &mut [Option<&mut u32>], handoff: &mut dyn FnMut(usize), release: &mut dyn FnMut(usize)) -> bool {
    if *count == 0 {
        return false;
    }
    if *count >= 200 {
        *count = 200;
    }
    if !has_handler {
        return false;
    }
    let n = *count;
    handoff(n);
    for i in 0..n {
        if let Some(f) = item_flags.get_mut(i).and_then(|o| o.as_deref_mut()) {
            *f &= !0x20;
        }
        release(i);
    }
    *count = 0;
    true
}

/// VA 008d4b60: 上限 100。data を持つ要素を context へ送り、managed の参照 0 で削除、配列零化。
pub fn f_008d4b60(count: &mut usize, has_context: bool, items: &mut [QItem], forward: &mut dyn FnMut(usize)) -> bool {
    if *count == 0 {
        return false;
    }
    if *count >= 100 {
        *count = 100;
    }
    if !has_context {
        return false;
    }
    let n = *count;
    let mut deleted = vec![false; n];
    for i in 0..n {
        if items[i].present && items[i].has_data {
            forward(i);
        }
        if items[i].present && items[i].managed {
            items[i].refs -= 1;
            if items[i].refs == 0 {
                deleted[i] = true;
            }
        }
    }
    for i in 0..n {
        if deleted[i] {
            items[i].present = false;
        }
    }
    *count = 0;
    true
}

/// VA 008d4c10: 上限 200。m8 を持つ要素を target へ通知し、各要素の参照を解放、配列零化。
pub fn f_008d4c10(count: &mut usize, has_target: bool, has_m8: &[bool], notify: &mut dyn FnMut(usize), release: &mut dyn FnMut(usize)) -> bool {
    if *count == 0 {
        return false;
    }
    if *count >= 200 {
        *count = 200;
    }
    if !has_target {
        return false;
    }
    let n = *count;
    for i in 0..n {
        if has_m8.get(i).copied().unwrap_or(false) {
            notify(i);
        }
        release(i);
    }
    *count = 0;
    true
}

/// VA 008d4cc0: 親グループ→配列 b→配列 a の順に refresh を伝える。
/// 戻り値: 呼び出し順序の記録用ラベル列。
pub fn f_008d4cc0(self_present: bool, group_items: usize, b_count: usize, a_count: usize, refresh_item: &mut dyn FnMut(&str, usize)) {
    let _parent = self_present;
    for i in 0..group_items {
        refresh_item("group", i);
    }
    for i in 0..b_count {
        refresh_item("b", i);
    }
    for i in 0..a_count {
        refresh_item("a", i);
    }
}

/// VA 008d6290: 上限 100 (0x64)。world を持たない要素について、
/// その world 一覧が全て現在の world と一致するときだけ world へ追加し、
/// フラグ付き要素は参照 0 で解放、配列零化。
pub struct Flush6290Item {
    pub present: bool,
    pub has_world: bool,
    pub worlds: Vec<u32>,
    pub flagged: bool,
    pub refs: i32,
    pub released: bool,
}
pub fn f_008d6290(count: &mut i32, has_world: bool, world_id: u32, items: &mut [Flush6290Item], add: &mut dyn FnMut(usize)) -> bool {
    if *count <= 0 {
        return false;
    }
    if *count >= 0x64 {
        *count = 0x64;
    }
    if !has_world {
        return false;
    }
    let n = *count as usize;
    for i in 0..n {
        if items[i].present && !items[i].has_world {
            let mut same = true;
            for w in &items[i].worlds {
                if !same {
                    break;
                }
                same = *w == world_id;
            }
            if same {
                add(i);
            }
        }
        if items[i].present && items[i].flagged {
            items[i].refs -= 1;
            if items[i].refs == 0 {
                items[i].released = true;
            }
        }
    }
    *count = 0;
    true
}

/// VA 008d60a0 の中核判定: phantom フラグ (m_14 & 0x30) が立っていれば拒否。
pub fn phantom_gate(flags: u32) -> bool {
    flags & 0x30 == 0
}

/// VA 008d60a0: エンティティ追加。文脈と entity があれば true。
/// deferred > 0 ならフラグ 0x20 を立ててキューへ（200 で 4 キューをフラッシュ）、
/// そうでなければ文脈へ即時追加する seam を呼ぶ。
#[derive(Default)]
pub struct AddEntityState {
    pub deferred: i32,
    pub phantom_count: usize,
    pub queued: Vec<usize>,
    pub flush_calls: u32,
    pub immediate_adds: u32,
}
pub fn f_008d60a0(st: &mut AddEntityState, has_ctx: bool, has_entity: bool, phantom_flags: Option<u32>, entity_id: usize) -> bool {
    let mut result = false;
    if has_ctx && has_entity {
        result = true;
        if st.deferred > 0 {
            match phantom_flags {
                None => return result,
                Some(f) if f & 0x30 != 0 => return result,
                _ => {}
            }
            if st.phantom_count >= 200 {
                st.flush_calls += 1;
            }
            st.queued.push(entity_id);
            st.phantom_count += 1;
        } else {
            match phantom_flags {
                None => return result,
                Some(f) if f & 0x30 != 0 => return result,
                _ => {}
            }
            st.immediate_adds += 1;
        }
    }
    result
}

/// VA 008d6140: キュー挿入。マネージャがあれば true。
/// count > 0 なら (size >= 200 で 4 キュー flush) kind 非零のときだけ参照を増やして格納、
/// count == 0 ならマネージャへ直接引き渡す。
#[derive(Default)]
pub struct InsertState {
    pub count: i32,
    pub size: usize,
    pub stored: Vec<usize>,
    pub flush_calls: u32,
    pub direct_handoffs: u32,
}
pub fn f_008d6140(st: &mut InsertState, has_mgr: bool, item: Option<&mut QItem>, item_id: usize) -> bool {
    let mut result = false;
    if has_mgr {
        if let Some(it) = item {
            result = true;
            if st.count > 0 {
                if st.size >= 200 {
                    st.flush_calls += 1;
                }
                if it.kind != 0 {
                    it.refs += 1;
                }
                st.stored.push(item_id);
                st.size += 1;
            } else {
                st.direct_handoffs += 1;
            }
        }
    }
    result
}

/// VA 008d8f60: ワールドへのアクション追加。ref オブジェクトをマップへ取り込み、
/// deferred なら 100 上限 flush 付きでキューへ、そうでなければ文脈で即時実行。
#[derive(Default)]
pub struct ActionAddState {
    pub deferred: i32,
    pub count48: usize,
    pub queued: Vec<usize>,
    pub flush_calls: u32,
    pub immediate: u32,
    pub ref_captured: bool,
}
pub fn f_008d8f60(st: &mut ActionAddState, has_ctx: bool, has_action: bool, has_ref_obj: bool, action_id: usize) -> bool {
    let mut result = false;
    if has_ctx && has_action {
        if has_ref_obj {
            st.ref_captured = true;
        }
        result = true;
        if st.deferred > 0 {
            if st.count48 >= 100 {
                st.flush_calls += 1;
            }
            st.queued.push(action_id);
            st.count48 += 1;
        } else {
            st.immediate += 1;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flush48d0_cap_and_destroy() {
        let mut items: Vec<Flush48d0Item> = (0..3)
            .map(|_| Flush48d0Item { present: true, has_owner: false, first: None, second: Some(true), managed: true, refs: 1, destroyed: false })
            .collect();
        let mut count = 3;
        let mut sent = vec![];
        let n = f_008d48d0(&mut count, false, &mut items, &mut |i| sent.push(i));
        assert_eq!(n, 3);
        assert_eq!(count, 0);
        assert!(items.iter().all(|i| i.destroyed));
        // blocked のときは何もしない
        let mut items2: Vec<Flush48d0Item> = vec![Flush48d0Item { present: true, has_owner: false, first: None, second: None, managed: false, refs: 0, destroyed: false }];
        let mut c2 = 1;
        assert_eq!(f_008d48d0(&mut c2, true, &mut items2, &mut |_| {}), 0);
        assert_eq!(c2, 1);
    }
    #[test]
    fn flush49b0_flags() {
        let mut f0: u32 = 0xff;
        let mut f1: u32 = 0x20;
        let mut flags: Vec<Option<&mut u32>> = vec![Some(&mut f0), Some(&mut f1)];
        let mut count = 2;
        let mut handed = 0;
        let ok = f_008d49b0(&mut count, true, &mut flags, &mut |n| handed = n, &mut |_| {});
        assert!(ok);
        assert_eq!(handed, 2);
        assert_eq!(count, 0);
        drop(flags);
        assert_eq!(f0, 0xdf);
        assert_eq!(f1, 0);
    }
    #[test]
    fn flush4a40_window() {
        let mut count = 10;
        let mut got = (0, 0);
        let mut rel = vec![];
        let mut noflags: Vec<Option<&mut u32>> = vec![];
        let ok = f_008d4a40(&mut count, 3, true, &mut noflags, &mut |s, n| got = (s, n), &mut |i| rel.push(i));
        assert!(ok);
        assert_eq!(got, (7, 3));
        assert_eq!(rel, vec![7, 8, 9]);
        assert_eq!(count, 7);
    }
    #[test]
    fn insert_and_action() {
        let mut st = InsertState::default();
        let mut it = QItem { present: true, kind: 1, refs: 0, ..Default::default() };
        assert!(f_008d6140(&mut st, true, Some(&mut it), 7));
        assert_eq!(st.direct_handoffs, 1);
        st.count = 1;
        assert!(f_008d6140(&mut st, true, Some(&mut it), 8));
        assert_eq!(it.refs, 1);
        assert_eq!(st.stored, vec![8]);
        let mut ast = ActionAddState::default();
        assert!(f_008d8f60(&mut ast, true, true, true, 3));
        assert_eq!(ast.immediate, 1);
        assert!(ast.ref_captured);
        ast.deferred = 1;
        assert!(f_008d8f60(&mut ast, true, true, false, 4));
        assert_eq!(ast.queued, vec![4]);
    }
    #[test]
    fn entity_add_gate() {
        let mut st = AddEntityState::default();
        assert!(!f_008d60a0(&mut st, false, true, Some(0), 1));
        assert!(f_008d60a0(&mut st, true, true, Some(0x10), 1));
        assert_eq!(st.immediate_adds, 0);
        assert!(f_008d60a0(&mut st, true, true, Some(0), 2));
        assert_eq!(st.immediate_adds, 1);
        st.deferred = 1;
        assert!(f_008d60a0(&mut st, true, true, Some(0), 3));
        assert_eq!(st.queued, vec![3]);
    }
}
