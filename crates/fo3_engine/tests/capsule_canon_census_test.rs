//! S19-8 の証拠基盤を固定する実データ回帰テスト (2026-12-17、
//! CAPSULE-CANON-REPORT)。
//!
//! 原典キャラクタコントローラのカプセル形状はデータ側に存在しない
//! ことの実測根拠:
//! - 出荷スケルトン NIF 群の bhkCapsuleShape は全て bhkRigidBody
//!   (ラグドール骨) と同数であり、コントローラ／ファントム所属の
//!   形状は含まれない。
//! - 一人称スケルトンには bhk ブロック自体が無い。
//! - Meshes BSA 内に "controller" を名に含むファイルは存在しない。
//!
//! いずれかが将来のデータ差し替え等で崩れたら、S19-8 の前提が
//! 変わるためテストで検出する。実データが無い環境ではスキップする。

use fo3_bsa::BsaArchive;
use fo3_nif::NifFile;
use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::Path;

const BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";

/// NIF ヘッダーのブロック型名センサス (型名 -> 個数)。
fn block_type_census(path: &str) -> Option<BTreeMap<String, usize>> {
    let mut bsa = BsaArchive::open(BSA_PATH).ok()?;
    let bytes = bsa.extract_file(path).ok()?;
    let mut cursor = Cursor::new(bytes);
    let nif = NifFile::read(&mut cursor).ok()?;
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for idx in &nif.header.block_type_indices {
        let name = nif.header.block_types[*idx as usize].clone();
        *counts.entry(name).or_default() += 1;
    }
    Some(counts)
}

fn count(census: &BTreeMap<String, usize>, name: &str) -> usize {
    census.get(name).copied().unwrap_or(0)
}

/// スケルトン内のカプセルは全てラグドール剛体所属であり、
/// コントローラ形状 (ファントム所属) は存在しない。
#[test]
fn skeleton_capsules_are_all_ragdoll_owned() {
    if !Path::new(BSA_PATH).exists() {
        return;
    }
    for (path, capsules, bodies) in [
        ("meshes\\characters\\_male\\skeleton.nif", 18, 18),
        ("meshes\\creatures\\dog\\skeleton.nif", 18, 18),
        ("meshes\\creatures\\deathclaw\\skeleton.nif", 31, 31),
    ] {
        let census = block_type_census(path).unwrap_or_else(|| panic!("{path} を読めること"));
        assert_eq!(
            count(&census, "bhkCapsuleShape"),
            capsules,
            "{path}: bhkCapsuleShape 個数 (2026-12-17 実測)"
        );
        assert_eq!(
            count(&census, "bhkRigidBody"),
            bodies,
            "{path}: bhkRigidBody 個数 (カプセルと同数 = 全て剛体所属)"
        );
        assert_eq!(
            count(&census, "bhkSimpleShapePhantom"),
            0,
            "{path}: コントローラ用ファントムは含まれない"
        );
        assert_eq!(
            count(&census, "bhkCharacterController"),
            0,
            "{path}: bhkCharacterController ブロックは存在しない"
        );
    }
}

/// 一人称スケルトンには bhk ブロックが一切無い。
#[test]
fn first_person_skeleton_has_no_bhk_blocks() {
    if !Path::new(BSA_PATH).exists() {
        return;
    }
    let census = block_type_census("meshes\\characters\\_1stperson\\skeleton.nif")
        .expect("一人称スケルトンを読めること");
    let bhk_total: usize = census
        .iter()
        .filter(|(name, _)| name.starts_with("bhk"))
        .map(|(_, c)| *c)
        .sum();
    assert_eq!(bhk_total, 0, "一人称スケルトンに bhk ブロックは無い");
}

/// Meshes BSA にコントローラ名義の NIF は存在しない。
#[test]
fn no_controller_named_file_in_meshes_bsa() {
    if !Path::new(BSA_PATH).exists() {
        return;
    }
    let bsa = BsaArchive::open(BSA_PATH).expect("BSA を開けること");
    let hits: Vec<&String> = bsa
        .list_files()
        .iter()
        .filter(|f| f.to_lowercase().contains("controller"))
        .collect();
    assert!(hits.is_empty(), "controller 名義ファイルは無い: {hits:?}");
}
