//! # 初期化ヘルパーモジュール
//!
//! 仮想ファイルシステム (VFS) の初期化および全 BSA アーカイブの常駐インデックス構築、
//! およびロードオーダー全体のマスター定義一括ロードを担当する。
//!
//! アーカイブのマウント順は本体に倣う: まず INI (`Fallout_default.ini` /
//! `Fallout.ini`) の `[Archive] SArchiveList` を列挙順に、次に各プラグインに
//! 付随する `<プラグイン名> - Main.bsa` / `<プラグイン名> - Sounds.bsa` を
//! ロードオーダー順にマウントする (後にマウントしたものが優先)。
//! INI が見つからない場合は本体同梱 `Fallout_default.ini` の既定一覧を使う。
//!
//! 参照元: Gamebryo 2.6 アーカイブマネージャ, `references/openmw/components/resource/resourcesystem.hpp`,
//! 本体バイナリの INI 読み込み (`GetPrivateProfileIntA` / `Fallout_default.ini` 参照、Ghidra project `fallout3`)

use fo3_esm::{EsmMasterContext, LoadOrder};
use fo3_vfs::VfsManager;
use std::collections::HashSet;
use std::path::Path;

/// INI が無い場合の既定アーカイブ一覧 (本体同梱 `Fallout_default.ini` の
/// `SArchiveList` と同一内容・同一順序)。
const FALLBACK_ARCHIVE_LIST: [&str; 6] = [
    "Fallout - Textures.bsa",
    "Fallout - Meshes.bsa",
    "Fallout - Voices.bsa",
    "Fallout - Sound.bsa",
    "Fallout - MenuVoices.bsa",
    "Fallout - Misc.bsa",
];

/// INI テキストから `[Archive] SArchiveList` の値を取り出す (最小実装)。
/// セクション名・キー名の大文字小文字は区別しない。
fn parse_archive_list(ini_text: &str) -> Vec<String> {
    let mut in_archive = false;
    for line in ini_text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_archive = line.eq_ignore_ascii_case("[Archive]");
            continue;
        }
        if !in_archive {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            if key.trim().eq_ignore_ascii_case("SArchiveList") {
                return value
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
        }
    }
    Vec::new()
}

/// データディレクトリとその親 (ゲームルート) から INI を探し、
/// アーカイブ一覧を読む。見つからなければ空ベクタ。
fn read_ini_archive_list(data_dir: &Path) -> Vec<String> {
    let mut candidates = vec![
        data_dir.join("Fallout.ini"),
        data_dir.join("Fallout_default.ini"),
    ];
    if let Some(parent) = data_dir.parent() {
        candidates.push(parent.join("Fallout.ini"));
        candidates.push(parent.join("Fallout_default.ini"));
    }
    for path in candidates {
        if let Ok(text) = std::fs::read_to_string(&path) {
            let list = parse_archive_list(&text);
            if !list.is_empty() {
                return list;
            }
        }
    }
    Vec::new()
}

/// BSA を 1 つマウントする (重複は無視、存在しないファイルは無視)。
fn try_mount(vfs: &mut VfsManager, mounted: &mut HashSet<String>, data_dir: &Path, name: &str) {
    if !mounted.insert(name.to_ascii_lowercase()) {
        return;
    }
    let bsa_file = data_dir.join(name);
    if bsa_file.exists() {
        if let Ok(archive) = fo3_bsa::BsaArchive::open(&bsa_file) {
            vfs.add_bsa(archive);
        }
    }
}

/// ゲーム起動時に仮想ファイルシステム (VFS) を初期化し、全 BSA アーカイブのインデックスを常駐させる。
pub fn initialize_vfs(data_dir: &str) -> VfsManager {
    let mut vfs = VfsManager::new();
    let data_p = Path::new(data_dir);
    vfs.add_loose_root(data_p);
    let mut mounted: HashSet<String> = HashSet::new();

    // 1. INI のアーカイブ一覧を列挙順にマウント (無ければ既定一覧)。
    let ini_list = read_ini_archive_list(data_p);
    let base_list: Vec<String> = if ini_list.is_empty() {
        FALLBACK_ARCHIVE_LIST.iter().map(|s| s.to_string()).collect()
    } else {
        ini_list
    };
    for name in &base_list {
        try_mount(&mut vfs, &mut mounted, data_p, name);
    }

    // 2. 各プラグイン付随アーカイブをロードオーダー順にマウント。
    if let Ok(order) = LoadOrder::discover(data_p) {
        for plugin in order.plugins() {
            let stem = Path::new(&plugin.file_name)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            for suffix in [" - Main.bsa", " - Sounds.bsa"] {
                try_mount(
                    &mut vfs,
                    &mut mounted,
                    data_p,
                    &format!("{}{}", stem, suffix),
                );
            }
        }
    }
    vfs
}

/// ロードオーダー全体 (Fallout3.esm + DLC マスター群 + プラグイン) から
/// 全静的定義を一括ロードして常駐させる。
pub fn initialize_master_context(data_dir: &str) -> EsmMasterContext {
    let data_p = Path::new(data_dir);
    match LoadOrder::discover(data_p) {
        Ok(order) if !order.is_empty() => {
            let names: Vec<&str> = order
                .plugins()
                .iter()
                .map(|p| p.file_name.as_str())
                .collect();
            println!("ロードオーダー: {:?}", names);
            match EsmMasterContext::load_from_load_order(&order) {
                Ok(ctx) => {
                    println!(
                        "マスター静的定義常駐完了: モデル={}, NPC={}, 防具={}, 光源={}, クエスト={}, AIパッケージ={}",
                        ctx.model_map.len(),
                        ctx.npc_map.len(),
                        ctx.armor_map.len(),
                        ctx.light_map.len(),
                        ctx.quest_map.len(),
                        ctx.pack_map.len(),
                    );
                    ctx
                }
                Err(e) => {
                    eprintln!("ロードオーダーの読み込みに失敗しました: {:?}", e);
                    EsmMasterContext::new()
                }
            }
        }
        _ => {
            // 発見に失敗した場合は従来通り Fallout3.esm 単体へフォールバック。
            let esm_path = data_p.join("Fallout3.esm");
            if esm_path.exists() {
                match EsmMasterContext::open_and_load(&esm_path) {
                    Ok(ctx) => ctx,
                    Err(e) => {
                        eprintln!("マスター ESM の読み込みに失敗しました: {:?}", e);
                        EsmMasterContext::new()
                    }
                }
            } else {
                eprintln!(
                    "マスター ESM が指定ディレクトリに見つかりません: {:?}",
                    esm_path
                );
                EsmMasterContext::new()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_archive_list() {
        let ini = "[General]\nFoo=bar\n[Archive]\nSArchiveList=Fallout - Textures.bsa, Fallout - Meshes.bsa\nbInvalidateOlderFiles=0\n";
        assert_eq!(
            parse_archive_list(ini),
            vec![
                "Fallout - Textures.bsa".to_string(),
                "Fallout - Meshes.bsa".to_string()
            ]
        );
        // セクション外・キー無しは空。
        assert!(parse_archive_list("[Archive]\nFoo=1\n").is_empty());
        assert!(parse_archive_list("SArchiveList=X.bsa\n").is_empty());
    }
}
