//! Havok メッシュのウォームアップと統合（バンドル B082）。
//!
//! 頂点ウォームアップの 2 本の走査と、メッシュ統合の全体手順。
//! 外部オブジェクトへの呼び出しは名前つきシームで表す。

use crate::b082_mesh_geom::{component_add, component_scale, dot3, Vec4};
use crate::b082_mesh_geom2::tetrahedron_volume6;

/// 頂点ウォームアップ第 1 走査: 接触位置 + 法線 * (offset * 0.1) を作り、
/// 符号付き距離シームが正なら w へ絶対値を入れて出力へ積み、
/// 頂点の操作添字へ出力位置を記録する。負なら操作添字は -1。
pub fn warmup_vertices(
    vertices: &mut [(Vec4, Vec4, i32)],
    offset: f32,
    signed_distance: &dyn Fn(Vec4, Vec4) -> f32,
    out: &mut Vec<Vec4>,
) {
    let warmup = offset * 0.1;
    for v in vertices.iter_mut() {
        let x = component_add(v.0, component_scale(v.1, warmup));
        let sd = signed_distance(v.1, x);
        if sd > 0.0 {
            let mut x = x;
            x[3] = sd.abs();
            out.push(x);
            v.2 = (out.len() - 1) as i32;
        } else {
            v.2 = -1;
        }
    }
}

/// ウォームアップ第 2 走査の三角形（辺ごとのリンクと相手情報）。
pub struct WarmupTriangle {
    /// 三角形法線。
    pub normal: Vec4,
    /// 頂点添字 3 つ。
    pub vertices: [usize; 3],
    /// 辺リンク（符号化値、0 = なし）。
    pub links: [u32; 3],
    /// 辺が主側かどうか。
    pub master: [bool; 3],
    /// リンク先三角形の法線。
    pub link_normal: [Option<Vec4>; 3],
    /// リンク先三角形の対頂点位置。
    pub link_apex: [Option<Vec4>; 3],
}

/// ウォームアップ第 2 走査: 三角形×辺の走査。
///
/// 法線が有効でない三角形は飛ばす。主側の辺ごとに: リンクがあれば
/// リンク先法線の有効性と内積（> 0.9999 で飛ばす）を確認し法線を加え、
/// 四面体体積（開始・終了・対頂点・リンク先対頂点）が
/// 1.192092896e-07 未満なら飛ばす。法線の正規化が成功する
/// （長さ二乗 > 0）場合、開始・終了頂点の操作添字が両方 0 以上なら
/// 形状ヒットシームを呼び、ヒットしなければ両端のウォームアップ点を
/// 出力へ積む。
#[allow(clippy::too_many_arguments)]
pub fn warmup_edges(
    vertex_positions: &[Vec4],
    vertex_ops: &[i32],
    warmup_points: &[Vec4],
    triangles: &[WarmupTriangle],
    normal_valid: &dyn Fn(Vec4) -> bool,
    test_hit: &dyn Fn(Vec4, Vec4) -> bool,
    edges_out: &mut Vec<Vec4>,
) {
    for t in triangles {
        if !normal_valid(t.normal) {
            continue;
        }
        for i in 0..3 {
            if !t.master[i] {
                continue;
            }
            let mut normal = t.normal;
            if t.links[i] & !3u32 != 0 {
                let ln = match t.link_normal[i] {
                    Some(n) => n,
                    None => continue,
                };
                if !normal_valid(ln) {
                    continue;
                }
                if dot3(t.normal, ln) > 0.9999 {
                    continue;
                }
                normal = component_add(normal, ln);
                let v0 = vertex_positions[t.vertices[i]];
                let v1 = vertex_positions[t.vertices[(9 >> (i << 1)) & 3]];
                let v2 = vertex_positions[t.vertices[(0x12 >> (i << 1)) & 3]];
                let v3 = match t.link_apex[i] {
                    Some(p) => p,
                    None => continue,
                };
                if tetrahedron_volume6(v0, v1, v2, v3) < 1.192092896e-07 {
                    continue;
                }
            }
            if dot3(normal, normal) > 0.0 {
                let s = t.vertices[i];
                let e = t.vertices[(9 >> (i << 1)) & 3];
                if vertex_ops[s] >= 0 && vertex_ops[e] >= 0 {
                    let a = warmup_points[vertex_ops[s] as usize];
                    let b = warmup_points[vertex_ops[e] as usize];
                    if !test_hit(a, b) {
                        edges_out.push(a);
                        edges_out.push(b);
                    }
                }
            }
        }
    }
}

