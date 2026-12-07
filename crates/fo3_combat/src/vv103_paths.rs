//! VV-103 下書き: パス・名前の導出群。
//!
//! 根拠: 正典 staging ファイル `src/f3staging/f3blk_00580000_o2.cpp` の
//! 各関数本体トレース。書式文字列や接頭辞などの文字列グローバルは
//! 呼び出し側シーム (引数) として渡し、本文の分岐・切断・再試行の
//! 順序を再現する。近傍の同型関数 (名前導出) の既存下書きと同じ流儀。

/// 原典 0x0058aa70: 基準名へ variant 別の接尾辞を付ける。
/// variant 0/1 は表の当該要素、それ以外は表の先頭要素を付ける。
/// 基準文字列と接尾辞表はシーム (グローバルの文字列実体)。
pub fn build_variant_name(base: &str, suffixes: &[&str; 2], variant: u32) -> String {
    let mut name = String::from(base);
    match variant {
        0 | 1 => name.push_str(suffixes[variant as usize]),
        _ => name.push_str(suffixes[0]),
    }
    name
}

/// 原典 0x0058c410: パスの拡張子を除き ".nif" を付けた名前を返す。
/// path が無い、または '.' が無ければ何も返さない。
/// '.' は最後の出現位置 (strrchr) で切断する。
/// 戻りは結果文字列への設定 (シーム側) の後に得られる中身そのもの。
pub fn derive_nif_name(path: Option<&str>) -> Option<String> {
    let path = path?;
    let dot = path.rfind('.')?;
    Some(format!("{}.nif", &path[..dot]))
}

/// 原典 0x0058c5b0: パスの拡張子を除き、書式で整形した名前を返す。
/// input が無い、または '.' (strrchr 相当) が無ければ何も返さない。
/// 書式文字列はシーム (グローバル文字列実体)。
pub fn derive_formatted_name(
    input: Option<&str>,
    format: &dyn Fn(&str) -> String,
) -> Option<String> {
    let input = input?;
    let dot = input.rfind('.')?;
    Some(format(&input[..dot]))
}

/// 原典 0x0058c660: パスの接頭辞を取り出して書式で整形する。
/// input が無ければ何も返さない。'_' が無ければ input をそのまま返す
/// (結果文字列へは設定しない)。'_' は strrchr 相当 (最後の出現) で
/// 切断する点に注意 (原典の探索関数は末尾方向探索)。
pub enum PrefixNameResult {
    /// 入力が無かった
    None,
    /// '_' が無く入力をそのまま返す
    Unchanged(String),
    /// 整形結果を設定した
    Formatted(String),
}

/// 原典 0x0058c660 本体 (上記コメント参照)。
pub fn derive_prefix_name(
    input: Option<&str>,
    format: &dyn Fn(&str) -> String,
) -> PrefixNameResult {
    let input = match input {
        None => return PrefixNameResult::None,
        Some(v) => v,
    };
    let underscore = match input.rfind('_') {
        None => return PrefixNameResult::Unchanged(String::from(input)),
        Some(i) => i,
    };
    PrefixNameResult::Formatted(format(&input[..underscore]))
}

/// 原典 0x0058caf0: 詳細テクスチャ名の探索。
/// path が無い・percent>100・mode>=2 なら何も返さない。
/// 拡張子を除いた base に、mode==1 なら 'F'、他は 'M' を付け、
/// 書式 (シーム) で `percent` の名前を作って存在確認する。
/// 無ければ percent を 10 単位で切り下げ (value/10*10) してから
/// 名前を作って確認し、value-=10 ずつ 0 以上まで繰り返す。
/// 全て無ければ結果へ代替文字列 (シーム) を設定し何も返さない。
pub fn find_detail_texture_name(
    mode: i32,
    percent: u8,
    path: Option<&str>,
    format_name: &dyn Fn(&str, char, i32) -> String,
    exists: &mut dyn FnMut(&str) -> bool,
    fallback: &str,
    set_result: &mut dyn FnMut(&str),
) -> Option<String> {
    let path = path?;
    let mut value = percent as i32;
    if value > 100 || mode >= 2 {
        return None;
    }
    let dot = path.rfind('.')?;
    let base = &path[..dot];
    let kind = if mode == 1 { 'F' } else { 'M' };
    let name = format_name(base, kind, value);
    set_result(&name);
    if exists(&name) {
        return Some(name);
    }
    value = value / 10 * 10;
    loop {
        let name = format_name(base, kind, value);
        set_result(&name);
        if exists(&name) {
            return Some(name);
        }
        value -= 10;
        if value < 0 {
            break;
        }
    }
    set_result(fallback);
    None
}

