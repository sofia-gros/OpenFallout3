//! 小物オブジェクト群 B（行 19–35）。
/// フィールドコピー用レコード (f18/f1c は float, i24 は int)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CopyRec { pub f1c: f32, pub f18: f32, pub i24: i32 }
/// 008f3010: vtbl を seam 表へ戻し、カウンタ seam を 1 減らし、基底処理 seam を呼ぶ。
pub fn f_008f3010(vtbl: &mut usize, counter: &mut i32, vtbl_seam: usize, base: &mut dyn FnMut()) { *vtbl = vtbl_seam; *counter -= 1; base(); }
/// 008f3040: 基底コピー seam の後に f1c, f18, i24 の順でコピーする。
pub fn f_008f3040(src: &CopyRec, dst: &mut CopyRec, base_copy: &mut dyn FnMut(&CopyRec, &mut CopyRec)) {
    base_copy(src, dst); dst.f1c = src.f1c; dst.f18 = src.f18; dst.i24 = src.i24;
}
/// 008f3070: IsEqual seam が真なら max/min 角度の一致も AND する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConstraintRec { pub max_angle: f32, pub min_angle: f32 }
pub fn f_008f3070(a: &ConstraintRec, b: &ConstraintRec, is_equal: &mut dyn FnMut(&ConstraintRec, &ConstraintRec) -> bool) -> bool {
    let mut eq = is_equal(a, b);
    if eq { eq = eq & (b.max_angle == a.max_angle); eq = eq & (b.min_angle == a.min_angle); }
    eq
}
/// 008f30d0: TLS 状態（seam 引数）が 3 ならそのまま返す。bit6 があれば (状態≠2 なら計算 seam+bit クリア、
/// 状態=2 なら何もしない)、無ければ bit0 で va4 seam、最後に保持体 seam の結果か状態を返す。
pub struct StateObj { pub bits: u32, pub held_result: Option<i32> }
pub fn f_008f30d0(o: &mut StateObj, tls_state: i32, compute: &mut dyn FnMut() -> i32, va4: &mut dyn FnMut() -> i32) -> i32 {
    let mut result = tls_state;
    if result != 3 {
        if o.bits & (1 << 6) != 0 {
            if result != 2 { result = compute(); o.bits &= !(1 << 6); return result; }
        } else if o.bits & 1 != 0 { return va4(); }
        if let Some(h) = o.held_result { return h; }
    }
    result
}
/// 008f31a0: 新規オブジェクト（seam 生成）へ基底コピー seam を適用し、f1c/f18/i24 をコピーして返す。
pub fn f_008f31a0(src: &CopyRec, value: i32, make: &mut dyn FnMut() -> CopyRec, base_copy: &mut dyn FnMut(&mut CopyRec, i32)) -> CopyRec {
    let mut p = make(); base_copy(&mut p, value); p.f1c = src.f1c; p.f18 = src.f18; p.i24 = src.i24; p
}
/// 008f3260: stream 初期化 seam、m18/m1c を読み、stream の版数フィールド <8 なら追加で2値読む（破棄）。
pub fn f_008f3260(m18: &mut i32, m1c: &mut i32, version_field: i32, read: &mut dyn FnMut() -> i32, init: &mut dyn FnMut()) {
    init(); *m18 = read(); *m1c = read();
    if version_field < 8 { let _buf = read(); let _buf2 = read(); }
}
/// 008f3310: 初期化 seam、flags |= 0x28、二次オブジェクトの値から index=(flags>>8)&0x1f で表引きして min/max を設定。
pub fn f_008f3310(flags: &mut u32, min: &mut f32, max: &mut f32, secondary_value: Option<u32>, table: &[(f32, f32)], init: &mut dyn FnMut()) {
    init(); *flags |= 0x28;
    let ui_flags = secondary_value.unwrap_or(0);
    let idx = ((ui_flags >> 8) & 0x1f) as usize;
    *min = table[idx].0; *max = table[idx].1;
}
/// 008f3360: stream の書込み seam を m18, m1c の順に呼び、書いた量を stream 位置へ加える。
pub fn f_008f3360(m18: i32, m1c: i32, stream_pos: &mut i32, pre: &mut dyn FnMut(), write: &mut dyn FnMut(i32) -> i32) {
    pre(); *stream_pos += write(m18); *stream_pos += write(m1c);
}
/// 008f3460 UpdateNodeState の状態モデル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeState { pub m14: i32, pub has_child: bool, pub ref_flags: Option<u32>, pub flags: u16, pub m18: f32, pub m20: i32 }
/// 008f3460: 状態 3 は即戻る。m14 があれば子の更新 seam 後に m14=0。
/// 参照ノードの bit6 が無く自 bit6 があれば（状態≠2 で）計算 seam + bit クリア。
/// 自 bit0 があり（参照なし or m18<1 or m20==1）なら vfA4 seam。最後に子の更新 seam。
pub fn f_008f3460(o: &mut NodeState, tls_state: i32, events: &mut Vec<&'static str>) {
    if tls_state == 3 { return; }
    if o.m14 != 0 { if o.has_child { events.push("update_child"); } o.m14 = 0; return; }
    let ref_bit6 = o.ref_flags.map(|f| (f >> 6) & 1 != 0).unwrap_or(false);
    if !ref_bit6 {
        if (o.flags >> 6) & 1 != 0 {
            if tls_state != 2 { events.push("compute"); o.flags = o.flags & 0xffbf; return; }
        } else if o.flags & 1 != 0 {
            if o.ref_flags.is_none() || o.m18 < 1.0 || o.m20 == 1 { events.push("vfA4"); }
            return;
        }
    }
    if o.has_child { events.push("update_child"); }
}
/// 008f3760: p が無ければ戻る。m20==6 は内部種別が 6 以外なら呼び出し、m20==1 は種別 7 のときだけ呼び出し、
/// それ以外は戻る。種別なし（q 無し）は呼び出しへ進む。
pub fn f_008f3760(m20: i32, has_p: bool, inner_kind: Option<i32>, call: &mut dyn FnMut(i32)) {
    if !has_p { return; }
    if m20 == 6 {
        if let Some(kind) = inner_kind { if kind != m20 { call(m20); return; } else { return; } }
        call(m20); return;
    }
    if m20 == 1 {
        match inner_kind { None => call(m20), Some(6) => call(m20), Some(7) => call(m20), Some(_) => {} }
        return;
    }
}
/// 種別抽出（008f37b0/008f37f0/008f3850 共通）: 保持ポインタ +0x10 の先の +0x1c を &0x7f。
pub fn extract_kind(has_target: bool, flags_at: Option<u32>) -> u32 { if has_target { flags_at.unwrap_or(0) & 0x7f } else { 0 } }
/// 008f37b0: 種別が 8 か 0x1d で m24 があれば v39 seam を呼ぶ。
pub fn f_008f37b0(kind: u32, m24: usize, call: &mut dyn FnMut(usize)) { if (kind == 8 || kind == 0x1d) && m24 != 0 { call(m24); } }
/// 008f37f0 InitOnce: カウンタが 0 の初回だけ、状態取得 seam と種別判定後の v39 seam を行う。
pub fn f_008f37f0(count: &mut i32, kind: u32, m24: usize, events: &mut Vec<&'static str>, call: &mut dyn FnMut(usize)) {
    let first = *count == 0; *count += 1;
    if first { events.push("state"); if kind == 8 || kind == 0x1d { if m24 != 0 { call(m24); } } }
}
/// 008f3850 UpdateCountdown: カウンタを減らし、正なら戻る。0 以下なら 0 に戻し、
/// 対象の種別が 8/0x1d で引数があれば呼び出す。
pub fn f_008f3850(count: &mut i32, has_target: bool, kind: u32, arg: usize, call: &mut dyn FnMut(usize)) {
    *count -= 1; if *count > 0 { return; }
    *count = 0;
    if !has_target { return; }
    if kind != 8 && kind != 0x1d { return; }
    if arg == 0 { return; }
    call(arg);
}
/// 008f38a0 GetFloatProperty: 既定 1.0。object があり解決 seam が当たれば +0x18 の float（seam 値）を返す。
pub fn f_008f38a0(object: i32, name_present: bool, resolve: &mut dyn FnMut(i32, bool) -> Option<f32>) -> f32 {
    let mut result = 1.0f32;
    if object != 0 { if let Some(v) = resolve(object, name_present) { result = v; } }
    result
}
/// 008f3950 のノード探索モデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchNode { pub cast_result: usize, pub parent_link: Option<Box<SearchNode>>, pub children: Vec<SearchNode>, pub is_scene: bool }
/// 008f3950: 自分→親リンク先（2回まで）→子 index（esize!=1 ? 1:0）→その子の子列の順に cast seam を試す。
pub fn f_008f3950(node: &SearchNode, cast: &mut dyn FnMut(&SearchNode) -> usize) -> usize {
    let mut r = cast(node); if r != 0 { return r; }
    let mut cur = node;
    for _ in 0..2 {
        match &cur.parent_link { Some(p) => { cur = p; r = cast(cur); if r != 0 { return r; } } None => break }
    }
    // 子選択: esize != 1 を index とする正典式（モデルでは children.len() を esize とする）
    let idx = if node.children.len() != 1 { 1 } else { 0 };
    if node.children.len() > idx {
        let child = &node.children[idx];
        r = cast(child); if r != 0 { return r; }
        if child.is_scene { for gc in &child.children { r = cast(gc); if r != 0 { return r; } } }
    }
    0
}
/// 008f4200: 探索結果があればその +0x18 float（seam 値）、無ければ 1.0。
pub fn f_008f4200(found_value: Option<f32>) -> f32 { found_value.unwrap_or(1.0) }
/// 008f4230 AddToViewerStrings: 基底 seam の後、名前付き項目を順に追加する。
pub fn f_008f4230(f18: f32, f1c: f32, flags: u16, i24: i32, add: &mut dyn FnMut(String), base: &mut dyn FnMut()) {
    base();
    add("".into()); // グローバル文字列 seam の項目
    add(format!("fHeirGain: {f18}"));
    add(format!("fVelGain: {f1c}"));
    add(format!("bBlendPos: {}", (flags >> 8) & 1));
    add(format!("bAlwaysBlend: {}", (flags >> 9) & 1));
    add(format!("Stored World: 0x{:08X}", i24 as u32));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn copy_rec_order() {
        let src = CopyRec { f1c: 1.0, f18: 2.0, i24: 3 }; let mut dst = CopyRec::default();
        f_008f3040(&src, &mut dst, &mut |_, _| {}); assert_eq!(dst, src);
        let made = f_008f31a0(&src, 0, &mut CopyRec::default, &mut |_, _| {}); assert_eq!(made, src);
    }
    #[test] fn constraint_equal() {
        let a = ConstraintRec { max_angle: 1.0, min_angle: -1.0 }; let b = a;
        assert!(f_008f3070(&a, &b, &mut |_, _| true));
        let c = ConstraintRec { max_angle: 2.0, ..a }; assert!(!f_008f3070(&a, &c, &mut |_, _| true));
        assert!(!f_008f3070(&a, &b, &mut |_, _| false));
    }
    #[test] fn state_obj_paths() {
        let mut o = StateObj { bits: 1 << 6, held_result: None };
        assert_eq!(f_008f30d0(&mut o, 1, &mut || 42, &mut || 7), 42); assert_eq!(o.bits, 0);
        let mut o2 = StateObj { bits: 1, held_result: None }; assert_eq!(f_008f30d0(&mut o2, 0, &mut || 42, &mut || 7), 7);
        let mut o3 = StateObj { bits: 0, held_result: Some(9) }; assert_eq!(f_008f30d0(&mut o3, 0, &mut || 42, &mut || 7), 9);
        let mut o4 = StateObj { bits: 0, held_result: None }; assert_eq!(f_008f30d0(&mut o4, 3, &mut || 42, &mut || 7), 3);
    }
    #[test] fn node_state_and_countdown() {
        let mut s = NodeState { m14: 1, has_child: true, ..Default::default() }; let mut ev = Vec::new();
        f_008f3460(&mut s, 0, &mut ev); assert_eq!(s.m14, 0); assert_eq!(ev, vec!["update_child"]);
        let mut c = 2; let mut calls = Vec::new();
        f_008f3850(&mut c, true, 8, 55, &mut |a| calls.push(a)); assert!(calls.is_empty());
        f_008f3850(&mut c, true, 8, 55, &mut |a| calls.push(a)); assert_eq!(calls, vec![55]); assert_eq!(c, 0);
        let mut c2 = 0; f_008f3850(&mut c2, true, 9, 55, &mut |a| calls.push(a)); assert_eq!(calls.len(), 1);
    }
    #[test] fn kind_and_init_once() {
        let mut calls = Vec::new(); f_008f37b0(8, 5, &mut |a| calls.push(a)); f_008f37b0(9, 5, &mut |a| calls.push(a)); f_008f37b0(0x1d, 0, &mut |a| calls.push(a));
        assert_eq!(calls, vec![5]);
        let mut n = 0; let mut ev = Vec::new(); let mut calls2 = Vec::new();
        f_008f37f0(&mut n, 8, 6, &mut ev, &mut |a| calls2.push(a)); f_008f37f0(&mut n, 8, 6, &mut ev, &mut |a| calls2.push(a));
        assert_eq!(calls2, vec![6]); assert_eq!(ev, vec!["state"]); assert_eq!(n, 2);
    }
    #[test] fn dispatch_by_kind() {
        let mut calls = Vec::new();
        f_008f3760(6, true, Some(7), &mut |v| calls.push(v)); assert_eq!(calls, vec![6]);
        calls.clear(); f_008f3760(6, true, Some(6), &mut |v| calls.push(v)); assert!(calls.is_empty());
        f_008f3760(1, true, Some(2), &mut |v| calls.push(v)); assert!(calls.is_empty());
        f_008f3760(1, true, None, &mut |v| calls.push(v)); assert_eq!(calls, vec![1]);
        f_008f3760(3, true, Some(7), &mut |v| calls.push(v)); assert_eq!(calls.len(), 1);
    }
    #[test] fn float_property_and_search() {
        assert_eq!(f_008f38a0(0, false, &mut |_, _| Some(3.0)), 1.0);
        assert_eq!(f_008f38a0(5, true, &mut |_, _| Some(3.0)), 3.0);
        assert_eq!(f_008f4200(None), 1.0); assert_eq!(f_008f4200(Some(2.5)), 2.5);
        let leaf = SearchNode { cast_result: 0, ..Default::default() };
        let root = SearchNode { children: vec![leaf.clone(), SearchNode { cast_result: 88, ..Default::default() }], ..Default::default() };
        assert_eq!(f_008f3950(&root, &mut |n| n.cast_result), 88);
    }
    #[test] fn stream_and_flags() {
        let (mut a, mut b) = (0, 0); let mut reads = vec![10, 20, 30, 40].into_iter();
        f_008f3260(&mut a, &mut b, 7, &mut || reads.next().unwrap(), &mut || {});
        assert_eq!((a, b), (10, 20));
        let (mut f, mut mn, mut mx) = (0u32, 0.0, 0.0);
        f_008f3310(&mut f, &mut mn, &mut mx, Some(0x300), &[(0.0, 1.0), (2.0, 3.0), (4.0, 5.0), (6.0, 7.0)], &mut || {});
        assert_eq!(f, 0x28); assert_eq!((mn, mx), (6.0, 7.0));
    }
    #[test] fn viewer_strings() {
        let mut got = Vec::new(); f_008f4230(1.5, 2.5, 0x300, 0x2a, &mut |s| got.push(s), &mut || {});
        assert_eq!(got.len(), 6); assert_eq!(got[1], "fHeirGain: 1.5"); assert_eq!(got[5], "Stored World: 0x0000002A");
    }
}
