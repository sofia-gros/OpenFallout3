//! テクスチャパレット（キャッシュ）の下書き：パスハッシュによる検索・挿入、
//! パス検索、登録、参照の少ない項目のパージ、削除。
//!
//! ロック取得・解放と参照カウント操作はイベント／シームで表し、処理順序と
//! 走査方向はトレースどおりに再現する。

/// キャッシュ項目。
#[derive(Debug, Clone, PartialEq)]
pub struct TextureCacheItem {
    /// テクスチャ識別子。
    pub texture_id: u32,
    /// リソース名（フルパス）。
    pub resource_name: String,
    /// 名前先頭からのオフセット（比較に使う開始位置）。
    pub name_offset: i16,
    /// テクスチャサイズレベル。
    pub size_level: u16,
    /// ファイルエントリがあるか。
    pub has_file_entry: bool,
    /// 参照カウント。
    pub ref_count: u32,
}

/// パス文字列のハッシュ（バケット選択用）。単純な多項式ハッシュで代替する
/// 内部シームであり、呼び出し側は戻り値をバケット添字として使う。
pub fn path_hash(name: &str) -> usize {
    let mut h: usize = 0;
    for b in name.bytes() {
        h = h.wrapping_mul(31).wrapping_add(b as usize);
    }
    h
}

/// パスのベース名開始オフセット。最後の区切り文字の直後を返す
/// （区切りがなければ 0）。大小文字の扱いは呼び出し側シームに委ねる。
pub fn path_name_offset(path: &str) -> usize {
    match path.rfind(['\\', '/']) {
        Some(idx) => idx + 1,
        None => 0,
    }
}

/// バケット列を持つキャッシュ。
#[derive(Debug, Default)]
pub struct TexturePalette {
    /// バケット列（各バケットは項目の連結リスト）。
    pub buckets: Vec<Vec<TextureCacheItem>>,
    /// 項目総数。
    pub item_count: i32,
}

impl TexturePalette {
    /// バケット数付きで作る。
    pub fn new(bucket_count: usize) -> Self {
        Self {
            buckets: vec![Vec::new(); bucket_count],
            item_count: 0,
        }
    }

    /// 検索または挿入。テクスチャのリソース名からオフセットとハッシュを
    /// 求め、同バケット内を名前（オフセット位置から）で比較して既存項目を
    /// 探す。なければ先頭へ新規項目を挿入し、総数を増やして返す。
    pub fn find_or_insert(&mut self, texture_id: u32, resource_name: &str) -> usize {
        let offset = path_name_offset(resource_name);
        let name = &resource_name[offset..];
        let hash = path_hash(name) % self.buckets.len().max(1);
        for (idx, item) in self.buckets[hash].iter().enumerate() {
            let other = &item.resource_name[item.name_offset as usize..];
            if other == name {
                return idx;
            }
        }
        let item = TextureCacheItem {
            texture_id,
            resource_name: resource_name.to_string(),
            name_offset: offset as i16,
            size_level: 0,
            has_file_entry: false,
            ref_count: 1,
        };
        self.buckets[hash].insert(0, item);
        self.item_count += 1;
        0
    }
}

/// パスでテクスチャを検索する。キャッシュが存在する場合だけロックし、
/// 旧テクスチャ参照を先に解放して空にし、7つのマップを末尾（スロット7）
/// から順に検索して最初に見つかった時点で止める。
pub fn find_texture_by_path(
    cache_present: bool,
    old_texture: &mut Option<u32>,
    search_map: impl FnMut(usize, &str) -> Option<u32>,
    events: &mut Vec<String>,
) -> (bool, Option<u32>) {
    let mut found = false;
    let mut result = None;
    if cache_present {
        events.push("lock".to_string());
        if old_texture.is_some() {
            events.push("release_old".to_string());
            *old_texture = None;
        }
        let mut search_map = search_map;
        let mut slot = 7usize;
        loop {
            if slot == 0 {
                break;
            }
            slot -= 1;
            if let Some(tex) = search_map(slot, "") {
                found = true;
                result = Some(tex);
            }
            if found {
                break;
            }
        }
        events.push("unlock".to_string());
    }
    (found, result)
}

