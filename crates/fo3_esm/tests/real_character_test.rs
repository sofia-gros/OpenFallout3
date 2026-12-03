//! Phase 9 実データ統合テスト: キャラクター系レコード群・AV 導出・
//! 派閥反応を、原典 Fallout 3 GOTY の実 ESM に対して検証する。
//!
//! データが無い環境ではスキップする (既存の real_esm_test.rs と同じ流儀)。
//! 期待値は全て実測:
//! - 型別総数 (6 ESM 合計) は diff-harness の esm モード実測値。
//! - AV 導出の一致率は NPC 人口 1,621 体 / 21,073 位置での実測
//!   (最頻残差は全 13 位置で 0、未タグ完全一致 88.9%、全体 82.1%)。
//! - 派閥反応は実データの名前付きペアで意味論を確定したもの。

use std::collections::HashMap;
use std::path::PathBuf;

use fo3_esm::actor_values::{
    av_index_of, derive_player_health, npc_actor_values, AvFormulaConstants,
    SKILL_AV_INDICES, SKILL_POS_THROWING,
};
use fo3_esm::faction::{REACTION_ALLY, REACTION_ENEMY, REACTION_FRIEND, REACTION_NEUTRAL};
use fo3_esm::master::EsmMasterContext;
use fo3_esm::reader::EsmReader;
use fo3_esm::types::FormId;

fn data_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data");
    if dir.join("Fallout3.esm").exists() {
        Some(dir)
    } else {
        None
    }
}

const ESM_FILES: [&str; 6] = [
    "Fallout3.esm",
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
];

fn load_ctx(file: &str) -> Option<EsmMasterContext> {
    let dir = data_dir()?;
    let path = dir.join(file);
    let mut reader = EsmReader::open(&path).ok()?;
    EsmMasterContext::load_from_reader(&mut reader).ok()
}

/// 型別総数 (6 ESM 合計) がハーネス実測と一致する。
#[test]
fn character_record_totals_match_harness() {
    let Some(dir) = data_dir() else { return };
    let (mut race, mut avif, mut perk, mut fact, mut clas, mut eyes, mut hdpt, mut vtyp) =
        (0, 0, 0, 0, 0, 0, 0, 0);
    for file in ESM_FILES {
        let path = dir.join(file);
        let Ok(mut reader) = EsmReader::open(&path) else {
            continue;
        };
        let Ok(maps) = reader.read_character_maps() else {
            continue;
        };
        race += maps.0.len();
        avif += maps.1.len();
        perk += maps.2.len();
        fact += maps.3.len();
        clas += maps.4.len();
        eyes += maps.5.len();
        hdpt += maps.6.len();
        vtyp += maps.7.len();
    }
    assert_eq!(race, 30, "RACE total");
    assert_eq!(avif, 60, "AVIF total");
    assert_eq!(perk, 115, "PERK total");
    assert_eq!(fact, 451, "FACT total");
    assert_eq!(clas, 55, "CLAS total");
    assert_eq!(eyes, 12, "EYES total");
    assert_eq!(hdpt, 61, "HDPT total");
    assert_eq!(vtyp, 131, "VTYP total");
}

/// AVIF 60 件全てが EDID で引け、主要インデックスが相関投票と一致する。
#[test]
fn avif_registry_and_index_table() {
    let Some(ctx) = load_ctx("Fallout3.esm") else {
        return;
    };
    assert_eq!(ctx.actor_value_map.len(), 60);
    // 投票確定アンカー
    assert_eq!(av_index_of("Strength"), Some(5));
    assert_eq!(av_index_of("Luck"), Some(11));
    assert_eq!(av_index_of("Health"), Some(16));
    assert_eq!(av_index_of("AVHealth"), Some(16)); // EDID 形式も受ける
    assert_eq!(av_index_of("Karma"), Some(23));
    assert_eq!(av_index_of("Barter"), Some(32));
    assert_eq!(av_index_of("Repair"), Some(39));
    assert_eq!(av_index_of("Unarmed"), Some(45));
    assert_eq!(av_index_of("Variable01"), Some(62));
    assert_eq!(av_index_of("Variable10"), Some(71));
    // スキル範囲 32..=45 が DNAM 順と一致
    for (i, idx) in SKILL_AV_INDICES.iter().enumerate() {
        assert_eq!(*idx, 32 + i as u32);
    }
    // GMST 定数が実データと一致する
    let k = AvFormulaConstants::from_gmst(&ctx.gmst_map);
    assert_eq!(k, AvFormulaConstants::canonical());
}

