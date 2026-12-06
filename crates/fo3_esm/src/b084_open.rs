//! B084 ファイルオープンとスレッド別複製群。

/// ファイルを開く際の拡張子フォールバック名を作る（L75・核）。
/// 拡張子があれば切り捨て、無ければそのまま、末尾に既定拡張子を付ける。
pub fn fallback_open_name(dir: &str, name: &str, default_ext: &str) -> String {
    let stem = match name.find('.') {
        Some(i) => &name[..i],
        None => name,
    };
    format!("{dir}{stem}{default_ext}")
}

/// オープン失敗時のエラーコード変換（L75・核）。
/// 内部エラー 2→2、13→9、それ以外は 0（変換なし）。
pub fn map_open_error(inner: u32) -> u32 {
    match inner {
        2 => 2,
        13 => 9,
        _ => 0,
    }
}

/// オープン後の再読込要否（L75・核）。
/// タグが 'REDR' でなく、版が期待値と異なれば再読込する。
pub fn needs_reopen(tag: u32, version: u32, expected_version: u32) -> bool {
    tag != 0x5245_4452 && version != expected_version
}

/// スレッド別複製のフラグ継承（L79・核）。
pub fn clone_inherited_flags(source_flags: u32) -> u32 {
    if source_flags & 1 != 0 {
        1
    } else {
        0
    }
}

/// スレッド別複製へ移す値のパッキング（L79・核）：上位バイトへ値を置く。
pub fn clone_pack_value(old: u32, value: u8) -> u32 {
    (old & 0x00ff_ffff) | ((value as u32) << 24)
}

/// ルートファイル解決（L80・核）。
/// 親をたどって根に至る。現在のスレッドが所有スレッドなら根をそのまま返し、
/// そうでなければスレッド別複製の対象になることを示す。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RootResolution {
    /// 根ファイルをそのまま使う。
    Direct(usize),
    /// 根ファイルのスレッド別複製を使う。
    CloneForThread(usize),
}

/// 親リンク列（None で根）から根の添字を求める。
pub fn resolve_root(parents: &[Option<usize>], start: usize) -> usize {
    let mut cur = start;
    while let Some(p) = parents.get(cur).copied().flatten() {
        cur = p;
    }
    cur
}

/// スレッド照合つきルート解決。
pub fn resolve_root_for_thread(parents: &[Option<usize>], start: usize, current_thread: u32, owner_thread: u32) -> RootResolution {
    let root = resolve_root(parents, start);
    if current_thread == owner_thread {
        RootResolution::Direct(root)
    } else {
        RootResolution::CloneForThread(root)
    }
}

/// 編集名の長さ（L81）。
///
/// 再入ガードが立っていれば 0。そうでなければガードを立てて名前を取り、
/// 名前があればそのバイト長、無ければ 0 を返す。
pub fn editor_name_length(guard: &mut bool, name: Option<&str>) -> i32 {
    if *guard {
        return 0;
    }
    *guard = true;
    let result = name.map(|n| n.len() as i32).unwrap_or(0);
    *guard = false;
    if name.is_some() {
        result
    } else {
        0
    }
}

/// 乱数生成器シングルトンへの参照トークン（L102・核）。
/// 原典は静的生成器そのものを返すため、識別トークンを返す形で表す。
pub fn generator_singleton_token() -> u64 {
    0x4752_4e47 // 'GRNG'
}

/// 汎用シングルトンへの参照トークン（L214・核）。
pub fn generic_singleton_token() -> u64 {
    0x5349_4e47 // 'SING'
}

/// 条件リスト解決の警告種別（L92・部分）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ListResolveWarning {
    /// 警告なし。
    None,
    /// 所有者あり・編集名あり。
    OwnerNamed,
    /// 所有者あり・編集名なし。
    OwnerUnnamed,
    /// 所有者なし。
    NoOwner,
}

/// リストが見つからない場合の警告種別を選ぶ。
pub fn list_resolve_warning(has_owner: bool, owner_name_len: i32) -> ListResolveWarning {
    if has_owner {
        if owner_name_len != 0 {
            ListResolveWarning::OwnerNamed
        } else {
            ListResolveWarning::OwnerUnnamed
        }
    } else {
        ListResolveWarning::NoOwner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback_name_strips_extension() {
        assert_eq!(fallback_open_name("Data\\", "Foo.esp", ".esm"), "Data\\Foo.esm");
        assert_eq!(fallback_open_name("Data\\", "Foo", ".esm"), "Data\\Foo.esm");
    }
    #[test]
    fn open_error_and_reopen() {
        assert_eq!(map_open_error(2), 2);
        assert_eq!(map_open_error(13), 9);
        assert_eq!(map_open_error(5), 0);
        assert!(needs_reopen(0x1111, 1, 2));
        assert!(!needs_reopen(0x5245_4452, 1, 2));
        assert!(!needs_reopen(0x1111, 2, 2));
    }
    #[test]
    fn clone_packing() {
        assert_eq!(clone_pack_value(0xaabb_ccdd, 0x12), 0x12bb_ccdd);
        assert_eq!(clone_inherited_flags(3), 1);
        assert_eq!(clone_inherited_flags(2), 0);
    }
    #[test]
    fn root_resolution() {
        let parents = vec![None, Some(0), Some(1)];
        assert_eq!(resolve_root(&parents, 2), 0);
        assert_eq!(resolve_root_for_thread(&parents, 2, 7, 7), RootResolution::Direct(0));
        assert_eq!(resolve_root_for_thread(&parents, 2, 8, 7), RootResolution::CloneForThread(0));
    }
    #[test]
    fn editor_name_length_guard() {
        let mut g = false;
        assert_eq!(editor_name_length(&mut g, Some("abcde")), 5);
        assert!(!g);
        assert_eq!(editor_name_length(&mut g, None), 0);
        let mut g2 = true;
        assert_eq!(editor_name_length(&mut g2, Some("abc")), 0);
    }
    #[test]
    fn warning_selection() {
        assert_eq!(list_resolve_warning(true, 3), ListResolveWarning::OwnerNamed);
        assert_eq!(list_resolve_warning(true, 0), ListResolveWarning::OwnerUnnamed);
        assert_eq!(list_resolve_warning(false, 0), ListResolveWarning::NoOwner);
    }
}
