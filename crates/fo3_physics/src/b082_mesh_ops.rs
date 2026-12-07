//! Havok メッシュ操作の部分着地（バンドル B082、下書き）。
//!
//! 三角形リストの走査・反転・分割・統合候補の核となる計算を着地させ、
//! ヒープ確保や他オブジェクトへの呼び出しは名前つきシームとして残す。

use crate::b082_mesh_geom::Vec4;

/// リスト中の三角形ノード（キー、3 頂点、リンク 3 本）。
#[derive(Clone)]
pub struct TriNode {
    /// 照合キー。
    pub key: i32,
    /// 頂点位置 3 つ。
    pub vertices: [Vec4; 3],
    /// 辺リンク（符号化値、0 = なし）。
    pub links: [u32; 3],
    /// 汎用ベクトル（反転時にスケールされる）。
    pub vec: Vec4,
    /// 削除済みかどうか。
    pub removed: bool,
}

/// キー一致ノードの重心を作り、変換シーム（キー引数つき）へ通してから
/// 照会シームへ渡し、結果がフラグと一致したら除去する。
/// 走査は次ノードを先に控えてから処理する（除去しても走査が壊れない）。
/// 末尾で完了フラグを 0 に戻す。戻り値は除去したノード数。
pub fn remove_triangles_by_key(
    nodes: &mut [TriNode],
    key: i32,
    flag: u8,
    transform_key: i32,
    transform: &mut dyn FnMut(i32, &mut Vec4),
    query: &mut dyn FnMut(Vec4) -> u8,
    done_flag: &mut u8,
) -> usize {
    let mut removed = 0;
    for i in 0..nodes.len() {
        if nodes[i].key == key && !nodes[i].removed {
            let a = nodes[i].vertices[0];
            let b = nodes[i].vertices[1];
            let c = nodes[i].vertices[2];
            let mut centroid = [
                (a[0] + b[0] + c[0]) * (1.0f32 / 3.0),
                (a[1] + b[1] + c[1]) * (1.0f32 / 3.0),
                (a[2] + b[2] + c[2]) * (1.0f32 / 3.0),
                (a[3] + b[3] + c[3]) * (1.0f32 / 3.0),
            ];
            transform(transform_key, &mut centroid);
            if query(centroid) == flag {
                nodes[i].removed = true;
                removed += 1;
            }
        }
    }
    *done_flag = 0;
    removed
}

/// キー一致ノードの辺を反転する。
///
/// 一致ノードごとに: ベクトルへ `scale` を掛け、(ノード, 辺) の組を 3 本分
/// 収集し、頂点 0 と 1 を入れ替える。その後、収集した組について
/// リンク先（符号化値の上位ビットがノード添字+1、下位 2 ビットが辺）の
/// リンクと自分のリンクを 0 にする。次に収集した組を統合シームへ渡し、
/// 完了フラグを 0 に戻す。
pub fn flip_edges_by_key(
    nodes: &mut [TriNode],
    key: i32,
    scale: f32,
    merge: &mut dyn FnMut(&[(usize, usize)]),
    done_flag: &mut u8,
) -> Vec<(usize, usize)> {
    let mut collected: Vec<(usize, usize)> = Vec::new();
    for i in 0..nodes.len() {
        if nodes[i].key == key {
            nodes[i].vec = crate::b082_mesh_geom::component_scale(nodes[i].vec, scale);
            for e in 0..3 {
                collected.push((i, e));
            }
            nodes[i].vertices.swap(0, 1);
        }
    }
    for &(i, e) in &collected {
        let v = nodes[i].links[e];
        if v & !3u32 != 0 {
            let other_node = ((v >> 2) - 1) as usize;
            let other_edge = (v & 3) as usize;
            if other_node < nodes.len() {
                nodes[other_node].links[other_edge] = 0;
            }
        }
        nodes[i].links[e] = 0;
    }
    merge(&collected);
    *done_flag = 0;
    collected
}

/// 三角形のパーツ番号で振り分ける: -1 は対象外、それ以外は番号順の組へ。
/// 戻り値は (パーツ番号, 三角形添字) の出現順リスト。
pub fn partition_by_part(parts: &[i32]) -> Vec<(i32, usize)> {
    let mut out = Vec::new();
    for (i, &p) in parts.iter().enumerate() {
        if p != -1 {
            out.push((p, i));
        }
    }
    out
}

/// 統合候補の選別: 6 つの頂点一致チェックシームが全て真の組だけを残す。
pub fn select_merge_pairs(pairs: &[(usize, usize)], has_vertex: &dyn Fn(usize, usize) -> bool) -> Vec<usize> {
    let mut merged = Vec::new();
    for &(a, b) in pairs {
        if merged.contains(&a) || merged.contains(&b) {
            continue;
        }
        // a が b の 3 頂点を持ち、b が a の 3 頂点を持つ場合のみ
        let forward = (0..3).all(|k| has_vertex(a, b * 3 + k));
        let backward = (0..3).all(|k| has_vertex(b, a * 3 + k));
        if forward && backward {
            merged.push(a);
            merged.push(b);
        }
    }
    merged
}

