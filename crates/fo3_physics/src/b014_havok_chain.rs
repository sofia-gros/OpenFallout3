//! B014 下書き: 制約チェーンの双方向探索（ユーティリティ）。
//!
//! 台帳トレースの訪問順・距離加算・出力組み立て順を写したもの。

use std::collections::HashMap;

/// チェーン探索の結果種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainSearchResult {
    /// 経路が見つかった。
    Success,
    /// 経路が見つからなかった／始点と終点が同一。
    Failure,
}

/// 2 実体間の最短制約経路を双方向探索で求める（制約チェーン用ユーティリティ）。
///
/// `edges` は (実体A, 実体B) の制約一覧（添字が制約の識別子）。
/// 成功時、entities_out は始点→終点の実体列、constraints_out はその間の制約列
/// （実体列より 1 短い）になる。探索の訪問順・距離加算（+1 ずつ）・
/// 出力組み立て順は元の手順どおり。
pub fn find_chain_between_entities(
    edges: &[(usize, usize)],
    entity_a: usize,
    entity_b: usize,
    entities_out: &mut Vec<usize>,
    constraints_out: &mut Vec<usize>,
) -> ChainSearchResult {
    if entity_a == entity_b {
        return ChainSearchResult::Failure;
    }
    // 全制約を走査して実体一覧と実体→添字表を作る。
    let mut entities: Vec<usize> = Vec::new();
    let mut index_of: HashMap<usize, i32> = HashMap::new();
    for &(a, b) in edges {
        if !index_of.contains_key(&a) {
            index_of.insert(a, entities.len() as i32);
            entities.push(a);
        }
        if !index_of.contains_key(&b) {
            index_of.insert(b, entities.len() as i32);
            entities.push(b);
        }
    }
    // 情報レコード: [所属サイド(-1=未訪問), 親実体の添字, 経由制約, 距離二乗相当]
    #[derive(Clone)]
    struct Info {
        side: i32,
        parent: i32,
        constraint: Option<usize>,
        distance: i32,
    }
    let mut infos: Vec<Info> = entities
        .iter()
        .map(|_| Info { side: -1, parent: -1, constraint: None, distance: 0 })
        .collect();
    let idx_a = index_of[&entity_a];
    let idx_b = index_of[&entity_b];
    let mut to_visit: [Vec<i32>; 2] = [Vec::new(), Vec::new()];
    let mut last_visited: [i32; 2] = [-1, -1];
    infos[idx_a as usize].side = 0;
    infos[idx_a as usize].distance = 0;
    infos[idx_b as usize].side = 1;
    infos[idx_b as usize].distance = 0;
    to_visit[0].push(idx_a);
    to_visit[1].push(idx_b);
    let mut connecting: Option<usize> = None;
    let mut end_idx: [i32; 2] = [0, 0];
    let mut length: [i32; 2] = [0, 0];
    let mut side: usize = 0;
    let mut done = false;
    while !done {
        let other = 1 - side;
        last_visited[side] += 1;
        let visit_pos = last_visited[side];
        if visit_pos as usize >= to_visit[side].len() {
            return ChainSearchResult::Failure;
        }
        let idx = to_visit[side][visit_pos as usize];
        let entity = entities[idx as usize];
        // 隣接実体と制約を集める。
        let mut adj_entities: Vec<usize> = Vec::new();
        let mut adj_constraints: Vec<usize> = Vec::new();
        for (ci, &(a, b)) in edges.iter().enumerate() {
            if a == entity {
                adj_entities.push(b);
                adj_constraints.push(ci);
            } else if b == entity {
                adj_entities.push(a);
                adj_constraints.push(ci);
            }
        }
        for a in 0..adj_entities.len() {
            if done {
                break;
            }
            let adj_idx = index_of[&adj_entities[a]];
            let adj_side = infos[adj_idx as usize].side;
            if adj_side == side as i32 {
                continue;
            }
            if adj_side == other as i32 {
                done = true;
                length[side] = infos[idx as usize].distance + 1;
                length[other] = infos[adj_idx as usize].distance + 1;
                end_idx[side] = idx;
                end_idx[other] = adj_idx;
                connecting = Some(adj_constraints[a]);
                break;
            }
            to_visit[side].push(adj_idx);
            infos[adj_idx as usize].side = side as i32;
            infos[adj_idx as usize].parent = idx;
            infos[adj_idx as usize].constraint = Some(adj_constraints[a]);
            infos[adj_idx as usize].distance = infos[idx as usize].distance + 1;
        }
        side = 1 - side;
    }
    // 出力組み立て: 側 0 は逆順に詰め、接続制約を境に側 1 を順に詰める。
    let total = (length[0] + length[1]) as usize;
    entities_out.clear();
    entities_out.resize(total, 0);
    constraints_out.clear();
    constraints_out.resize(total, 0);
    let mut idx = end_idx[0];
    for e in (1..length[0]).rev() {
        entities_out[e as usize] = entities[idx as usize];
        if let Some(c) = infos[idx as usize].constraint {
            constraints_out[(e - 1) as usize] = c;
        }
        idx = infos[idx as usize].parent;
    }
    entities_out[0] = entities[idx as usize];
    if let Some(c) = connecting {
        constraints_out[(length[0] - 1) as usize] = c;
    }
    let mut idx = end_idx[1];
    let base = length[0] as usize;
    for e in 0..length[1] {
        entities_out[base + e as usize] = entities[idx as usize];
        if let Some(c) = infos[idx as usize].constraint {
            constraints_out[base + e as usize] = c;
        }
        idx = infos[idx as usize].parent;
    }
    constraints_out.pop();
    ChainSearchResult::Success
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chain_search_finds_path() {
        // 実体 10-20-30-40 の直線チェーン。始点 10、終点 40。
        let edges = [(10, 20), (20, 30), (30, 40)];
        let mut ents = Vec::new();
        let mut cons = Vec::new();
        let r = find_chain_between_entities(&edges, 10, 40, &mut ents, &mut cons);
        assert_eq!(r, ChainSearchResult::Success);
        assert_eq!(ents, vec![10, 20, 30, 40]);
        assert_eq!(cons, vec![0, 1, 2]);
    }

    #[test]
    fn chain_search_same_entity_fails() {
        let edges = [(10, 20)];
        let mut ents = Vec::new();
        let mut cons = Vec::new();
        assert_eq!(
            find_chain_between_entities(&edges, 10, 10, &mut ents, &mut cons),
            ChainSearchResult::Failure
        );
    }

}
