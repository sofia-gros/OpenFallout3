//! B100: 収集・アイランド操作・キャラクタプロキシ等の構造操作群。
//! 未モデル化 callee は名前つきシーム。下書きであり PASS は自己認証しない。

use crate::b100_world::HkArray;

/// 収集対象アイテム（00926830 / 009284c0 共通形）。
#[derive(Clone, Debug, PartialEq)]
pub struct GatherItem {
    /// 所有ノードのハンドル。
    pub owner_node: i64,
    /// w04 フラグ（非0なら w06 を増やす）。
    pub w04: u16,
    /// w06 カウンタ。
    pub w06: u16,
}

/// ノード（00926830 の owner->node20 相当）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GatherNode {
    /// unk25 フラグバイト。
    pub unk25: u8,
    /// unk22（0xffff が未登録）。
    pub unk22: u16,
    /// 登録先配列。
    pub array40: HkArray<i64>,
}

/// VA 00926830: テーブル走査し、所有ノードが一致するアイテムを out へ集める。
/// 一致時は参照カウント的処理（シーム）とノード登録を行う。順序はトレース通り。
pub fn gather_owned_items(
    items: &[GatherItem],
    owner_node_id: i64,
    node: &mut GatherNode,
    out: &mut HkArray<usize>,
    grow: &mut dyn FnMut(&mut HkArray<usize>),
    register: &mut dyn FnMut(i64, usize),
) {
    for (i, item) in items.iter().enumerate() {
        if item.owner_node == owner_node_id {
            out.push_grow(i, grow);
            if item.w04 != 0 {
                // w06 の増加は呼び出し側の所有物であるため register シーム経由で通知する
                register(item.owner_node, i);
            }
            register(owner_node_id, i);
            node.unk25 = (node.unk25 & 0xdf) | 0x10;
            if node.unk22 == 0xffff {
                node.unk22 = node.array40.size() as u16;
                let mut arr = std::mem::take(&mut node.array40);
                arr.push_grow(owner_node_id, &mut |a: &mut HkArray<i64>| {
                    a.capacity_and_flags += 4;
                });
                node.array40 = arr;
            }
        }
    }
}

/// VA 009284c0 の子エントリ。
#[derive(Clone, Debug, PartialEq)]
pub struct KidEntry {
    /// 種別（7 が対象）。
    pub kind: i32,
    /// 自身のハンドル（ent と同一なら対象）。
    pub handle: i64,
}

/// VA 009284c0 の局所収集判定: 収集列の全要素が「種別7 または ent 自身」であれば真。
/// 元実装は goto で内側ループを抜ける構造（1つでも不一致なら不採用）。
pub fn kid_qualifies(gathered: &[KidEntry], ent_handle: i64) -> bool {
    for e in gathered {
        if e.kind != 7 && e.handle != ent_handle {
            return false;
        }
    }
    true
}

/// VA 009265a0 のエントリ。
#[derive(Clone, Debug, PartialEq)]
pub struct PickEntry {
    /// アイテム。
    pub item: i32,
    /// サブオブジェクトの formType。
    pub sub_form_type: i32,
    /// サブオブジェクトの island ハンドル。
    pub sub_island: i64,
}

/// VA 009265a0: リスト走査。formType==7 なら直接2シームを呼び、
/// そうでなく mode==7 かつ島一致（シーム判定）なら島側へ呼ぶ。
pub fn pick_island_entries(
    entries: &[PickEntry],
    mode: i32,
    list_island: i64,
    pick_island: &dyn Fn(i32, i64, i64) -> i64,
    add_record: &mut dyn FnMut(i32),
    add_owner: &mut dyn FnMut(i32),
    add_island: &mut dyn FnMut(i64, i32),
) {
    if entries.is_empty() {
        return;
    }
    for entry in entries {
        if entry.sub_form_type == 7 {
            add_record(entry.item);
            add_owner(entry.item);
        } else if mode == 7 {
            if pick_island(entry.item, list_island, entry.sub_island) == list_island {
                add_island(entry.sub_island, entry.item);
                add_owner(entry.item);
            }
        }
    }
}

