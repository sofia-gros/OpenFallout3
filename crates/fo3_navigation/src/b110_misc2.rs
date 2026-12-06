//! B110 ハッシュ表・リンク表・レベル伝播まわりの下書き。
//! 未モデル化の呼び出し先は名前つきシームとして分離する。検証は後段フェーズ。

use crate::b110_geom::Pt3;

/// ハッシュ表のノード（アリーナ方式）。
#[derive(Clone, Debug)]
pub struct HashNode {
    pub key: u16,
    pub next: Option<usize>,
    pub cleared: bool,
    pub deleted: bool,
}

/// 台帳 G013:332 用ハッシュ表モデル。
#[derive(Clone, Debug, Default)]
pub struct KeyHashTable {
    pub buckets: Vec<Option<usize>>,
    pub nodes: Vec<HashNode>,
    pub count: usize,
}

/// 台帳 G013:332 — キーを探して連結から外し、消去して件数を減らす。
pub fn hash_remove(table: &mut KeyHashTable, key: u16, hash_index: usize) -> bool {
    let item = table.buckets[hash_index];
    if let Some(item_idx) = item {
        if table.nodes[item_idx].key == key {
            let next = table.nodes[item_idx].next;
            table.buckets[hash_index] = next;
            table.nodes[item_idx].cleared = true;
            table.nodes[item_idx].deleted = true;
            table.count -= 1;
            return true;
        }
        let mut prior = item_idx;
        let mut next = table.nodes[prior].next;
        while let Some(n) = next {
            if table.nodes[n].key == key {
                break;
            }
            prior = n;
            next = table.nodes[n].next;
        }
        if let Some(n) = next {
            let nn = table.nodes[n].next;
            table.nodes[prior].next = nn;
            table.nodes[n].cleared = true;
            table.nodes[n].deleted = true;
            table.count -= 1;
            return true;
        }
    }
    false
}

/// 台帳 G013:336 — 2つの配列からレベル値（ビット13..15）の最大を集める。
pub fn max_level_scan(
    entries_flags: &[u32],
    arr_a: &[usize],
    arr_b: &[usize],
) -> u32 {
    let mut maxv: u32 = 0;
    for &i in arr_a {
        let v = (entries_flags[i] >> 13) & 7;
        if maxv <= v {
            maxv = v;
        }
    }
    for &i in arr_b {
        let v = (entries_flags[i] >> 13) & 7;
        if maxv <= v {
            maxv = v;
        }
    }
    maxv
}

/// 台帳 G013:337 — 範囲とインデックス列のノードへレベル+1（上限7）を書き込む。
pub fn bump_levels(nodes_flags: &mut [u32], range_start: usize, range_count: usize, level: u16, indices: &[usize]) {
    for i in range_start..range_start + range_count {
        let mut lvl = level + 1;
        if lvl > 7 {
            lvl = 7;
        }
        let idx = i;
        nodes_flags[idx] = (nodes_flags[idx] & 0xffff_1fff) | ((lvl as u32) << 13);
    }
    for &k in indices {
        let cur = ((nodes_flags[k] >> 13) & 7) as u16;
        let mut lvl = cur + 1;
        if lvl > 7 {
            lvl = 7;
        }
        nodes_flags[k] = (nodes_flags[k] & 0xffff_1fff) | ((lvl as u32) << 13);
    }
}

/// リンク表の1件。
#[derive(Clone, Copy, Debug)]
pub struct LinkEntry {
    pub first: u16,
    pub second: u16,
    pub slot_first: u32,
    pub slot_second: u32,
}

/// 台帳 G013:338 — リンク表をたどり、両端ノードのリンクスロットを相互に設定。
pub fn apply_link_table(links: &[LinkEntry], node_flags: &mut [u32], node_links: &mut [[u16; 8]]) {
    for e in links {
        if e.first == 0xffff || e.second == 0xffff {
            continue;
        }
        let slot = e.slot_first as usize;
        let node = e.first as usize;
        node_flags[node] &= !(1u32 << slot);
        node_links[node][slot] = e.second;
        let slot2 = e.slot_second as usize;
        let node2 = e.second as usize;
        node_flags[node2] &= !(1u32 << slot2);
        node_links[node2][slot2] = e.first;
    }
}

