//! B061 staging系（G351）その2: リンクノード解決、メッシュ複写の中核。

/// リンク。
#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    /// リンクの添字（配列内の書込位置）。
    pub index: usize,
    /// 3つのノード添字。
    pub nodes: [usize; 3],
}

/// リンクノード解決（G351:1203 の中核）。
/// ノードごとに大きさ total の配列を用意し link.index 位置へ
/// ノードを入れ、同じノードが複数配列位置に現れたら
/// 最初のものを残して残りを複写（シーム clone）に置き換え、
/// 複写個数を数える。最後にリンク側を配列の値で書き戻す。
/// 戻り値: 複写個数。
pub fn resolve_link_nodes(
    links: &mut [Link],
    total: usize,
    clone_seam: &dyn Fn(usize) -> usize,
) -> usize {
    use std::collections::HashMap;
    // ノード -> 長さ total の配列（None埋め）
    let mut map: HashMap<usize, Vec<Option<usize>>> = HashMap::new();
    for link in links.iter() {
        for node in link.nodes {
            let arr = map.entry(node).or_insert_with(|| vec![None; total]);
            arr[link.index] = Some(node);
        }
    }
    let mut copies = 0usize;
    for arr in map.values_mut() {
        let mut first: Option<usize> = None;
        for slot in arr.iter_mut() {
            if let Some(v) = *slot {
                if let Some(f) = first {
                    *slot = Some(clone_seam(f));
                    copies += 1;
                } else {
                    first = Some(v);
                }
            }
        }
    }
    for link in links.iter_mut() {
        for j in 0..3 {
            let node = link.nodes[j];
            if let Some(arr) = map.get(&node) {
                if let Some(v) = arr[link.index] {
                    link.nodes[j] = v;
                }
            }
        }
    }
    copies
}

/// メッシュ複写の中核（G351:1204）。
/// 頂点を複写して旧→新の対応を作り、三角形の頂点を差し替え、
/// 辺については裸でなければリンク先を引き、既知なら結合し、
/// 未知なら対応表へ登録する。
/// 入力: 頂点数、三角形の頂点添字列、辺情報
/// (三角形添字, 辺番号, 裸か, リンク先uid, 自分のuid)。
/// 戻り値: (新頂点対応表, 新三角形, 結合した辺の (自分のuid, リンク先uid) 列)
pub fn copy_mesh_core(
    vertex_count: usize,
    triangles: &[[usize; 3]],
    edges: &[(usize, usize, bool, u64, u64)],
) -> (Vec<usize>, Vec<[usize; 3]>, Vec<(u64, u64)>) {
    use std::collections::HashMap;
    let vertex_map: Vec<usize> = (0..vertex_count).collect();
    let new_triangles: Vec<[usize; 3]> = triangles
        .iter()
        .map(|t| [vertex_map[t[0]], vertex_map[t[1]], vertex_map[t[2]]])
        .collect();
    // 辺対応表: 裸の辺は「自分のリンク先uid -> 自分のuid」で登録し、
    // 裸でない辺はリンク先uidで引いて、見つかれば元辺uidの登録を
    // 削除して結合する（戻り値の bound に記録）。
    let mut edge_map: HashMap<u64, u64> = HashMap::new();
    let mut bound = Vec::new();
    for (_tri, _i, naked, link_uid, own_uid) in edges {
        if !naked {
            if let Some(&linked_uid) = edge_map.get(link_uid) {
                edge_map.remove(own_uid);
                bound.push((*own_uid, linked_uid));
            }
        } else {
            edge_map.insert(*link_uid, *own_uid);
        }
    }
    (vertex_map, new_triangles, bound)
}
