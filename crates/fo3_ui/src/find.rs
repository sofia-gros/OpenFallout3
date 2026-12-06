//! リスト検索系（名前ハッシュ検索、物々交換エントリ検索、キー検索）。

/// VA 006215d0 のリスト項目: 名前を持つ項目。
#[derive(Clone, Debug, PartialEq)]
pub struct FindItem {
    pub name: String,
}

/// VA 006215d0: 名前ハッシュが key に一致する最初の項目の添字を返す。
/// hash: 名前ハッシュ化シーム。
pub fn find_by_name<H: FnMut(&str) -> u32>(items: &[FindItem], key: u32, hash: &mut H) -> Option<usize> {
    for (i, item) in items.iter().enumerate() {
        if hash(&item.name) == key {
            return Some(i);
        }
    }
    None
}

/// VA 00621610: 見つかれば項目へ apply シームを適用し true。
pub fn find_and_apply<H: FnMut(&str) -> u32, A: FnMut(usize, i32)>(
    items: &[FindItem], id: i32, arg: i32, hash: &mut H, apply: &mut A,
) -> bool {
    if let Some(m) = find_by_name(items, id as u32, hash) {
        apply(m, arg);
        return true;
    }
    false
}

/// VA 00621640: 見つかれば項目の query シーム結果、無ければ 0。
pub fn find_and_query<H: FnMut(&str) -> u32, Q: FnMut(usize) -> i32>(
    items: &[FindItem], key: i32, hash: &mut H, query: &mut Q,
) -> i32 {
    if let Some(target) = find_by_name(items, key as u32, hash) {
        return query(target);
    }
    0
}

/// VA 00621660: 見つかれば項目へ handle シームを適用し true。
pub fn find_and_handle<H: FnMut(&str) -> u32, A: FnMut(usize, i32)>(
    items: &[FindItem], param1: i32, param2: i32, hash: &mut H, apply: &mut A,
) -> bool {
    if let Some(target) = find_by_name(items, param1 as u32, hash) {
        apply(target, param2);
        return true;
    }
    false
}

/// VA 00621690: 見つかればハンドラシームを適用し true。
pub fn find_and_dispatch<H: FnMut(&str) -> u32, A: FnMut(usize, i32)>(
    items: &[FindItem], id: i32, arg: i32, hash: &mut H, apply: &mut A,
) -> bool {
    if let Some(h) = find_by_name(items, id as u32, hash) {
        apply(h, arg);
        return true;
    }
    false
}

/// VA 00632580 の交換エントリ: キーと先頭値（任意）を持つ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarterItem {
    pub key: u32,
    pub first: Option<i32>,
}

/// VA 00632580 のリストノード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarterNode {
    pub item: Option<BarterItem>,
}

/// VA 00632580: キー一致かつ先頭値一致の項目を探す（先頭値なしは 0 として比較）。
pub fn barter_find(nodes: &[BarterNode], key_item: &BarterItem) -> Option<BarterItem> {
    let mut found: Option<BarterItem> = None;
    let mut i = 0;
    while found.is_none() && i < nodes.len() {
        if let Some(x) = nodes[i].item {
            if key_item.key == x.key {
                let lf = key_item.first.unwrap_or(0);
                let xf = x.first.unwrap_or(0);
                if lf == xf {
                    found = Some(x);
                }
            }
        } else {
            break;
        }
        i += 1;
    }
    found
}

/// VA 00636fb0 のキー/値エントリ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapEntry {
    pub key: u32,
    pub value: usize,
}

/// VA 00636fb0: キーで値を引く。途中の空エントリで打ち切る（トレースどおり）。
pub fn map_lookup(entries: &[Option<MapEntry>], key: u32) -> Option<usize> {
    if key == 0 {
        return None;
    }
    for entry in entries {
        let entry = (*entry)?;
        if entry.key == key {
            return Some(entry.value);
        }
    }
    None
}

/// VA 00632d70: 対象が無ければ 0、あれば find シームの結果。
pub fn find_or_zero<F: FnMut(usize) -> i32>(target: Option<usize>, find: &mut F) -> i32 {
    match target {
        None => 0,
        Some(t) => find(t),
    }
}

/// VA 0062cfc0: ID で対象を引くシームが見つかれば破棄シームを呼んで true。
pub fn delete_by_id<L: FnMut(u32) -> Option<usize>, D: FnMut(usize)>(
    id: u32, lookup: &mut L, destroy: &mut D,
) -> bool {
    if let Some(object) = lookup(id) {
        destroy(object);
        return true;
    }
    false
}

/// VA 0063dc20 の項目: 特性 0xfac を持つタイル（float 値で事前解決）とペイロード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IndexItem {
    pub trait_fac: f32,
    pub payload: usize,
}

/// VA 0063dc20: positional=true なら位置、false なら特性 0xfac の値が (float)index に
/// 一致する項目を探す。空リストなら None。
pub fn index_lookup(items: &[IndexItem], index: u32, positional: bool) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    if positional {
        // WHILE(node) { IF(i++==index) break; node=node->next } と等価な走査
        let mut i: u32 = 0;
        let mut node: Option<usize> = Some(0);
        while let Some(n) = node {
            let cur = i;
            i += 1;
            if cur == index {
                return Some(n);
            }
            node = if n + 1 < items.len() { Some(n + 1) } else { None };
        }
        return None;
    }
    let wanted = index as f32;
    for (i, item) in items.iter().enumerate() {
        if item.trait_fac == wanted {
            return Some(i);
        }
    }
    None
}

/// VA 0063dcc0: 0063dc20 で項目を引き、そのペイロードを返す。
pub fn map_deref_lookup(items: &[IndexItem], a: u32, b: u32) -> Option<usize> {
    let p = index_lookup(items, a, b != 0)?;
    Some(items[p].payload)
}