/// 台帳 G013:346 の要素モデル。
#[derive(Clone, Debug)]
pub struct PairEntry {
    pub first_flag2: bool,
    pub first_flag6: bool,
    pub second_flag2: bool,
    pub second_flag6: bool,
    pub kind10: u32,
    pub has_resource: bool,
    pub first_dead: bool,
    pub second_dead: bool,
    pub released: bool,
}

/// 台帳 G013:346 — 条件に合う要素を解放（シーム相当の印）して除去する走査。
pub fn cleanup_pair_entries(entries: &mut Vec<PairEntry>) {
    let mut i = 0usize;
    while i < entries.len() {
        let e = &entries[i];
        let cond_a = (!e.first_flag2 && e.first_flag6)
            || (!e.second_flag2 && e.second_flag6)
            || (e.first_flag2 && e.second_flag2 && e.kind10 != 1);
        let cond_b = e.kind10 == 1 && (e.first_dead || e.second_dead);
        if cond_a || cond_b {
            if entries[i].has_resource {
                entries[i].released = true;
            }
            entries.remove(i);
            continue;
        }
        i += 1;
    }
}

/// 頂点参照のモデル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VertexRef {
    pub index: usize,
    pub flag2: bool,
    pub flag6: bool,
}

/// 台帳 G013:349 — 頂点ペアが辺として追加可能か。
/// 点包含テストはシーム、線分交差は G013:316 の述語を使う。
pub fn vertex_pair_ok(
    a: VertexRef,
    b: VertexRef,
    vertices: &[Pt3],
    edges: &[(usize, usize)],
    point_test: &dyn Fn(Pt3) -> bool,
) -> bool {
    if a.flag2 && b.flag2 {
        return false;
    }
    if !a.flag2 && a.flag6 {
        return false;
    }
    if !b.flag2 && b.flag6 {
        return false;
    }
    let pa = vertices[a.index];
    let pb = vertices[b.index];
    let first = crate::b110_geom::Pt2::new(pa.x, pa.y);
    let second = crate::b110_geom::Pt2::new(pb.x, pb.y);
    if a.flag2 != b.flag2 {
        let mid = Pt3::new((pa.x + pb.x) * 0.5, (pa.y + pb.y) * 0.5, (pa.z + pb.z) * 0.5);
        if !point_test(mid) {
            return false;
        }
    }
    for i in (0..edges.len()).rev() {
        let (ea, eb) = edges[i];
        if (ea == a.index && eb == b.index) || (ea == b.index && eb == a.index) {
            return false;
        }
        if ea != a.index && eb != a.index && ea != b.index && eb != b.index {
            let pc = vertices[ea];
            let pd = vertices[eb];
            let third = crate::b110_geom::Pt2::new(pc.x, pc.y);
            let fourth = crate::b110_geom::Pt2::new(pd.x, pd.y);
            if crate::b110_geom_b::segments_cross_predicate(first, second, third, fourth) {
                return false;
            }
        }
        let _ = i;
    }
    true
}

/// 台帳 G013:350 のレコードモデル。
#[derive(Clone, Debug)]
pub struct PoolRecord {
    pub index: u16,
    pub kind: u8,
    pub a: u8,
    pub b: u8,
    pub valid: bool,
    pub field06: u32,
}

