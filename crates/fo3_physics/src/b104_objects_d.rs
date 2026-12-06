//! 小物オブジェクト群 D（行 67–90）。
/// 008f9a50: this→unk08→unk10→unk08 と辿れた場合だけ v15 seam を呼び、最後に基底 seam を呼ぶ。
pub fn f_008f9a50(chain: [bool; 4], events: &mut Vec<&'static str>) {
    if chain.iter().all(|&b| b) { events.push("v15"); }
    events.push("base");
}
/// 008f9a90 SetHkObjectUserData の対象解決: hkObject→holder→link→target。
pub fn resolve_target(holder_link_target: Option<usize>) -> usize { holder_link_target.unwrap_or(0) }
/// 008f9a90: bAdd なら対象の参照を増やし userData=self、そうでなければ world 登録 seam の後に
/// 参照を減らして 0 になれば解放 seam、userData=0。最後に対象へ userData を書き、参照更新 seam。
pub fn f_008f9a90(self_id: usize, has_self: bool, target: usize, target_refs: &mut i32, hk_user_data: &mut Option<usize>, b_add: bool, events: &mut Vec<&'static str>, update_ref: &mut dyn FnMut(bool)) {
    let pv: Option<usize>;
    if b_add {
        if has_self && target != 0 { *target_refs += 1; }
        pv = Some(self_id);
    } else {
        events.push("register_world");
        if target != 0 { *target_refs -= 1; if *target_refs == 0 { events.push("release_target"); } }
        pv = None;
    }
    if has_self { *hk_user_data = pv; }
    update_ref(b_add);
}
/// 008fa0e0 AddDebugNodeToWorld: world が解決できる場合だけ、ノード生成/名前付け/色付け/
/// マテリアル付与/world 追加を行い、ノードを返す（解決できない場合も入力ノードを返す）。
#[derive(Clone, Debug, PartialEq)]
pub struct DebugNode { pub id: usize, pub has_name: bool, pub has_material: bool }
pub fn f_008fa0e0(world_ok: bool, node: Option<DebugNode>, shape_layer: u32, color_differs: bool, next_id: &mut usize, events: &mut Vec<String>) -> Option<DebugNode> {
    if !world_ok { return node; }
    let mut node = match node { Some(n) => n, None => { *next_id += 1; DebugNode { id: *next_id, has_name: false, has_material: false } } };
    if !node.has_name { node.has_name = true; events.push("set_name".into()); }
    events.push(format!("color:{shape_layer}"));
    if color_differs { node.has_material = true; events.push("attach_material".into()); }
    events.push("add_to_world".into());
    Some(node)
}
/// 008fa3f0: guard seam の後、対象があれば有効化 seam、結果取得 seam、非 0 なら適用 seam。
pub fn f_008fa3f0(has_target: bool, lookup_result: usize, events: &mut Vec<&'static str>) {
    events.push("guard");
    if has_target { events.push("enable"); if lookup_result != 0 { events.push("apply"); } }
}
/// 008fa480: 対象の平面が seam 定数と一致するか変換 seam が失敗すれば、行列と平面を定数で上書きし、
/// 最後に UpdateNodeState（行27相当）seam を呼ぶ。
pub fn f_008fa480(has_target: bool, plane_matches: bool, transform_ok: bool, overwritten: &mut bool, tail: &mut dyn FnMut()) {
    if has_target && (plane_matches || !transform_ok) { *overwritten = true; }
    tail();
}
/// 008fa770 UpdateChainCollision: ルートが scene で "Chain01" があり親があれば、
/// 各子の衝突オブジェクトへ Unk_2A と更新 seam を順に呼ぶ。
pub fn f_008fa770(is_scene: bool, has_chain: bool, has_parent: bool, child_collisions: &[bool], events: &mut Vec<String>) {
    if !is_scene { return; }
    if !has_chain { return; }
    events.push("update_self".into());
    if !has_parent { return; }
    for (i, &has) in child_collisions.iter().enumerate() {
        if has { events.push(format!("unk2a:{i}")); events.push(format!("update_child:{i}")); }
    }
}
/// 008fb470: 5引数を初期化 seam へそのまま渡す。
pub fn f_008fb470(args: (i32, i32, i32, i32, i32), init: &mut dyn FnMut(i32, i32, i32, i32, i32)) { init(args.0, args.1, args.2, args.3, args.4); }
/// 008fb630 WriteScriptTargetInfo: 書込み seam の後、対象の m18/m1c を out へ書く（対象が無ければ 0）。
pub fn f_008fb630(out: &mut (u32, u32), target: Option<(u32, u32)>, write: &mut dyn FnMut()) {
    write();
    out.0 = target.map(|t| t.0).unwrap_or(0);
    out.1 = target.map(|t| t.1).unwrap_or(0);
}
/// 008fb680/008fbc00 共通の clone 処理モデル（85 は scale 段が先行する差分のみ）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CloneData { pub first: usize, pub second: usize }
/// 008fb680 ClonePhysicsData: first/second の owner を控え、両スロットを 0 にし、
/// first があれば map seam で clone を解決、second は map が当たればそれ、無ければ Clone seam。
/// 最後に生成 seam（008f7e50 相当）を呼ぶ。
pub fn f_008fb680(data: &mut CloneData, map_hit_first: Option<usize>, map_hit_second: Option<usize>, clone_second: usize, events: &mut Vec<&'static str>) {
    let first = data.first; let second = data.second;
    data.first = 0; data.second = 0;
    if first != 0 {
        if let Some(c) = map_hit_first { data.first = c; }
        if second != 0 {
            let clone = match map_hit_second { Some(c) => c, None => clone_second };
            data.second = clone;
        }
    }
    events.push("create_dest");
}
/// 008fbc00: scale != 1.0 なら Scale seam が先行する以外は 008fb680 と同型。
pub fn f_008fbc00(data: &mut CloneData, scale: f32, map_hit_first: Option<usize>, map_hit_second: Option<usize>, clone_second: usize, events: &mut Vec<&'static str>) {
    if scale != 1.0 { events.push("scale"); }
    f_008fb680(data, map_hit_first, map_hit_second, clone_second, events);
}
/// 008fb740: stream に対して初期化 seam を2回、LoadBinary seam（行57相当）、結果があれば [1],[2] を 0 にする。
pub fn f_008fb740(result_cell: Option<&mut [i32; 3]>, events: &mut Vec<&'static str>) {
    events.push("stream_init"); events.push("stream_init"); events.push("load_binary");
    if let Some(c) = result_cell { c[1] = 0; c[2] = 0; }
}
/// 008fb780: 2つの loaded object と constraint data があれば entityA/entityB を設定し、基底 seam を呼ぶ。
pub fn f_008fb780(data: Option<&mut (usize, usize)>, body_a: Option<usize>, body_b: Option<usize>, events: &mut Vec<&'static str>) {
    if let (Some(d), Some(a)) = (data, body_a) { d.0 = a; d.1 = body_b.unwrap_or(0); }
    events.push("link_base");
}
/// 008fb7f0: 基底比較 seam が真なら m18 同士、続けて m1c 同士の比較で結果を更新する。
pub fn f_008fb7f0(a: Option<(i32, i32)>, b: Option<(i32, i32)>, base: &mut dyn FnMut() -> bool) -> bool {
    let mut result = base();
    if result {
        result = a.map(|x| x.0).unwrap_or(0) == b.map(|x| x.0).unwrap_or(0);
        if result { result = a.map(|x| x.1).unwrap_or(0) == b.map(|x| x.1).unwrap_or(0); }
    }
    result
}
/// 008fb870 GetResultValue: 'A'/'a' なら A 側、それ以外は他方の結果オブジェクトの m0c、無ければ 0。
pub fn f_008fb870(c: char, a_result: Option<i32>, other_result: Option<i32>) -> i32 {
    let y = if c == 'A' || c == 'a' { a_result } else { other_result };
    y.unwrap_or(0)
}
/// 008fb8b0: this と保持ポインタがあれば、相手の保持ポインタへ転送 seam を呼ぶ。
pub fn f_008fb8b0(present: bool, held: usize, other_held: usize, call: &mut dyn FnMut(usize, usize)) {
    if present && held != 0 { call(held, other_held); }
}
/// 008fb8d0: this と対象があれば arg[2] を対象へ設定する seam を呼ぶ。
pub fn f_008fb8d0(present: bool, has_target: bool, arg: &[usize; 3], set: &mut dyn FnMut(usize)) {
    if present && has_target { set(arg[2]); }
}
/// 008fb960: node の対象があれば v15 seam、最後に基底 seam。
pub fn f_008fb960(node_target: bool, events: &mut Vec<&'static str>) {
    if node_target { events.push("v15"); }
    events.push("base");
}
/// 008fb9a0 DispatchChainNodes: m18/m1c の各値について（0 の場合は 0 のまま）Dispatch seam を呼び、
/// 最後に SaveSerializeData（行62相当）seam。
pub fn f_008fb9a0(values: Option<(usize, usize)>, dispatched: &mut Vec<usize>, events: &mut Vec<&'static str>) {
    let (n, k) = (values.map(|v| v.0).unwrap_or(0), values.map(|v| v.1).unwrap_or(0));
    dispatched.push(n); dispatched.push(k);
    events.push("save_serialize");
}
/// 008fbe10 SetValueAndReset: 取得 seam の結果（-4 調整済みとして受ける）へ、
/// value[1] < 0x11 なら拡張設定 seam、そうでなければ通常設定 seam。その後フラグ 0 と後処理 seam。
pub fn f_008fbe10(value: &[i32], events: &mut Vec<String>, tail_flag: &mut i32) {
    if (value[1] as u32) < 0x11 { events.push("set_ex".into()); } else { events.push("set".into()); }
    *tail_flag = 0;
    events.push("mA8".into());
}
/// 008fbef0 DispatchToInnerSlot: sub の保持先があれば Slot21 seam、最後に基底 seam。
pub fn f_008fbef0(arg: i32, sub_inner: Option<usize>, events: &mut Vec<String>) {
    if let Some(p) = sub_inner { events.push(format!("slot21:{p}:{arg}")); }
    events.push(format!("base:{arg}"));
}
/// 008fbf30 InvokeRefTarget: 参照 seam の結果（-4 調整済み）へ v03 seam を呼ぶ（結果 0 の場合は対象なしとして受け取る）。
pub fn f_008fbf30(a: i32, target: Option<usize>, call: &mut dyn FnMut(usize, i32)) {
    if let Some(t) = target { call(t, a); }
}
/// 008fbf70: stream 適用 seam の後、結果の内部対象があれば v6 seam と v41(1) seam。
pub fn f_008fbf70(has_thing: bool, has_inner: bool, events: &mut Vec<&'static str>) {
    events.push("apply_stream");
    if has_thing && has_inner { events.push("v6"); events.push("v41:1"); }
}
/// 008fc120: owner があり、相手の種別が異なれば detach/attach/登録 seam 列を呼んで true、
/// 相手が無ければ detach のみ。owner が無ければ false。
pub fn f_008fc120(has_owner: bool, other_kind: Option<i32>, self_kind: i32, events: &mut Vec<&'static str>) -> bool {
    let mut r = false;
    if has_owner {
        match other_kind {
            Some(k) => { if k != self_kind { events.push("detach"); events.push("attach"); events.push("register"); r = true; } }
            None => { events.push("detach"); }
        }
    }
    r
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn user_data_add_remove() {
        let (mut refs, mut ud) = (1i32, None);
        let mut ev = Vec::new();
        f_008f9a90(7, true, 42, &mut refs, &mut ud, true, &mut ev, &mut |_| {});
        assert_eq!(refs, 2); assert_eq!(ud, Some(7));
        f_008f9a90(7, true, 42, &mut refs, &mut ud, false, &mut ev, &mut |_| {});
        assert_eq!(refs, 1); assert_eq!(ud, None); assert_eq!(ev, vec!["register_world"]);
        let (mut refs2, mut ud2) = (1i32, None); let mut ev2 = Vec::new();
        f_008f9a90(7, true, 42, &mut refs2, &mut ud2, false, &mut ev2, &mut |_| {});
        assert_eq!(ev2, vec!["register_world", "release_target"]);
    }
    #[test] fn debug_node() {
        let mut id = 0; let mut ev = Vec::new();
        let n = f_008fa0e0(true, None, 8, true, &mut id, &mut ev).unwrap();
        assert!(n.has_name && n.has_material); assert_eq!(ev.len(), 4);
        let mut ev2 = Vec::new(); assert_eq!(f_008fa0e0(false, None, 8, true, &mut id, &mut ev2), None); assert!(ev2.is_empty());
    }
    #[test] fn chain_collision() {
        let mut ev = Vec::new(); f_008fa770(true, true, true, &[true, false, true], &mut ev);
        assert_eq!(ev, vec!["update_self", "unk2a:0", "update_child:0", "unk2a:2", "update_child:2"]);
        let mut ev2 = Vec::new(); f_008fa770(false, true, true, &[true], &mut ev2); assert!(ev2.is_empty());
    }
    #[test] fn clone_data() {
        let mut d = CloneData { first: 10, second: 20 }; let mut ev = Vec::new();
        f_008fb680(&mut d, Some(11), None, 22, &mut ev);
        assert_eq!(d, CloneData { first: 11, second: 22 });
        let mut d2 = CloneData { first: 0, second: 20 }; let mut ev2 = Vec::new();
        f_008fb680(&mut d2, Some(11), Some(21), 22, &mut ev2); assert_eq!(d2.second, 0); // first が無いと second は処理されない
        let mut d3 = CloneData { first: 10, second: 20 }; let mut ev3 = Vec::new();
        f_008fbc00(&mut d3, 2.0, Some(11), Some(21), 22, &mut ev3); assert_eq!(ev3[0], "scale"); assert_eq!(d3.second, 21);
    }
    #[test] fn constraint_link_and_equal() {
        let mut cell = (0usize, 0usize); let mut ev = Vec::new();
        f_008fb780(Some(&mut cell), Some(5), None, &mut ev); assert_eq!(cell, (5, 0));
        assert!(f_008fb7f0(Some((1, 2)), Some((1, 2)), &mut || true));
        assert!(!f_008fb7f0(Some((1, 2)), Some((1, 3)), &mut || true));
        assert!(!f_008fb7f0(Some((1, 2)), Some((1, 2)), &mut || false));
    }
    #[test] fn result_value_and_dispatch() {
        assert_eq!(f_008fb870('A', Some(9), Some(3)), 9);
        assert_eq!(f_008fb870('a', Some(9), Some(3)), 9);
        assert_eq!(f_008fb870('x', Some(9), Some(3)), 3);
        assert_eq!(f_008fb870('x', Some(9), None), 0);
        let mut disp = Vec::new(); let mut ev = Vec::new();
        f_008fb9a0(Some((4, 5)), &mut disp, &mut ev); assert_eq!(disp, vec![4, 5]);
        let mut disp2 = Vec::new(); f_008fb9a0(None, &mut disp2, &mut ev); assert_eq!(disp2, vec![0, 0]);
    }
    #[test] fn set_value_reset_threshold() {
        let mut ev = Vec::new(); let mut flag = 9;
        f_008fbe10(&[0, 0x10], &mut ev, &mut flag); assert_eq!(ev[0], "set_ex"); assert_eq!(flag, 0);
        let mut ev2 = Vec::new(); f_008fbe10(&[0, 0x11], &mut ev2, &mut flag); assert_eq!(ev2[0], "set");
    }
    #[test] fn attach_other() {
        let mut ev = Vec::new();
        assert!(f_008fc120(true, Some(2), 1, &mut ev)); assert_eq!(ev, vec!["detach", "attach", "register"]);
        let mut ev2 = Vec::new(); assert!(!f_008fc120(true, Some(1), 1, &mut ev2)); assert!(ev2.is_empty());
        let mut ev3 = Vec::new(); assert!(!f_008fc120(true, None, 1, &mut ev3)); assert_eq!(ev3, vec!["detach"]);
        assert!(!f_008fc120(false, Some(2), 1, &mut Vec::new()));
    }
}