/// VA 00926df0 のアイテム。
#[derive(Clone, Debug, PartialEq)]
pub struct MgrItem {
    /// unk20（自由リスト内位置）。
    pub unk20: u16,
    /// unk26 フラグ。
    pub unk26: u8,
    /// unk44。
    pub unk44: i64,
    /// 子の数。
    pub num_children: i32,
}

/// VA 00926df0: 予約シームが失敗したらフラグを立てて即時復帰。
/// 成功時は本体配列へ追加、自由リストから抜き、各子へ2シームを呼び、
/// 最後に2シームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn mgr_move_item(
    item: &mut MgrItem,
    mgr_list_count: i32,
    reserve_ok: bool,
    body: &mut HkArray<i64>,
    item_handle: i64,
    free_list: &mut Vec<i64>,
    child_notify: &mut dyn FnMut(i64, i32),
    finalize_a: &mut dyn FnMut(i64),
    finalize_b: &mut dyn FnMut(),
) -> bool {
    if !reserve_ok {
        item.unk26 = (item.unk26 & 0xf7) | 4;
        return false;
    }
    body.push_grow(item_handle, &mut |a: &mut HkArray<i64>| {
        a.capacity_and_flags += 4;
    });
    // 自由リストの末尾と入れ替えて除去
    let idx = item.unk20 as usize;
    let last = free_list[free_list.len() - 1];
    free_list[idx] = last;
    free_list.pop();
    item.unk20 = (mgr_list_count - 1) as u16;
    item.unk26 &= 0xfc;
    item.unk44 = item_handle;
    for i in 0..item.num_children {
        child_notify(item.unk44, i);
    }
    finalize_a(item_handle);
    finalize_b();
    true
}

/// VA 00928690 の制約。
#[derive(Clone, Debug, PartialEq)]
pub struct ConstraintRef {
    /// ハンドル。
    pub handle: i64,
    /// 制約が集めたエンティティ列。
    pub entities: Vec<usize>,
}

/// VA 00928690 のエンティティ。
#[derive(Clone, Debug, PartialEq)]
pub struct EntRef {
    /// 運動種別（7 は固定扱いでペア追加対象外）。
    pub motion_type: i32,
    /// 所属アイランド。
    pub island: i64,
}

/// VA 00928690: 制約を所属アイランド（または固定アイランド）へ移し、
/// 固定でない場合は集めたエンティティと self のペア追加判定を行う。
/// ペア追加条件は AddPair 要素: 双方 motionType!=7 かつアイランドが異なること。
pub fn move_constraints(
    constraints: &[ConstraintRef],
    self_idx: usize,
    entities: &[EntRef],
    self_island: i64,
    fixed_island: i64,
    add_to_island: &mut dyn FnMut(i64, i64),
    remove_ref: &mut dyn FnMut(i64),
    add_pair: &mut dyn FnMut(usize, usize),
) {
    for c in constraints {
        if self_island != fixed_island {
            add_to_island(self_island, c.handle);
            remove_ref(c.handle);
            for &j in &c.entities {
                if entities[j].motion_type != 7 && j != self_idx {
                    let a = &entities[j];
                    let b = &entities[self_idx];
                    if a.motion_type != 7 && b.motion_type != 7 && a.island != b.island {
                        add_pair(j, self_idx);
                    }
                }
            }
        } else {
            add_to_island(fixed_island, c.handle);
            remove_ref(c.handle);
        }
    }
}

/// VA 00927940 のアイランド。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Island {
    /// エンティティ（ハンドル）。
    pub entities: Vec<i64>,
    /// アクション（None は空き）。
    pub actions: Vec<Option<i64>>,
    /// 格納インデックス。
    pub storage_index: u16,
    /// raw26（bit2 が state、bit3 が act の近傍。モデルでは個別保持）。
    pub raw26: u32,
    /// act ビット。
    pub act: bool,
    /// state ビット。
    pub state: bool,
    /// raw25。
    pub raw25: u32,
    /// bits25 の2フラグ。
    pub bits25: (bool, bool),
    /// f1c 累計。
    pub f1c: i32,
    /// dirtyIndex（0xffff は未登録）。
    pub dirty_index: u16,
    /// f58 ハンドル。
    pub f58: i64,
}

