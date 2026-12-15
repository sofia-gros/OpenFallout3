//! # アクター状態の ConditionSubject への投入 (Phase 9)
//!
//! P3 の条件エンジン (fo3_script::conditions) が参照する
//! `ConditionSubject.factions` / `actor_values` / `base_actor_values` /
//! `permanent_actor_values` と、コンテキスト側の
//! `faction_combat_reactions` を、実レコード (NPC_ / CREA / FACT) から
//! 構築する。これまでビューアはこれらを空のまま渡していたため、
//! GetInFaction / GetFactionRank / GetActorValue 等の条件が
//! 常にデフォルト値で評価されていた。
//!
//! 所持品 (`inventory`) と装備 (`equipped`) も同じくベースレコード
//! から投入する。原典ではアクター生成時にベースレコードの所持品が
//! 実所持品へコピーされ、条件関数 GetItemCount (fn 47) /
//! GetEquipped (fn 182) はその実所持品・実装備を読む
//! (ScriptFunction テーブル @0xF54B78 の同定については
//! F3DECOMP-REFERENCE 参照)。本エンジンには参照ごとの実行時
//! 所持品ストアが存在しない (スクリプトの per-reference inventory は
//! ScriptVm 側のシーム) ため、派閥・AV と同じくマスターレコードを
//! 単一の供給元として評価のたびに導出する。

use fo3_esm::actor_values::npc_actor_values;
use fo3_esm::records::npc::InventoryItem;
use fo3_esm::records::{CreatureRecord, LvliRecord, NpcRecord};
use fo3_esm::{EsmMasterContext, FormId};
use fo3_script::conditions::ConditionSubject;

/// 所持品プールの 1 件。(アイテム, 個数, アウトフィット/WNAM 由来か)。
/// 装備導出では出現順と由来 (指定着用品かどうか) が必要なため、
/// 個数マップとは別に出現順を保持したプールを構築する。
type InventoryPool = Vec<(FormId, u32, bool)>;

/// CNTO 1 件分をプールへ加える。LVLI 参照は
/// [`resolve_leveled_item`] で決定的に解決する。
fn push_inventory_item(
    master: &EsmMasterContext,
    level: i32,
    item: FormId,
    count: u32,
    designated: bool,
    pool: &mut InventoryPool,
    depth: u32,
) {
    if count == 0 {
        return;
    }
    if let Some(lvli) = master.lvli_map.get(&item) {
        if depth < 8 {
            resolve_leveled_item(master, level, lvli, count, designated, pool, depth + 1);
        }
        return;
    }
    if let Some(entry) = pool
        .iter_mut()
        .find(|(id, _, d)| *id == item && *d == designated)
    {
        entry.1 = entry.1.saturating_add(count);
    } else {
        pool.push((item, count, designated));
    }
}

