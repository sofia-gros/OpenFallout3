//! B079 ワールド系 (後半): 拘束のワールド追加 (ledger-G029:52)。
//!
//! ポインタで結ばれた原典の構造は、インデクスとオフセットで置き換えたシーム構造で再現する。

/// 拘束エンティティ (シーム)。
#[derive(Clone, Debug, Default)]
pub struct ConstraintEntity {
    /// 固定か。
    pub fixed: bool,
    /// UID。
    pub uid: u32,
    /// 所属シミュレーションアイランド番号。
    pub island: usize,
    /// ワールド番号。
    pub world: usize,
    /// マスター拘束列。
    pub masters: MasterList,
    /// スレーブ拘束列 (拘束ID)。
    pub slaves: Vec<usize>,
    /// ランタイム領域 (バイト列)。
    pub runtime_arena: Vec<u8>,
}

/// マスター拘束列 (容量つき)。
#[derive(Clone, Debug, Default)]
pub struct MasterList {
    /// 要素。
    pub items: Vec<ConstraintInfo>,
    /// 容量。
    pub capacity: usize,
}

/// 拘束内部情報。
#[derive(Clone, Debug, Default)]
pub struct ConstraintInfo {
    /// 拘束ID。
    pub constraint: usize,
    /// エンティティ対。
    pub entities: [usize; 2],
    /// アトム種別。
    pub atoms_type: u8,
    /// アトム総サイズ。
    pub atoms_size: u16,
    /// 優先度。
    pub priority: i32,
    /// マスター側 (0/1)。
    pub who_is_master: usize,
    /// 通常種別か。
    pub is_normal_type: bool,
    /// コールバック要求ビット。
    pub callback_request: u32,
    /// ソルバ結果数。
    pub num_solver_results: i32,
    /// ソルバ一時要素数。
    pub num_solver_elem_temps: i32,
    /// スキーマ総サイズ。
    pub size_of_schemas: i32,
    /// ランタイム領域内オフセット (なしなら None)。
    pub runtime_offset: Option<usize>,
    /// ランタイムサイズ。
    pub runtime_size: u16,
    /// スレーブ側インデクス。
    pub slave_index: u16,
    /// 自分自身を指す内部参照 (マスター列内インデクス)。
    pub internal_index: usize,
}

/// 拘束インスタンス (シーム)。
#[derive(Clone, Debug, Default)]
pub struct ConstraintInstance {
    /// 拘束ID (イベント・スレーブ登録で使う識別子)。
    pub id: usize,
    /// 参照カウント。
    pub ref_count: i32,
    /// エンティティ対。
    pub entities: [usize; 2],
    /// 優先度。
    pub priority: i32,
    /// アトム種別 (データ側)。
    pub data_atoms_type: u8,
    /// アトム種別 (修飾子側、修飾子がある場合にこちらを読む)。
    pub modifier_atoms_type: u8,
    /// アトム総サイズ (データ側)。
    pub data_atoms_size: usize,
    /// 修飾子があるか。
    pub has_modifiers: bool,
    /// 修飾子アトムサイズ。
    pub modifier_atom_size: u16,
    /// 修飾子のコールバックビット (シーム)。
    pub modifier_callback_bits: u32,
    /// ヤコビアンコールバックが必要か (シーム)。
    pub build_jacobian_callback_required: bool,
    /// 拘束種別。
    pub constraint_type: i32,
    /// ランタイム要求フラグ (シーム入力)。
    pub want_runtime: bool,
    /// 外部ランタイムサイズ (未整列、シーム)。
    pub runtime_size_raw: usize,
    /// 所有アイランド。
    pub owner_island: usize,
    /// 内部情報への参照 (マスター列内インデクス)。
    pub internal: Option<usize>,
}

/// ワールド追加時の外部作用イベント (検証用に記録するシームログ)。
#[derive(Clone, Debug, PartialEq)]
pub enum ConstraintEvent {
    /// アイランド統合作用。
    MergeIslands { world: usize, a: usize, b: usize },
    /// アイランドへの拘束追加作用。
    AddToIsland { constraint: usize },
    /// インスタンス追加作用 (ランタイムオフセットとサイズ)。
    AddInstance { constraint: usize, runtime_offset: Option<usize>, runtime_size: u16 },
}

