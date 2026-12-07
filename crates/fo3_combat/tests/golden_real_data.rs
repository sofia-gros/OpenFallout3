//! 実データ差分テスト (Phase 7)。
//!
//! GOTY のロードオーダー (6 ESM) を実際に読み、独立実装
//! (golden_gen.py が PHASE7-SPEC.md から生成した golden) と全武器の
//! 紙面ダメージ / V.A.T.S. 数値を突き合わせる。
//! ESM が見つからない環境ではスキップする (FO3_DATA_DIR で上書き可能)。

use std::collections::HashMap;
use std::path::PathBuf;

use fo3_combat::damage::PaperDamageInput;
use fo3_combat::state::av;
use fo3_combat::{
    attack_ap_cost, paper_damage, vats_hit_chance, AvSet, CombatSettings, ScriptedRng,
    VatsChanceInput, VatsWeapon, WeaponAttack,
};
use fo3_esm::{EsmMasterContext, FormId, LoadOrder};

const PLUGINS: [&str; 6] = [
    "Fallout3.esm",
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
];

fn load_ctx() -> Option<(EsmMasterContext, LoadOrder)> {
    let dir = std::env::var("FO3_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data")
        });
    let paths: Vec<PathBuf> = PLUGINS.iter().map(|p| dir.join(p)).collect();
    if paths.iter().any(|p| !p.exists()) {
        return None;
    }
    let order = LoadOrder::from_paths(&paths).expect("load order");
    let ctx = EsmMasterContext::load_from_load_order(&order).expect("context load");
    Some((ctx, order))
}

/// golden 攻撃者: 支配スキル = グリッド値、腕コンディション 100、AV17/56 = 0。
fn golden_attacker(skill_av: u32, skill: f32) -> AvSet {
    AvSet::new()
        .set(skill_av, skill)
        .set(av::LEFT_ATTACK_CONDITION, 100.0)
        .set(av::RIGHT_ATTACK_CONDITION, 100.0)
        .set(av::MELEE_DAMAGE, 0.0)
        .set(av::UNARMED_DAMAGE, 0.0)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3 + 1e-3 * b.abs()
}

/// レコード内部の参照 (ローカル空間) を全体空間へ変換して解決する。
fn resolve_weapon<'c>(
    ctx: &'c EsmMasterContext,
    order: &LoadOrder,
    global: FormId,
    cond: f32,
) -> (WeaponAttack, &'c fo3_esm::WeapRecord) {
    let rec = ctx
        .weapon_map
        .get(&global)
        .unwrap_or_else(|| panic!("weapon {:08x} missing from context", global.0));
    let origin = order.origin_of(global).expect("origin");
    let resolve = |local: FormId| order.globalize(origin, local);
    let ammo = rec
        .ammo_id
        .and_then(|l| resolve(l))
        .and_then(|g| ctx.ammo_map.get(&g));
    let proj_id = rec
        .projectile_override
        .or_else(|| rec.dnam.as_ref().map(|d| d.projectile))
        .and_then(|l| resolve(l));
    let proj = proj_id.and_then(|g| ctx.projectile_map.get(&g));
    let mut w = WeaponAttack::from_record(rec, cond, ammo, proj);
    w.is_fists_form = global.0 == 0x0000_01F4;
    (w, rec)
}

#[test]
fn paper_damage_matches_independent_golden() {
    let Some((ctx, order)) = load_ctx() else {
        eprintln!("Fallout 3 GOTY data not found; skipping real-data differential test");
        return;
    };
    let settings = CombatSettings::from_gmst_map(&ctx.gmst_map);
    // 設定が実データから引けていることの確認 (ESM 値)
    assert_eq!(settings.get("fDamageSkillBase"), 0.5);
    assert_eq!(settings.get("fDamageGunWeapCondMult"), 0.34);
    assert!(
        ctx.weapon_map.len() >= 290,
        "weapons: {}",
        ctx.weapon_map.len()
    );

    let golden = include_str!("golden_paper_damage.tsv");
    let mut checked = 0usize;
    for line in golden.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let formid = FormId(u32::from_str_radix(cols[0], 16).unwrap());
        let skill: f32 = cols[2].parse().unwrap();
        let cond: f32 = cols[3].parse().unwrap();
        let expected: f32 = cols[4].parse().unwrap();
        let (w, _rec) = resolve_weapon(&ctx, &order, formid, cond);
        let attacker = golden_attacker(w.skill_av, skill);
        let input = PaperDamageInput {
            attacker: Some(&attacker),
            weapon: Some(&w),
            external_mult: 1.0,
            skip_effect: false,
            unarmed_cond_base: 0.0,
            unarmed_cond_mult: 0.0,
            bonus_add: 0.0,
            skill_scale: 0.01,
            default_skill: 0.0,
            final_scale_value: 1.0,
            final_scale_blocked: false,
        };
        let got = paper_damage(&input, &settings);
        assert!(
            close(got, expected),
            "paper damage mismatch {} skill={skill} cond={cond}: rust={got} golden={expected}",
            cols[1]
        );
        checked += 1;
    }
    assert!(checked >= 290 * 9, "checked {checked}");
}

