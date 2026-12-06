//! 木・リスト走査系の下書き群。
/// 走査対象ノード（汎用モデル）: 保持オブジェクト id、次ポインタ相当 index、子グループ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WalkNode {
    pub key_object: usize,
    pub next: Option<usize>,
    pub children: Vec<usize>,
    pub flag_holder: Option<usize>,
    pub extra: Option<usize>,
}
/// フラグ保持体（m_0c）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlagHolder { pub flags: u32 }

/// 008f1d80 / 00c80330 SetFlagRecursive: 保持体の bit5 を立て/落とし、子へ再帰する（同一本体が2行ある）。
pub fn set_flag_recursive(nodes: &mut [WalkNode], holders: &mut [FlagHolder], set: bool, node_idx: usize) {
    if let Some(h) = nodes[node_idx].flag_holder { if set { holders[h].flags |= 0x20; } else { holders[h].flags &= 0xffdf; } }
    let children = nodes[node_idx].children.clone();
    for item in children { set_flag_recursive(nodes, holders, set, item); }
}
pub fn f_008f1d80(set: bool, nodes: &mut [WalkNode], holders: &mut [FlagHolder], node: usize) { set_flag_recursive(nodes, holders, set, node); }
pub fn f_00c80330(set: bool, nodes: &mut [WalkNode], holders: &mut [FlagHolder], node: usize) { set_flag_recursive(nodes, holders, set, node); }

/// 004c25a0 RemoveNode 相当のリスト操作を index リストでモデル化する。
/// 戻り値: (削除されたノード index のリスト, 参照解放された key のリスト)。
/// 正典順序: キーが無ければ即戻る。先頭一致なら next を繰り上げて旧 next を破棄、
/// 一致が無ければ何もしない、途中一致なら前任の next を繋ぎ替えて破棄する。
pub fn f_004c25a0(list: &mut Vec<WalkNode>, head: usize, key_object: usize, destroyed: &mut Vec<usize>, released: &mut Vec<usize>) {
    if key_object == 0 { return; }
    // 先頭ノードの next / key を正典どおり先に読む
    let nx = list[head].next;
    if nx.is_none() && list[head].key_object == 0 { return; }
    // do-while 走査
    let mut cur = head; let mut prev = head;
    loop {
        if list[cur].key_object == key_object { break; }
        prev = cur;
        match list[cur].next { Some(n) => cur = n, None => return, }
    }
    if cur == head {
        if let Some(nx_idx) = nx {
            list[head].next = list[nx_idx].next;
            list[head].key_object = list[nx_idx].key_object;
            list[nx_idx].next = None;
            destroyed.push(nx_idx);
            return;
        }
        let r = list[head].key_object;
        if r != 0 { released.push(r); list[head].key_object = 0; }
        return;
    }
    list[prev].next = list[cur].next;
    list[cur].next = None;
    destroyed.push(cur);
}
/// 005b5fd0: 保持オブジェクトが無ければ戻る。末尾まで辿り、末尾が保持していれば
/// 新ノードを後ろに付け、保持していなければ末尾へ直接書く。
pub fn f_005b5fd0(list: &mut Vec<WalkNode>, head: usize, retained: usize, new_node: WalkNode) -> Option<usize> {
    if retained == 0 { return None; }
    let mut pk = head;
    while let Some(n) = list[pk].next { pk = n; }
    if list[pk].key_object != 0 {
        list.push(new_node); let ni = list.len() - 1; list[pk].next = Some(ni); Some(ni)
    } else { list[pk].key_object = retained; None }
}
/// 005e5540 用の形状ノード木。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeNode { pub resource: usize, pub shape_flags: Option<i32>, pub children: Vec<ShapeNode> }
/// hit 記録（unk08 と resource 参照）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hit { pub unk08: i32, pub resource: usize }
/// 005e5540: container/resource/shape を辿り、type(=flags & 0x7f) が {2,4,10,20,28} なら
/// hit.unk08=0、resource 参照を設定（seam）し、後処理 seam を呼んで true。
/// そうでなければ子グループの各子へ再帰し、最初に true になった時点で戻る。
pub fn f_005e5540(node: &ShapeNode, hit: &mut Hit, set_ref: &mut dyn FnMut(&mut Hit, usize), post: &mut dyn FnMut(&mut Hit)) -> bool {
    if node.resource != 0 {
        let ty = node.shape_flags.map(|f| f & 0x7f).unwrap_or(0);
        if matches!(ty, 2 | 4 | 10 | 20 | 28) {
            hit.unk08 = 0;
            set_ref(hit, node.resource);
            post(hit);
            return true;
        }
    }
    for child in &node.children { if f_005e5540(child, hit, set_ref, post) { return true; } }
    false
}
#[cfg(test)]
mod tests {
    use super::*;
    fn node(key: usize, next: Option<usize>) -> WalkNode { WalkNode { key_object: key, next, ..Default::default() } }
    #[test] fn flag_recursive() {
        let mut nodes = vec![WalkNode { flag_holder: Some(0), children: vec![1], ..Default::default() }, WalkNode { flag_holder: Some(1), ..Default::default() }];
        let mut hs = vec![FlagHolder { flags: 0 }, FlagHolder { flags: 0xff }];
        f_008f1d80(true, &mut nodes, &mut hs, 0); assert_eq!(hs[0].flags, 0x20); assert_eq!(hs[1].flags, 0xff);
        f_00c80330(false, &mut nodes, &mut hs, 0); assert_eq!(hs[0].flags, 0); assert_eq!(hs[1].flags, 0xdf);
    }
    #[test] fn remove_head_with_next() {
        let mut list = vec![node(10, Some(1)), node(20, Some(2)), node(30, None)];
        let (mut d, mut r) = (Vec::new(), Vec::new());
        f_004c25a0(&mut list, 0, 10, &mut d, &mut r);
        assert_eq!(list[0].key_object, 20); assert_eq!(list[0].next, Some(2)); assert_eq!(d, vec![1]);
    }
    #[test] fn remove_middle_and_missing() {
        let mut list = vec![node(10, Some(1)), node(20, Some(2)), node(30, None)];
        let (mut d, mut r) = (Vec::new(), Vec::new());
        f_004c25a0(&mut list, 0, 20, &mut d, &mut r);
        assert_eq!(list[0].next, Some(2)); assert_eq!(d, vec![1]);
        let mut list2 = vec![node(10, Some(1)), node(20, None)];
        f_004c25a0(&mut list2, 0, 99, &mut d, &mut r); assert_eq!(list2[0].next, Some(1));
    }
    #[test] fn remove_head_no_next_releases() {
        let mut list = vec![node(10, None)];
        let (mut d, mut r) = (Vec::new(), Vec::new());
        f_004c25a0(&mut list, 0, 10, &mut d, &mut r);
        assert_eq!(list[0].key_object, 0); assert_eq!(r, vec![10]); assert!(d.is_empty());
    }
    #[test] fn append_retained() {
        let mut list = vec![node(10, Some(1)), node(0, None)];
        assert_eq!(f_005b5fd0(&mut list, 0, 42, node(0, None)), None); assert_eq!(list[1].key_object, 42);
        let mut list = vec![node(10, None)];
        let ni = f_005b5fd0(&mut list, 0, 42, node(42, None)); assert_eq!(ni, Some(1)); assert_eq!(list[0].next, Some(1));
        assert_eq!(f_005b5fd0(&mut list, 0, 0, node(0, None)), None);
    }
}