/// VA 00927940: アイランド b を a へ統合し a を返す（戻り値は a 側が存続）。
/// 細部のワールド操作（ロック・リスト付け替え・削除等）はシームで順序のみ再現する。
/// 戻り値: 存続側が a か b か（常に入れ替え後は a 側）。
pub fn merge_islands(
    world_lock: &mut i32,
    a: &mut Island,
    b: &mut Island,
    hooks: &mut MergeHooks,
) {
    // サイズ（と格納順）で大きい方を a にする
    if a.entities.len() <= b.entities.len()
        && (a.entities.len() < b.entities.len() || a.storage_index > b.storage_index)
    {
        std::mem::swap(a, b);
    }
    *world_lock += 1;
    let active = a.act || b.act;
    let state = a.state || b.state;
    if active {
        if !a.act {
            a.raw26 = (a.raw26 & !8) | 4;
            (hooks.activate)(a.storage_index);
        } else if !b.act {
            b.raw26 = (b.raw26 & !8) | 4;
            (hooks.activate)(b.storage_index);
        }
    }
    a.raw25 |= b.raw25 & 0xc;
    (hooks.world_absorb)(a.storage_index);
    (hooks.deactivate_b)(b.storage_index);
    (hooks.merge_f58)(a.f58, b.f58);
    (hooks.world_reindex)(a.storage_index);
    // エンティティ移行
    let old_size = a.entities.len();
    let mut idx = old_size as u16;
    let b_entities = std::mem::take(&mut b.entities);
    for e in &b_entities {
        a.entities.push(*e);
        (hooks.reassign_entity)(*e, a.storage_index, idx);
        idx += 1;
    }
    // アクション移行（空でないものだけを詰める）
    let mut n = a.actions.len();
    a.actions.resize(a.actions.len() + b.actions.len(), None);
    for act in b.actions.iter().flatten() {
        a.actions[n] = Some(*act);
        n += 1;
    }
    a.actions.truncate(n);
    (hooks.reassign_constraints)(a.storage_index);
    a.f1c += b.f1c;
    b.f1c = 0;
    // 所属リストから b を除去（末尾と入れ替え）
    (hooks.remove_from_list)(b.storage_index, b.act);
    a.bits25.0 = a.bits25.0 || b.bits25.0;
    a.bits25.1 = a.bits25.1 || b.bits25.1;
    a.state = state;
    if b.dirty_index != 0xffff && a.dirty_index == 0xffff {
        a.dirty_index = (hooks.dirty_push)(a.storage_index);
    }
    (hooks.free_island)(b.storage_index);
    if a.act {
        (hooks.maybe_promote_first)(a.storage_index);
    }
    *world_lock -= 1;
    if *world_lock == 0 {
        (hooks.on_unlock)();
    }
}

/// VA 00927940 のシーム束。
pub struct MergeHooks {
    /// 非アクティブ側の有効化。
    pub activate: Box<dyn FnMut(u16)>,
    /// ワールド側の吸収処理。
    pub world_absorb: Box<dyn FnMut(u16)>,
    /// b の無効化。
    pub deactivate_b: Box<dyn FnMut(u16)>,
    /// f58 の統合。
    pub merge_f58: Box<dyn FnMut(i64, i64)>,
    /// ワールド側の再索引。
    pub world_reindex: Box<dyn FnMut(u16)>,
    /// エンティティの所属変更通知。
    pub reassign_entity: Box<dyn FnMut(i64, u16, u16)>,
    /// 制約の所属変更。
    pub reassign_constraints: Box<dyn FnMut(u16)>,
    /// 所属リストからの除去。
    pub remove_from_list: Box<dyn FnMut(u16, bool)>,
    /// dirty リスト追加（新しい dirtyIndex を返す）。
    pub dirty_push: Box<dyn FnMut(u16) -> u16>,
    /// b の解放。
    pub free_island: Box<dyn FnMut(u16)>,
    /// 先頭への昇格判定。
    pub maybe_promote_first: Box<dyn FnMut(u16)>,
    /// ロック解除時の処理（f8c/f80 条件は呼び出し側でゲートする）。
    pub on_unlock: Box<dyn FnMut()>,
}

