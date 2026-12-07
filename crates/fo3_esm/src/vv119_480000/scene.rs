//! シーングラフの更新振り分けと近接判定。正典根拠:
//! vv-117/canon/0049dd70.txt, 0049de40.txt, 0049dec0.txt,
//! 0049df50.txt, 00494270.txt。

/// 更新データ。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UpdateData {
    /// 時刻。
    pub time: f32,
    /// コントローラ更新フラグ。
    pub controllers: u8,
    /// プロパティ更新フラグ。
    pub properties: u8,
    /// エフェクト更新フラグ。
    pub effects: u8,
    /// 境界更新フラグ。
    pub bounds: u8,
    /// 変換更新フラグ。
    pub transforms: u8,
}

impl UpdateData {
    /// 全フラグ 0 で作る。
    pub fn new(time: f32) -> UpdateData {
        UpdateData { time, controllers: 0, properties: 0, effects: 0, bounds: 0, transforms: 0 }
    }
}

/// コントローラノード。
pub struct CtrlNode {
    /// RTTI 識別子。
    pub rtti: u32,
    /// 次ノードの添字。
    pub next: Option<usize>,
    /// vfn94 更新の記録。
    pub updates: Vec<UpdateData>,
    /// 対象行 0049db10 呼び出しの記録 (時刻, フラグ)。
    pub db10_calls: Vec<(f32, i32)>,
}

/// 正典 0049de40: コントローラ列を全て辿り、RTTI が第 1 のグローバル
/// と一致するノードは (時刻, 0) で専用更新を呼び、第 2 のグローバル
/// と一致するノードは全フラグ 0 の更新データで更新する。それ以外は
/// 何もしない。
pub fn controllers_dispatch_all(
    nodes: &mut [CtrlNode],
    head: Option<usize>,
    rtti_a: u32,
    rtti_b: u32,
    time: f32,
) {
    let mut cur = head;
    while let Some(idx) = cur {
        let next = nodes[idx].next;
        if nodes[idx].rtti == rtti_a {
            nodes[idx].db10_calls.push((time, 0));
        } else if nodes[idx].rtti == rtti_b {
            nodes[idx].updates.push(UpdateData::new(time));
        }
        cur = next;
    }
}

/// 更新ターゲット (対象行 0049dd00 の担当範囲)。
pub trait UpdateTarget {
    /// 更新する (データ, true)。
    fn update_with(&mut self, data: &UpdateData, flag: bool);
}

/// 正典 0049dd70: 全体モードを 3 にし、コントローラ列を辿って
/// RTTI が 2 つの対象型のどちらでもない最初のノードへ全フラグ 0 の
/// 更新データを渡して打ち切る (対象型のノードは読み飛ばす)。次に
/// ターゲットがあれば controllers=1 の更新データで更新する。最後に
/// 全体モードを 0 へ戻す。モード遷移は mode_log に記録する。
pub fn scene_update_dispatch(
    nodes: &mut [CtrlNode],
    head: Option<usize>,
    rtti_a: u32,
    rtti_b: u32,
    time: f32,
    target: Option<&mut dyn UpdateTarget>,
    mode_log: &mut Vec<i32>,
) {
    mode_log.push(3);
    let mut cur = head;
    while let Some(idx) = cur {
        let next = nodes[idx].next;
        let rtti = nodes[idx].rtti;
        if rtti == rtti_a || rtti == rtti_b {
            cur = next;
        } else {
            nodes[idx].updates.push(UpdateData::new(time));
            break;
        }
    }
    if let Some(t) = target {
        let mut data = UpdateData::new(time);
        data.controllers = 1;
        t.update_with(&data, true);
    }
    mode_log.push(0);
}

/// 子を持つノード (再帰処理用)。
pub struct TreeNode {
    /// ノードかどうか (vfn0C の結果に対応)。
    pub is_node: bool,
    /// 子ノードの添字列。
    pub children: Vec<Option<usize>>,
}

