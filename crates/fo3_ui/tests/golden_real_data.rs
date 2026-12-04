//! 実データ差分テスト (Phase 11c)。
//!
//! - 辞書: 実インストールの Fallout - Misc.bsa から FalloutDict.txt を
//!   fo3_bsa で読み、golden_gen.py の独立 BSA リーダが生成した
//!   golden_dict.tsv (長さ別単語数と境界単語) と突き合わせる。
//! - INI: 実 Fallout_default.ini を fo3_ui::ini で読み、独立 Python
//!   パーサの数えたキー総数・原典参照数 (golden_ini.tsv) と突き合わせる。
//!
//! データが見つからない環境ではスキップする (FO3_DATA_DIR で上書き可能)。

use std::path::PathBuf;

use fo3_ui::hacking::{candidates_of_length, parse_dictionary};
use fo3_ui::ini::{count_referenced, IniDocument};

fn data_dir() -> PathBuf {
    std::env::var("FO3_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data")
        })
}

fn golden(name: &str) -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(name);
    std::fs::read_to_string(path).ok()
}

#[test]
fn dictionary_census_matches_golden() {
    let bsa_path = data_dir().join("Fallout - Misc.bsa");
    let golden_text = match golden("golden_dict.tsv") {
        Some(g) => g,
        None => {
            eprintln!("golden_dict.tsv not generated; skipping");
            return;
        }
    };
    if !bsa_path.exists() {
        eprintln!("Fallout - Misc.bsa not found; skipping");
        return;
    }
    let mut archive = fo3_bsa::BsaArchive::open(&bsa_path).expect("open Misc.bsa");
    let dict_name = archive
        .list_files()
        .iter()
        .find(|n| n.to_lowercase().ends_with("falloutdict.txt"))
        .cloned()
        .expect("falloutdict.txt in Misc.bsa");
    let bytes = archive.extract_file(&dict_name).expect("extract dict");
    let words = parse_dictionary(&bytes);

    let mut total: Option<usize> = None;
    let mut by_len: Vec<(usize, usize, String, String)> = Vec::new();
    for line in golden_text.lines() {
        if line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "total" => total = Some(f[1].parse().unwrap()),
            "len" => by_len.push((
                f[1].parse().unwrap(),
                f[2].parse().unwrap(),
                f[3].to_string(),
                f[4].to_string(),
            )),
            _ => {}
        }
    }
    assert_eq!(words.len(), total.expect("golden total"));
    for (len, count, first, last) in by_len {
        let cands = candidates_of_length(&words, len);
        assert_eq!(cands.len(), count, "candidate count for length {len}");
        assert_eq!(cands.first().copied().unwrap_or(""), first, "first word len {len}");
        assert_eq!(cands.last().copied().unwrap_or(""), last, "last word len {len}");
    }
    eprintln!(
        "dictionary census: {} words, lengths verified",
        words.len()
    );
}

#[test]
fn default_ini_census_matches_golden() {
    let golden_text = match golden("golden_ini.tsv") {
        Some(g) => g,
        None => {
            eprintln!("golden_ini.tsv not generated; skipping");
            return;
        }
    };
    let ini_path = data_dir().parent().unwrap().join("Fallout_default.ini");
    if !ini_path.exists() {
        eprintln!("Fallout_default.ini not found; skipping");
        return;
    }
    let bytes = std::fs::read(&ini_path).expect("read default ini");
    let doc = IniDocument::parse(&bytes);
    let mut total: Option<usize> = None;
    let mut referenced: Option<usize> = None;
    for line in golden_text.lines() {
        if line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "total_keys" => total = Some(f[1].parse().unwrap()),
            "referenced" => referenced = Some(f[1].parse().unwrap()),
            _ => {}
        }
    }
    assert_eq!(doc.key_count(), total.expect("golden total_keys"));
    assert_eq!(count_referenced(&doc), referenced.expect("golden referenced"));
    eprintln!(
        "default INI census: {} keys, {} referenced by the binary",
        doc.key_count(),
        count_referenced(&doc)
    );
}
