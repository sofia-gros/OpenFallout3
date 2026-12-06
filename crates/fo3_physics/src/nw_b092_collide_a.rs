//! B092 ドラフト (接触コレクタ / レコード整理 / アクション列挙系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_types::*;

/// VA 00969f70 のアイテム: 種別と位置・方向。
#[derive(Clone, Copy, Debug, Default)]
pub struct OverlapItem {
    pub kind: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub dx: f32,
    pub dy: f32,
    pub dz: f32,
}

/// VA 00969f70: a が種別 1 で b が種別 1 でない場合のみ、a の方向と
/// (a - b) の内積が正なら true。それ以外は false。
pub fn item_dominates(a: &OverlapItem, b: &OverlapItem) -> bool {
    if a.kind == 1 && b.kind != 1 {
        let delta = V4::new(a.x - b.x, a.y - b.y, a.z - b.z, 0.0);
        let dot = a.dy * delta.y + a.dx * delta.x + a.dz * delta.z;
        if dot > 0.0 {
            return true;
        }
    }
    false
}

/// VA 00969ff0 のレコード列。
#[derive(Clone, Debug, Default)]
pub struct OverlapRecordSet {
    pub data: Vec<OverlapItem>,
    /// 次リンク先のレコード列 (GetNextRecord の対象)。
    pub next: Option<Vec<OverlapItem>>,
    /// 削除されたインデックスの記録 (トレース確認用)。
    pub removed: Vec<usize>,
}

/// VA 00969ff0: 後ろから前に走査し、先行レコードに支配されるレコードを
/// 削除する。次リンクがある場合はその全レコードとも照合する。
/// 支配判定は VA 00969f70 (item_dominates)。
pub fn prune_dominated_records(set: &mut OverlapRecordSet) {
    let mut i = set.data.len() as i32 - 1;
    while i > 0 {
        let mut j = i - 1;
        if j != 0 {
            let candidate = set.data[i as usize];
            let mut earlier_idx = j;
            loop {
                earlier_idx -= 1;
                j -= 1;
                let earlier = set.data[earlier_idx as usize];
                if item_dominates(&earlier, &candidate) {
                    set.data.remove(i as usize);
                    set.removed.push(i as usize);
                    break;
                }
                if j == 0 {
                    break;
                }
            }
        }
        i -= 1;
    }
    if let Some(next) = &set.next {
        let next_items = next.clone();
        let mut j = next_items.len();
        while j != 0 {
            j -= 1;
            let mut i2 = set.data.len();
            while i2 != 0 {
                i2 -= 1;
                let other = next_items[j];
                let cur = set.data[i2];
                if item_dominates(&other, &cur) {
                    set.data.remove(i2);
                    set.removed.push(i2);
                }
            }
        }
    }
}

/// VA 0096a1d0 の状態列レコード。
#[derive(Clone, Debug, Default)]
pub struct PhantomStateSet {
    /// 状態列 (0 = 未通知, 1 = 通知済み)。
    pub states: Vec<i32>,
    /// 衝突可能オブジェクトの種別列。
    pub coll_types: Vec<i32>,
    /// ワールド有無とリスナ有無 (レコードごと)。
    pub has_world: Vec<bool>,
    pub has_listener: Vec<bool>,
    /// 通知記録: (レコード番号, true=Added / false=Removed)。
    pub notified: Vec<(usize, bool)>,
    /// 末尾掃除で削除されたレコード番号。
    pub swept: Vec<usize>,
}

/// VA 0096a1d0: 種別 14/16 のレコードについて、状態 0 なら Added、
/// 状態 1 なら Removed を通知する (ワールドとリスナとコールバックが
/// ある場合のみ)。その後後ろから走査し、状態 1 のレコードを削除し、
/// それ以外は状態を 1 にする。コールバック有無はシーム (has_callback)。
pub fn phantom_flush_states(set: &mut PhantomStateSet, has_callback: bool) {
    let n = set.states.len();
    for i in 0..n {
        let kind = set.coll_types[i];
        if set.has_world[i] && set.has_listener[i] {
            if kind == 14 || kind == 16 {
                if has_callback {
                    if set.states[i] == 0 {
                        set.notified.push((i, true));
                    } else if set.states[i] == 1 {
                        set.notified.push((i, false));
                    }
                }
            }
        }
    }
    let mut i = n as i32 - 1;
    while i >= 0 {
        let idx = i as usize;
        if set.states[idx] == 1 {
            set.states.remove(idx);
            set.coll_types.remove(idx);
            set.has_world.remove(idx);
            set.has_listener.remove(idx);
            set.swept.push(idx);
        } else {
            set.states[idx] = 1;
        }
        i -= 1;
    }
}

/// VA 0096a3b0 の接触点。
#[derive(Clone, Copy, Debug, Default)]
pub struct CdPointIn {
    pub contact_normal: V4,
    pub root_a: usize,
    pub root_b: usize,
    pub owner_b: Option<usize>,
    pub shape_key_a: u32,
    pub shape_key_b: u32,
    pub is_entity: bool,
    pub is_layer30: bool,
    /// B 形状が三角形かと、その頂点。
    pub triangle: Option<[V4; 3]>,
}

/// VA 0096a3b0 のヒット記録。
#[derive(Clone, Copy, Debug, Default)]
pub struct CollectorHit {
    pub normal: V4,
    pub root_a: usize,
    pub root_b: usize,
    pub state: i32,
    pub shape_key_b: u32,
}