/// 正典 0049dec0: ノードの切り離し (再帰)。ノードがあれば所有者の
/// スロット列を先頭から count 件走査し、一致した最初のスロットを、
/// その添字がグローバル添字と異なる場合に限り 0 にする (走査は
/// 最初の一致で打ち切る)。次にノードの子 (ノード型の場合) を
/// 全て再帰処理する。
/// 注: 正典はノードが null の場合でも子取得の呼び出しを無条件に
/// 行うため null で全体が落ちる (バグ種別3の正典クラッシュ)。
/// 本実装でも None のノード (先頭・子を問わない) は panic する。
pub fn detach_recursive(
    slots: &mut [Option<usize>],
    count: u16,
    nodes: &[TreeNode],
    node: Option<usize>,
    global_index: u16,
) {
    let idx = node.expect("node must exist (canon dereferences it unchecked)");
    for i in 0..count as usize {
        if slots[i] == Some(idx) {
            if i as u16 != global_index {
                slots[i] = None;
            }
            break;
        }
    }
    if nodes[idx].is_node {
        let children = nodes[idx].children.clone();
        for child in children {
            // 正典は全ての子へ無条件に再帰する。null の子は再帰先の
            // 無条件呼び出しで全体が落ちるため、None の子もそのまま
            // 渡して panic させる (飛ばして継続はしない)。
            detach_recursive(slots, count, nodes, child, global_index);
        }
    }
}

/// ID 解決の外部処理 (0049df50 用)。
pub trait IdResolver {
    /// ノードの ID を得る。
    fn get_id(&mut self, node: usize) -> u16;
    /// ID へフラグを設定する。
    fn set_flag(&mut self, id: u16, flag: i32);
}

/// 正典 0049df50: ノードの無効化 (再帰)。ノードがあれば ID を取得し、
/// グローバル添字と異なれば (id, 0) でフラグ設定する。次にノードの
/// 子を全て再帰処理する (null ノードの扱いは 0049dec0 と同じ:
/// 先頭・子を問わず None は panic し、全体が止まる)。
pub fn invalidate_recursive(
    nodes: &[TreeNode],
    node: Option<usize>,
    global_index: u16,
    resolver: &mut dyn IdResolver,
) {
    let idx = node.expect("node must exist (canon dereferences it unchecked)");
    let id = resolver.get_id(idx);
    if id != global_index {
        resolver.set_flag(id, 0);
    }
    if nodes[idx].is_node {
        let children = nodes[idx].children.clone();
        for child in children {
            // 正典は全ての子へ無条件に再帰する。null の子で全体が
            // 落ちるため、None の子もそのまま渡して panic させる。
            invalidate_recursive(nodes, child, global_index, resolver);
        }
    }
}

/// アクター。
pub struct Actor {
    /// 位置。
    pub position: [f32; 3],
    /// 状態チェック (引数 0) の結果。
    pub state_blocked: bool,
}