/// 自動計算 NPC 人口に対するスキル導出の実測一致率を再現する。
#[test]
fn npc_skill_derivation_population_rates() {
    // 位置ごとの残差ヒストグラムと一致カウンタ
    let mut residual_hist: [HashMap<i32, u32>; 14] = Default::default();
    let (mut untagged_hit, mut untagged_total) = (0u32, 0u32);
    let (mut all_hit, mut all_total) = (0u32, 0u32);
    let mut npcs = 0u32;
    for file in ESM_FILES {
        let Some(ctx) = load_ctx(file) else { continue };
        for npc in ctx.npc_map.values() {
            let auto_calc = npc
                .base_data
                .map(|b| b.flags & fo3_esm::actor_values::ACBS_FLAG_AUTO_CALC != 0)
                .unwrap_or(false);
            if !auto_calc {
                continue;
            }
            let Some(stored) = &npc.skill_values else {
                continue;
            };
            npcs += 1;
            let derived = npc_actor_values(&ctx, npc);
            let tags: Vec<u32> = npc
                .class
                .and_then(|c| ctx.class_map.get(&c))
                .and_then(|rec| rec.data)
                .map(|d| {
                    d.tag_skills
                        .iter()
                        .filter(|t| (32..=45).contains(*t))
                        .map(|t| *t as u32)
                        .collect()
                })
                .unwrap_or_default();
            for (pos, av) in SKILL_AV_INDICES.iter().enumerate() {
                if pos == SKILL_POS_THROWING {
                    continue; // 形骸スキルは導出式を持たない
                }
                let dv = derived.base_value(*av) as i32;
                let sv = stored.skills[pos] as i32;
                *residual_hist[pos].entry(sv - dv).or_insert(0) += 1;
                all_total += 1;
                if sv == dv {
                    all_hit += 1;
                }
                if !tags.contains(av) {
                    untagged_total += 1;
                    if sv == dv {
                        untagged_hit += 1;
                    }
                }
            }
        }
    }
    if npcs == 0 {
        return; // データ無し
    }
    // 実測人口 (1,621 体) と同規模であること
    assert!(npcs > 1500, "auto-calc population {npcs}");
    // 全 13 位置で最頻残差が 0
    for (pos, hist) in residual_hist.iter().enumerate() {
        if pos == SKILL_POS_THROWING {
            continue;
        }
        let mode = hist.iter().max_by_key(|(_, c)| *c).map(|(r, _)| *r);
        assert_eq!(mode, Some(0), "position {pos} mode residual");
    }
    let untagged_rate = untagged_hit as f64 / untagged_total as f64;
    let all_rate = all_hit as f64 / all_total as f64;
    assert!(
        untagged_rate >= 0.85,
        "untagged exact rate {untagged_rate:.3} (measured 0.889)"
    );
    assert!(
        all_rate >= 0.80,
        "overall exact rate {all_rate:.3} (measured 0.821)"
    );
}

/// プレイヤー NPC レコードと体力式。
#[test]
fn player_record_and_health_formula() {
    let Some(ctx) = load_ctx("Fallout3.esm") else {
        return;
    };
    let player = ctx
        .npc_map
        .get(&FormId(0x0000_0007))
        .expect("Player NPC record");
    let stats = player.stats.as_ref().expect("Player DATA");
    assert_eq!(stats.base_health, 100);
    assert_eq!(stats.special, [5, 5, 5, 5, 5, 5, 5]);
    // レベル 1 / End 5 の開始体力は 200
    assert_eq!(derive_player_health(100, 5, 1), 200.0);
    // 非自動計算なので npc_actor_values の体力は基礎体力そのまま
    let set = npc_actor_values(&ctx, player);
    assert_eq!(set.base_value(av_index_of("Health").unwrap()), 100.0);
}

