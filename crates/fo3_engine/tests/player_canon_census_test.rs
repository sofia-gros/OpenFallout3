//! プレイヤー動作の正典センサスを固定する実データ回帰テスト
//! (2026-12-17、VAULT-ESCAPE-PLAYER-INVENTORY)。
//!
//! 固定する実測:
//! - 移動・AP・VATS 系 GMST はマージ済みロードオーダー
//!   (Fallout3.esm + DLC 5 本) の実値。移動速度 77 / 走行倍率 4 /
//!   スニーク倍率 0.57、AP = 65 + 2×AGI、VATS 被ダメージ倍率 0.1。
//! - ロコモーション経路表 (成人/子供/幼児/一人称クラス別) の
//!   全パスが出荷 BSA に実在する (S-PLR-1/2/3 修正後の固定。
//!   旧表は方向系・ジャンプ系が実在しないファイルを指して
//!   いた)。子供系・幼児系は方向 8 件のみが存在する。
//! - Vault 経路の武器の DNAM アニメーション種別: 素手 (Fists) 0、
//!   警棒 1、野球バット 2、10mm ピストル 3、BB 銃 5。
//!
//! 実データが無い環境ではスキップする。

use fo3_bsa::BsaArchive;
use fo3_engine::player::LocomotionState as L;
use fo3_esm::records::GmstValue;
use fo3_esm::EsmReader;
use std::collections::HashSet;
use std::path::Path;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";

fn merged_gmst() -> Option<std::collections::HashMap<String, GmstValue>> {
    let mut merged = std::collections::HashMap::new();
    for f in [
        "Fallout3.esm",
        "Anchorage.esm",
        "ThePitt.esm",
        "BrokenSteel.esm",
        "PointLookout.esm",
        "Zeta.esm",
    ] {
        let path = format!("{ESM_DIR}/{f}");
        if !Path::new(&path).exists() {
            continue;
        }
        let mut reader = EsmReader::open(&path).ok()?;
        let map = reader.read_gmst_map().ok()?;
        merged.extend(map);
    }
    if merged.is_empty() {
        None
    } else {
        Some(merged)
    }
}

fn gmst_f(map: &std::collections::HashMap<String, GmstValue>, key: &str) -> f32 {
    match map.get(key) {
        Some(GmstValue::Float(f)) => *f,
        Some(GmstValue::Int(i)) => *i as f32,
        other => panic!("{key} が数値 GMST として存在すること: {other:?}"),
    }
}

/// 移動速度と AP / VATS の基礎 GMST (マージ済み実測)。
#[test]
fn movement_and_vats_gmst_measured() {
    let Some(map) = merged_gmst() else { return };
    assert_eq!(gmst_f(&map, "FMOVEBASESPEED"), 77.0);
    assert_eq!(gmst_f(&map, "FMOVERUNMULT"), 4.0);
    assert_eq!(gmst_f(&map, "FMOVESNEAKMULT"), 0.57);
    assert_eq!(gmst_f(&map, "FMOVELEGCONDITIONMULT"), 0.9);
    assert_eq!(gmst_f(&map, "FMOVEONECRIPPLEDLEGSPEEDMULT"), 0.85);
    assert_eq!(gmst_f(&map, "FMOVETWOCRIPPLEDLEGSSPEEDMULT"), 0.75);
    assert_eq!(gmst_f(&map, "FAVDACTIONPOINTSBASE"), 65.0);
    assert_eq!(gmst_f(&map, "FAVDACTIONPOINTSMULT"), 2.0);
    assert_eq!(gmst_f(&map, "FACTIONPOINTSATTACKUNARMED"), 22.0);
    assert_eq!(gmst_f(&map, "FACTIONPOINTSATTACKONEHANDMELEE"), 15.0);
    assert_eq!(gmst_f(&map, "FACTIONPOINTSATTACKTWOHANDMELEE"), 30.0);
    assert_eq!(gmst_f(&map, "FACTIONPOINTSATTACKPISTOL"), 20.0);
    assert_eq!(gmst_f(&map, "FACTIONPOINTSATTACKRIFLE"), 25.0);
    assert_eq!(gmst_f(&map, "FACTIONPOINTSRELOAD"), 10.0);
    assert_eq!(gmst_f(&map, "FVATSPLAYERDAMAGEMULT"), 0.1);
    assert_eq!(gmst_f(&map, "FVATSPLAYERTIMEUPDATEMULT"), 6.0);
    assert_eq!(gmst_f(&map, "FVATSPLAYBACKDELAY"), 0.17);
    assert_eq!(gmst_f(&map, "FJUMPFALLHEIGHTMIN"), 600.0);
    assert_eq!(gmst_f(&map, "FJUMPFALLVELOCITYMIN"), 2785.0);
}