/// 台帳 G013:350 — プールからレコードを作り、a/b が両方0なら点テストで有効判定。
/// 割り当て失敗時は None（元はヌル参照で継続するが、下書きでは安全側に倒す）。
pub fn make_pool_record(
    index: u16,
    kind: u8,
    a: u8,
    b: u8,
    alloc: &mut dyn FnMut() -> Option<PoolRecord>,
    point_at_index: Pt3,
    point_test: &dyn Fn(&Pt3) -> bool,
) -> Option<PoolRecord> {
    let mut p = alloc()?;
    p.index = index;
    p.kind = kind;
    p.a = a;
    p.b = b;
    p.valid = false;
    p.field06 = 0;
    let valid = if a == 0 && b == 0 {
        point_test(&point_at_index)
    } else {
        true
    };
    p.valid = valid;
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_remove_cases() {
        let mut t = KeyHashTable {
            buckets: vec![Some(0)],
            nodes: vec![
                HashNode { key: 10, next: Some(1), cleared: false, deleted: false },
                HashNode { key: 20, next: None, cleared: false, deleted: false },
            ],
            count: 2,
        };
        assert!(hash_remove(&mut t, 20, 0));
        assert_eq!(t.count, 1);
        assert_eq!(t.nodes[0].next, None);
        assert!(hash_remove(&mut t, 10, 0));
        assert_eq!(t.buckets[0], None);
        assert!(!hash_remove(&mut t, 99, 0));
    }

    #[test]
    fn level_cases() {
        // フラグのビット13..15 に 3 と 5 を埋める
        let flags = vec![3u32 << 13, 5u32 << 13, 1u32 << 13];
        assert_eq!(max_level_scan(&flags, &[0, 2], &[1]), 5);
        let mut nodes = vec![0u32; 4];
        bump_levels(&mut nodes, 0, 2, 2, &[3]);
        assert_eq!((nodes[0] >> 13) & 7, 3);
        assert_eq!((nodes[3] >> 13) & 7, 1);
        let mut nodes2 = vec![7u32 << 13];
        bump_levels(&mut nodes2, 0, 0, 0, &[0]);
        assert_eq!((nodes2[0] >> 13) & 7, 7);
    }

    #[test]
    fn link_table_cases() {
        let links = vec![
            LinkEntry { first: 0, second: 1, slot_first: 2, slot_second: 3 },
            LinkEntry { first: 0xffff, second: 1, slot_first: 0, slot_second: 0 },
        ];
        let mut flags = vec![0xffffu32; 2];
        let mut node_links = vec![[0u16; 8]; 2];
        apply_link_table(&links, &mut flags, &mut node_links);
        assert_eq!(node_links[0][2], 1);
        assert_eq!(node_links[1][3], 0);
        assert_eq!(flags[0] & (1 << 2), 0);
    }

    #[test]
    fn cleanup_cases() {
        let mut entries = vec![
            PairEntry { first_flag2: false, first_flag6: true, second_flag2: false, second_flag6: false, kind10: 0, has_resource: true, first_dead: false, second_dead: false, released: false },
            PairEntry { first_flag2: false, first_flag6: false, second_flag2: false, second_flag6: false, kind10: 0, has_resource: false, first_dead: false, second_dead: false, released: false },
        ];
        cleanup_pair_entries(&mut entries);
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn pair_ok_and_record() {
        let verts = vec![Pt3::new(0.0, 0.0, 0.0), Pt3::new(1.0, 0.0, 0.0)];
        let a = VertexRef { index: 0, flag2: false, flag6: false };
        let b = VertexRef { index: 1, flag2: false, flag6: false };
        assert!(vertex_pair_ok(a, b, &verts, &[], &|_| true));
        assert!(!vertex_pair_ok(a, b, &verts, &[(0, 1)], &|_| true));
        let mut alloc = || Some(PoolRecord { index: 0, kind: 0, a: 0, b: 0, valid: false, field06: 9 });
        let rec = make_pool_record(7, 2, 0, 0, &mut alloc, Pt3::default(), &|_| true).unwrap();
        assert_eq!(rec.index, 7);
        assert!(rec.valid);
        let rec2 = make_pool_record(7, 2, 1, 0, &mut alloc, Pt3::default(), &|_| false).unwrap();
        assert!(rec2.valid);
    }

}