/// VA 00920d10 の接触点（プロキシ用）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProxyPoint {
    /// 接触距離。
    pub distance: f32,
    /// ルート衝突体B。
    pub root_b: i64,
}

/// VA 00920d10: キャラクタプロキシのマニフォールド更新。
/// リスナ付け替え・面距離・面検索はシーム。手順の骨格（走査順序と分岐）はトレース通り。
#[allow(clippy::too_many_arguments)]
pub fn update_proxy_manifold(
    manifold: &mut Vec<ProxyPoint>,
    bodies: &mut Vec<i64>,
    phantoms: &mut Vec<i64>,
    start_hits: &[ProxyPoint],
    cast_hits: &[ProxyPoint],
    surface_distance: &dyn Fn(&ProxyPoint, &ProxyPoint) -> f32,
    find_surface: &dyn Fn(&[ProxyPoint], &ProxyPoint) -> i32,
    rigid_body_of: &dyn Fn(i64) -> Option<i64>,
    phantom_of: &dyn Fn(i64) -> Option<i64>,
    events: &mut dyn FnMut(&str, ProxyPoint),
) {
    bodies.clear();
    phantoms.clear();
    let mut minimum_penetration = 3.40282e+38f32;
    let mut hits: Vec<ProxyPoint> = start_hits.to_vec();
    for h in &hits {
        if h.distance < minimum_penetration {
            minimum_penetration = h.distance;
        }
    }
    // 既存マニフォールドを後方から照合
    let mut s = manifold.len() as i32 - 1;
    while s >= 0 {
        let current = manifold[s as usize];
        let mut best_index: i32 = -1;
        let mut min_distance = 1.1f32;
        for (h, surface) in hits.iter().enumerate() {
            let distance = surface_distance(surface, &current);
            if distance < min_distance {
                min_distance = distance;
                best_index = h as i32;
            }
        }
        if best_index >= 0 {
            let surface = hits[best_index as usize];
            if surface.root_b != current.root_b {
                events("removed", current);
                events("added", surface);
            }
            manifold[s as usize] = surface;
            hits.remove(best_index as usize);
        } else {
            events("removed", current);
            manifold.remove(s as usize);
        }
        s -= 1;
    }
    // 残った開始ヒットのうち最小貫入と一致するものを取り込む
    let mut h = 0;
    while h < hits.len() {
        let surface = hits[h];
        if surface.distance == minimum_penetration {
            let index = find_surface(manifold, &surface);
            if index >= 0 {
                let current = manifold[index as usize];
                if surface.root_b != current.root_b {
                    events("removed", current);
                    events("added", surface);
                }
                manifold[index as usize] = surface;
            } else {
                events("added", surface);
                manifold.push(surface);
            }
        }
        h += 1;
    }
    // キャスト側の先頭ヒット
    if !cast_hits.is_empty() {
        let surface = cast_hits[0];
        if find_surface(manifold, &surface) == -1 {
            events("added", surface);
            manifold.push(surface);
        }
    }
    // 近接重複の除去（後方から）
    let mut p1 = manifold.len() as i32 - 1;
    while p1 > 0 {
        let mut remove = false;
        let mut p2 = p1 - 1;
        while p2 >= 0 {
            let distance = surface_distance(&manifold[p1 as usize], &manifold[p2 as usize]);
            if distance < 0.1 {
                remove = true;
                break;
            }
            p2 -= 1;
        }
        if remove {
            let pt = manifold[p1 as usize];
            events("removed", pt);
            manifold.remove(p1 as usize);
        }
        p1 -= 1;
    }
    // リスナ再登録
    for i in 0..manifold.len() {
        if let Some(body) = rigid_body_of(manifold[i].root_b) {
            if !bodies.contains(&body) {
                bodies.push(body);
            }
        }
        if let Some(phantom) = phantom_of(manifold[i].root_b) {
            if !phantoms.contains(&phantom) {
                phantoms.push(phantom);
            }
        }
    }
}