/// 拘束をワールドへ追加する (ledger-G029:52)。
///
/// entities/islands はシーム構造。islands は各アイランドの拘束数カウンタ。
/// 優先度→UID 順のソート挿入と、ランタイム領域の詰め替え (オフセット再計算) を含む。
pub fn add_constraint_to_world(
    constraint: &mut ConstraintInstance,
    entities: &mut [ConstraintEntity],
    island_constraint_counts: &mut [i32],
    events: &mut Vec<ConstraintEvent>,
) {
    constraint.ref_count += 1;
    let mut ci = ConstraintInfo {
        constraint: constraint.id,
        entities: constraint.entities,
        ..Default::default()
    };
    if constraint.has_modifiers {
        ci.atoms_type = constraint.modifier_atoms_type;
        ci.atoms_size = constraint.modifier_atom_size;
    } else {
        ci.atoms_type = constraint.data_atoms_type;
        ci.atoms_size = constraint.data_atoms_size as u16;
    }
    ci.priority = constraint.priority;
    let e0 = ci.entities[0];
    let e1 = ci.entities[1];
    if !entities[e0].fixed && !entities[e1].fixed && entities[e0].island != entities[e1].island {
        events.push(ConstraintEvent::MergeIslands { world: entities[e0].world, a: e0, b: e1 });
    }
    ci.who_is_master = if entities[e0].fixed { 1 } else { 0 };
    let master_entity = ci.entities[ci.who_is_master];
    constraint.owner_island = entities[master_entity].island;
    island_constraint_counts[constraint.owner_island] += 1;
    let atom_type = ci.atoms_type;
    ci.is_normal_type = true;
    ci.callback_request = 0;
    if atom_type == 1 {
        ci.callback_request = 2;
        if constraint.build_jacobian_callback_required {
            ci.callback_request |= 4;
        }
        ci.is_normal_type = constraint.constraint_type == 0;
    } else if atom_type == 0x14 {
        ci.callback_request = 2;
    }
    if constraint.has_modifiers {
        ci.callback_request |= constraint.modifier_callback_bits;
    }
    ci.num_solver_results = 0;
    ci.num_solver_elem_temps = 0;
    ci.size_of_schemas = 0;
    events.push(ConstraintEvent::AddToIsland { constraint: constraint.id });
    // ソート挿入位置の決定: 優先度 → e0 UID → e1 UID
    let num_masters = entities[master_entity].masters.items.len();
    let mut insert_pos = num_masters;
    for i in 0..num_masters {
        let cur = &entities[master_entity].masters.items[i];
        if cur.priority > ci.priority {
            insert_pos = i;
            break;
        }
        if cur.priority == ci.priority {
            let cur_uid = entities[cur.entities[0]].uid;
            let new_uid = entities[e0].uid;
            if cur_uid > new_uid {
                insert_pos = i;
                break;
            }
            if cur_uid == new_uid && entities[cur.entities[1]].uid > entities[e1].uid {
                insert_pos = i;
                break;
            }
        }
    }
    let first_changed = if num_masters < entities[master_entity].masters.capacity { insert_pos } else { 0 };
    entities[master_entity].masters.items.insert(insert_pos, ci);
    // 挿入以降の内部参照を自分自身へ向け直す
    let size = entities[master_entity].masters.items.len();
    for i in first_changed..size {
        entities[master_entity].masters.items[i].internal_index = i;
    }
    constraint.internal = Some(insert_pos);
    // ランタイム領域の確保と詰め替え
    let aligned = (constraint.runtime_size_raw + 15) & !15;
    let internal_idx = insert_pos;
    if aligned != 0 {
        entities[master_entity].masters.items[internal_idx].runtime_size = aligned as u16;
        let old_size = entities[master_entity].runtime_arena.len();
        entities[master_entity].runtime_arena.resize(old_size + aligned, 0);
        // insert_pos より前のランタイム末尾が挿入位置
        let mut position = 0usize;
        for i in 0..insert_pos {
            let c = &entities[master_entity].masters.items[i];
            if let Some(off) = c.runtime_offset {
                position = off + c.runtime_size as usize;
            }
        }
        let rest_len = old_size - position;
        entities[master_entity].runtime_arena.copy_within(position..position + rest_len, position + aligned);
        entities[master_entity].masters.items[internal_idx].runtime_offset = Some(position);
        // 後続要素のランタイムは確保ぶん後方へずれる
        let size2 = entities[master_entity].masters.items.len();
        for i in (insert_pos + 1)..size2 {
            if let Some(off) = entities[master_entity].masters.items[i].runtime_offset {
                entities[master_entity].masters.items[i].runtime_offset = Some(off + aligned);
            }
        }
    } else {
        entities[master_entity].masters.items[internal_idx].runtime_offset = None;
    }
    let (rt_off, rt_size) = {
        let c = &entities[master_entity].masters.items[internal_idx];
        (c.runtime_offset, c.runtime_size)
    };
    events.push(ConstraintEvent::AddInstance { constraint: constraint.id, runtime_offset: rt_off, runtime_size: rt_size });
    // スレーブ側へ登録
    let slave_entity = entities[master_entity].masters.items[internal_idx].entities[1 - entities[master_entity].masters.items[internal_idx].who_is_master];
    let slave_index = entities[slave_entity].slaves.len() as u16;
    entities[master_entity].masters.items[internal_idx].slave_index = slave_index;
    entities[slave_entity].slaves.push(constraint.id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b079_core::{Aabb, Vec4};
    use crate::b079_world::{PairFinder, PairRecord};

    #[test]
    fn pair_finder_basic() {
        let mut finder = PairFinder { flag: false, item_count: 3, idx: vec![0, 2, 1], indexed_values: vec![0, 1, 1] };
        let boxes = [Vec4::new(0.0, 0.0, 0.0, 0.0), Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(2.0, 0.0, 0.0, 0.0)];
        let get_box = |i: i16| boxes[i as usize];
        let mut sunk: Vec<Aabb> = Vec::new();
        let mut out: Vec<PairRecord> = Vec::new();
        let hit = finder.find_pairs(
            1.0e30,
            -1.0e30,
            &get_box,
            &mut |a| sunk.push(*a),
            &mut |_, _, p0, p1| {
                *p0 = Vec4::all(1.0);
                *p1 = Vec4::all(2.0);
                true
            },
            &|_| vec![0],
            &mut out,
        );
        assert!(hit);
        // i=1: idx=2 (値1) → ペア (2,1); i=2: idx=1 (値1) → ペア (1,2)
        assert_eq!(out.len(), 2);
        assert_eq!((out[0].key_point_a, out[0].key_point_b), (2, 1));
        assert_eq!((out[1].key_point_a, out[1].key_point_b), (1, 2));
        assert_eq!(sunk.len(), 1);
        // マーク: 到達先 0 は 2、c=2 と c=1 は 1
        assert_eq!(finder.indexed_values[0], 2);
        assert_eq!(finder.indexed_values[2], 1);
        assert_eq!(finder.indexed_values[1], 1);
    }

    #[test]
    fn pair_finder_empty_sets_flag() {
        let mut finder = PairFinder { flag: false, item_count: 1, idx: vec![0], indexed_values: vec![0] };
        let mut out: Vec<PairRecord> = Vec::new();
        let hit = finder.find_pairs(0.0, 0.0, &|_| Vec4::zero(), &mut |_| {}, &mut |_, _, _, _| false, &|_| vec![], &mut out);
        assert!(!hit);
        assert!(finder.flag);
    }

    fn entity(uid: u32, fixed: bool, island: usize, capacity: usize) -> ConstraintEntity {
        ConstraintEntity {
            fixed,
            uid,
            island,
            world: 0,
            masters: MasterList { items: vec![], capacity },
            slaves: vec![],
            runtime_arena: vec![],
        }
    }

    #[test]
    fn add_constraint_sorted_insert_and_runtime() {
        let mut entities = vec![entity(10, false, 0, 16), entity(20, false, 0, 16), entity(30, false, 1, 16)];
        let mut counts = [0i32; 2];
        let mut events = Vec::new();
        // 既存マスター (優先度5, ランタイム16バイト at 0)
        entities[0].masters.items.push(ConstraintInfo {
            entities: [0, 1],
            priority: 5,
            runtime_offset: Some(0),
            runtime_size: 16,
            ..Default::default()
        });
        entities[0].runtime_arena = vec![0u8; 16];
        let mut c = ConstraintInstance {
            entities: [0, 1],
            priority: 3,
            data_atoms_type: 1,
            data_atoms_size: 32,
            constraint_type: 0,
            build_jacobian_callback_required: true,
            runtime_size_raw: 20, // → 32 整列
            ..Default::default()
        };
        add_constraint_to_world(&mut c, &mut entities, &mut counts, &mut events);
        assert_eq!(c.ref_count, 1);
        assert_eq!(counts[0], 1);
        // 優先度3 < 5 なので先頭へ挿入
        assert_eq!(entities[0].masters.items.len(), 2);
        let ci = &entities[0].masters.items[0];
        assert_eq!(ci.priority, 3);
        assert_eq!(ci.callback_request, 2 | 4);
        assert!(ci.is_normal_type);
        assert_eq!(ci.atoms_size, 32);
        // ランタイム: 新規は位置0、既存は32後方へ
        assert_eq!(ci.runtime_offset, Some(0));
        assert_eq!(ci.runtime_size, 32);
        assert_eq!(entities[0].masters.items[1].runtime_offset, Some(32));
        assert_eq!(entities[0].runtime_arena.len(), 48);
        // スレーブは entities[1] (who_is_master=0)
        assert_eq!(ci.slave_index, 0);
        assert_eq!(entities[1].slaves.len(), 1);
        assert!(events.iter().any(|e| matches!(e, ConstraintEvent::AddToIsland { .. })));
    }

    #[test]
    fn add_constraint_island_merge_event() {
        let mut entities = vec![entity(1, false, 0, 4), entity(2, false, 1, 4)];
        let mut counts = [0i32; 2];
        let mut events = Vec::new();
        let mut c = ConstraintInstance { entities: [0, 1], data_atoms_type: 0x14, ..Default::default() };
        add_constraint_to_world(&mut c, &mut entities, &mut counts, &mut events);
        assert!(events.iter().any(|e| matches!(e, ConstraintEvent::MergeIslands { a: 0, b: 1, .. })));
        assert_eq!(entities[0].masters.items[0].callback_request, 2);
    }
}
