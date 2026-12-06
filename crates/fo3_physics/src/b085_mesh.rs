//! 量子化メッシュ（双子・次辺リンクを持つ辺配列）の走査と検証。

/// メッシュの辺。`next`/`twin` は辺配列への添字、`mark` は訪問印。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshEdge {
    /// 次の辺の添字。
    pub next: i32,
    /// 双子辺の添字。
    pub twin: i32,
    /// 始点頂点の添字。
    pub vertex: i32,
    /// 訪問印（0/1）。
    pub mark: i32,
}

/// 辺 `start` から到達できる全辺に訪問印を付ける（深さ優先、明示スタック）。
/// トレース順: スタックへ積む→末尾を取り出す→`next` 環をたどり印を付ける→
/// 再び `next` 環をたどり、未訪問の双子をスタックへ積む。
pub fn flood_mark_visited(edges: &mut [MeshEdge], start: usize) {
    let mut stack: Vec<usize> = Vec::new();
    stack.push(start);
    while let Some(edge) = stack.pop() {
        let mut current = edge;
        loop {
            current = edges[current].next as usize;
            edges[current].mark = 1;
            if current == edge {
                break;
            }
        }
        let mut current = edge;
        loop {
            current = edges[current].next as usize;
            let twin = edges[current].twin as usize;
            if edges[twin].mark == 0 {
                stack.push(twin);
            }
            if current == edge {
                break;
            }
        }
    }
}

/// メッシュ整合性検証。双子の相互性・頂点連続性・3辺閉路・全辺到達性を
/// トレースの順序で検査し、全て真なら true。
/// 注意: 2番目の検査はトレース通り `edges[twin].next` を引くため、
/// 双子が範囲外の場合は原典同様に不正アクセスとなる（呼び出し側は
/// 1番目の検査で弾かれた時点で短絡する `&&` 連鎖として実装）。
pub fn validate_mesh(edges: &mut [MeshEdge]) -> bool {
    let n = edges.len() as i32;
    let mut result = true;
    for i in 0..n {
        let t = edges[i as usize].twin;
        let valid = t >= 0 && t < n;
        result = result && valid && edges[t as usize].twin == i;
    }
    for i in 0..n {
        // トレース: result && edges[edges[edges[i].twin].next].vertex == edges[i].vertex
        // 短絡評価により result が偽なら右辺は評価しない。
        result = result && {
            let twin = edges[i as usize].twin as usize;
            let next_of_twin = edges[twin].next as usize;
            edges[next_of_twin].vertex == edges[i as usize].vertex
        };
    }
    if n > 2 {
        for i in 0..n {
            result = result && {
                let a = edges[i as usize].next as usize;
                let b = edges[a].next as usize;
                let c = edges[b].next as usize;
                c as i32 == i
            };
        }
    }
    for e in edges.iter_mut() {
        e.mark = 0;
    }
    if !edges.is_empty() {
        flood_mark_visited(edges, 0);
    }
    for i in 0..n as usize {
        result = result && edges[i].mark == 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle_mesh() -> Vec<MeshEdge> {
        // 3辺の閉じた三角形: next は循環、twin は自分自身ではない相互対応。
        // 辺0: v0->v1, 辺1: v1->v2, 辺2: v2->v0。各辺の twin は逆向き辺として
        // 同じ辺集合内で相互参照させる簡易モデル（twin の next の頂点が自頂点）。
        vec![
            MeshEdge { next: 1, twin: 1, vertex: 0, mark: 0 },
            MeshEdge { next: 2, twin: 0, vertex: 0, mark: 0 },
            MeshEdge { next: 0, twin: 2, vertex: 0, mark: 0 },
        ]
    }

    #[test]
    fn flood_marks_all_in_cycle() {
        let mut e = triangle_mesh();
        flood_mark_visited(&mut e, 0);
        assert!(e.iter().all(|x| x.mark == 1));
    }

    #[test]
    fn validate_rejects_broken_twin() {
        let mut e = triangle_mesh();
        e[1].twin = 2; // 相互性が壊れる
        assert!(!validate_mesh(&mut e));
    }
}