/// 原典 0x0058cc20: 低詳細名の解決。
/// path が無ければ何も返さない。'_' (strchr、先頭方向) があれば
/// 名前へ path 全体を設定し、元の path をそのまま返す。
/// '.' (strrchr) が無ければ元の path を返す。
/// 拡張子を除いて書式 (シーム) で低詳細名を作り名前へ設定し、
/// 接頭辞書式 (シーム) で全体パスを作って存在確認する。
/// 場所が 0 (見つからない) なら何も返さず、そうでなければ
/// 設定した名前を返す。存在確認の有無自体が無い場合は 0 扱い。
pub enum LodNameResult {
    /// 返値なし
    None,
    /// 元の path をそのまま返す
    Original(String),
    /// 設定した名前を返す
    Name(String),
}

/// 原典 0x0058cc20 本体 (上記コメント参照)。
pub fn resolve_lod_name(
    path: Option<&str>,
    format_lod: &dyn Fn(&str) -> String,
    format_full: &dyn Fn(&str) -> String,
    locate: &mut dyn FnMut(&str) -> i32,
    set_name: &mut dyn FnMut(&str),
) -> LodNameResult {
    let path = match path {
        None => return LodNameResult::None,
        Some(v) => v,
    };
    if path.contains('_') {
        set_name(path);
        return LodNameResult::Original(String::from(path));
    }
    let dot = match path.rfind('.') {
        None => return LodNameResult::Original(String::from(path)),
        Some(i) => i,
    };
    let lod = format_lod(&path[..dot]);
    set_name(&lod);
    let full = format_full(&lod);
    let location = locate(&full);
    if location == 0 {
        return LodNameResult::None;
    }
    LodNameResult::Name(lod)
}

/// 原典 0x005959c0: 未準備なら名前から派生パスを作って読み込む。
/// ready なら何もしない。名前が無い、または '.' が無ければ何もしない。
/// '.' で切断し接尾辞 (シーム: グローバル文字列) を付けて
/// 読み込み関数 → 準備関数 (0x005957f0 相当) の順に呼ぶ。
pub fn load_derived_if_not_ready(
    ready: bool,
    name: Option<&str>,
    suffix: &str,
    load: &mut dyn FnMut(&str),
    prepare: &mut dyn FnMut(),
) {
    if !ready {
        if let Some(current) = name {
            let mut path = String::from(current);
            if let Some(dot) = path.rfind('.') {
                path.truncate(dot);
                path.push_str(suffix);
                load(&path);
                prepare();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_name_default_uses_first() {
        let table = ["_a", "_b"];
        assert_eq!(build_variant_name("base", &table, 1), "base_b");
        assert_eq!(build_variant_name("base", &table, 9), "base_a");
    }

    #[test]
    fn nif_name_last_dot() {
        assert_eq!(derive_nif_name(Some("a.b/c.d")), Some("a.b/c.nif".to_string()));
        assert_eq!(derive_nif_name(Some("nodot")), None);
        assert_eq!(derive_nif_name(None), None);
    }

    #[test]
    fn prefix_name_unchanged_without_underscore() {
        let fmt = |s: &str| format!("X{s}");
        match derive_prefix_name(Some("abc"), &fmt) {
            PrefixNameResult::Unchanged(v) => assert_eq!(v, "abc"),
            _ => panic!("unexpected"),
        }
        match derive_prefix_name(Some("a_b_c"), &fmt) {
            PrefixNameResult::Formatted(v) => assert_eq!(v, "Xa_b"),
            _ => panic!("unexpected"),
        }
    }

    #[test]
    fn detail_search_steps_down() {
        let fmt = |base: &str, kind: char, v: i32| format!("{base}{kind}{v}");
        let mut tried: Vec<String> = Vec::new();
        let mut exists = |name: &str| {
            tried.push(name.to_string());
            name.ends_with("M80")
        };
        let mut set = |_: &str| {};
        let found = find_detail_texture_name(0, 87, Some("tex.dds"), &fmt, &mut exists, "FB", &mut set);
        assert_eq!(found, Some("texM80".to_string()));
        assert_eq!(tried, vec!["texM87", "texM80"]);
        let mut never = |_: &str| false;
        let mut last_set = String::new();
        let mut set2 = |s: &str| last_set = s.to_string();
        let none = find_detail_texture_name(0, 5, Some("tex.dds"), &fmt, &mut never, "FB", &mut set2);
        assert_eq!(none, None);
        assert_eq!(last_set, "FB");
    }

    #[test]
    fn lod_underscore_shortcut() {
        let fmt = |s: &str| format!("{s}_lod");
        let full = |s: &str| format!("full:{s}");
        let mut locate = |_: &str| 1;
        let mut set = |_: &str| {};
        match resolve_lod_name(Some("a_b.nif"), &fmt, &full, &mut locate, &mut set) {
            LodNameResult::Original(v) => assert_eq!(v, "a_b.nif"),
            _ => panic!("unexpected"),
        }
        match resolve_lod_name(Some("ab.nif"), &fmt, &full, &mut locate, &mut set) {
            LodNameResult::Name(v) => assert_eq!(v, "ab_lod"),
            _ => panic!("unexpected"),
        }
    }
}
