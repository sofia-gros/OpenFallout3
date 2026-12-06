//! 3 軸スイープの 1 軸分の走査。端点列を先頭から末尾手前まで辿り、
//! 開いているノード同士のペアを列挙する。
//!
//! 走査は端点インデックス 1 から開始し、最後の端点は含まない。
//! 最大点では該当する開リストからノードを除去し、最小点では
//! 先に開クエリ全件、続いて（自ノードがクエリの場合のみ）開その他
//! 全件とペアを作ってから、自ノードを開リストへ追加する。

/// スイープ端点。ノード番号と最大点かどうかの組。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SweepEndPoint {
    /// ノード番号。
    pub node_index: u32,
    /// 最大点なら true、最小点なら false。
    pub is_max: bool,
}

/// クエリノード判定用のビットフィールドから、ノードがクエリかどうかを読む。
pub fn is_query_node(bit_field: &[u32], node_index: u32) -> bool {
    let word = bit_field[(node_index >> 5) as usize];
    word & (1u32 << (node_index & 0x1f)) != 0
}

/// 1 軸分の走査を行い、見つけたペアを `add_pair` へ順に渡す。
///
/// `add_pair` には (開いていたノード, 新しく現れたノード) の順で渡る。
/// 最大点の除去は、開リストに存在する場合にのみ行う。
pub fn sweep_axis(
    end_points: &[SweepEndPoint],
    bit_field_of_query_nodes: &[u32],
    mut add_pair: impl FnMut(u32, u32),
) {
    let mut open_query_nodes: Vec<u32> = Vec::new();
    let mut open_other_nodes: Vec<u32> = Vec::new();
    if end_points.len() < 2 {
        return;
    }
    let ep_end = end_points.len() - 1;
    let mut ep = 1usize;
    while ep < ep_end {
        let point = end_points[ep];
        ep += 1;
        let node_index = point.node_index;
        let query = is_query_node(bit_field_of_query_nodes, node_index);
        if point.is_max {
            let list = if query {
                &mut open_query_nodes
            } else {
                &mut open_other_nodes
            };
            if let Some(index) = list.iter().position(|&n| n == node_index) {
                list.remove(index);
            }
            continue;
        }
        for &open in &open_query_nodes {
            add_pair(open, node_index);
        }
        if query {
            for &open in &open_other_nodes {
                add_pair(open, node_index);
            }
            open_query_nodes.push(node_index);
        } else {
            open_other_nodes.push(node_index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_bitfield_reads_word_and_bit() {
        let field = [0b1010u32, 1u32 << 3];
        assert!(is_query_node(&field, 1));
        assert!(!is_query_node(&field, 0));
        assert!(is_query_node(&field, 32 + 3));
    }

    #[test]
    fn sweep_pairs_open_nodes_in_order_and_removes_on_max() {
        // 端点: [先頭ダミー, 0最小, 1最小, 0最大, 2最小, 末尾ダミー]
        // クエリはノード 2 のみ。新規ノードはまず開クエリ全件と組み、
        // 自分がクエリの場合だけ開その他とも組む。ノード 1 はクエリ
        // でないため開その他 [0] とは組まず、ペアは (1,2) のみ。
        let points = [
            SweepEndPoint { node_index: 99, is_max: false },
            SweepEndPoint { node_index: 0, is_max: false },
            SweepEndPoint { node_index: 1, is_max: false },
            SweepEndPoint { node_index: 0, is_max: true },
            SweepEndPoint { node_index: 2, is_max: false },
            SweepEndPoint { node_index: 98, is_max: false },
        ];
        let field = [0b100u32];
        let mut pairs = Vec::new();
        sweep_axis(&points, &field, |a, b| pairs.push((a, b)));
        assert_eq!(pairs, vec![(1, 2)]);
    }
}
