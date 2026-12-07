//! メッシュのパーツ分割（バンドル B082）。

use std::collections::HashMap;

/// 分割元の三角形。
#[derive(Clone, Copy, Debug)]
pub struct PartSourceTriangle {
    /// パーツ番号（-1 は対象外）。
    pub part: i32,
    /// 頂点ハンドル 3 つ。
    pub vertices: [u64; 3],
    /// 辺リンク 3 つ（対象三角形の添字と辺添字、無ければ None）。
    pub links: [Option<(usize, usize)>; 3],
}

/// 分割先の三角形。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartDestTriangle {
    /// 分割先頂点の添字 3 つ。
    pub vertices: [usize; 3],
    /// 辺リンク値 3 つ（対象三角形の一意番号 * 16 + 辺添字、0 は無効）。
    pub links: [u64; 3],
}

/// 分割先メッシュ。
#[derive(Clone, Debug)]
pub struct PartDestMesh {
    /// マテリアル。
    pub material: i32,
    /// 複製された頂点ハンドル列（複製順）。
    pub vertices: Vec<u64>,
    /// 三角形列。
    pub triangles: Vec<PartDestTriangle>,
}

/// パーツ分割の外部操作シーム。
pub trait PartMeshOps {
    /// パーツ数の照会。
    fn part_count(&mut self) -> i32;
    /// 単純化（許容値ペアを渡す）。
    fn simplify(&mut self, mesh_index: usize, tolerance_a: f32, tolerance_b: f32);
    /// ハル構築。
    fn build_hull(&mut self, mesh_index: usize);
}

/// 元三角形+辺の符号化キー。
fn source_key(triangle: usize, edge: usize) -> u64 {
    (triangle as u64) * 16 + edge as u64
}

/// 分割先三角形+辺の符号化リンク値。
fn dest_link(triangle_uid: usize, edge: usize) -> u64 {
    (triangle_uid as u64) * 16 + edge as u64
}