#[test]
fn vats_matches_independent_golden() {
    let Some((ctx, order)) = load_ctx() else {
        eprintln!("Fallout 3 GOTY data not found; skipping real-data differential test");
        return;
    };
    let settings = CombatSettings::from_gmst_map(&ctx.gmst_map);
    let golden = include_str!("golden_vats.tsv");
    let mut ap_checked: HashMap<u32, f32> = HashMap::new();
    let mut chance_checked = 0usize;
    for line in golden.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let formid = FormId(u32::from_str_radix(cols[0], 16).unwrap());
        let ap_expected: f32 = cols[2].parse().unwrap();
        let dist: f32 = cols[3].parse().unwrap();
        let spread: f32 = cols[4].parse().unwrap();
        let chance_expected: f32 = cols[5].parse().unwrap();
        let (w, _rec) = resolve_weapon(&ctx, &order, formid, 1.0);
        if let std::collections::hash_map::Entry::Vacant(e) = ap_checked.entry(formid.0) {
            let ap = attack_ap_cost(&w, &settings);
            assert!(
                close(ap, ap_expected),
                "AP mismatch {}: rust={ap} golden={ap_expected}",
                cols[1]
            );
            e.insert(ap);
        }
        // golden scenario: governing skill 50, arm conditions 100,
        // weapon condition 1.0, ammo chance 1.0 (no ammo object),
        // target bound 120, no target object (not destructible, not
        // thrown, no stealth values), no explosion component, weapon
        // range not limited, spread bonus 0.
        let attacker = golden_attacker(w.skill_av, 50.0);
        let vw = VatsWeapon {
            weapon_type: w.weapon_type as i8,
            explosion_proximity: None,
            range: w.range_base,
            spread,
            limited_range: false,
            skill_av: w.skill_av,
        };
        let input = VatsChanceInput {
            attacker: &attacker,
            target: None,
            weapon: Some(&vw),
            spread_bonus: 0.0,
            ammo_count: None,
            mod_ammo_count: None,
            weapon_condition: 1.0,
            distance: dist,
            target_bound_size: 120.0,
            chance_log: None,
        };
        let got = vats_hit_chance(&input, &settings);
        assert!(
            close(got, chance_expected),
            "VATS chance mismatch {} dist={dist} spread={spread}: rust={got} golden={chance_expected}",
            cols[1]
        );
        chance_checked += 1;
    }
    assert!(ap_checked.len() >= 290, "ap checked {}", ap_checked.len());
    assert!(chance_checked >= 290 * 4, "chance checked {chance_checked}");
}

#[test]
fn weapon_parser_reads_real_damage() {
    let Some((ctx, _order)) = load_ctx() else {
        eprintln!("Fallout 3 GOTY data not found; skipping real-data differential test");
        return;
    };
    // 旧パーサのバグ (Oblivion 形式) では全武器ダメージが 0 だった。
    // 実測アンカー: アサルトライフル 8, スナイパー 40, 10mm ピストル 9。
    let by_edid = |edid: &str| {
        ctx.weapon_map
            .values()
            .find(|w| w.editor_id.as_deref() == Some(edid))
    };
    let ar = by_edid("WeapAssaultRifle").expect("assault rifle");
    assert_eq!(ar.damage, 8);
    assert_eq!(ar.clip_size, 24);
    let sr = by_edid("WeapSniperRifle").expect("sniper rifle");
    assert_eq!(sr.damage, 40);
    let dnam = sr.dnam.as_ref().expect("sniper dnam");
    assert_eq!(dnam.vats_ap_cost, 38.0);
    assert_eq!(dnam.min_spread, 0.0);
    assert_eq!(dnam.max_spread, 1.0);
    let pistol = by_edid("Weap10mmPistol").expect("10mm pistol");
    assert_eq!(pistol.damage, 9);
}
