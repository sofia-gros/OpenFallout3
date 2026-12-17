//! Step 18: NPC の目が真っ黒になる問題の回帰テスト。
//!
//! 原因 (実データで確定): アクター組み立てが目・歯・舌パーツに
//! BSA 内に存在しないファイル名 (eyelleft.nif / eyelright.nif /
//! teethupper.nif / teethlower.nif / tongue.nif) を指定していたため、
//! パーツが無言で欠落し、眼窩が空洞になっていた。実在名は
//! RACE レコードの頭部部位リスト (INDX 6=左目, 7=右目 等) が持ち、
//! 目テクスチャは NPC の ENAM → EYES レコードの ICON が決める
//! (原典 exe 0x00559110 の目テクスチャ差し替え、既定は EyeDefault)。
//!
//! 本テストは GPU を使わず、部位パス解決とテクスチャパス解決を
//! 実 ESM で検証する。実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use fo3_engine::loader::{resolve_eye_texture_path, DEFAULT_EYE_TEXTURE_PATH};
use fo3_engine::types::{get_actor_part_paths, race_head_part_models};
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

fn load_master() -> Option<EsmMasterContext> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    Some(EsmMasterContext::load_from_reader(&mut reader).expect("load master"))
}

fn race_by_edid<'a>(master: &'a EsmMasterContext, edid: &str) -> &'a fo3_esm::RaceRecord {
    master
        .race_map
        .values()
        .find(|r| r.edid == edid)
        .unwrap_or_else(|| panic!("種族 {} が実データに無い", edid))
}

/// 旧指定の存在しないファイル名が、どの経路の部位リストにも
/// 混入していないことを確認する。
fn assert_no_phantom_parts(paths: &[String]) {
    const PHANTOMS: [&str; 5] = [
        "eyelleft.nif",
        "eyelright.nif",
        "teethupper.nif",
        "teethlower.nif",
        "tongue.nif",
    ];
    for p in paths {
        let lower = p.to_ascii_lowercase();
        for phantom in PHANTOMS {
            assert!(
                !lower.ends_with(phantom),
                "存在しないパーツ名 {} が部位リストに含まれている: {}",
                phantom,
                p
            );
        }
    }
}

#[test]
fn race_head_parts_resolve_to_real_eye_meshes() {
    let Some(master) = load_master() else { return };

    // Caucasian 男: 実測どおりの部位列 (INDX 0,2,3,4,5,6,7)
    let caucasian = race_by_edid(&master, "Caucasian");
    let male = race_head_part_models(caucasian, false);
    assert_eq!(
        male,
        vec![
            "meshes\\Characters\\Head\\HeadHuman.NIF",
            "meshes\\Characters\\Head\\MouthHuman.NIF",
            "meshes\\Characters\\Head\\TeethLowerHuman.NIF",
            "meshes\\Characters\\Head\\TeethUpperHuman.NIF",
            "meshes\\Characters\\Head\\TongueHuman.NIF",
            "meshes\\Characters\\Head\\EyeLeftHuman.NIF",
            "meshes\\Characters\\Head\\EyeRightHuman.NIF",
        ]
    );

    // Caucasian 女: 頭と目は女性用、歯・舌・口は共通
    let female = race_head_part_models(caucasian, true);
    assert!(female.contains(&"meshes\\Characters\\Head\\HeadFemale.NIF".to_string()));
    assert!(female.contains(&"meshes\\Characters\\Head\\EyeLeftHumanFemale.NIF".to_string()));
    assert!(female.contains(&"meshes\\Characters\\Head\\EyeRightHumanFemale.NIF".to_string()));
    assert!(female.contains(&"meshes\\Characters\\Head\\TeethUpperHuman.NIF".to_string()));

    // Ghoul: 頭は HeadGhoul、目は人間用と共通 (実データどおり)
    let ghoul = race_by_edid(&master, "Ghoul");
    let ghoul_male = race_head_part_models(ghoul, false);
    assert!(ghoul_male.contains(&"meshes\\Characters\\Head\\HeadGhoul.NIF".to_string()));
    assert!(ghoul_male.contains(&"meshes\\Characters\\Head\\EyeLeftHuman.NIF".to_string()));
    assert!(ghoul_male.contains(&"meshes\\Characters\\Head\\EyeRightHuman.NIF".to_string()));

    // 組み立て経路: RACE 解決済みモデルを使うと目パーツが部位列に入る
    let parts = get_actor_part_paths(
        false,
        caucasian.form_id,
        Some(&male),
        "meshes\\characters\\_male\\upperbody.nif",
        None,
        None,
        None,
        None,
        None,
        false,
    );
    assert!(parts.contains(&"meshes\\Characters\\Head\\EyeLeftHuman.NIF".to_string()));
    assert!(parts.contains(&"meshes\\Characters\\Head\\EyeRightHuman.NIF".to_string()));
    assert_no_phantom_parts(&parts);
}