/// LVLI (レベルドリスト) をアクターのレベルで決定的に解決する。
///
/// 意味論の供給元は正典トレース済みの `fo3_esm::leveled_list`
/// (`LeveledList::fill_container` / `select_for_level`):
/// - flags & 0x04: chance-none を一括で判定し、全エントリを付与する
///   経路 (WithAmmo 系: 武器と弾薬が同時に付与される)。
/// - flags & 0x02: CNTO 個数分の回数だけ単一抽選する経路。
/// - それ以外: 単一抽選。候補はレベル以下のエントリで、flags & 0x01
///   (全レベル帯から計算) が無ければ最高レベル帯のみが候補になる。
///
/// 原典の抽選は個体ごとの乱数を含むため、ベースレコードからの
/// 導出では再現できない。ここでは抽選を行わず、候補の先頭を採る
/// 決定的導出とする (LVLC 出現で `try_resolve_creature` が先頭候補を
/// 採る既存規則と同じ扱い)。chance-none (LVLD) も個体ごとの
/// 乱数であるため導出では判定しない。
fn resolve_leveled_item(
    master: &EsmMasterContext,
    level: i32,
    lvli: &LvliRecord,
    count: u32,
    designated: bool,
    pool: &mut InventoryPool,
    depth: u32,
) {
    // fill_container はレベルを 1 未満にしない。
    let level = level.max(1);
    let qualifying: Vec<_> = lvli
        .entries
        .iter()
        .filter(|e| e.level as i32 <= level)
        .collect();
    if qualifying.is_empty() {
        return;
    }
    if lvli.flags & 0x04 != 0 {
        for entry in qualifying {
            let n = count.saturating_mul(entry.count.max(0) as u32);
            push_inventory_item(master, level, entry.item, n, designated, pool, depth);
        }
        return;
    }
    let candidates: Vec<_> = if lvli.flags & 0x01 != 0 {
        qualifying
    } else {
        let best = qualifying.iter().map(|e| e.level).max().unwrap_or(0);
        qualifying
            .into_iter()
            .filter(|e| e.level == best)
            .collect()
    };
    let chosen = candidates[0];
    let n = count.saturating_mul(chosen.count.max(0) as u32);
    push_inventory_item(master, level, chosen.item, n, designated, pool, depth);
}

/// アウトフィット (DOFT → OTFT) とデフォルト防具 (WNAM) と CNTO から
/// NPC の所持品プールを構築する。出現順はローダーの装備展開
/// (`loader::actor::try_resolve_actor`) と同じく
/// アウトフィット → WNAM → CNTO の順とする。
fn npc_inventory_pool(
    master: &EsmMasterContext,
    npc: &NpcRecord,
    level: i32,
) -> InventoryPool {
    let mut pool: InventoryPool = Vec::new();
    if let Some(outfit_id) = npc.default_outfit {
        match master.outfit_map.get(&outfit_id) {
            Some(outfit) => {
                for item in &outfit.inventory {
                    push_inventory_item(master, level, *item, 1, true, &mut pool, 0);
                }
            }
            // OTFT が引けない場合はローダーと同じく DOFT 自体を 1 件とする。
            None => push_inventory_item(master, level, outfit_id, 1, true, &mut pool, 0),
        }
    }
    if let Some(armor) = npc.default_armor {
        push_inventory_item(master, level, armor, 1, true, &mut pool, 0);
    }
    for inv in &npc.inventory {
        push_inventory_item(master, level, inv.item, inv.count, false, &mut pool, 0);
    }
    pool
}

/// CREA の所持品プール (CNTO 相当の `items` のみ)。
fn creature_inventory_pool(
    master: &EsmMasterContext,
    items: &[InventoryItem],
    level: i32,
) -> InventoryPool {
    let mut pool: InventoryPool = Vec::new();
    for inv in items {
        push_inventory_item(master, level, inv.item, inv.count, false, &mut pool, 0);
    }
    pool
}

/// プールを subject の所持品へ写し、装備集合を導出する。
///
/// 装備の規則: アウトフィット / WNAM 由来 (指定着用品) は先に装備
/// し、CNTO 由来分は出現順に、武器は先頭 1 件のみ、防具は
/// バイペッドスロット (BMDT の armor_flags) がまだ埋まっていない
/// ものを装備する。これはローダーの描画選択 (`loader::actor` が
/// スロットごとに最初の防具と最初の武器モデルを選ぶ) と戦闘装備
/// 解決 (`combat::equipment` が CNTO 出現順の最初の武器を採る) が
/// 既に使っている規則であり、画面に見えている着用品と
/// GetEquipped の答えが一致する。
fn apply_inventory_pool(master: &EsmMasterContext, pool: &InventoryPool, subject: &mut ConditionSubject) {
    for (item, count, _) in pool {
        *subject.inventory.entry(*item).or_insert(0) += count;
    }
    let mut used_slots: u32 = 0;
    let mut weapon_equipped = false;
    for designated_pass in [true, false] {
        for (item, _, designated) in pool {
            if *designated != designated_pass {
                continue;
            }
            if let Some(armo) = master.armor_map.get(item) {
                if designated_pass || armo.armor_flags & used_slots == 0 {
                    subject.equipped.insert(*item);
                    used_slots |= armo.armor_flags;
                }
            } else if master.weapon_map.contains_key(item) && (designated_pass || !weapon_equipped) {
                subject.equipped.insert(*item);
                weapon_equipped = true;
            }
        }
    }
}