/// メッシュ統合の全体手順。
///
/// 対象オブジェクトを生成・初期化シームで作り、報告シーム（行 0x8fd）を
/// 呼ぶ。次に「両側の更新シーム → 組の照会シーム → 各組へ統合試行シーム」
/// を、統合が 1 件でも起きる間繰り返す。1 件でも統合が起きた場合:
/// 報告シーム（行 0x918）、両側の更新、組の再照会、未統合の組について
/// 6 つの頂点一致チェックが全て真なら両三角形を統合済みにし
/// 両側から除去シームで取り除く。報告シーム（行 0x939）と自側の更新を
/// 呼んで true を返す。統合が起きなければ対象を破棄シームへ渡し
/// false を返す。報告シームの引数は行番号、更新シームの引数は
/// （true = 対象側、false = 自側）、除去シームの引数は
/// （true = 対象側の三角形か, 三角形添字）。
#[allow(clippy::too_many_arguments)]
pub fn mesh_merge(
    create_and_init: &mut dyn FnMut(),
    report: &mut dyn FnMut(i32),
    refresh: &mut dyn FnMut(bool),
    query_pairs: &mut dyn FnMut(bool) -> Vec<(usize, usize)>,
    try_merge_pair: &mut dyn FnMut(usize, usize) -> bool,
    has_vertex: &dyn Fn(usize, usize) -> bool,
    remove_triangle: &mut dyn FnMut(bool, usize),
    delete_obj: &mut dyn FnMut(),
) -> bool {
    create_and_init();
    report(0x8fd);
    let mut phase_flag = false;
    loop {
        let mut found = false;
        refresh(true);
        refresh(false);
        let pairs = query_pairs(false);
        for &(a, b) in &pairs {
            if try_merge_pair(a, b) {
                found = true;
                phase_flag = true;
            }
        }
        if !found {
            break;
        }
    }
    if phase_flag {
        report(0x918);
        refresh(true);
        refresh(false);
        let pairs = query_pairs(true);
        let mut merged: Vec<usize> = Vec::new();
        for &(a, b) in &pairs {
            if merged.contains(&a) || merged.contains(&b) {
                continue;
            }
            let forward = (0..3).all(|k| has_vertex(a, b * 3 + k));
            let backward = (0..3).all(|k| has_vertex(b, a * 3 + k));
            if forward && backward {
                merged.push(a);
                merged.push(b);
                remove_triangle(false, a);
                remove_triangle(true, b);
            }
        }
        report(0x939);
        refresh(false);
        return true;
    }
    delete_obj();
    false
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warmup_marks_index() {
        let mut vs = vec![([0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], 99), ([1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], 99)];
        let mut out = Vec::new();
        warmup_vertices(&mut vs, 10.0, &|_, x| if x[0] == 0.0 { 2.0 } else { -1.0 }, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0][3], 2.0);
        assert_eq!(vs[0].2, 0);
        assert_eq!(vs[1].2, -1);
    }

    #[test]
    fn mesh_merge_phases() {
        let events = std::cell::RefCell::new(Vec::new());
        let tries = std::cell::Cell::new(0);
        let ok = mesh_merge(
            &mut || events.borrow_mut().push("create"),
            &mut |line| events.borrow_mut().push(match line { 0x8fd => "r1", 0x918 => "r2", _ => "r3" }),
            &mut |obj| events.borrow_mut().push(if obj { "obj" } else { "this" }),
            &mut |second| if second { vec![(0usize, 1usize)] } else { vec![(0, 1)] },
            &mut |_, _| { let c = tries.get(); tries.set(c + 1); c == 0 },
            &|_, _| true,
            &mut |obj, _| events.borrow_mut().push(if obj { "rmobj" } else { "rmthis" }),
            &mut || events.borrow_mut().push("delete"),
        );
        assert!(ok);
        assert_eq!(*events.borrow(), vec!["create", "r1", "obj", "this", "obj", "this", "r2", "obj", "this", "rmthis", "rmobj", "r3", "this"]);
        // 統合が起きない場合は破棄される
        let mut deleted = false;
        let ok2 = mesh_merge(
            &mut || {}, &mut |_| {}, &mut |_| {}, &mut |_| vec![(0, 1)],
            &mut |_, _| false, &|_, _| true, &mut |_, _| {}, &mut || deleted = true,
        );
        assert!(!ok2);
        assert!(deleted);
    }

    #[test]
    fn warmup_edges_unbound() {
        // リンクなし・主側・法線有効・両端の操作添字あり → ヒットなしで 2 点が出る
        let tris = vec![WarmupTriangle {
            normal: [0.0, 0.0, 1.0, 0.0],
            vertices: [0, 1, 2],
            links: [0; 3],
            master: [true, false, false],
            link_normal: [None; 3],
            link_apex: [None; 3],
        }];
        let mut out = Vec::new();
        warmup_edges(
            &[[0.0; 4], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]],
            &[0, 1, -1],
            &[[5.0, 0.0, 0.0, 0.0], [6.0, 0.0, 0.0, 0.0]],
            &tris,
            &|n| n[2] > 0.0,
            &|_, _| false,
            &mut out,
        );
        assert_eq!(out, vec![[5.0, 0.0, 0.0, 0.0], [6.0, 0.0, 0.0, 0.0]]);
    }
}