/// 派閥反応の意味論を実データの名前付きペアで検証する。
#[test]
fn faction_reactions_over_real_data() {
    let Some(ctx) = load_ctx("Fallout3.esm") else {
        return;
    };
    let by_edid = |edid: &str| -> FormId {
        ctx.faction_map
            .values()
            .find(|f| f.edid.eq_ignore_ascii_case(edid))
            .map(|f| f.form_id)
            .unwrap_or_else(|| panic!("faction {edid} not found"))
    };
    let player = by_edid("PlayerFaction");
    // 同一派閥 = Ally
    assert_eq!(ctx.faction_combat_reaction(player, player), REACTION_ALLY);
    // プレイヤーを憎む派閥 = Enemy
    let hate = by_edid("MS13HatePlayerFaction");
    assert_eq!(ctx.faction_combat_reaction(hate, player), REACTION_ENEMY);
    // 商人派閥 → プレイヤー = Neutral
    let trader = by_edid("TraderFaction");
    assert_eq!(ctx.faction_combat_reaction(trader, player), REACTION_NEUTRAL);
    // フォロワー派閥 → プレイヤー = Friend
    let follower = by_edid("FollowerFaction");
    assert_eq!(ctx.faction_combat_reaction(follower, player), REACTION_FRIEND);
    // 一括マップにも同じ関係が入る
    let map = ctx.build_faction_combat_reactions();
    assert_eq!(map.get(&(hate, player)), Some(&REACTION_ENEMY));
    // ランク称号: BrotherhoodSteelFaction は 0=Squire, 1=Knight (実測)
    let bos = ctx
        .faction_map
        .get(&by_edid("BrotherhoodSteelFaction"))
        .unwrap();
    assert_eq!(bos.rank_title(0, false), Some("Squire"));
    assert_eq!(bos.rank_title(1, false), Some("Knight"));
}

/// PERK / RACE のスポットチェック (実測値)。
#[test]
fn perk_and_race_spot_checks() {
    let Some(ctx) = load_ctx("Fallout3.esm") else {
        return;
    };
    let chemist = ctx
        .perk_map
        .values()
        .find(|p| p.edid.eq_ignore_ascii_case("Chemist"))
        .expect("Chemist perk");
    let data = chemist.data.expect("Chemist DATA");
    assert_eq!(data.min_level, 14);
    assert_eq!(data.playable, 1);
    // スクリプトブロック (SCHR/SCDA/SCTX) を持つパークは実データで
    // Cannibal / RoboticsExpert / MisterSandman の 3 件のみ (実測)。
    let cannibal = ctx
        .perk_map
        .values()
        .find(|p| p.edid.eq_ignore_ascii_case("Cannibal"))
        .expect("Cannibal perk");
    assert!(cannibal.script.is_some(), "Cannibal carries a script block");
    let with_scripts = ctx.perk_map.values().filter(|p| p.script.is_some()).count();
    assert_eq!(with_scripts, 3);

    let caucasian = ctx
        .race_map
        .values()
        .find(|r| r.edid.eq_ignore_ascii_case("Caucasian"))
        .expect("Caucasian race");
    assert_eq!(
        caucasian.voice_types,
        Some([FormId(0x2D), FormId(0x2E)])
    );
    assert_eq!(caucasian.older_race, Some(FormId(0x42C3)));
    assert_eq!(caucasian.younger_race, Some(FormId(0x42C2)));
    assert!(caucasian.facegen_male.geometry_symmetric.is_some());
    assert!(caucasian.facegen_male.texture_symmetric.is_some());
}
