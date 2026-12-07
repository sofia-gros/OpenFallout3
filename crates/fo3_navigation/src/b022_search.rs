//! 経路探索まわりの下書き（A* ノード登録、視点スムーザ探索、
//! ハンドル対の片付け、レコード設定）。近傍展開は b022_search_c。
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
///
/// 長さが 1e-06 より大きいときだけ 1/長さ を掛け、それ以外
/// （長さ 1e-06 以下）は (0, 0, 0) を返す。
pub fn norm3(a: Vec3) -> Vec3 {
    let l = len3(a);
    if l > 1e-06 {
        mul3(a, 1.0 / l)
    } else {
        [0.0, 0.0, 0.0]
    }
}

/// マネージャつきポインタのモデル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ManagedPtr {
    /// マネージャがあるか。
    pub has_manager: bool,
    /// 参照先オブジェクトの参照カウント。
    pub references: i32,
}

/// ハンドル 1 本をリセットする。
///
/// 順序: ポインタがあれば、参照先の参照カウントを 1 減らし、
/// 減らした結果が 0 なら破棄シームを呼ぶ。その後ポインタを
/// None 化する。
fn reset_handle(handle: &mut Option<ManagedPtr>, destroy: &mut impl FnMut(&ManagedPtr)) {
    if let Some(mut target) = *handle {
        target.references -= 1;
        if target.references == 0 {
            destroy(&target);
        }
    }
    *handle = None;
}

/// ハンドル対を片付ける。
///
/// 順序: 第 1 のポインタがありマネージャがあれば除去シームを呼ぶ。
/// 第 2 も同様。その後、第 1・第 2 の順にリセットする（参照
/// カウントを減らし、0 になれば破棄シームを呼んでから None 化）。
pub fn cleanup_handle_pair(
    first: &mut Option<ManagedPtr>,
    second: &mut Option<ManagedPtr>,
    mut remove: impl FnMut(&ManagedPtr),
    mut destroy: impl FnMut(&ManagedPtr),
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
    reset_handle(first, &mut destroy);
    reset_handle(second, &mut destroy);
}

/// レコードのモデル。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct SimpleRecord {
    /// オフセット 0x04。
    pub m04: i32,
    /// オフセット 0x08（参照カウントつきオブジェクトへの
    /// スマートポインタ。オブジェクトトークン、無しは None）。
    pub m08: Option<usize>,
}

/// レコードへ 2 フィールドを設定する。
///
/// 順序: 先に値フィールドを書く。次にスマートポインタを代入
/// する: 現在の参照先と新しい参照先が違うときだけ、古い参照先
/// の参照カウント減少シームを呼び、ポインタを差し替え、新しい
/// 参照先の参照カウント増加シームを呼ぶ（どちらも参照先が
/// ある場合のみ）。
pub fn set_record_fields(
    record: &mut SimpleRecord,
    value: i32,
    object: Option<usize>,
    mut dec_ref: impl FnMut(usize),
    mut inc_ref: impl FnMut(usize),
) {
    record.m04 = value;
    if record.m08 != object {
        if let Some(old) = record.m08 {
            dec_ref(old);
        }
        record.m08 = object;
        if let Some(new) = record.m08 {
            inc_ref(new);
        }
    }
}

/// A* ノードのモデル。
#[derive(Debug, Clone)]
pub struct AStarNode {
    /// 現在の経路コスト。
    pub cost: f32,
    /// 最終コスト。
    pub list_cost: f32,
    /// 親ノード添字。
    pub parent: Option<usize>,
    /// 前ノードへのリンク添字。
    pub prev_link: Option<usize>,
    /// リスト内ノード添字。
    pub list_node: Option<usize>,
    /// キー。
    pub key: u32,
    /// ハッシュ鎖の次ノード添字。
    pub next: Option<usize>,
}

impl AStarNode {
    /// 新規ノードの初期状態。全フィールドを零にする
    /// （親・現在コスト・前リンク・最終コスト・リストノード・
    /// キー・次ノード）。
    pub fn fresh() -> Self {
        AStarNode {
            cost: 0.0,
            list_cost: 0.0,
            parent: None,
            prev_link: None,
            list_node: None,
            key: 0,
            next: None,
        }
    }
}

/// ハッシュ表のバケット数（固定）。
pub const ASTAR_BUCKET_COUNT: usize = 2039;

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
    /// 固定 2039 バケットで生成する。
    pub fn new() -> Self {
        AStarTable {
            nodes: Vec::new(),
            buckets: vec![None; ASTAR_BUCKET_COUNT],
        }
    }
}

