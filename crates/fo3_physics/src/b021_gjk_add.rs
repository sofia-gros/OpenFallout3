//! B021 ドラフト: GSK マニフォールドへの接触点追加。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

use crate::b021_gjk::{compact_used_vertices, ManifoldEntry, ManifoldSet};

/// 接触キー（台帳 G305:7）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactKey {
    /// A 側頂点数
    pub num_a: i32,
    /// B 側頂点数
    pub num_b: i32,
    /// 頂点 id 列（A 側の後に B 側）
    pub ids: Vec<u16>,
}

/// 接触レコード（台帳 G305:7）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ContactRecord {
    /// id
    pub id: u16,
    /// データトークン
    pub data: usize,
}

/// 接触キャッシュ（台帳 G305:7）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ContactCache {
    /// 点列
    pub points: Vec<ContactRecord>,
}

/// 接触文脈（台帳 G305:7）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactContext {
    /// ユーザデータトークン
    pub user_data: usize,
}

/// 接触マネージャのシーム（台帳 G305:7）。
pub trait ContactManager {
    /// 接触の除去。
    fn remove(&mut self, id: u16, user_data: usize);
    /// 接触の追加。失敗時は 0xffff。
    fn add(
        &mut self,
        a: usize,
        b: usize,
        c: usize,
        context: &ContactContext,
        key: &ContactKey,
        point: &mut ContactRecord,
    ) -> u16;
}

/// 追加処理のシーム（台帳 G305:7）。
pub struct AddPointSeams<'a> {
    /// キャッシュ内インデックスの決定
    pub cache_index: fn(&ContactCache) -> i32,
    /// 更新対象エントリの取得（ContactEntry(set, 0) 相当）
    pub entry_for_update: fn(&mut ManifoldSet) -> &mut ManifoldEntry,
    /// マネージャ
    pub manager: &'a mut dyn ContactManager,
}