/// メッシュをパーツごとに分割する。戻り値はパーツ数。
///
/// 手順: パーツ数を照会し、0 なら 0 を返す。出力先と対応表を
/// パーツ数分だけ用意し、辺対応表の容量を三角形数 * 3 で確保する。
/// 元三角形を順に走査し、パーツが -1 でないものについて、分割先が
/// 無ければマテリアルを引き継いで作り、三角形を複製する。各隅は
/// 対応表で引かれ、無ければ頂点を複製して記録し、リンクは 0 にする。
/// 各辺は、リンク先が有効で同じパーツなら、リンク先キーで辺対応表を
/// 引く: 既にあれば互いのリンクへ相手を書き込み対応表から消し、
/// 無ければ自分の辺をキーとして登録し、自分のリンクへリンク先キーを
/// 書く。最後にパーツごとに単純化（指定時）とハル構築（指定時）を呼ぶ。
/// 正典は分割先が無いパーツでも単純化/ハル構築を無条件に参照するが、
/// それはヌル参照という未定義動作であり移植対象外のため、分割先が
/// ある場合にだけ呼ぶ。
pub fn partition_into_parts(
    source: &[PartSourceTriangle],
    material: i32,
    simplify: bool,
    convex: bool,
    tolerance_a: f32,
    tolerance_b: f32,
    ops: &mut dyn PartMeshOps,
) -> (i32, Vec<Option<PartDestMesh>>) {
    let parts = ops.part_count();
    if parts == 0 {
        return (0, Vec::new());
    }
    let parts = parts as usize;
    let mut destinations: Vec<Option<PartDestMesh>> = Vec::new();
    destinations.resize_with(parts, || None);
    let mut maps: Vec<HashMap<u64, usize>> = Vec::new();
    maps.resize_with(parts, HashMap::new);
    let mut edge_map: HashMap<u64, (usize, usize)> = HashMap::with_capacity(source.len() * 3);
    // 分割先三角形の一意番号は生成順の通し番号
    let mut next_uid = 0usize;
    let mut uid_of: Vec<Vec<usize>> = vec![Vec::new(); parts];
    for (source_index, tri) in source.iter().enumerate() {
        let group = tri.part;
        if group == -1 {
            continue;
        }
        let g = group as usize;
        if destinations[g].is_none() {
            destinations[g] = Some(PartDestMesh { material, vertices: Vec::new(), triangles: Vec::new() });
        }
        let mut dest_tri = PartDestTriangle { vertices: [0; 3], links: [0; 3] };
        for i in 0..3 {
            let old = tri.vertices[i];
            let vertex = match maps[g].get(&old) {
                Some(&v) => v,
                None => {
                    let mesh = destinations[g].as_mut().unwrap();
                    mesh.vertices.push(old);
                    let v = mesh.vertices.len() - 1;
                    maps[g].insert(old, v);
                    v
                }
            };
            dest_tri.vertices[i] = vertex;
        }
        let uid = next_uid;
        next_uid += 1;
        destinations[g].as_mut().unwrap().triangles.push(dest_tri);
        uid_of[g].push(uid);
        let dest_pos = destinations[g].as_ref().unwrap().triangles.len() - 1;
        for i in 0..3 {
            if let Some((link_tri, link_edge)) = tri.links[i] {
                if source[link_tri].part != tri.part {
                    continue;
                }
                let key = source_key(link_tri, link_edge);
                match edge_map.remove(&key) {
                    Some((mapped_uid, mapped_edge)) => {
                        // 相手の分割先三角形を探して相互に書き込む
                        destinations[g].as_mut().unwrap().triangles[dest_pos].links[i] =
                            dest_link(mapped_uid, mapped_edge);
                        'find: for m in 0..parts {
                            if let Some(mesh) = destinations[m].as_mut() {
                                for (pos, t) in mesh.triangles.iter_mut().enumerate() {
                                    if uid_of[m][pos] == mapped_uid {
                                        t.links[mapped_edge] = dest_link(uid, i);
                                        break 'find;
                                    }
                                }
                            }
                        }
                    }
                    None => {
                        edge_map.insert(source_key(source_index, i), (uid, i));
                        destinations[g].as_mut().unwrap().triangles[dest_pos].links[i] = key;
                    }
                }
            }
        }
    }
    let result = parts as i32;
    for i in 0..parts {
        if destinations[i].is_none() {
            continue;
        }
        if simplify {
            ops.simplify(i, tolerance_a, tolerance_b);
        }
        if convex {
            ops.build_hull(i);
        }
    }
    (result, destinations)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct FakeOps {
        parts: i32,
        log: Rc<RefCell<Vec<String>>>,
    }
    impl PartMeshOps for FakeOps {
        fn part_count(&mut self) -> i32 { self.parts }
        fn simplify(&mut self, mesh: usize, a: f32, b: f32) {
            self.log.borrow_mut().push(format!("simplify {mesh} {a} {b}"));
        }
        fn build_hull(&mut self, mesh: usize) {
            self.log.borrow_mut().push(format!("hull {mesh}"));
        }
    }

    #[test]
    fn zero_parts_returns_zero() {
        let mut ops = FakeOps { parts: 0, log: Rc::new(RefCell::new(Vec::new())) };
        let (n, out) = partition_into_parts(&[], 3, false, false, 0.0, 0.0, &mut ops);
        assert_eq!(n, 0);
        assert!(out.is_empty());
    }

    #[test]
    fn split_dedupes_vertices_and_links_edges() {
        // 辺を共有する 2 三角形（同じパーツ）と、対象外 1 件
        let source = vec![
            PartSourceTriangle { part: 0, vertices: [10, 11, 12], links: [None, Some((1, 2)), None] },
            PartSourceTriangle { part: 0, vertices: [11, 13, 12], links: [None, None, Some((0, 1))] },
            PartSourceTriangle { part: -1, vertices: [1, 2, 3], links: [None; 3] },
        ];
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut ops = FakeOps { parts: 1, log: log.clone() };
        let (n, out) = partition_into_parts(&source, 7, true, true, 0.5, 0.25, &mut ops);
        assert_eq!(n, 1);
        let mesh = out[0].as_ref().unwrap();
        assert_eq!(mesh.material, 7);
        // 頂点は複製順に 10,11,12,13 の 4 つ（重複なし）
        assert_eq!(mesh.vertices, vec![10, 11, 12, 13]);
        assert_eq!(mesh.triangles.len(), 2);
        // 相互リンクが張られる: 三角形0の辺1 <-> 三角形1の辺2
        assert_eq!(mesh.triangles[0].links[1], dest_link(1, 2));
        assert_eq!(mesh.triangles[1].links[2], dest_link(0, 1));
        assert_eq!(*log.borrow(), vec!["simplify 0 0.5 0.25", "hull 0"]);
    }

    #[test]
    fn cross_part_link_is_ignored() {
        let source = vec![
            PartSourceTriangle { part: 0, vertices: [1, 2, 3], links: [Some((1, 0)), None, None] },
            PartSourceTriangle { part: 1, vertices: [1, 2, 3], links: [Some((0, 0)), None, None] },
        ];
        let mut ops = FakeOps { parts: 2, log: Rc::new(RefCell::new(Vec::new())) };
        let (_, out) = partition_into_parts(&source, 0, false, false, 0.0, 0.0, &mut ops);
        assert_eq!(out[0].as_ref().unwrap().triangles[0].links, [0; 3]);
        assert_eq!(out[1].as_ref().unwrap().triangles[0].links, [0; 3]);
    }
}