/// 境界辺の収集: グループが 0 以上で、リンクがないかリンク先の
/// グループが異なる辺だけを、そのグループの境界として集める。
pub struct FaceInfo {
    /// グループ番号。
    pub group: i32,
    /// タグ。
    pub tag: i32,
    /// 辺リンク（符号化値、対象面の添字+1 を上位に持つ。0 = なし）。
    pub links: [u32; 3],
}

/// グループごとのタグ表と境界辺リストを作る。
pub fn collect_group_boundaries(faces: &[FaceInfo], group_count: usize) -> (Vec<i32>, Vec<Vec<(usize, usize)>>) {
    let mut tags = vec![-1i32; group_count];
    let mut edges: Vec<Vec<(usize, usize)>> = vec![Vec::new(); group_count];
    for (fi, face) in faces.iter().enumerate() {
        if face.group >= 0 {
            let g = face.group as usize;
            tags[g] = face.tag;
            for side in 0..3 {
                let v = face.links[side];
                let is_boundary = v & !3u32 == 0 || {
                    let other = ((v >> 2) - 1) as usize;
                    other >= faces.len() || faces[other].group != face.group
                };
                if is_boundary {
                    edges[g].push((fi, side));
                }
            }
        }
    }
    (tags, edges)
}

/// メッシュ状態の初期値（コンストラクタの全フィールド、設定順）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MeshStateDefaults {
    /// 有効フラグ（1）。
    pub active: u8,
    /// 0 初期化される値の列 1（オフセット順 4 件）。
    pub zeros_a: [i32; 4],
    /// 所有なし容量ビット列 1。
    pub cap_a: u32,
    /// 0 初期化される値。
    pub zero_c: i32,
    /// 0 初期化される値。
    pub zero_d: i32,
    /// 所有なし容量ビット列 2。
    pub cap_b: u32,
    /// 0 初期化される値。
    pub zero_e: i32,
    /// 0 初期化される値。
    pub zero_f: i32,
    /// 第 3 配列の 0 初期化される値 2 件。
    pub zeros_c: [i32; 2],
    /// 所有なし容量ビット列 3。
    pub cap_c: u32,
    /// 0 初期化される値。
    pub zero_g: i32,
    /// 0 初期化される値。
    pub zero_h: i32,
    /// 所有なし容量ビット列 4。
    pub cap_d: u32,
    /// 0 初期化される値。
    pub zero_i: i32,
    /// 0 初期化される値。
    pub zero_j: i32,
    /// 所有なし容量ビット列 5。
    pub cap_e: u32,
    /// 初期値シームから入る 64 ビット値。
    pub initial: f64,
    /// 共有ポインタが設定されるかどうか。
    pub ptr_set: bool,
    /// 0 初期化される値。
    pub zero_k: i32,
    /// 角度から計算される値: sqrt(angle) * scale_a * scale_b * 2。
    pub computed: f32,
    /// 0 初期化される末尾値。
    pub tail_zero: f32,
}

/// コンストラクタ: フィールドを順に初期化する。途中で部分オブジェクトの
/// 構築シームを呼び、最後に状態初期化シームを呼ぶ。
/// 計算値は sqrt(angle) * scale_a * scale_b * 2。
pub fn mesh_state_defaults(
    initial: f64,
    angle: f32,
    scale_a: f32,
    scale_b: f32,
    sub_construct: &mut dyn FnMut(),
    reset_state: &mut dyn FnMut(),
) -> MeshStateDefaults {
    sub_construct();
    let state = MeshStateDefaults {
        active: 1,
        zeros_a: [0; 4],
        cap_a: 0x8000_0000,
        zero_c: 0,
        zero_d: 0,
        cap_b: 0x8000_0000,
        zero_e: 0,
        zero_f: 0,
        zeros_c: [0; 2],
        cap_c: 0x8000_0000,
        zero_g: 0,
        zero_h: 0,
        cap_d: 0x8000_0000,
        zero_i: 0,
        zero_j: 0,
        cap_e: 0x8000_0000,
        initial,
        ptr_set: true,
        zero_k: 0,
        computed: angle.sqrt() * scale_a * scale_b * 2.0,
        tail_zero: 0.0,
    };
    reset_state();
    state
}

