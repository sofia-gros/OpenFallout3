//! Step 18 / S18-LIP-EGM-NAME: FaceGen モーフ (EGM/EGT) 名解決の回帰テスト。
//!
//! 旧実装は `headmale.egm` / `headmale.egt` という出荷データに存在しない
//! 名前を読んでいたため、男性の EGM は女性用 (headfemale.egm) へ無言で
//! フォールバックし、男性の EGT 合成は一切走らなかった。原典 FaceGen は
//! 頭 NIF と同名 (拡張子のみ .egm / .egt) のモーフを対で読む。
//!
//! 本テストは実 ESM (Fallout3.esm 全 RACE) と実 Meshes BSA で、
//! 導出規則を全種族 × 男女で検証する。実データが無い環境ではスキップする。

use fo3_bsa::BsaArchive;
use fo3_engine::types::{facegen_morph_paths, fallback_head_model, race_head_model};
use fo3_esm::{EsmMasterContext, EsmReader};
use fo3_vfs::VfsManager;
use std::collections::BTreeSet;
use std::path::Path;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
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

fn meshes_vfs() -> Option<VfsManager> {
    let path = format!("{}/Fallout - Meshes.bsa", DATA_DIR);
    if !Path::new(&path).exists() {
        eprintln!("Meshes BSA が無いためスキップ: {}", path);
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(BsaArchive::open(&path).expect("open bsa"));
    Some(vfs)
}

/// 全種族 × 男女: 頭モデルから導出した EGM/EGT が実 BSA に存在し、
/// 男女で頭モデルが異なる種族ではモーフも性別ごとに分かれる。
#[test]
fn race_head_morphs_resolve_to_real_files() {
    let (Some(master), Some(mut vfs)) = (load_master(), meshes_vfs()) else {
        return;
    };

    assert_eq!(master.race_map.len(), 22, "Fallout3.esm の RACE 数が想定と違う");
    let mut head_models = BTreeSet::new();
    for race in master.race_map.values() {
        let mut per_sex = Vec::new();
        for is_female in [false, true] {
            let head = race_head_model(race, is_female).unwrap_or_else(|| {
                panic!("種族 {} (female={}) に頭モデルが無い", race.edid, is_female)
            });
            let (egm, egt) = facegen_morph_paths(&head);
            assert!(
                vfs.exists(&egm),
                "種族 {} (female={}) の EGM が実 BSA に無い: {}",
                race.edid, is_female, egm
            );
            assert!(
                vfs.exists(&egt),
                "種族 {} (female={}) の EGT が実 BSA に無い: {}",
                race.edid, is_female, egt
            );
            assert!(
                !egm.to_ascii_lowercase().contains("headmale"),
                "存在しない旧名が導出されている: {}",
                egm
            );
            head_models.insert(head);
            per_sex.push((egm, egt));
        }
        // ベースゲームの種族は全て男女で頭モデルが異なる (実測) ため、
        // モーフも性別ごとに別の実ファイルへ解決されるはず。
        assert_ne!(
            per_sex[0], per_sex[1],
            "種族 {} のモーフが男女で同一に解決されている",
            race.edid
        );
    }

    // 実測した頭モデルの全集合 (成人/子供/老人 × 男女 + グール男女)。
    let expected: BTreeSet<String> = [
        "meshes\\Characters\\Head\\HeadHuman.NIF",
        "meshes\\Characters\\Head\\HeadFemale.NIF",
        "meshes\\Characters\\Head\\HeadChild.NIF",
        "meshes\\Characters\\Head\\HeadChildFemale.NIF",
        "meshes\\Characters\\Head\\HeadOld.NIF",
        "meshes\\Characters\\Head\\HeadOldFemale.NIF",
        "meshes\\Characters\\Head\\HeadGhoul.NIF",
        "meshes\\Characters\\Head\\HeadGhoulFemale.NIF",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(head_models, expected, "頭モデルの集合が実測と違う");
}

/// 種族レコードが無い経路のフォールバック頭モデルから導出した
/// EGM/EGT も実在する (グール / 人間)。種族 ID は実 ESM から引く。
#[test]
fn fallback_head_morphs_resolve_to_real_files() {
    let (Some(master), Some(mut vfs)) = (load_master(), meshes_vfs()) else {
        return;
    };

    for edid in ["Ghoul", "Caucasian"] {
        let race = master
            .race_map
            .values()
            .find(|r| r.edid == edid)
            .unwrap_or_else(|| panic!("種族 {} が実データに無い", edid));
        let (egm, egt) = facegen_morph_paths(fallback_head_model(race.form_id));
        assert!(
            vfs.exists(&egm),
            "{} のフォールバック EGM が無い: {}",
            edid, egm
        );
        assert!(
            vfs.exists(&egt),
            "{} のフォールバック EGT が無い: {}",
            edid, egt
        );
    }
}