/// NPC レコードから条件評価用の subject を構築する。
/// ファクションは SNAM (ランク i8 → i32)、アクター値は
/// fo3_esm::actor_values の導出 (SPECIAL / スキル / 体力) から投入する。
pub fn npc_condition_subject(master: &EsmMasterContext, npc: &NpcRecord) -> ConditionSubject {
    let mut subject = ConditionSubject {
        base_id: Some(npc.form_id),
        race: Some(npc.race),
        class_id: npc.class,
        voice_type: npc.voice_type,
        is_female: npc.is_female,
        level: npc.base_data.map(|b| b.level as i32).unwrap_or(0),
        is_essential: npc
            .base_data
            .map(|b| b.flags & 0x0002 != 0)
            .unwrap_or(false),
        ..Default::default()
    };
    for f in &npc.factions {
        subject.factions.insert(f.faction, f.rank as i32);
    }
    let values = npc_actor_values(master, npc);
    subject.base_actor_values = values.base_as_map();
    subject.permanent_actor_values = values.permanent_as_map();
    subject.actor_values = values.current_as_map();
    if let Some(health_idx) = fo3_esm::actor_values::av_index_of("Health") {
        let cur = values.get(health_idx);
        let base = values.base_value(health_idx);
        if base > 0.0 {
            subject.health_percentage = (cur / base).clamp(0.0, 1.0);
        }
    }
    let pool = npc_inventory_pool(master, npc, subject.level);
    apply_inventory_pool(master, &pool, &mut subject);
    subject
}

/// CREA レコードから条件評価用の subject を構築する。
/// クリーチャーのアクター値は DATA (体力・攻撃力・SPECIAL) と
/// ACBS/AIDT の範囲で投入する (スキル導出は NPC 専用)。
/// 所持品 (CNTO 相当の `items`) と装備も NPC と同じ規則で投入する。
pub fn creature_condition_subject(
    master: &EsmMasterContext,
    creature: &CreatureRecord,
) -> ConditionSubject {
    let mut subject = ConditionSubject {
        base_id: Some(creature.form_id),
        voice_type: creature.voice_type,
        is_creature: true,
        level: creature.base_data.map(|b| b.level as i32).unwrap_or(0),
        is_essential: creature
            .base_data
            .map(|b| b.flags & 0x0002 != 0)
            .unwrap_or(false),
        ..Default::default()
    };
    for f in &creature.factions {
        subject.factions.insert(f.faction, f.rank as i32);
    }
    if let Some(stats) = &creature.stats {
        subject.creature_type = stats.creature_type as u32;
        if let Some(health_idx) = fo3_esm::actor_values::av_index_of("Health") {
            subject
                .base_actor_values
                .insert(health_idx, stats.health as f32);
            subject
                .permanent_actor_values
                .insert(health_idx, stats.health as f32);
            subject
                .actor_values
                .insert(health_idx, stats.health as f32);
            subject.health_percentage = 1.0;
        }
        // SPECIAL (DATA 末尾 7 バイト) を AV インデックスへ写す。
        for (i, v) in stats.special.iter().enumerate() {
            if let Some(idx) = fo3_esm::actor_values::SPECIAL_AV_INDICES.get(i) {
                subject.base_actor_values.insert(*idx, *v as f32);
                subject.permanent_actor_values.insert(*idx, *v as f32);
                subject.actor_values.insert(*idx, *v as f32);
            }
        }
    }
    let pool = creature_inventory_pool(master, &creature.items, subject.level);
    apply_inventory_pool(master, &pool, &mut subject);
    subject
}