/// 正典 00494270: 近接アクター判定。リストを辿り、プレイヤー自身が
/// いれば true。そうでないアクターについては、状態チェック (0) が
/// 偽のときだけ、z を 0 にしたプレイヤーとの平面距離
/// (二乗和は y, x, z の順に float で加算し、倍精度 sqrt して
/// f32 へ戻す) が半径以下なら true。全て外れたら false。
/// 注: アクターが null の場合は正典ではプレイヤーとの同一判定の
/// 後に落ちる。本実装でも None のアクターは同一判定 (両方 None)
/// 以外では panic する (メモに記録)。
pub fn any_actor_near(
    actors: &[Option<Actor>],
    list: &[Option<usize>],
    player: Option<usize>,
    radius: f32,
) -> bool {
    for &entry in list {
        let actor_idx = entry;
        if actor_idx == player {
            return true;
        }
        let actor = actors[actor_idx.expect("actor must exist")]
            .as_ref()
            .expect("actor must exist");
        if !actor.state_blocked {
            let player_actor = actors[player.expect("player must exist")]
                .as_ref()
                .expect("player must exist");
            let mut pp = player_actor.position;
            let mut op = actor.position;
            pp[2] = 0.0;
            op[2] = 0.0;
            let dx = pp[0] - op[0];
            let dy = pp[1] - op[1];
            let dz = pp[2] - op[2];
            let squared = dy * dy + dx * dx + dz * dz;
            let distance = ((squared as f64).sqrt()) as f32;
            if distance <= radius {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(rtti: u32, next: Option<usize>) -> CtrlNode {
        CtrlNode { rtti, next, updates: vec![], db10_calls: vec![] }
    }

    #[test]
    fn dispatch_all_routes() {
        let mut nodes = vec![node(1, Some(1)), node(2, Some(2)), node(3, None)];
        controllers_dispatch_all(&mut nodes, Some(0), 1, 2, 0.5);
        assert_eq!(nodes[0].db10_calls, vec![(0.5, 0)]);
        assert_eq!(nodes[1].updates.len(), 1);
        assert!(nodes[2].updates.is_empty());
    }

    struct Target {
        calls: Vec<(UpdateData, bool)>,
    }
    impl UpdateTarget for Target {
        fn update_with(&mut self, data: &UpdateData, flag: bool) {
            self.calls.push((*data, flag));
        }
    }

    #[test]
    fn dispatch_first_nonmatching_only() {
        let mut nodes = vec![node(1, Some(1)), node(9, Some(2)), node(9, None)];
        let mut t = Target { calls: vec![] };
        let mut log = vec![];
        scene_update_dispatch(&mut nodes, Some(0), 1, 2, 1.0, Some(&mut t), &mut log);
        assert!(nodes[0].updates.is_empty());
        assert_eq!(nodes[1].updates.len(), 1);
        assert!(nodes[2].updates.is_empty());
        assert_eq!(t.calls.len(), 1);
        assert_eq!(t.calls[0].0.controllers, 1);
        assert_eq!(log, vec![3, 0]);
    }

    #[test]
    fn detach_clears_slot_except_global() {
        let nodes = vec![
            TreeNode { is_node: true, children: vec![Some(1)] },
            TreeNode { is_node: false, children: vec![] },
        ];
        let mut slots = vec![Some(1), Some(0)];
        detach_recursive(&mut slots, 2, &nodes, Some(0), 1);
        // 親 (0) は添字 1 = グローバル添字なので残る。子 (1) は添字 0 で消える
        assert_eq!(slots, vec![None, Some(0)]);
    }

    #[test]
    #[should_panic]
    fn detach_null_child_panics() {
        // 正典は null の子でも無条件に再帰先の呼び出しを行い全体が落ちる
        let nodes = vec![
            TreeNode { is_node: true, children: vec![None] },
            TreeNode { is_node: false, children: vec![] },
        ];
        let mut slots = vec![Some(0)];
        detach_recursive(&mut slots, 1, &nodes, Some(0), 9);
    }

    struct NullResolver;
    impl IdResolver for NullResolver {
        fn get_id(&mut self, _node: usize) -> u16 {
            7
        }
        fn set_flag(&mut self, _id: u16, _flag: i32) {}
    }

    #[test]
    #[should_panic]
    fn invalidate_null_child_panics() {
        let nodes = vec![
            TreeNode { is_node: true, children: vec![None] },
            TreeNode { is_node: false, children: vec![] },
        ];
        invalidate_recursive(&nodes, Some(0), 9, &mut NullResolver);
    }

    #[test]
    fn near_distance_ignores_z() {
        let actors = vec![
            Some(Actor { position: [0.0, 0.0, 100.0], state_blocked: false }),
            Some(Actor { position: [3.0, 4.0, -100.0], state_blocked: false }),
        ];
        // 平面距離 5 (3-4-5)
        assert!(any_actor_near(&actors, &[Some(1)], Some(0), 5.0));
        assert!(!any_actor_near(&actors, &[Some(1)], Some(0), 4.9));
        // プレイヤー自身がいれば true
        assert!(any_actor_near(&actors, &[Some(0)], Some(0), 0.0));
    }
}