#[test]
fn fallback_part_names_are_real_files() {
    // 種族レコードを持たない経路のフォールバックも実在名のみで構成される
    for is_female in [false, true] {
        let parts = get_actor_part_paths(
            is_female,
            FormId(0),
            None,
            "meshes\\characters\\_male\\upperbody.nif",
            None,
            None,
            None,
            None,
            None,
            false,
        );
        assert_no_phantom_parts(&parts);
        let joined = parts.join(" ").to_ascii_lowercase();
        assert!(joined.contains("eyelefthuman"), "左目パーツが無い: {:?}", parts);
        assert!(joined.contains("eyerighthuman"), "右目パーツが無い: {:?}", parts);
        if is_female {
            assert!(joined.contains("eyelefthumanfemale.nif"));
            assert!(joined.contains("eyerighthumanfemale.nif"));
        }
    }
}

#[test]
fn npc_eye_texture_resolution() {
    let Some(master) = load_master() else { return };

    let mut with_eyes = 0usize;
    let mut non_default = 0usize;
    let mut dangling = 0usize;
    let mut without_eyes = 0usize;
    for npc in master.npc_map.values() {
        let resolved = resolve_eye_texture_path(&master, npc);
        match npc.eyes {
            Some(eyes_id) => {
                with_eyes += 1;
                match master.eyes_map.get(&eyes_id) {
                    Some(rec) => {
                        let expected = match rec.icon.as_deref() {
                            Some(icon) if !icon.is_empty() => format!("textures\\{}", icon),
                            _ => DEFAULT_EYE_TEXTURE_PATH.to_string(),
                        };
                        assert_eq!(resolved, expected, "NPC {} の目テクスチャ解決が不一致", npc.edid);
                        if expected != DEFAULT_EYE_TEXTURE_PATH {
                            non_default += 1;
                        }
                    }
                    None => dangling += 1,
                }
            }
            None => {
                without_eyes += 1;
                assert_eq!(
                    resolved, DEFAULT_EYE_TEXTURE_PATH,
                    "ENAM の無い NPC {} は原典既定の EyeDefault になるはず",
                    npc.edid
                );
            }
        }
    }

    // 実データの規模感: ENAM を持つ NPC が多数おり、既定以外の目色も実在する
    assert!(with_eyes > 50, "ENAM を持つ NPC が想定より少ない: {}", with_eyes);
    assert!(non_default > 10, "既定以外の目色を持つ NPC が想定より少ない: {}", non_default);
    assert!(without_eyes > 0, "ENAM の無い NPC が居ないのは不自然");
    assert_eq!(dangling, 0, "ENAM が実在しない EYES を指す NPC が {} 件ある", dangling);

    // 既定テクスチャは実在の EYES (EyeDefault) の ICON と一致する
    let eye_default = master
        .eyes_map
        .values()
        .find(|e| e.edid == "EyeDefault")
        .expect("EyeDefault レコードが実データに無い");
    assert_eq!(
        DEFAULT_EYE_TEXTURE_PATH,
        format!("textures\\{}", eye_default.icon.as_deref().unwrap_or(""))
            .to_ascii_lowercase()
    );
}
