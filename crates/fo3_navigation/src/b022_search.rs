//! 経路探索まわりの下書き（A* ノード登録、視点スムーザ探索、
//! ハンドル対の片付け、レコード設定、近傍展開の骨格）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 3 成分ベクトル。
pub type Vec3 = [f32; 3];

/// ベクトルの減算。
pub fn sub3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// ベクトルの加算。
pub fn add3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
/// スカラ倍。
pub fn mul3(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
/// 外積。
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
/// 長さ。
pub fn len3(a: Vec3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
/// XY 平面の二乗長。
pub fn sqr_len_xy(a: Vec3) -> f32 {
    a[0] * a[0] + a[1] * a[1]
}
/// 正規化。
pub fn norm3(a: Vec3) -> Vec3 {
    let l = len3(a);
    if l == 0.0 {
        a
    } else {
        mul3(a, 1.0 / l)
    }
}

/// マネージャつきポインタのモデル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ManagedPtr {
    /// マネージャがあるか。
    pub has_manager: bool,
}

/// ハンドル対を片付ける。
///
/// 順序: 第 1 のポインタがありマネージャがあれば除去シームを呼ぶ。
/// 第 2 も同様。その後、両方をリセット（None 化）する。
pub fn cleanup_handle_pair(
    first: &mut Option<ManagedPtr>,
    second: &mut Option<ManagedPtr>,
    mut remove: impl FnMut(&ManagedPtr),
) {
    if let Some(p) = first {
        if p.has_manager {
            remove(p);
        }
    }
    if let Some(p) = second {
        if p.has_manager {
            remove(p);
        }
    }
    *first = None;
    *second = None;
}

/// レコードのモデル。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct SimpleRecord {
    /// オフセット 0x04。
    pub m04: i32,
    /// オフセット 0x08（オブジェクトトークン）。
    pub m08: usize,
}

/// レコードへ 2 フィールドを設定する。
pub fn set_record_fields(record: &mut SimpleRecord, value: i32, object: usize) {
    record.m04 = value;
    record.m08 = object;
}

/// A* ノードのモデル。
#[derive(Debug, Clone)]
pub struct AStarNode {
    /// キー。
    pub key: u32,
    /// 現在の経路コスト。
    pub cost: f32,
    /// ハッシュ鎖の次ノード添字。
    pub next: Option<usize>,
}

/// A* 登録の結果区分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AStarInsert {
    /// 既存ノードのコストを下げて更新した。
    Updated,
    /// 既存ノードがあり変更なし。
    Unchanged,
    /// 新規ノードを作った。
    Created,
}

/// A* 探索のノード表モデル。
#[derive(Debug, Default)]
pub struct AStarTable {
    /// ノード置き場。
    pub nodes: Vec<AStarNode>,
    /// バケット先頭の添字。
    pub buckets: Vec<Option<usize>>,
}

impl AStarTable {
    /// バケット数を指定して生成する。
    pub fn new(bucket_count: usize) -> Self {
        AStarTable {
            nodes: Vec::new(),
            buckets: vec![None; bucket_count.max(1)],
        }
    }
}

/// A* ノードを登録または更新する。
///
/// バケット先頭が同じキーなら、コストが下がる場合だけキュー除去
/// シームを呼んでコストを書き換える。先頭が別キーなら鎖をたどり
/// 同じ探索を行う。見つからなければ確保シームで新規ノードを作り、
/// キーとコストを設定して鎖の先頭へつなぐ。
pub fn astar_insert<ChooseBucket, Carve, QueueRemove>(
    table: &mut AStarTable,
    key: u32,
    weight: f32,
    choose_bucket: ChooseBucket,
    carve: Carve,
    mut queue_remove: QueueRemove,
) -> (AStarInsert, usize)
where
    ChooseBucket: Fn(u32) -> usize,
    Carve: FnOnce(&mut Vec<AStarNode>) -> usize,
    QueueRemove: FnMut(usize),
{
    let bucket = choose_bucket(key) % table.buckets.len();
    if let Some(head) = table.buckets[bucket] {
        if table.nodes[head].key == key {
            if table.nodes[head].cost > weight {
                queue_remove(head);
                table.nodes[head].cost = weight;
                return (AStarInsert::Updated, head);
            }
            return (AStarInsert::Unchanged, head);
        }
        let mut walk = table.nodes[head].next;
        while let Some(i) = walk {
            if table.nodes[i].key == key {
                if table.nodes[i].cost > weight {
                    queue_remove(i);
                    table.nodes[i].cost = weight;
                    return (AStarInsert::Updated, i);
                }
                return (AStarInsert::Unchanged, i);
            }
            walk = table.nodes[i].next;
        }
    }
    let idx = carve(&mut table.nodes);
    table.nodes[idx].key = key;
    table.nodes[idx].cost = weight;
    table.nodes[idx].next = table.buckets[bucket];
    table.buckets[bucket] = Some(idx);
    (AStarInsert::Created, idx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_pair_order() {
        let mut first = Some(ManagedPtr { has_manager: true });
        let mut second = Some(ManagedPtr { has_manager: false });
        let mut removed = 0;
        cleanup_handle_pair(&mut first, &mut second, |_| removed += 1);
        assert_eq!(removed, 1);
        assert!(first.is_none() && second.is_none());
    }

    #[test]
    fn astar_create_update_unchanged() {
        let mut table = AStarTable::new(4);
        let carve = |nodes: &mut Vec<AStarNode>| {
            nodes.push(AStarNode {
                key: 0,
                cost: 0.0,
                next: None,
            });
            nodes.len() - 1
        };
        let (r1, _) = astar_insert(&mut table, 7, 5.0, |k| (k % 4) as usize, carve, |_| {});
        assert_eq!(r1, AStarInsert::Created);
        let (r2, _) = astar_insert(
            &mut table,
            7,
            9.0,
            |k| (k % 4) as usize,
            |_| unreachable!(),
            |_| {},
        );
        assert_eq!(r2, AStarInsert::Unchanged);
        let mut removed = 0;
        let (r3, idx) = astar_insert(
            &mut table,
            7,
            3.0,
            |k| (k % 4) as usize,
            |_| unreachable!(),
            |_| removed += 1,
        );
        assert_eq!(r3, AStarInsert::Updated);
        assert_eq!(removed, 1);
        assert_eq!(table.nodes[idx].cost, 3.0);
    }
}
