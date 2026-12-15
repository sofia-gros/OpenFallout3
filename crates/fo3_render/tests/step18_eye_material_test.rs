//! Step 18 / S18-EYE-1: 目 NIF 自身のマテリアル副スロットの実データ回帰テスト。
//!
//! 旧シーム S18-EYE-1 は「目 NIF の法線/グロー/スペキュラは Meshes BSA が
//! VM に無く未検証」だった。実 BSA が VM に揃ったため、全バリアントを
//! 実測して確定させる:
//!
//! - 目 NIF は全 8 バリアント (男/女 × 成人/子供 × 左右) が同一の
//!   マテリアル構成: BSShaderTextureSet は slot0 = EyeDefault.dds、
//!   slot1 = textures\shared\Flat_n.dds のみで、グロー等の後段スロットは
//!   空。SLSF2_Glow_Map (flags2 bit 6) も立っていない。
//! - NiMaterialProperty はスペキュラ黒・エミッシブ黒・光沢 60・alpha 1。
//! - 描画側のスロット解決 (`find_texture_paths`) がこの実測と一致する
//!   (diffuse は部位解決後に EYES 差し替えで上書きされる前提で、
//!   NIF 自身の slot0 が EyeDefault であることも含めて検証する)。
//!
//! EyeBrown.dds については、出荷データ全体 (ベース Textures.bsa) に
//! 存在しないことを確定させる。EYES レコードのうち非空 ICON が
//! 実在しないファイルを指すのは EyeBrown の 1 件のみ
//! (eyeReanimate は ICON 自体が空で参照なし)。
//!
//! 実 BSA / 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use fo3_bsa::BsaArchive;
use fo3_nif::{NifBlock, NifFile};
use fo3_render::scene::mesh::find_texture_paths;
use fo3_vfs::VfsManager;
use std::io::Cursor;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

const EYE_NIFS: [&str; 8] = [
    "meshes\\characters\\head\\eyelefthuman.nif",
    "meshes\\characters\\head\\eyerighthuman.nif",
    "meshes\\characters\\head\\eyelefthumanfemale.nif",
    "meshes\\characters\\head\\eyerighthumanfemale.nif",
    "meshes\\characters\\head\\eyelefthumanchild.nif",
    "meshes\\characters\\head\\eyerighthumanchild.nif",
    "meshes\\characters\\head\\eyelefthumanchildfemale.nif",
    "meshes\\characters\\head\\eyerighthumanchildfemale.nif",
];

