//! 文字列テーブル / フォント正規対応表の実データ検証。
//!
//! - 出荷メニュー XML 全 99 本 (Fallout - Misc.bsa) の `&-sX;`
//!   参照を全数収集し、正規テーブルで解決できることを示す。
//!   解決できないのは出荷 XML 側の綴り揺れ 2 件 (sOK / squit)
//!   のみであることを固定する。
//! - フォントは Fallout - Textures.bsa から正規対応表で
//!   8 本全てが読めることを示す。

use std::collections::BTreeSet;

use fo3_render::menu_tile::{FontSet, StringTable};

const GAME_DATA: &str = "/home/hatch/workspace/openfallout3/game-data";

fn open_bsa(name: &str) -> Option<fo3_bsa::BsaArchive> {
    let path = format!("{GAME_DATA}/{name}");
    if !std::path::Path::new(&path).exists() {
        eprintln!("skip: {path} not present");
        return None;
    }
    Some(fo3_bsa::BsaArchive::open(&path).expect("open bsa"))
}

/// `&-sX;` 参照を名前文字の範囲で切り出す (XML 実データ向け)。
fn collect_string_refs(text: &str, out: &mut BTreeSet<String>) {
    let mut rest = text;
    while let Some(i) = rest.find("&-s") {
        let after = &rest[i + 3..];
        let name_len = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .count();
        if name_len > 0 && after[name_len..].starts_with(';') {
            out.insert(format!("s{}", &after[..name_len]));
        }
        rest = &after[name_len.max(1)..];
    }
}

#[test]
fn all_shipped_string_refs_resolve() {
    let Some(archive) = open_bsa("Fallout - Misc.bsa") else {
        return;
    };
    let files = archive.list_files().to_vec();
    let mut vfs = fo3_vfs::VfsManager::new();
    vfs.add_bsa(archive);
    let mut refs = BTreeSet::new();
    let mut menu_count = 0;
    for f in &files {
        let lower = f.to_lowercase();
        if lower.starts_with("menus\\") && lower.ends_with(".xml") {
            menu_count += 1;
            let bytes = vfs.read(f).expect("read menu xml");
            collect_string_refs(&String::from_utf8_lossy(&bytes), &mut refs);
        }
    }
    assert_eq!(menu_count, 99);
    assert_eq!(refs.len(), 102, "参照の総数 (実測センサス)");

    let table = StringTable::canonical();
    let missing: Vec<_> = refs.iter().filter(|r| table.get(r).is_none()).collect();
    // 出荷 XML 側の綴り揺れ 2 件のみが未解決 (exe テーブルには
    // sOk / sQuit しか無い)。それ以外が欠けたら転写の欠落。
    assert_eq!(missing.len(), 2, "未解決参照: {missing:?}");
    assert!(missing.iter().any(|m| m.as_str() == "sOK"));
    assert!(missing.iter().any(|m| m.as_str() == "squit"));
}

#[test]
fn canonical_font_set_loads_from_shipped_bsa() {
    let Some(archive) = open_bsa("Fallout - Textures.bsa") else {
        return;
    };
    let mut vfs = fo3_vfs::VfsManager::new();
    vfs.add_bsa(archive);
    let set = FontSet::from_vfs(&mut vfs).expect("canonical font set");
    assert_eq!(set.fonts.len(), 8);
    assert_eq!(set.default_id, 1);
    // ID 4 = Monofonto_VeryLarge02_Dialogs2 (.fnt ヘッダの
    // テクスチャ名で裏付ける)。
    let f4 = set.fonts.get(&4).expect("font 4");
    assert!(
        f4.texture_name.to_lowercase().contains("dialogs2"),
        "font 4 texture: {}",
        f4.texture_name
    );
    // ID 1 = Glow_Monofonto_Large。
    let f1 = set.fonts.get(&1).expect("font 1");
    assert!(
        f1.texture_name.contains("Monofonto_Large"),
        "font 1 texture: {}",
        f1.texture_name
    );
    // 未指定 (ID 0) は既定 ID へ解決される。
    assert!(set.get(0).is_some());
}