/// VA 00931000: クローン。dst が無ければ生成シームで作り、2部材をコピーシームで写し、
/// scale≠1 ならスケール適用シーム、最後に仕上げシームの結果を返す。
pub fn clone_with_scale<T>(
    src_first: i64,
    src_second: i64,
    dst: Option<T>,
    make: &dyn Fn() -> T,
    copy_part: &mut dyn FnMut(&mut T, i64),
    scale: f32,
    apply_scale: &mut dyn FnMut(&mut T, f32),
    finish: &mut dyn FnMut(T) -> T,
) -> T {
    let mut dst = match dst {
        Some(d) => d,
        None => make(),
    };
    copy_part(&mut dst, src_first);
    copy_part(&mut dst, src_second);
    if scale != 1.0 {
        apply_scale(&mut dst, scale);
    }
    finish(dst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kid_qualifies_logic() {
        let ent = 42;
        assert!(kid_qualifies(&[KidEntry { kind: 7, handle: 1 }, KidEntry { kind: 0, handle: 42 }], ent));
        assert!(!kid_qualifies(&[KidEntry { kind: 0, handle: 1 }], ent));
        assert!(kid_qualifies(&[], ent));
    }

    #[test]
    fn pick_entries() {
        let entries = vec![
            PickEntry { item: 1, sub_form_type: 7, sub_island: 0 },
            PickEntry { item: 2, sub_form_type: 1, sub_island: 55 },
            PickEntry { item: 3, sub_form_type: 1, sub_island: 66 },
        ];
        let log = std::cell::RefCell::new(Vec::new());
        pick_island_entries(
            &entries,
            7,
            55,
            &|_item, list_island, _sub| list_island,
            &mut |i| log.borrow_mut().push(("rec", i)),
            &mut |i| log.borrow_mut().push(("own", i)),
            &mut |isl, i| log.borrow_mut().push(("isl", i + isl as i32)),
        );
        // 1: rec+own / 2: isl(55+2)+own / 3: isl(55+3)+own（pick は list_island を返すモック）
        assert_eq!(
            *log.borrow(),
            vec![("rec", 1), ("own", 1), ("isl", 57), ("own", 2), ("isl", 69), ("own", 3)]
        );
    }

    #[test]
    fn mgr_move_failure() {
        let mut item = MgrItem { unk20: 0, unk26: 0xff, unk44: 0, num_children: 0 };
        let mut body = HkArray::default();
        let mut free = vec![10, 11];
        let ok = mgr_move_item(
            &mut item,
            1,
            false,
            &mut body,
            99,
            &mut free,
            &mut |_, _| {},
            &mut |_| {},
            &mut || {},
        );
        assert!(!ok);
        assert_eq!(item.unk26, 0xf7 | 4);
    }

    #[test]
    fn clone_with_scale_order() {
        let order = std::cell::RefCell::new(Vec::new());
        let out = clone_with_scale(
            1,
            2,
            None,
            &|| 0i32,
            &mut |_d, part| order.borrow_mut().push(part),
            2.0,
            &mut |_d, _s| order.borrow_mut().push(99),
            &mut |d| d + 1,
        );
        assert_eq!(*order.borrow(), vec![1, 2, 99]);
        assert_eq!(out, 1);
    }

    #[test]
    fn proxy_manifold_basic() {
        let mut manifold = vec![ProxyPoint { distance: 0.5, root_b: 10 }];
        let mut bodies = Vec::new();
        let mut phantoms = Vec::new();
        let start = vec![ProxyPoint { distance: 0.5, root_b: 10 }];
        let mut ev = Vec::new();
        update_proxy_manifold(
            &mut manifold,
            &mut bodies,
            &mut phantoms,
            &start,
            &[],
            &|a, b| (a.distance - b.distance).abs(),
            &|m, p| m.iter().position(|x| x.root_b == p.root_b).map(|i| i as i32).unwrap_or(-1),
            &|root| Some(root + 1000),
            &|_| None,
            &mut |kind, _| ev.push(kind.to_string()),
        );
        assert_eq!(manifold.len(), 1);
        assert_eq!(bodies, vec![1010]);
        assert!(ev.is_empty());
    }
}