/// 接触点の追加（台帳 G305:7）— 部分着地。
/// 満杯時はキャッシュインデックスで置換し（失敗で 5、追加失敗で
/// 末尾詰め直して 6）、空きがある時は末尾へ追加する（遅延不可の
/// 追加失敗で 5）。その後、キーの頂点を頂点列へ登録し、
/// オフセットを埋める。中核の分岐と順序は着地し、マネージャと
/// エントリ取得はシームに残す。
#[allow(clippy::too_many_arguments)]
pub fn add_contact_point(
    set: &mut ManifoldSet,
    a: usize,
    b: usize,
    c: usize,
    context: &ContactContext,
    key: &ContactKey,
    point: &mut ContactRecord,
    cache: &mut ContactCache,
    seams: &mut AddPointSeams,
    defer: bool,
) -> i32 {
    let mut replaced = 4i32;
    let id: u16;
    if set.count == 4 {
        let index = (seams.cache_index)(cache);
        if index == 4 {
            return 5;
        }
        let index = index as usize;
        seams
            .manager
            .remove(set.entries[index].id, context.user_data);
        if index != 0 {
            set.entries[index] = set.entries[0];
        } else {
            set.entries[index] = set.entries[1];
        }
        compact_used_vertices(set);
        let new_id = seams.manager.add(a, b, c, context, key, point);
        if new_id == 0xffff {
            set.entries[0] = set.entries[3];
            let res = set.count as usize;
            let new_count = res - 1;
            set.count = new_count as u8;
            let words = ((set.num_a as i32 + set.num_b as i32 - 1) >> 1) as usize;
            let dst = new_count * 2;
            let src = res * 2;
            for w in 0..=words {
                set.tail_words[dst + w] = set.tail_words[src + w];
            }
            let from = cache.points[3];
            cache.points[index] = from;
            return 6;
        }
        id = new_id;
        point.id = id;
        let fresh = *point;
        cache.points[index] = fresh;
        replaced = index as i32;
    } else {
        let new_id = if defer && key.num_b != 3 {
            0xffff
        } else {
            let nid = seams.manager.add(a, b, c, context, key, point);
            if nid == 0xffff {
                return 5;
            }
            nid
        };
        id = new_id;
        point.id = id;
        let res = set.count as usize;
        let new_count = res + 1;
        let last_word = ((set.num_b as i32 + set.num_a as i32 - 1) >> 1) as usize;
        let dst = new_count * 2;
        let src = res * 2;
        for w in (0..=last_word).rev() {
            set.tail_words[dst + w] = set.tail_words[src + w];
        }
        if set.entries.len() <= res {
            set.entries.resize(res + 1, ManifoldEntry::default());
        }
        let first = set.entries[0];
        set.entries[res] = first;
        set.count = new_count as u8;
    }
    {
        let entry = (seams.entry_for_update)(set);
        entry.num_a = key.num_a as u8;
        entry.num_b = key.num_b as u8;
        entry.offs = [0; 4];
        entry.id = id;
    }
    let mut selected = 0u32;
    for i in 0..key.num_a as usize {
        let vertex = key.ids[i];
        let mut index = 0usize;
        let mut found = false;
        while index < set.num_a as usize {
            if set.vertex_id(index) == vertex {
                found = true;
                break;
            }
            index += 1;
        }
        if !found {
            let mut end = set.num_a as usize + set.num_b as usize;
            while end > index {
                let prev = set.vertex_id(end - 1);
                set.set_vertex_id(end, prev);
                end -= 1;
            }
            set.set_vertex_id(index, vertex);
            set.num_a += 1;
            selected += 0x10;
        }
        let entry = (seams.entry_for_update)(set);
        entry.offs[i] = (index << 4) as u8;
    }
    if selected != 0 {
        for contact in 1..set.count as usize {
            let (num_a, num_b) = {
                let e = &set.entries[contact];
                (e.num_a as usize, e.num_b as usize)
            };
            for j in num_a..num_a + num_b {
                set.entries[contact].offs[j] =
                    set.entries[contact].offs[j].wrapping_add(selected as u8);
            }
        }
    }
    let mut i = 0usize;
    while i < key.num_b as usize {
        let vertex = key.ids[key.num_a as usize + i];
        let mut index = set.num_a as usize;
        let end = set.num_a as usize + set.num_b as usize;
        let mut found = false;
        while index < end {
            if set.vertex_id(index) == vertex {
                found = true;
                break;
            }
            index += 1;
        }
        if !found {
            set.set_vertex_id(index, vertex);
            set.num_b += 1;
        }
        let entry = (seams.entry_for_update)(set);
        entry.offs[key.num_a as usize + i] = (index << 4) as u8;
        i += 1;
    }
    replaced
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Mgr;
    impl ContactManager for Mgr {
        fn remove(&mut self, _id: u16, _u: usize) {}
        fn add(
            &mut self,
            _a: usize,
            _b: usize,
            _c: usize,
            _ctx: &ContactContext,
            _key: &ContactKey,
            _point: &mut ContactRecord,
        ) -> u16 {
            42
        }
    }

    #[test]
    fn append_path_adds_entry() {
        let mut set = ManifoldSet {
            num_a: 1,
            num_b: 0,
            count: 1,
            entries: vec![ManifoldEntry::default()],
            tail_words: vec![0; 16],
        };
        set.set_vertex_id(0, 7);
        let mut cache = ContactCache {
            points: vec![ContactRecord::default(); 4],
        };
        let mut mgr = Mgr;
        let mut seams = AddPointSeams {
            cache_index: |_c| 4,
            entry_for_update: |s| &mut s.entries[0],
            manager: &mut mgr,
        };
        let key = ContactKey { num_a: 1, num_b: 0, ids: vec![7] };
        let mut point = ContactRecord::default();
        let ctx = ContactContext { user_data: 0 };
        let r = add_contact_point(
            &mut set, 0, 0, 0, &ctx, &key, &mut point, &mut cache, &mut seams, false,
        );
        assert_eq!(r, 4);
        assert_eq!(set.count, 2);
        assert_eq!(point.id, 42);
    }
}
