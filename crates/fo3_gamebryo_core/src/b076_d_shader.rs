//! B076 シェーダ・テクスチャ・子走査群の下書き。

/// テクスチャ所有者の振分: 記述子の値が保持値と異なれば EC フラグで二つのコレクションへ振り分け、
/// 等しければ該当コレクションからノードを探し、あれば光源除去シームを呼ぶ。
pub fn texture_owner_route(desc_differs: bool, desc_ec: bool, node_found: bool) -> &'static str {
    if desc_differs { if desc_ec { "add_to_c0" } else { "add_to_b4" } }
    else if node_found { "remove_light_from_node" } else { "none" }
}

/// ハッシュ走査: 連結リストを辿り、記録が非空でキーが一致したら処理シームを呼んで戻る。
pub fn fnv_lookup_walk(nodes: &[(Option<i32>, Option<usize>)], key: i32) -> Option<usize> {
    let mut cur = Some(0usize);
    if nodes.is_empty() { return None; }
    while let Some(c) = cur {
        let (record_key, next) = nodes[c];
        let nxt = next;
        if let Some(k) = record_key { if k == key { return Some(c); } }
        cur = nxt;
        if cur.is_none() { break; }
    }
    None
}

/// 子走査の対象ノード。
#[derive(Debug, Default)]
pub struct VisitNode { /// ジオメトリかどうか。
    pub is_geometry: bool, /// シーンノードかどうか。
    pub is_scene_node: bool, /// 子群。
    pub children: Vec<VisitNode> }
/// 子を順に走査する: ジオメトリなら attach で付着シーム、そうでなければ除去シーム。
/// シーンノードなら再帰する。それ以外は何もしない。
pub fn visit_node_children(node: &VisitNode, attach: bool, log: &mut Vec<&'static str>) {
    for child in &node.children {
        if child.is_geometry { log.push(if attach { "attach_geometry" } else { "detach_geometry" }); }
        else if child.is_scene_node { visit_node_children(child, attach, log); }
    }
}
/// シーンマネージャ入口: 対象が非空のときだけ子走査を呼ぶ。
pub fn scene_manager_visit(target: Option<&VisitNode>, flag: i32, log: &mut Vec<&'static str>) {
    if let Some(t) = target { visit_node_children(t, flag != 0, log); }
}

/// 値配列の破棄 (添字 0): 値があれば削除し、配列破棄シームを (0, 0) で呼ぶ。
pub fn destroy_param_slot0(values: &[Option<usize>; 3]) -> Vec<&'static str> {
    if values[0].is_some() { vec!["delete_value0", "array_destroy_0_0"] } else { vec![] }
}
/// 複数配列の破棄: 添字 2→(params)1→0 の順に、値があれば削除し null 格納シームを呼ぶ順序を返す。
pub fn destroy_multi_order(items2: bool, params1: bool, params0: bool) -> Vec<&'static str> {
    let mut v = Vec::new();
    if items2 { v.push("delete_items2"); v.push("clear_items2"); }
    if params1 { v.push("delete_params1"); v.push("clear_params1"); }
    if params0 { v.push("delete_params0"); v.push("clear_params0"); }
    v
}

/// 生成時の二つの量: 両方とも 0.5。
pub fn ctor_amounts() -> (f32, f32) { (0.5, 0.5) }
/// 配列初期化シームの引数 (2)。
pub fn ctor_array_arg() -> i32 { 2 }

/// シェーダパラメータ適用: 第一パラメータへ二つの Vector4 を設定し true を返す順序。
/// 一つ目は (58,5C,60,64)、二つ目は (6C,70,68,0.0) の順で読む。
pub fn apply_shader_params(fields: &[f32; 8]) -> [(usize, [f32; 4]); 2] {
    [(0, [fields[0], fields[1], fields[2], fields[3]]), (1, [fields[5], fields[6], fields[4], 0.0])]
}
/// ゲート判定: +0x58 の f32 が 0 より大きく、かつグローバルフラグが真なら 1、それ以外は 0。
pub fn gate_float_and_flag(value_at_58: f32, global_flag: bool) -> i32 {
    if value_at_58 > 0.0 && global_flag { 1 } else { 0 }
}
/// ゲート判定 (別フィールド版): +0x6C の f32 で同じ判定を行う。
pub fn gate_float_6c(value_at_6c: f32, global_flag: bool) -> i32 { gate_float_and_flag(value_at_6c, global_flag) }

/// 効果パラメータ更新の中核計算: near/far から (near, far-near, near*far) を作り、
/// 三つの Vector4 (第二パラメータ) と二つ (第一パラメータ、末尾は 0.5,0.5,0,0) を返す。
pub fn update_shader_params(near: f32, far: f32, v7c: [f32; 4], v6c: [f32; 4], v5c: f32, v8c: [f32; 3]) -> Vec<(usize, [f32; 4])> {
    let (value60, value64, value68) = (near, far - near, near * far);
    vec![(0, v7c), (1, v6c), (2, [v5c, value60, value64, value68]), (0, [v8c[0], v8c[1], v8c[2], 0.0]), (1, [0.5, 0.5, 0.0, 0.0])]
}

/// サブオブジェクト初期化の順序シーム: 描画ターゲット生成→配列添字2へ設定→
/// テクスチャ設定シーム→配列添字3へ設定。
pub fn init_subobjects_order() -> [&'static str; 4] { ["create_render_target_0x27", "array_set_2", "set_image_space_texture", "array_set_3"] }
/// 描画済みテクスチャ処理の順序シーム: テクスチャの次要素を取得して登録し、配列の添字2と3へ 0 を設定する。
pub fn rendered_texture_order() -> [&'static str; 3] { ["add_rendered_texture", "array_set_2_zero", "array_set_3_zero"] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn gate() { assert_eq!(gate_float_and_flag(0.5, true), 1); assert_eq!(gate_float_and_flag(0.5, false), 0); assert_eq!(gate_float_and_flag(0.0, true), 0); assert_eq!(gate_float_6c(-1.0, true), 0); }
    #[test] fn apply_params() { let r = apply_shader_params(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]); assert_eq!(r[1], (1, [6.0, 7.0, 5.0, 0.0])); }
    #[test] fn update_params() { let r = update_shader_params(10.0, 110.0, [0.0; 4], [0.0; 4], 3.0, [9.0, 8.0, 7.0]); assert_eq!(r[2], (2, [3.0, 10.0, 100.0, 1100.0])); assert_eq!(r[4], (1, [0.5, 0.5, 0.0, 0.0])); }
    #[test] fn visit() { let n = VisitNode { children: vec![VisitNode { is_geometry: true, ..Default::default() }], ..Default::default() }; let mut log = Vec::new(); visit_node_children(&n, true, &mut log); assert_eq!(log, ["attach_geometry"]); }
    #[test] fn fnv_walk() { let nodes = vec![(Some(1), Some(1)), (Some(2), None)]; assert_eq!(fnv_lookup_walk(&nodes, 2), Some(1)); assert_eq!(fnv_lookup_walk(&nodes, 9), None); assert_eq!(fnv_lookup_walk(&[], 1), None); }
}
