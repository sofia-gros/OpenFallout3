//! # アクター状態の ConditionSubject への投入 (Phase 9)
//!
//! P3 の条件エンジン (fo3_script::conditions) が参照する
//! `ConditionSubject.factions` / `actor_values` / `base_actor_values` /
//! `permanent_actor_values` と、コンテキスト側の
//! `faction_combat_reactions` を、実レコード (NPC_ / CREA / FACT) から
//! 構築する。これまでビューアはこれらを空のまま渡していたため、
//! GetInFaction / GetFactionRank / GetActorValue 等の条件が
//! 常にデフォルト値で評価されていた。

use fo3_esm::actor_values::npc_actor_values;
use fo3_esm::records::{CreatureRecord, NpcRecord};
use fo3_esm::{EsmMasterContext, FormId};
use fo3_script::conditions::ConditionSubject;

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
    subject
}

/// CREA レコードから条件評価用の subject を構築する。
/// クリーチャーのアクター値は DATA (体力・攻撃力・SPECIAL) と
/// ACBS/AIDT の範囲で投入する (スキル導出は NPC 専用)。
pub fn creature_condition_subject(creature: &CreatureRecord) -> ConditionSubject {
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
    subject
}

/// ベース FormID から subject を引く (NPC → CREA の順)。
pub fn subject_for_base(master: &EsmMasterContext, base: FormId) -> ConditionSubject {
    if let Some(npc) = master.npc_map.get(&base) {
        npc_condition_subject(master, npc)
    } else if let Some(creature) = master.creature_map.get(&base) {
        creature_condition_subject(creature)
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
}
