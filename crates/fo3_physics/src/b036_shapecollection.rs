//! 形状コレクションエージェントの下書き: 子形状への一括ディスパッチ、
//! 逆順処理、最近接点・侵入・接点処理のキー走査とエージェント管理。

/// プロファイラ区間の開始/終了マーカー名。
pub const PROFILE_BEGIN: &str = "TtShapeCollection";
/// プロファイラ区間の終了マーカー名。
pub const PROFILE_END: &str = "Et";

/// 子エントリ一括通知の中核: 配列の奇数位置（i*2+1）にある対象へ
/// 仮想スロット7（シーム）で引数を渡し、最後に自分へスロット0で 1 を渡す。
/// 戻り値は通知した件数。
pub fn notify_collection_entries(
    entries: &[u64],
    count: usize,
    arg: i32,
    mut call_entry: impl FnMut(u64, i32),
    mut call_self: impl FnMut(i32),
) -> usize {
    let mut n = 0;
    for i in 0..count {
        if let Some(&obj) = entries.get(i * 2 + 1) {
            call_entry(obj, arg);
            n += 1;
        }
    }
    call_self(1);
    n
}

/// do-while 型の一括呼び出し: 件数が正の場合のみ、順に全件へ呼ぶ（シーム）。
pub fn call_all_items(count: usize, mut call: impl FnMut(usize)) -> usize {
    let mut i = 0;
    if count > 0 {
        loop {
            call(i);
            i += 1;
            if i >= count {
                break;
            }
        }
    }
    i
}

/// 逆順処理の中核: 末尾から先頭へ、各エントリについて子形状の解決（シーム）と
/// 結果の受け渡し（シーム）を対で行う。戻り値は処理件数。
pub fn process_entries_reverse(
    count: usize,
    mut resolve: impl FnMut(usize) -> u64,
    mut handle: impl FnMut(usize, u64),
) -> usize {
    let mut done = 0;
    let mut i = count as i32 - 1;
    while i >= 0 {
        let shape = resolve(i as usize);
        handle(i as usize, shape);
        done += 1;
        i -= 1;
    }
    done
}

/// 前方処理の中核（接点系）: 先頭から順に、キーで子形状を引き（シーム）、
/// 新しい対象へ差し替えて処理（シーム）し、コレクタのヒット距離が
/// 0 でなければ即座に止める。戻り値は処理件数。
pub fn process_entries_forward(
    keys: &[u32],
    mut process: impl FnMut(u32) -> f32,
) -> usize {
    let mut done = 0;
    for &key in keys {
        let hit_distance = process(key);
        done += 1;
        if hit_distance != 0.0 {
            break;
        }
    }
    done
}

/// キー走査の共通中核（最近接点/侵入系）: キーを辿り（呼び出し側が列挙）、
/// フィルタ（シーム）が有効なキーだけディスパッチ（シーム）し、
/// 早期終了フラグ（シーム）が立ったら止める。戻り値はディスパッチ件数。
pub fn walk_keys_filtered(
    keys: &[u32],
    mut enabled: impl FnMut(u32) -> bool,
    mut dispatch: impl FnMut(u32),
    mut early_out: impl FnMut() -> bool,
) -> usize {
    let mut done = 0;
    for &key in keys {
        if enabled(key) {
            dispatch(key);
            done += 1;
            if early_out() {
                break;
            }
        }
    }
    done
}

/// エージェント管理の1キー分の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentAction {
    /// 新規エージェントを割り当てた
    AllocateNew,
    /// 既存エージェントで接点処理した
    ProcessExisting,
    /// 無効化された既存エージェントを掃除して除去した
    CleanupAndRemove,
    /// 何もしなかった
    None,
}

/// エージェント管理の中核: キーごとに既存位置を探し、有効なら
/// （無ければ割り当て、有れば接点処理）、無効で既存があれば
/// 掃除して除去する。
pub fn manage_agent_for_key(
    existing_index: Option<usize>,
    collision_enabled: bool,
) -> AgentAction {
    match (existing_index, collision_enabled) {
        (None, true) => AgentAction::AllocateNew,
        (Some(_), true) => AgentAction::ProcessExisting,
        (Some(_), false) => AgentAction::CleanupAndRemove,
        (None, false) => AgentAction::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notify_odd_slots_then_self() {
        let entries = [10, 11, 20, 21, 30, 31];
        let mut got = Vec::new();
        let mut self_arg = 0;
        let n = notify_collection_entries(&entries, 3, 7, |o, a| got.push((o, a)), |a| self_arg = a);
        assert_eq!(n, 3);
        assert_eq!(got, [(11, 7), (21, 7), (31, 7)]);
        assert_eq!(self_arg, 1);
    }

    #[test]
    fn call_all_and_reverse() {
        let mut order = Vec::new();
        assert_eq!(call_all_items(3, |i| order.push(i)), 3);
        assert_eq!(order, [0, 1, 2]);
        assert_eq!(call_all_items(0, |_| panic!("呼ばれない")), 0);
        let mut rev = Vec::new();
        let n = process_entries_reverse(3, |i| (i * 10) as u64, |i, _| rev.push(i));
        assert_eq!(n, 3);
        assert_eq!(rev, [2, 1, 0]);
    }

    #[test]
    fn forward_breaks_on_hit() {
        let mut seen = Vec::new();
        let n = process_entries_forward(&[5, 6, 7], |k| {
            seen.push(k);
            if k == 6 { 1.5 } else { 0.0 }
        });
        assert_eq!(n, 2);
        assert_eq!(seen, [5, 6]);
    }

    #[test]
    fn filtered_walk() {
        let mut dispatched = Vec::new();
        let count = std::cell::Cell::new(0usize);
        let n = walk_keys_filtered(
            &[1, 2, 3, 4],
            |k| k % 2 == 0,
            |k| {
                dispatched.push(k);
                count.set(count.get() + 1);
            },
            || count.get() >= 2,
        );
        assert_eq!(n, 2);
        assert_eq!(dispatched, [2, 4]);
    }

    #[test]
    fn agent_management() {
        assert_eq!(manage_agent_for_key(None, true), AgentAction::AllocateNew);
        assert_eq!(manage_agent_for_key(Some(0), true), AgentAction::ProcessExisting);
        assert_eq!(manage_agent_for_key(Some(0), false), AgentAction::CleanupAndRemove);
        assert_eq!(manage_agent_for_key(None, false), AgentAction::None);
    }
}