fn vfs_with(bsa_name: &str) -> Option<VfsManager> {
    let path = format!("{}/{}", DATA_DIR, bsa_name);
    if !std::path::Path::new(&path).exists() {
        eprintln!("{} が無いためスキップ", path);
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(BsaArchive::open(&path).expect("open bsa"));
    Some(vfs)
}

/// 目 NIF のマテリアル実態: テクスチャセットは diffuse + フラット法線のみ、
/// グロー無し、マテリアルプロパティは全バリアント共通の実測値。
#[test]
fn eye_nif_material_slots_match_measured_data() {
    let Some(mut vfs) = vfs_with("Fallout - Meshes.bsa") else {
        return;
    };

    for path in EYE_NIFS {
        let bytes = vfs
            .read(path)
            .unwrap_or_else(|e| panic!("目 NIF {} が読めない: {:?}", path, e));
        let nif = NifFile::read(&mut Cursor::new(&bytes))
            .unwrap_or_else(|e| panic!("目 NIF {} のパース失敗: {:?}", path, e));

        // ジオメトリとそのプロパティ列を採取
        let mut geometries = 0usize;
        for block in &nif.blocks {
            let props: &[i32] = match block {
                NifBlock::NiTriShape(s) => {
                    geometries += 1;
                    &s.geom.av.properties
                }
                NifBlock::NiTriStrips(s) => {
                    geometries += 1;
                    &s.geom.av.properties
                }
                _ => continue,
            };

            // 描画側の解決が実測スロットと一致する
            let (diff, norm, glow) = find_texture_paths(props, &nif);
            assert_eq!(
                diff.as_deref(),
                Some("textures\\characters\\eyes\\EyeDefault.dds"),
                "{} の diffuse スロットが実測と違う",
                path
            );
            assert_eq!(
                norm.as_deref(),
                Some("textures\\shared\\Flat_n.dds"),
                "{} の normal スロットが実測と違う",
                path
            );
            assert_eq!(glow, None, "{} にグローがあってはならない", path);

            // シェーダープロパティ: グローフラグが立っていないこと
            for &pi in props {
                if pi >= 0 && (pi as usize) < nif.blocks.len() {
                    if let NifBlock::BSShaderPPLightingProperty(sp) = &nif.blocks[pi as usize] {
                        assert_eq!(
                            sp.shader_flags2 & (1 << 6),
                            0,
                            "{} に SLSF2_Glow_Map が立っている",
                            path
                        );
                        assert!(sp.texture_set >= 0, "{} にテクスチャセットが無い", path);
                    }
                }
            }
        }
        assert_eq!(geometries, 1, "{} のジオメトリ数が想定と違う", path);

        // マテリアルプロパティは全バリアント共通の実測値
        let mut materials = 0usize;
        for block in &nif.blocks {
            if let NifBlock::NiMaterialProperty(mp) = block {
                materials += 1;
                assert_eq!(
                    (mp.specular_color.r, mp.specular_color.g, mp.specular_color.b),
                    (0.0, 0.0, 0.0),
                    "{} のスペキュラ色が実測と違う",
                    path
                );
                assert_eq!(
                    (mp.emissive_color.r, mp.emissive_color.g, mp.emissive_color.b),
                    (0.0, 0.0, 0.0),
                    "{} のエミッシブ色が実測と違う",
                    path
                );
                assert_eq!(mp.glossiness, 60.0, "{} の光沢が実測と違う", path);
                assert_eq!(mp.alpha, 1.0, "{} の alpha が実測と違う", path);
            }
        }
        assert_eq!(materials, 1, "{} のマテリアル数が想定と違う", path);
    }
}

/// 目テクスチャの出荷センサス: Textures.bsa の characters\eyes は
/// 実測 10 ファイルのみで、EyeBrown.dds は存在しない。
/// EYES レコードの非空 ICON が実在しないファイルを指すのは EyeBrown のみ。
#[test]
fn eye_texture_census_and_eyes_records() {
    let Some(tex_vfs) = vfs_with("Fallout - Textures.bsa") else {
        return;
    };

    let mut eye_tex: Vec<String> = tex_vfs
        .all_file_paths()
        .into_iter()
        .filter(|p| p.to_ascii_lowercase().contains("characters\\eyes\\"))
        .collect();
    eye_tex.sort();
    let expected: Vec<String> = [
        "textures\\characters\\eyes\\eyeblue.dds",
        "textures\\characters\\eyes\\eyebluef.dds",
        "textures\\characters\\eyes\\eyedarkbrown.dds",
        "textures\\characters\\eyes\\eyedarkbrownf.dds",
        "textures\\characters\\eyes\\eyedefault.dds",
        "textures\\characters\\eyes\\eyedefaultf.dds",
        "textures\\characters\\eyes\\eyeghoul.dds",
        "textures\\characters\\eyes\\eyegreen.dds",
        "textures\\characters\\eyes\\eyegreenf.dds",
        "textures\\characters\\eyes\\eyeraider.dds",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(eye_tex, expected, "目テクスチャのセンサスが実測と違う");
    assert!(
        !tex_vfs.exists("textures\\characters\\eyes\\EyeBrown.dds"),
        "EyeBrown.dds が存在する (旧観測と矛盾)"
    );

    // EYES レコード側の突合 (実 ESM)
    let esm_path = std::path::Path::new(ESM_PATH);
    if !esm_path.exists() {
        eprintln!("Fallout3.esm が無いため EYES 突合をスキップ");
        return;
    }
    let mut reader = fo3_esm::EsmReader::open(esm_path).expect("open esm");
    let master = fo3_esm::EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    let mut missing_icons: Vec<String> = Vec::new();
    for rec in master.eyes_map.values() {
        let icon = rec.icon.as_deref().unwrap_or("");
        if icon.is_empty() {
            continue; // ICON 自体が空 = テクスチャ参照なし (eyeReanimate)
        }
        if !tex_vfs.exists(&format!("textures\\{}", icon)) {
            missing_icons.push(rec.edid.clone());
        }
    }
    missing_icons.sort();
    assert_eq!(
        missing_icons,
        vec!["EyeBrown".to_string()],
        "実在しないテクスチャを指す EYES は EyeBrown のみのはず"
    );

    // EyeBrown を ENAM で指す NPC の実測数 (原典でもテクスチャ欠落になる母数)
    let eyebrown_id = master
        .eyes_map
        .values()
        .find(|e| e.edid == "EyeBrown")
        .map(|e| e.form_id);
    let brown_npcs = master
        .npc_map
        .values()
        .filter(|n| n.eyes == eyebrown_id)
        .count();
    assert_eq!(brown_npcs, 0, "EyeBrown 参照 NPC 数が実測と違う");
}
