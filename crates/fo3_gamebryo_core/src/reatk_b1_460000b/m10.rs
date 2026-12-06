//! m10: 0x00478d70 の下書き。

/// パス置換テーブル（文字列定数は未同定のため引数で受ける）。
pub struct PathTables {
    /// プラットフォーム節の候補（4件・検索にも置換にも使う）。
    pub platform_names: [String; 4],
    /// 言語節の候補（5件・検索にも置換にも使う）。
    pub lang_names: [String; 5],
}

/// 0x00478d70 の seam 群。
pub struct PathSeams {
    /// プラットフォーム番号（0 または 1）。
    pub platform: Box<dyn Fn() -> i32>,
    /// 言語番号。
    pub language: Box<dyn Fn() -> i32>,
}

/// 区切り文字（\ または /）が直後に続く出現を探す。
fn find_with_sep(hay: &str, pat: &str, start: usize) -> Option<(usize, u8)> {
    if pat.is_empty() {
        return None;
    }
    let bytes = hay.as_bytes();
    let mut from = start;
    while let Some(rel) = hay[from..].find(pat) {
        let abs = from + rel;
        let after = abs + pat.len();
        if after < hay.len() && (bytes[after] == b'\\' || bytes[after] == b'/') {
            return Some((abs, bytes[after]));
        }
        from = abs + pat.len();
    }
    None
}

/// 0x00478d70: パス中のプラットフォーム節を platform 番号の名前へ、
/// 続く言語節を language 番号の名前へ置換する。各節は区切り文字が
/// 直後に続く出現だけが対象。out_size は原典のバッファ上限で、
/// ここでは記録のみ（文字列は伸長する）。
pub fn rewrite_path(path: &str, _out_size: usize, tables: &PathTables, seams: &PathSeams) -> (String, bool) {
    let platform = (seams.platform)();
    let language = (seams.language)();
    let mut out = String::new();
    let mut changed = false;
    let mut cursor: &str = path;
    for pat in &tables.platform_names {
        if let Some((found, sep)) = find_with_sep(path, pat, 0) {
            if found > 0 {
                out.push_str(&path[..found]);
            }
            out.push_str(&tables.platform_names[platform as usize]);
            out.push(sep as char);
            cursor = &path[found + pat.len() + 1..];
            changed = true;
            break;
        }
    }
    for pat in &tables.lang_names {
        if let Some((found, sep)) = find_with_sep(cursor, pat, 0) {
            if found > 0 {
                out.push_str(&cursor[..found]);
            }
            out.push_str(&tables.lang_names[language as usize]);
            out.push(sep as char);
            cursor = &cursor[found + pat.len() + 1..];
            changed = true;
            break;
        }
    }
    out.push_str(cursor);
    (out, changed)
}
