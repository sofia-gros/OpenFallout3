//! その2: オブジェクト退役と全体クリーンアップ（ロック付き）。
//! 副作用はイベント列、ロック取得／解放も順序どおり記録する。

#[derive(Debug, Clone, PartialEq)]
pub enum Ev {
    Lock,
    Unlock,
    ResetChildren(u32),
    DetachNodeEntry(u32),
    RegistryRemove(u32),
    PendingAppend(u32),
    Destroy(u32),
    MapClear(u8),
    MapResizeZero(u8),
    ListClear(u8),
    PendingGrow(u32),
    ReleaseItem(u8, u32),
    RemoveRegistered(u32),
    DecrementRef(u32),
    ReleaseRef(u32),
    FreeRefStorage,
}

/// 0x006e33e0: 保留リストに既にあればロック解放して即帰る。無ければ子リセット・ノード切り離し・
/// 登録解除を行い、保留可否フラグと文脈フラグで「保留リストへ追加」か「破棄」かを決める。
#[allow(clippy::too_many_arguments)]
pub fn retire_object(
    target: u32,
    pending_items: &[u32],
    pending_count: u32,
    pending_capacity: u32,
    pending_grow_by: u32,
    group_children: Option<&[u32]>,
    node_entries: [Option<u32>; 2],
    can_pend: bool,
    context_blocks: bool,
    events: &mut Vec<Ev>,
) -> u32 {
    events.push(Ev::Lock);
    for i in 0..pending_count {
        if target == pending_items[i as usize] {
            events.push(Ev::Unlock);
            return pending_count;
        }
    }
    events.push(Ev::ResetChildren(target));
    if let Some(children) = group_children {
        for &c in children {
            events.push(Ev::ResetChildren(c));
        }
    }
    for e in node_entries.into_iter().flatten() {
        events.push(Ev::DetachNodeEntry(e));
    }
    events.push(Ev::RegistryRemove(target));
    let mut count = pending_count;
    if can_pend && !context_blocks {
        if count >= pending_capacity {
            events.push(Ev::PendingGrow(count + pending_grow_by));
        }
        events.push(Ev::PendingAppend(target));
        count += 1;
    } else {
        events.push(Ev::Destroy(target));
    }
    events.push(Ev::Unlock);
    count
}

/// 0x006e39c0: 全体クリーンアップ。順序: ロック→有効フラグ保存＆無効化→マップ0番クリア→
/// 第一リスト全件解放＆クリア→第二リスト全件解放＆クリア→マップ1番クリア→登録リスト先頭除去の反復＆クリア→
/// 参照配列の減算（0で解放）→ストレージ解放→フラグ復元→ロック解放。
pub fn cleanup_all(
    first_items: &[Option<u32>],
    second_items: &[Option<u32>],
    registered: &[Option<u32>],
    ref_counts: &[i32],
    ref_storage_present: bool,
    enabled: &mut bool,
    events: &mut Vec<Ev>,
) {
    events.push(Ev::Lock);
    let was_enabled = *enabled;
    *enabled = false;
    events.push(Ev::MapClear(0));
    events.push(Ev::MapResizeZero(0));
    for &it in first_items {
        if let Some(v) = it {
            events.push(Ev::ReleaseItem(0, v));
        }
    }
    events.push(Ev::ListClear(0));
    for &it in second_items {
        if let Some(v) = it {
            events.push(Ev::ReleaseItem(1, v));
        }
    }
    events.push(Ev::ListClear(1));
    events.push(Ev::MapClear(1));
    events.push(Ev::MapResizeZero(1));
    for &it in registered {
        if let Some(v) = it {
            events.push(Ev::RemoveRegistered(v));
        }
    }
    events.push(Ev::ListClear(2));
    for (i, &c) in ref_counts.iter().enumerate() {
        events.push(Ev::DecrementRef(i as u32));
        if c.wrapping_sub(1) == 0 {
            events.push(Ev::ReleaseRef(i as u32));
        }
    }
    if ref_storage_present {
        events.push(Ev::FreeRefStorage);
    }
    *enabled = was_enabled;
    events.push(Ev::Unlock);
}