/// A* ノードを登録または更新する。
///
/// バケットは キー % 2039（固定）。バケット先頭が同じキーなら、
/// コストが下がる場合だけ結果ノードへそのノードを入れ、キュー
/// 除去シームを呼んでからコストを書き換える。コストが下がら
/// なければ結果ノードには一切触れず「変更なし」を返す。先頭が
/// 別キーなら鎖をたどり同じ探索を行う。見つからなければ確保
/// シームで場所を取り、全フィールド零初期化した新規ノードを
/// 置いてから、キーとコストを設定し鎖の先頭へつなぐ。
pub fn astar_insert<Carve, QueueRemove>(
    table: &mut AStarTable,
    key: u32,
    weight: f32,
    out_node: &mut Option<usize>,
    carve: Carve,
    mut queue_remove: QueueRemove,
) -> AStarInsert
where
    Carve: FnOnce(&mut Vec<AStarNode>) -> usize,
    QueueRemove: FnMut(usize),
{
    let bucket = (key % ASTAR_BUCKET_COUNT as u32) as usize;
    if let Some(head) = table.buckets[bucket] {
        if table.nodes[head].key == key {
            if table.nodes[head].cost > weight {
                *out_node = Some(head);
                queue_remove(head);
                table.nodes[head].cost = weight;
                return AStarInsert::Updated;
            }
            return AStarInsert::Unchanged;
        }
        let mut walk = table.nodes[head].next;
        while let Some(i) = walk {
            if table.nodes[i].key == key {
                if table.nodes[i].cost > weight {
                    *out_node = Some(i);
                    queue_remove(i);
                    table.nodes[i].cost = weight;
                    return AStarInsert::Updated;
                }
                return AStarInsert::Unchanged;
            }
            walk = table.nodes[i].next;
        }
    }
    let idx = carve(&mut table.nodes);
    table.nodes[idx] = AStarNode::fresh();
    table.nodes[idx].key = key;
    table.nodes[idx].cost = weight;
    table.nodes[idx].next = table.buckets[bucket];
    table.buckets[bucket] = Some(idx);
    *out_node = Some(idx);
    AStarInsert::Created
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_pair_order() {
        let mut first = Some(ManagedPtr {
            has_manager: true,
            references: 1,
        });
        let mut second = Some(ManagedPtr {
            has_manager: false,
            references: 2,
        });
        let mut removed = 0;
        let mut destroyed = 0;
        cleanup_handle_pair(
            &mut first,
            &mut second,
            |_| removed += 1,
            |_| destroyed += 1,
        );
        assert_eq!(removed, 1);
        // 第 1 は 1→0 で破棄、第 2 は 2→1 で破棄なし。
        assert_eq!(destroyed, 1);
        assert!(first.is_none() && second.is_none());
    }

    #[test]
    fn set_record_refcount_order() {
        let mut record = SimpleRecord {
            m04: 0,
            m08: Some(10),
        };
        let events = std::cell::RefCell::new(Vec::new());
        set_record_fields(
            &mut record,
            42,
            Some(20),
            |old| events.borrow_mut().push(('d', old)),
            |new| events.borrow_mut().push(('i', new)),
        );
        assert_eq!(record.m04, 42);
        assert_eq!(record.m08, Some(20));
        // 順序: 古い参照先を減らしてから新しい参照先を増やす。
        assert_eq!(*events.borrow(), vec![('d', 10), ('i', 20)]);
        // 同じ参照先の再代入では増減は起きない。
        let events2 = std::cell::RefCell::new(Vec::new());
        set_record_fields(
            &mut record,
            7,
            Some(20),
            |old| events2.borrow_mut().push(('d', old)),
            |new| events2.borrow_mut().push(('i', new)),
        );
        assert!(events2.borrow().is_empty());
    }

    #[test]
    fn astar_create_update_unchanged() {
        let mut table = AStarTable::new();
        let carve = |nodes: &mut Vec<AStarNode>| {
            nodes.push(AStarNode::fresh());
            nodes.len() - 1
        };
        let mut out = None;
        let r1 = astar_insert(&mut table, 7, 5.0, &mut out, carve, |_| {});
        assert_eq!(r1, AStarInsert::Created);
        let idx = out.expect("created sets out node");
        // 新規ノードはキーとコスト以外すべて零初期化される。
        let node = &table.nodes[idx];
        assert_eq!(node.key, 7);
        assert_eq!(node.cost, 5.0);
        assert_eq!(node.list_cost, 0.0);
        assert!(node.parent.is_none() && node.prev_link.is_none());
        assert!(node.list_node.is_none());
        // 変更なしのときは結果ノードに触れない。
        let mut out2 = None;
        let r2 = astar_insert(&mut table, 7, 9.0, &mut out2, |_| unreachable!(), |_| {});
        assert_eq!(r2, AStarInsert::Unchanged);
        assert!(out2.is_none());
        let mut removed = 0;
        let mut out3 = None;
        let r3 = astar_insert(
            &mut table,
            7,
            3.0,
            &mut out3,
            |_| unreachable!(),
            |_| removed += 1,
        );
        assert_eq!(r3, AStarInsert::Updated);
        assert_eq!(removed, 1);
        assert_eq!(out3, Some(idx));
        assert_eq!(table.nodes[idx].cost, 3.0);
    }
}