/// 生成ファクトリの状態決定。
///
/// 状態は 10 で始まり、構築シームの結果で上書きされる。結果が 0 の場合、
/// まず準備シームを呼び、各ピースについて: ハルがなければ 2、
/// 比率 < high || 広がり < low なら 8 を書く（走査は打ち切らない）。
/// 最終状態が 0 ならピースを出力へ移し、それ以外なら null でない
/// ピースだけを破棄シームへ渡す。その後ピース列の後始末シームを呼び、
/// 最後に構築側の破棄シームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn factory_decide(
    build_status: i32,
    pieces: &[Option<(f32, f32)>],
    low: f32,
    high: f32,
    prepare: &mut dyn FnMut(),
    destroy_piece: &mut dyn FnMut(usize),
    pieces_cleanup: &mut dyn FnMut(),
    builder_destroy: &mut dyn FnMut(),
    output: &mut Vec<usize>,
    destroyed: &mut Vec<usize>,
) -> i32 {
    // 状態はまず 10 が書かれ、直後に構築結果で上書きされる
    let mut status = build_status;
    if status == 0 {
        prepare();
        for piece in pieces.iter() {
            match piece {
                None => status = 2,
                Some((ratio, extent)) => {
                    if *ratio < high || *extent < low {
                        status = 8;
                    }
                }
            }
        }
        if status == 0 {
            for i in 0..pieces.len() {
                output.push(i);
            }
        } else {
            for (i, piece) in pieces.iter().enumerate() {
                if piece.is_some() {
                    destroy_piece(i);
                    destroyed.push(i);
                }
            }
        }
        pieces_cleanup();
    }
    builder_destroy();
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(key: i32) -> TriNode {
        TriNode { key, vertices: [[0.0; 4], [3.0, 0.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0]], links: [0; 3], vec: [1.0; 4], removed: false }
    }

    #[test]
    fn remove_by_key_uses_centroid() {
        let mut nodes = vec![node(5), node(7)];
        let mut flag = 9u8;
        // 重心は (1,1,0,0)。照会シームは重心 x=1 のときだけ 3 を返す。
        let n = remove_triangles_by_key(&mut nodes, 5, 3, 7, &mut |_, _| {}, &mut |c| if c[0] == 1.0 { 3 } else { 0 }, &mut flag);
        assert_eq!(n, 1);
        assert!(nodes[0].removed);
        assert!(!nodes[1].removed);
        assert_eq!(flag, 0);
    }

    #[test]
    fn flip_clears_links_both_sides() {
        let mut a = node(5);
        let mut b = node(9);
        // a の辺0 → b の辺1: 符号化 ((1+1)<<2)|1 = 9、b の辺1 → a の辺0: ((0+1)<<2)|0 = 4
        a.links[0] = 9;
        b.links[1] = 4;
        let mut nodes = vec![a, b];
        let mut flag = 9u8;
        let mut merged: Vec<(usize, usize)> = Vec::new();
        let collected = flip_edges_by_key(&mut nodes, 5, 2.0, &mut |pairs| merged.extend_from_slice(pairs), &mut flag);
        assert_eq!(merged.len(), 3);
        assert_eq!(collected.len(), 3);
        assert_eq!(nodes[0].links[0], 0);
        assert_eq!(nodes[1].links[1], 0);
        assert_eq!(nodes[0].vec, [2.0; 4]);
        assert_eq!(nodes[0].vertices[0], [3.0, 0.0, 0.0, 0.0]);
        assert_eq!(flag, 0);
    }

    #[test]
    fn partition_and_merge() {
        assert_eq!(partition_by_part(&[-1, 2, 0, 2]), vec![(2, 1), (0, 2), (2, 3)]);
        let pairs = vec![(0usize, 1usize), (1, 2)];
        let sel = select_merge_pairs(&pairs, &|_, _| true);
        assert_eq!(sel, vec![0, 1]);
    }

    #[test]
    fn group_boundaries_collect() {
        let faces = vec![
            FaceInfo { group: 0, tag: 7, links: [0, 0, 0] },
            FaceInfo { group: 1, tag: 8, links: [0, 0, 0] },
        ];
        let (tags, edges) = collect_group_boundaries(&faces, 2);
        assert_eq!(tags, vec![7, 8]);
        assert_eq!(edges[0].len(), 3);
        assert_eq!(edges[1].len(), 3);
    }

    #[test]
    fn defaults_and_factory() {
        let order = std::cell::RefCell::new(Vec::new());
        let d = mesh_state_defaults(2.5, 4.0, 1.0, 3.0, &mut || order.borrow_mut().push("sub"), &mut || order.borrow_mut().push("reset"));
        assert_eq!(d.computed, 12.0);
        assert_eq!(d.cap_a, 0x8000_0000);
        assert_eq!(d.cap_e, 0x8000_0000);
        assert_eq!(d.initial, 2.5);
        assert!(d.ptr_set);
        assert_eq!(*order.borrow(), vec!["sub", "reset"]);
        let mut out = Vec::new();
        let mut dead = Vec::new();
        // 比率 0.5 < high 1.0 → 状態 8、破棄へ。null ピースは破棄されない。
        let s = factory_decide(0, &[Some((0.5, 10.0)), None], 1.0, 1.0, &mut || {}, &mut |_| {}, &mut || {}, &mut || {}, &mut out, &mut dead);
        assert_eq!(s, 2);
        assert_eq!(dead, vec![0]);
        let mut out2 = Vec::new();
        let mut dead2 = Vec::new();
        let s2 = factory_decide(0, &[Some((2.0, 10.0))], 1.0, 1.0, &mut || {}, &mut |_| {}, &mut || {}, &mut || {}, &mut out2, &mut dead2);
        assert_eq!(s2, 0);
        assert_eq!(out2, vec![0]);
    }

}