/// ベース FormID から subject を引く (NPC → CREA の順)。
pub fn subject_for_base(master: &EsmMasterContext, base: FormId) -> ConditionSubject {
    if let Some(npc) = master.npc_map.get(&base) {
        npc_condition_subject(master, npc)
    } else if let Some(creature) = master.creature_map.get(&base) {
        creature_condition_subject(master, creature)
    } else {
        ConditionSubject::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::records::npc::NpcFaction;
    use fo3_esm::records::NpcStats;

    fn sample_npc() -> NpcRecord {
        let mut npc = NpcRecord {
            form_id: FormId(0x0001_0001),
            edid: "TestNpc".to_string(),
            full_name: None,
            bounds: None,
            is_female: true,
            base_data: None,
            race: FormId(0x19),
            class: None,
            stats: Some(NpcStats {
                base_health: 120,
                special: [6, 5, 7, 4, 8, 5, 9],
                raw: Vec::new(),
            }),
            skill_values: None,
            ai_data: None,
            factions: vec![NpcFaction {
                faction: FormId(0x0001_C21E),
                rank: 2,
                tail: [0; 3],
            }],
            default_armor: None,
            default_outfit: None,
            hair: None,
            hair_length: None,
            hair_color: None,
            eyes: None,
            head_parts: Vec::new(),
            model: None,
            model_texture_data: Vec::new(),
            death_item: None,
            template: None,
            combat_style: None,
            ownership: None,
            spells: Vec::new(),
            eamt: None,
            nam4: None,
            nam5: None,
            nam6: None,
            nam7: None,
            inventory: Vec::new(),
            facegen_geometry_symmetric: None,
            facegen_geometry_asymmetric: None,
            facegen_texture_symmetric: None,
            ai_packages: Vec::new(),
            script: None,
            voice_type: None,
        };
        npc.skill_values = Some(fo3_esm::records::NpcSkills {
            skills: [20; 14],
            tail: Vec::new(),
        });
        npc
    }

    #[test]
    fn npc_subject_carries_factions_and_values() {
        let master = EsmMasterContext::new();
        let npc = sample_npc();
        let subject = npc_condition_subject(&master, &npc);
        assert_eq!(subject.factions.get(&FormId(0x0001_C21E)), Some(&2));
        assert!(subject.is_female);
        let health_idx = fo3_esm::actor_values::av_index_of("Health").unwrap();
        assert_eq!(subject.base_actor_values[&health_idx], 120.0);
        assert_eq!(subject.health_percentage, 1.0);
        // Strength (SPECIAL 先頭) が AV として引ける
        let str_idx = fo3_esm::actor_values::SPECIAL_AV_INDICES[0];
        assert_eq!(subject.actor_values[&str_idx], 6.0);
    }

    #[test]
    fn npc_subject_carries_inventory_counts() {
        let master = EsmMasterContext::new();
        let mut npc = sample_npc();
        // 同一アイテムの複数 CNTO エントリは合算される。
        npc.inventory = vec![
            InventoryItem {
                item: FormId(0x0000_00AA),
                count: 2,
            },
            InventoryItem {
                item: FormId(0x0000_00AA),
                count: 3,
            },
            InventoryItem {
                item: FormId(0x0000_00BB),
                count: 1,
            },
        ];
        let subject = npc_condition_subject(&master, &npc);
        assert_eq!(subject.inventory.get(&FormId(0x0000_00AA)), Some(&5));
        assert_eq!(subject.inventory.get(&FormId(0x0000_00BB)), Some(&1));
        // マスターに防具/武器レコードが無いため装備は導出されない。
        assert!(subject.equipped.is_empty());
    }
}
