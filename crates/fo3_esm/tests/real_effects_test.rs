//! Phase 10a 実データテスト: SPEL / MGEF / ENCH / EFSH / ALCH / INGR。
//!
//! 期待値は 2026-12-04 の Phase 10a 測定 (全 6 ESM の生バイト走査) から:
//! 総数 SPEL 207 / MGEF 202 / ENCH 139 / EFSH 68 / ALCH 83 / INGR 1、
//! 効果項目 (EFID) 総数 806 件 (798 件解決 + 8 件は出荷データに
//! 存在しない 0x0000014F への宙吊り参照)、項目条件 (CTDA)
//! 179 件、MGEF DATA 不変条件 (base cost 0.0 / projectile speed 1.0 /
//! school -1)、ENCH 型内訳 (weapon 38 / apparel 101)。

use fo3_esm::actor_values::ActorValueSet;
use fo3_esm::effects::{apply_ingestible, classify, is_script_effect, resolve_effects, EffectLayer};
use fo3_esm::load_order::LoadOrder;
use fo3_esm::master::EsmMasterContext;
use fo3_esm::{EffectItem, EsmReader, FormId};
use std::path::PathBuf;

const ESM_FILES: [&str; 6] = [
    "Fallout3.esm",
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
];

fn data_dir() -> PathBuf {
    PathBuf::from(r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data")
}

fn load_ctx(file: &str) -> Option<EsmMasterContext> {
    let path = data_dir().join(file);
    if !path.exists() {
        return None;
    }
    let mut reader = EsmReader::open(&path).ok()?;
    EsmMasterContext::load_from_reader(&mut reader).ok()
}

/// 総数センサス (Phase 0/10a 測定と一致すること)。
#[test]
fn effect_record_totals_match_census() {
    let dir = data_dir();
    if !dir.exists() {
        return;
    }
    let (mut spel, mut mgef, mut ench, mut efsh, mut alch, mut ingr) =
        (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    for file in ESM_FILES {
        let mut reader = EsmReader::open(dir.join(file)).unwrap();
        let (s, m, e, f, a, i) = reader.read_effect_maps().unwrap();
        spel += s.len();
        mgef += m.len();
        ench += e.len();
        efsh += f.len();
        alch += a.len();
        ingr += i.len();
    }
    assert_eq!(spel, 207, "SPEL total");
    assert_eq!(mgef, 202, "MGEF total");
    assert_eq!(ench, 139, "ENCH total");
    assert_eq!(efsh, 68, "EFSH total");
    assert_eq!(alch, 83, "ALCH total");
    assert_eq!(ingr, 1, "INGR total");
}

/// 全効果項目 (806 件) の解決センサス: 798 件が定義済み MGEF に解決し、
/// 残り 8 件は全て EFID 0x0000014F への参照で、この FormID のレコードは
/// 出荷データのどこにも存在しない (バニラ薬物 8 件が持つ中毒タイマー
/// 項目の宙吊り参照 — 原典データ自体の性質であり、落とさず数える)。
/// 項目条件は 179 件。SPEL の cost/level は全件 0、addiction 型 SPEL は
/// 10 件。ENCH の型内訳と charge/cost 0 も検証する。
#[test]
fn all_effect_items_resolve_to_mgef() {
    let dir = data_dir();
    if !dir.exists() {
        return;
    }
    let paths: Vec<PathBuf> = ESM_FILES.iter().map(|f| dir.join(f)).collect();
    let order = LoadOrder::from_paths(&paths).unwrap();
    let merged = EsmMasterContext::load_from_load_order(&order).unwrap();

    let mut items = 0usize;
    let mut conditions = 0usize;
    let mut unresolved_ids: Vec<FormId> = Vec::new();
    let mut addiction_spells = 0usize;
    let (mut ench_weapon, mut ench_apparel) = (0usize, 0usize);
    for (idx, file) in ESM_FILES.iter().enumerate() {
        let mut reader = EsmReader::open(dir.join(file)).unwrap();
        let (spells, _m, enchs, _f, alchs, ingrs) = reader.read_effect_maps().unwrap();
        let mut check = |list: &[EffectItem]| {
            for item in list {
                items += 1;
                conditions += item.conditions.len();
                let global = order
                    .globalize(idx, item.effect_id)
                    .unwrap_or(item.effect_id);
                if !merged.magic_effect_map.contains_key(&global) {
                    unresolved_ids.push(item.effect_id);
                }
            }
        };
        for spel in spells.values() {
            check(&spel.effects);
            let spit = spel.spit.as_ref().expect("SPEL without SPIT");
            assert_eq!(spit.cost, 0);
            assert_eq!(spit.level, 0);
            if spit.spell_type == fo3_esm::SPELL_TYPE_ADDICTION {
                addiction_spells += 1;
            }
        }
        for ench in enchs.values() {
            check(&ench.effects);
            let enit = ench.enit.as_ref().expect("ENCH without ENIT");
            assert_eq!(enit.charge, 0);
            assert_eq!(enit.cost, 0);
            match enit.ench_type {
                fo3_esm::ENCH_TYPE_WEAPON => ench_weapon += 1,
                fo3_esm::ENCH_TYPE_APPAREL => ench_apparel += 1,
                other => panic!("unexpected ENCH type {other}"),
            }
        }
        for alch in alchs.values() {
            check(&alch.effects);
        }
        for ingr in ingrs.values() {
            check(&ingr.effects);
        }
    }
    assert_eq!(items, 806, "total effect items");
    assert_eq!(conditions, 179, "total item conditions");
    // 宙吊り参照は 8 件、全て 0x0000014F (出荷データに存在しない)。
    assert_eq!(unresolved_ids.len(), 8, "dangling EFIDs");
    assert!(
        unresolved_ids.iter().all(|id| id.0 & 0x00FF_FFFF == 0x14F),
        "unexpected dangling EFIDs: {unresolved_ids:?}"
    );
    assert_eq!(addiction_spells, 10, "addiction-type SPELs");
    assert_eq!(ench_weapon, 38);
    assert_eq!(ench_apparel, 101);
}

/// MGEF DATA の不変条件と、EFSH / SOUN 参照の解決 (Fallout3.esm)。
#[test]
fn mgef_data_invariants_and_refs() {
    let Some(ctx) = load_ctx("Fallout3.esm") else {
        return;
    };
    let mut with_data = 0usize;
    for mgef in ctx.magic_effect_map.values() {
        let data = mgef.data.as_ref().expect("MGEF without DATA");
        with_data += 1;
        assert_eq!(data.base_cost, 0.0);
        assert_eq!(data.projectile_speed, 1.0);
        assert_eq!(data.school, -1);
        for shader in [data.effect_shader, data.object_shader] {
            if shader.0 != 0 {
                assert!(
                    ctx.effect_shader_map.contains_key(&shader),
                    "MGEF {} shader ref unresolved",
                    mgef.edid
                );
            }
        }
        if data.casting_sound.0 != 0 {
            assert!(
                ctx.soun_map.contains_key(&data.casting_sound),
                "MGEF {} casting sound unresolved",
                mgef.edid
            );
        }
    }
    assert_eq!(with_data, ctx.magic_effect_map.len());
}

/// EFSH DATA の長さ分布 (308 が正規形、短形は末尾切り捨て)。
#[test]
fn efsh_data_shapes() {
    let dir = data_dir();
    if !dir.exists() {
        return;
    }
    let mut full = 0usize;
    let mut total = 0usize;
    for file in ESM_FILES {
        let mut reader = EsmReader::open(dir.join(file)).unwrap();
        let (_s, _m, _e, efshs, _a, _i) = reader.read_effect_maps().unwrap();
        for efsh in efshs.values() {
            total += 1;
            let data = efsh.data.as_ref().expect("EFSH without DATA");
            assert!(data.membrane.is_some(), "membrane block missing");
            assert!(data.particle.is_some(), "particle block missing");
            if data.raw.len() == 308 {
                full += 1;
            }
            assert!(
                [224usize, 244, 248, 284, 300, 308].contains(&data.raw.len()),
                "unexpected EFSH DATA length {}",
                data.raw.len()
            );
        }
    }
    assert_eq!(total, 68);
    assert_eq!(full, 56, "canonical 308-byte EFSH count");
}

/// 分類の実例 (Fallout3.esm): 敵性はダメージプール、回復系は負の
/// ダメージプール、薬物増強は正の修正プール、中毒症状は負の修正プール、
/// スクリプト/専用アーキタイプは継ぎ目。
#[test]
fn classification_exemplars() {
    let Some(ctx) = load_ctx("Fallout3.esm") else {
        return;
    };
    let class_of = |edid: &str| {
        let (fid, mgef) = ctx
            .magic_effect_map
            .iter()
            .find(|(_, m)| m.edid == edid)
            .unwrap_or_else(|| panic!("MGEF {edid} not found"));
        let item = EffectItem {
            effect_id: *fid,
            magnitude: 10,
            area: 0,
            duration: 60,
            range: 0,
            actor_value: -1,
            conditions: Vec::new(),
        };
        let items = [item];
        let (resolved, unresolved) = resolve_effects(&ctx, &items);
        assert_eq!(unresolved, 0);
        let _ = mgef;
        classify(&resolved[0])
    };
    // FireDamage: hostile value modifier on Health (AV via MGEF = 16).
    let app = class_of("FireDamage").expect("FireDamage unclassified");
    assert_eq!(app.layer, EffectLayer::DamagePool);
    assert_eq!(app.signed_magnitude, 10);
    assert_eq!(app.actor_value, 16);
    // RestoreHealth: no hostile/detrimental/recover bits → restore.
    let app = class_of("RestoreHealth").expect("RestoreHealth unclassified");
    assert_eq!(app.layer, EffectLayer::DamagePool);
    assert_eq!(app.signed_magnitude, -10);
    // ChemIncHealthBuffout: Recover bit → positive modifier.
    let app = class_of("ChemIncHealthBuffout").expect("ChemIncHealthBuffout unclassified");
    assert_eq!(app.layer, EffectLayer::ModifierPool);
    assert_eq!(app.signed_magnitude, 10);
    // AddictRedCHBuffout: Detrimental bit → negative modifier.
    let app = class_of("AddictRedCHBuffout").expect("AddictRedCHBuffout unclassified");
    assert_eq!(app.layer, EffectLayer::ModifierPool);
    assert_eq!(app.signed_magnitude, -10);
    // Paralysis (archetype 24) is a seam.
    assert!(class_of("Paralysis").is_none());
    // Script archetype (1) is a seam, flagged by is_script_effect.
    let (fid, _) = ctx
        .magic_effect_map
        .iter()
        .find(|(_, m)| m.edid == "MS13RemoveCollarEffect")
        .expect("script MGEF not found");
    let item = EffectItem {
        effect_id: *fid,
        magnitude: 0,
        area: 0,
        duration: 0,
        range: 0,
        actor_value: -1,
        conditions: Vec::new(),
    };
    let items = [item];
    let (resolved, _) = resolve_effects(&ctx, &items);
    assert!(is_script_effect(&resolved[0]));
    assert!(classify(&resolved[0]).is_none());
}

/// Stimpak の実データ形: 2 項目 (magnitude 30/36、両方 AV 16)、
/// 各項目に条件 1 件 (回復量の Medicine 閾値バリアント)。
#[test]
fn stimpak_effect_shape() {
    let Some(ctx) = load_ctx("Fallout3.esm") else {
        return;
    };
    let stimpak = ctx
        .alch_map
        .values()
        .find(|a| a.editor_id.as_deref() == Some("Stimpak"))
        .expect("Stimpak not found");
    assert_eq!(stimpak.effects.len(), 2);
    let mags: Vec<i32> = stimpak.effects.iter().map(|e| e.magnitude).collect();
    assert_eq!(mags, vec![30, 36]);
    for effect in &stimpak.effects {
        assert_eq!(effect.actor_value, 16, "Health");
        assert_eq!(effect.conditions.len(), 1);
    }
    let cmps: Vec<f32> = stimpak
        .effects
        .iter()
        .map(|e| e.conditions[0].comparison_value)
        .collect();
    assert_eq!(cmps, vec![0.0, 1.0]);
    // 消費音は SOUN に解決する。
    let sound = stimpak.consume_sound.expect("Stimpak consume sound");
    assert!(ctx.soun_map.contains_key(&sound));
    assert!(stimpak.addiction_spel.is_none());
}

/// Buffout の摂取シナリオ: 効果 4 件 (ST+2 / EN+3 / Health+60 /
/// 中毒タイマー) が AV セットへ入り、中毒ロール成功で addiction
/// SPEL が適用される。タイマー項目の EFID 0x0000014F は出荷データに
/// 存在しない宙吊り参照であり、unresolved として数えられる
/// (原典でも中毒は ENIT の addiction spell + chance で駆動される)。
#[test]
fn buffout_ingestion_scenario() {
    let Some(ctx) = load_ctx("Fallout3.esm") else {
        return;
    };
    let buffout = ctx
        .alch_map
        .values()
        .find(|a| a.editor_id.as_deref() == Some("Buffout"))
        .expect("Buffout not found");
    assert_eq!(buffout.effects.len(), 4);
    let avs: Vec<i32> = buffout.effects.iter().map(|e| e.actor_value).collect();
    assert_eq!(avs, vec![5, 7, 16, -1]);
    let addiction_id = buffout.addiction_spel.expect("Buffout addiction spell");
    let addiction_spell = ctx
        .spell_map
        .get(&addiction_id)
        .expect("addiction spell unresolved");
    assert_eq!(
        addiction_spell.spit.as_ref().unwrap().spell_type,
        fo3_esm::SPELL_TYPE_ADDICTION
    );
    assert!((buffout.addiction_chance - 0.1).abs() < 1e-6);

    // 中毒成立時: WithdrawalBuffout (ST-1 / EN-1, 実データ) が即時に
    // 重なるため、正味は ST +1 / EN +2 / Health +60 になる。
    let mut av = ActorValueSet::new();
    let outcome = apply_ingestible(&ctx, &mut av, buffout, 0.05, |_| true);
    assert_eq!(
        av.temp_mods.get(&5).copied().unwrap_or(0.0),
        1.0,
        "Strength +2 chem, -1 withdrawal"
    );
    assert_eq!(
        av.temp_mods.get(&7).copied().unwrap_or(0.0),
        2.0,
        "Endurance +3 chem, -1 withdrawal"
    );
    assert_eq!(
        av.temp_mods.get(&16).copied().unwrap_or(0.0),
        60.0,
        "Health modifier +60"
    );
    assert_eq!(
        outcome.applied.unresolved, 1,
        "addiction timer item dangles to nonexistent 0x0000014F"
    );
    assert_eq!(outcome.applied.unmodelled, 0);
    let (_, addiction) = outcome.addiction.expect("addiction should trigger");
    assert_eq!(addiction.timed.len(), 2, "two withdrawal modifiers");

    // ロール失敗では中毒せず、薬効のみが残る。
    let mut av2 = ActorValueSet::new();
    let outcome2 = apply_ingestible(&ctx, &mut av2, buffout, 0.5, |_| true);
    assert!(outcome2.addiction.is_none());
    assert_eq!(av2.temp_mods.get(&5).copied().unwrap_or(0.0), 2.0);
    assert_eq!(av2.temp_mods.get(&7).copied().unwrap_or(0.0), 3.0);
    assert_eq!(av2.temp_mods.get(&16).copied().unwrap_or(0.0), 60.0);
}

/// ALCH の中毒参照センサス: 17 件が type 10 の SPEL に解決し、
/// 消費音 82 件が SOUN に解決する。
#[test]
fn alch_addiction_and_sound_census() {
    let dir = data_dir();
    if !dir.exists() {
        return;
    }
    let paths: Vec<PathBuf> = ESM_FILES.iter().map(|f| dir.join(f)).collect();
    let order = LoadOrder::from_paths(&paths).unwrap();
    let merged = EsmMasterContext::load_from_load_order(&order).unwrap();
    let mut addictions = 0usize;
    let mut sounds = 0usize;
    for (idx, file) in ESM_FILES.iter().enumerate() {
        let mut reader = EsmReader::open(dir.join(file)).unwrap();
        let (_s, _m, _e, _f, alchs, _i) = reader.read_effect_maps().unwrap();
        for alch in alchs.values() {
            if let Some(spel) = alch.addiction_spel {
                addictions += 1;
                let global = order.globalize(idx, spel).unwrap_or(spel);
                let spell = merged
                    .spell_map
                    .get(&global)
                    .expect("addiction spell unresolved");
                assert_eq!(
                    spell.spit.as_ref().unwrap().spell_type,
                    fo3_esm::SPELL_TYPE_ADDICTION
                );
            }
            if let Some(sound) = alch.consume_sound {
                sounds += 1;
                let global = order.globalize(idx, sound).unwrap_or(sound);
                assert!(
                    merged.soun_map.contains_key(&global),
                    "consume sound unresolved"
                );
            }
        }
    }
    assert_eq!(addictions, 17);
    assert_eq!(sounds, 82);
}
