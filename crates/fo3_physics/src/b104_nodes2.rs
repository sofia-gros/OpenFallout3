//! 木走査の続き: コントローラ処理、作業スタック、結果収集。
use crate::b104_nodes::WalkNode;

/// 008f1df0 ProcessControllerList のエントリモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CtrlEntry {
    pub object: usize,        // 0 = リスト終端相当
    pub is_controller: bool,  // IsKindOfType 結果
    pub ctrl_type: i32,
    pub link_active: bool,
    pub owner_manager: usize,
    pub key_object: usize,    // case 8 で除去するキー
}
/// 008f1df0: エントリ列を辿り、type 2/7/13 は非アクティブ時に HandleControllerData、
/// アクティブ時に link 処理 seam、type 8 は manager 呼び出し seam の後にエントリ除去 seam。
/// 最後に子ノードへ再帰する。呼び出し順序は events に記録する形で seam 化する。
pub fn f_008f1df0(entries: &[CtrlEntry], children: &[usize], events: &mut Vec<String>, remove_entry: &mut dyn FnMut(usize)) {
    for e in entries {
        if e.object == 0 { break; }
        if e.is_controller {
            match e.ctrl_type {
                2 | 7 | 13 => {
                    if !e.link_active { events.push(format!("handle:{}", e.owner_manager)); }
                    if e.link_active { events.push("link_active".into()); }
                }
                8 => {
                    events.push(format!("manager_call:{}", e.owner_manager));
                    remove_entry(e.key_object);
                }
                _ => {}
            }
        }
    }
    for &c in children { events.push(format!("recurse:{c}")); }
}
/// 008f2760: 作業スタック探索。extra_of が 0 でないノードに当たればそれを返す。
/// 子は深さ上限内なら (child, depth+1) をスタック先頭へ挿入し、末尾から取り出して再帰する。
pub fn f_008f2760(children_of: &dyn Fn(&[WalkNode], usize) -> Vec<usize>, nodes: &[WalkNode], node: usize, max_depth: u32, depth: u32, extra_of: &mut dyn FnMut(usize) -> usize) -> usize {
    let mut stack: Vec<(usize, u32)> = Vec::new();
    f_008f2760_inner(children_of, nodes, node, max_depth, depth, extra_of, &mut stack)
}
fn f_008f2760_inner(children_of: &dyn Fn(&[WalkNode], usize) -> Vec<usize>, nodes: &[WalkNode], node: usize, max_depth: u32, depth: u32, extra_of: &mut dyn FnMut(usize) -> usize, stack: &mut Vec<(usize, u32)>) -> usize {
    let mut result = extra_of(node);
    if result == 0 && depth < max_depth {
        for item in children_of(nodes, node) { stack.insert(0, (item, depth + 1)); }
    }
    if !stack.is_empty() && result == 0 {
        let (next_node, high) = stack.pop().unwrap();
        result = f_008f2760_inner(children_of, nodes, next_node, max_depth, high, extra_of, stack);
    }
    result
}
/// 容量付き配列（収集系で共用）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PtrArray { pub data: Vec<usize>, pub capacity: u32 }
impl PtrArray {
    /// 正典の成長チェック: count == (capacity & 0x3fffffff) なら seam で成長させる。
    pub fn push_checked(&mut self, value: usize, grow: &mut dyn FnMut(&mut PtrArray)) {
        if self.data.len() as u32 == (self.capacity & 0x3fff_ffff) { grow(self); }
        self.data.push(value);
    }
}
/// 結果を持つ木ノード。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeNode { pub result_value: Option<usize>, pub result_slot: Option<usize>, pub children: Vec<TreeNode> }
/// 00c80930 CollectTreeResultValues: 結果データの整数値を配列へ追加し、子へ再帰する（null 子も含め全子）。
pub fn f_00c80930(node: &TreeNode, arr: &mut PtrArray, grow: &mut dyn FnMut(&mut PtrArray)) {
    if let Some(v) = node.result_value { arr.push_checked(v, grow); }
    for child in &node.children { f_00c80930(child, arr, grow); }
}
/// 00c809e0 AppendSpawnedPtr: 生成 seam の結果を容量チェック付きで追加する。
pub fn f_00c809e0(spawned: usize, arr: &mut PtrArray, grow: &mut dyn FnMut(&mut PtrArray)) { arr.push_checked(spawned, grow); }
/// 00c81db0 SetTreeValue: 結果スロットへ値を書き、子へ再帰する。
pub fn f_00c81db0(node: &mut TreeNode, value: usize, slots: &mut [usize]) {
    if let Some(s) = node.result_slot { slots[s] = value; }
    for child in &mut node.children { f_00c81db0(child, value, slots); }
}
/// 008fa4f0 AccumulateParentTransforms: stop で初期化 seam、そうでなければ親へ再帰後に
/// 自分の state を合成 seam で output へ代入する。
pub fn f_008fa4f0(parents: &[Option<usize>], states: &[i32], node: Option<usize>, stop: Option<usize>, output: &mut i32, init: &mut dyn FnMut(&mut i32), combine: &mut dyn FnMut(i32, &mut i32)) {
    let n = match node { None => return, Some(n) => n };
    if node == stop { init(output); return; }
    f_008fa4f0(parents, states, parents[n], stop, output, init, combine);
    combine(states[n], output);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn controller_list_events() {
        let es = vec![
            CtrlEntry { object: 1, is_controller: true, ctrl_type: 2, link_active: false, owner_manager: 7, key_object: 0 },
            CtrlEntry { object: 2, is_controller: true, ctrl_type: 8, link_active: false, owner_manager: 9, key_object: 55 },
            CtrlEntry { object: 0, is_controller: true, ctrl_type: 2, link_active: false, owner_manager: 1, key_object: 0 },
        ];
        let mut ev = Vec::new(); let mut removed = Vec::new();
        f_008f1df0(&es, &[3], &mut ev, &mut |k| removed.push(k));
        assert_eq!(ev, vec!["handle:7".to_string(), "manager_call:9".to_string(), "recurse:3".to_string()]);
        assert_eq!(removed, vec![55]);
    }
    #[test] fn work_stack_finds_extra() {
        let nodes = vec![
            WalkNode { children: vec![1, 2], ..Default::default() },
            WalkNode::default(), WalkNode::default(),
        ];
        let r = f_008f2760(&|ns, i| ns[i].children.clone(), &nodes, 0, 4, 0, &mut |n| if n == 2 { 99 } else { 0 });
        assert_eq!(r, 99);
        // 深さ上限 0 では子を積まない
        let r2 = f_008f2760(&|ns, i| ns[i].children.clone(), &nodes, 0, 0, 0, &mut |n| if n == 2 { 99 } else { 0 });
        assert_eq!(r2, 0);
    }
    #[test] fn collect_and_set_tree() {
        let tree = TreeNode { result_value: Some(5), result_slot: Some(0), children: vec![TreeNode { result_value: None, result_slot: Some(1), children: vec![] }, TreeNode { result_value: Some(6), result_slot: None, children: vec![] }] };
        let mut arr = PtrArray { data: vec![], capacity: 1 };
        let mut grows = 0; f_00c80930(&tree, &mut arr, &mut |a| { grows += 1; a.capacity += 4; });
        assert_eq!(arr.data, vec![5, 6]); assert_eq!(grows, 1);
        let mut t2 = tree.clone(); let mut slots = [0usize; 2]; f_00c81db0(&mut t2, 77, &mut slots); assert_eq!(slots, [77, 77]);
    }
    #[test] fn accumulate_parents() {
        let parents = vec![None, Some(0), Some(1)]; let states = vec![10, 20, 30];
        let mut out = 0; let mut order = Vec::new();
        f_008fa4f0(&parents, &states, Some(2), Some(0), &mut out, &mut |o| *o = 1, &mut |s, o| { order.push(s); *o += s; });
        assert_eq!(order, vec![20, 30]); assert_eq!(out, 51);
        let mut out2 = 5; f_008fa4f0(&parents, &states, None, Some(0), &mut out2, &mut |o| *o = 1, &mut |_, _| {}); assert_eq!(out2, 5);
    }
}