/// テクスチャを登録する。マネージャが存在する場合だけロックし、優先度を
/// 求めて検索・挿入し、サイズレベルを記録する。ファイルエントリがなければ
/// （引数または検索シームで）エントリを求め、登録シームを呼ぶ。
pub fn set_texture(
    manager_present: bool,
    priority: usize,
    palette: &mut TexturePalette,
    texture_id: u32,
    resource_name: &str,
    entry: Option<u32>,
    find_entry: impl FnOnce() -> Option<u32>,
    register: impl FnOnce(u32, usize),
    events: &mut Vec<String>,
) {
    if manager_present {
        events.push("lock".to_string());
        let idx = palette.find_or_insert(texture_id, resource_name);
        let hash = path_hash(&resource_name[path_name_offset(resource_name)..])
            % palette.buckets.len().max(1);
        palette.buckets[hash][idx].size_level = priority as u16;
        if !palette.buckets[hash][idx].has_file_entry {
            let entry = entry.or_else(find_entry);
            if let Some(e) = entry {
                palette.buckets[hash][idx].has_file_entry = true;
                register(e, idx);
            }
        }
        events.push("unlock".to_string());
    }
}

/// 参照カウントが 2 の項目を上限件数まで取り除くパージ。走査は
/// 「次へ進めてから判定」の順序で、最後の項目の参照を最後に減らす。
pub fn purge_cache(
    cache_present: bool,
    items: &mut Vec<TextureCacheItem>,
    limit: i32,
    events: &mut Vec<String>,
) -> i32 {
    let mut removed = 0;
    if cache_present {
        events.push("lock".to_string());
        let mut i = 0;
        let mut last_ref: Option<usize> = None;
        while i < items.len() {
            let item_ref = items[i].ref_count;
            if item_ref == 2 {
                if items[i].has_file_entry {
                    events.push("remove_by_key".to_string());
                }
                last_ref = Some(i);
                items.remove(i);
                removed += 1;
                if removed >= limit {
                    break;
                }
            } else {
                last_ref = Some(i);
                i += 1;
            }
        }
        if let Some(idx) = last_ref {
            if idx < items.len() {
                items[idx].ref_count = items[idx].ref_count.saturating_sub(1);
                if items[idx].ref_count == 0 {
                    events.push("delete_last".to_string());
                }
            }
        }
        events.push("unlock".to_string());
    }
    removed
}

/// テクスチャをキャッシュから削除する。項目が見つかればファイルエントリ
/// の除去→ノード除去の順で処理し真を返す。
pub fn remove_texture(
    cache_present: bool,
    palette: &mut TexturePalette,
    texture_id: u32,
    events: &mut Vec<String>,
) -> bool {
    let mut result = false;
    if cache_present {
        events.push("lock".to_string());
        for bucket in palette.buckets.iter_mut() {
            if let Some(pos) = bucket.iter().position(|it| it.texture_id == texture_id) {
                if bucket[pos].has_file_entry {
                    events.push("remove_by_key".to_string());
                }
                bucket.remove(pos);
                palette.item_count -= 1;
                result = true;
                break;
            }
        }
        events.push("unlock".to_string());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_or_insert_dedupes() {
        let mut p = TexturePalette::new(16);
        p.find_or_insert(1, "textures\\a.dds");
        p.find_or_insert(1, "textures\\a.dds");
        assert_eq!(p.item_count, 1);
        p.find_or_insert(2, "textures\\b.dds");
        assert_eq!(p.item_count, 2);
    }

    #[test]
    fn find_by_path_scans_from_slot6() {
        let mut old = Some(99u32);
        let mut events = Vec::new();
        let mut seen_slots = Vec::new();
        let (found, tex) = find_texture_by_path(
            true,
            &mut old,
            |slot, _| {
                seen_slots.push(slot);
                if slot == 5 {
                    Some(42)
                } else {
                    None
                }
            },
            &mut events,
        );
        assert!(found);
        assert_eq!(tex, Some(42));
        assert_eq!(seen_slots, vec![6, 5]);
        assert_eq!(old, None);
        assert_eq!(events, vec!["lock", "release_old", "unlock"]);
    }

    #[test]
    fn purge_removes_refcount2() {
        let mut items = vec![
            TextureCacheItem {
                texture_id: 1,
                resource_name: "a".into(),
                name_offset: 0,
                size_level: 0,
                has_file_entry: true,
                ref_count: 2,
            },
            TextureCacheItem {
                texture_id: 2,
                resource_name: "b".into(),
                name_offset: 0,
                size_level: 0,
                has_file_entry: false,
                ref_count: 5,
            },
        ];
        let mut events = Vec::new();
        let removed = purge_cache(true, &mut items, 10, &mut events);
        assert_eq!(removed, 1);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].texture_id, 2);
    }

    #[test]
    fn remove_texture_flow() {
        let mut p = TexturePalette::new(4);
        p.find_or_insert(7, "x\\y.dds");
        let mut events = Vec::new();
        assert!(remove_texture(true, &mut p, 7, &mut events));
        assert_eq!(p.item_count, 0);
        assert!(!remove_texture(true, &mut p, 7, &mut events));
    }
}