/// VA 0096a3b0 のコレクタ状態。
#[derive(Clone, Debug, Default)]
pub struct PointCollector {
    pub bodies: Vec<usize>,
    pub states: Vec<i32>,
    pub new_points: Vec<CollectorHit>,
    pub hits: Vec<CollectorHit>,
    /// VA 00969ff0 の整理が走った回数。
    pub prune_calls: u32,
}

/// VA 0096a3b0: 接触点を取り込む。所有者が無ければ何もしない。未登録の
/// 所有者は登録し新規点を追加、登録済みで状態 1 のものは状態を 2 に
/// する (局所変数への代入のみで列へは書き戻さない原典トレース通り)。
/// 所有者がエンティティ系ならヒットを追加し、三角形なら法線の向きと
/// 許容余弦 (cos(0.008726646192371845)) で状態を決め整理を呼ぶ。
/// 法線のワールド変換はシーム (motion_rotate)。
pub fn collector_add_point(
    collector: &mut PointCollector,
    point: &CdPointIn,
    motion_rotate: impl Fn(V4) -> V4,
) {
    let owner = match point.owner_b {
        None => return,
        Some(o) => o,
    };
    let index = collector.bodies.iter().position(|&b| b == owner);
    match index {
        None => {
            collector.bodies.push(owner);
            collector.new_points.push(CollectorHit {
                normal: point.contact_normal,
                root_a: point.root_a,
                root_b: point.root_b,
                state: point.shape_key_a as i32,
                shape_key_b: point.shape_key_b,
            });
            collector.states.push(0);
        }
        Some(idx) => {
            let state = collector.states[idx];
            if state == 1 {
                let _next = 2;
                let _ = _next;
            }
        }
    }
    if point.is_entity || point.is_layer30 {
        let mut hit = CollectorHit {
            normal: point.contact_normal,
            root_a: point.root_a,
            root_b: point.root_b,
            state: 0,
            shape_key_b: point.shape_key_b,
        };
        let cos_tolerance = 0.008726646192371845f32.cos();
        if let Some(tri) = point.triangle {
            hit.state = 2;
            let edge0 = V4::sub4(tri[1], tri[0]);
            let edge1 = V4::sub4(tri[2], tri[1]);
            let mut normal = V4::cross(edge0, edge1).normalize3();
            normal = motion_rotate(normal);
            if normal.dot3(hit.normal) < 0.0 {
                normal = normal.neg3();
            }
            if normal.dot3(hit.normal) > cos_tolerance {
                hit.state = 1;
            }
            collector.prune_calls += 1;
        }
        collector.hits.push(hit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dominates_rules() {
        let a = OverlapItem {
            kind: 1,
            x: 2.0,
            dx: 1.0,
            ..Default::default()
        };
        let b = OverlapItem {
            kind: 2,
            ..Default::default()
        };
        assert!(item_dominates(&a, &b));
        let a2 = OverlapItem {
            kind: 2,
            ..a
        };
        assert!(!item_dominates(&a2, &b));
        let a3 = OverlapItem {
            x: -2.0,
            ..a
        };
        assert!(!item_dominates(&a3, &b));
    }

    #[test]
    fn prune_removes_dominated() {
        // 走査は i=2 から: earlier は data[j] から前置減算で下がる原典形の
        // ため、最初に照合されるのは data[0]。data[0] (種別1, x=5, +x
        // 方向) が data[2] (x=0) を支配する: delta=a-b=(5,0,0),
        // dot=5>0 で削除される。
        let mut set = OverlapRecordSet {
            data: vec![
                OverlapItem {
                    kind: 1,
                    x: 5.0,
                    dx: 1.0,
                    ..Default::default()
                },
                OverlapItem {
                    kind: 2,
                    ..Default::default()
                },
                OverlapItem {
                    kind: 2,
                    x: 0.0,
                    ..Default::default()
                },
            ],
            next: None,
            removed: vec![],
        };
        prune_dominated_records(&mut set);
        assert_eq!(set.data.len(), 2);
        assert_eq!(set.removed, vec![2]);
    }

    #[test]
    fn phantom_flush_cycle() {
        let mut set = PhantomStateSet {
            states: vec![0, 1],
            coll_types: vec![14, 16],
            has_world: vec![true, true],
            has_listener: vec![true, true],
            notified: vec![],
            swept: vec![],
        };
        phantom_flush_states(&mut set, true);
        assert_eq!(set.notified, vec![(0, true), (1, false)]);
        // 状態1だった 1 件が掃除され、残りは状態1になる。
        assert_eq!(set.states, vec![1]);
        assert_eq!(set.swept, vec![1]);
    }

    #[test]
    fn collector_new_and_hit() {
        let mut c = PointCollector::default();
        let p = CdPointIn {
            contact_normal: V4::new(0.0, 0.0, 1.0, 0.0),
            root_a: 1,
            root_b: 2,
            owner_b: Some(9),
            shape_key_a: 3,
            shape_key_b: 4,
            is_entity: true,
            is_layer30: false,
            triangle: Some([
                V4::new(0.0, 0.0, 0.0, 0.0),
                V4::new(1.0, 0.0, 0.0, 0.0),
                V4::new(1.0, 1.0, 0.0, 0.0),
            ]),
        };
        collector_add_point(&mut c, &p, |v| v);
        assert_eq!(c.bodies, vec![9]);
        assert_eq!(c.new_points.len(), 1);
        assert_eq!(c.new_points[0].state, 3);
        assert_eq!(c.hits.len(), 1);
        assert_eq!(c.hits[0].state, 1);
        assert_eq!(c.prune_calls, 1);
        // 所有者なしは無視。
        let p2 = CdPointIn {
            owner_b: None,
            ..p
        };
        collector_add_point(&mut c, &p2, |v| v);
        assert_eq!(c.bodies.len(), 1);
    }

}