fn bsa_file_set() -> Option<HashSet<String>> {
    if !Path::new(BSA_PATH).exists() {
        return None;
    }
    let bsa = BsaArchive::open(BSA_PATH).ok()?;
    Some(bsa.list_files().iter().map(|f| f.to_lowercase()).collect())
}

/// ロコモーション経路表の実在センサス。S-PLR-1 / S-PLR-2 /
/// S-PLR-3 の修正後 (2026-12-17) は、全表の全パスが出荷 BSA に
/// 実在することを固定する (旧表が実在しないファイル指していた
/// ことの証拠は VAULT-ESCAPE-PLAYER-INVENTORY と git 履歴)。
#[test]
fn locomotion_path_census() {
    let Some(set) = bsa_file_set() else { return };
    let full = |rel: &str| format!("meshes\\{}", rel.to_lowercase());
    // 三人称・成人表: 全 20 状態のパスが実在する (方向系は
    // locomotion\male\、ジャンプ系は _male ルート)。
    for s in L::ALL {
        let p = full(s.kf_relative_path());
        assert!(set.contains(&p), "成人表 {s:?} のパス {p} が実在すること");
    }
    // jumpstart 相当のファイルは出荷データに存在しない
    // (JumpStart は mtjumploop.kf を使う規則の根拠)。
    assert!(!set.contains("meshes\\characters\\_male\\mtjumpstart.kf"));
    assert!(!set.contains("meshes\\characters\\_male\\locomotion\\male\\mtjumpstart.kf"));
    // 子供表: 方向 8 件のみ Some で全て実在、他は None。
    for s in L::ALL {
        match s.kf_relative_path_child() {
            Some(rel) => {
                assert!(s.is_directional(), "子供表は方向系のみ: {s:?}");
                let p = full(rel);
                assert!(set.contains(&p), "子供表 {s:?} のパス {p} が実在すること");
            }
            None => assert!(!s.is_directional(), "方向系 {s:?} に子供パスがあること"),
        }
    }
    // 幼児表 (一人称ツリー): 方向 8 件のみ Some で全て実在、他は None。
    for s in L::ALL {
        match s.kf_relative_path_toddler() {
            Some(rel) => {
                assert!(s.is_directional(), "幼児表は方向系のみ: {s:?}");
                let p = full(rel);
                assert!(set.contains(&p), "幼児表 {s:?} のパス {p} が実在すること");
            }
            None => assert!(!s.is_directional(), "方向系 {s:?} に幼児パスがあること"),
        }
    }
    // 一人称表: 全クラス (0..=9) × 全状態のパスが実在する。
    // 方向セットの無いクラスは mt 系統へのフォールバックで
    // 実在が保たれる。
    for class in 0..=9u32 {
        for s in L::ALL {
            let p = full(&s.kf_relative_path_first_person(class));
            assert!(
                set.contains(&p),
                "一人称表 class={class} {s:?} のパス {p} が実在すること"
            );
        }
    }
    // 一人称の Pip-Boy / 装備 / 攻撃クリップの実在 (棚卸しの固定)。
    for p in [
        "meshes\\characters\\_1stperson\\locomotion\\male\\pipboy.kf",
        "meshes\\characters\\_1stperson\\locomotion\\female\\pipboyfemale.kf",
        "meshes\\characters\\_1stperson\\pipboychild.kf",
        "meshes\\characters\\_1stperson\\1hpequip.kf",
        "meshes\\characters\\_1stperson\\1hpattack3.kf",
        "meshes\\characters\\_1stperson\\1hmattackpower.kf",
        "meshes\\characters\\_1stperson\\2hrhandgrip2_bbgun.kf",
    ] {
        assert!(set.contains(p), "{p} が実在すること");
    }
}

/// Vault 経路の武器の DNAM アニメーション種別 (実測)。
#[test]
fn vault_path_weapon_anim_types() {
    let path = format!("{ESM_DIR}/Fallout3.esm");
    if !Path::new(&path).exists() {
        return;
    }
    let mut reader = EsmReader::open(&path).expect("esm");
    let (weapons, _ammo) = reader.read_weapon_maps().expect("weap");
    let mut found: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for rec in weapons.values() {
        if let Some(edid) = &rec.editor_id {
            found.insert(edid.clone(), rec.weapon_type);
        }
    }
    assert_eq!(found.get("Fists"), Some(&0));
    assert_eq!(found.get("WeapPoliceBaton"), Some(&1));
    assert_eq!(found.get("WeapBaseballBat"), Some(&2));
    assert_eq!(found.get("Weap10mmPistol"), Some(&3));
    assert_eq!(found.get("CG02WeapBBGun"), Some(&5));
    assert_eq!(found.get("WeapBBGun"), Some(&5));
}
