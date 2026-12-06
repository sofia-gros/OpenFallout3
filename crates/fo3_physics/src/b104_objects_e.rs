//! 小物オブジェクト群 E（行 91–116）。
/// 008fc200: 基底実装 seam へ (body, add) をそのまま委譲し結果を返す。
pub fn f_008fc200(body: usize, add: bool, run: &mut dyn FnMut(usize, bool) -> bool) -> bool { run(body, add) }
/// 008fc580: stream 初期化 seam、v5 seam、unk08 読み seam の順。
pub fn f_008fc580(unk08: &mut i32, events: &mut Vec<&'static str>, read: &mut dyn FnMut() -> i32) {
    events.push("stream_init"); events.push("v5"); *unk08 = read();
}
/// 008fc5d0: 版数 2 を保存 seam、m0c/m10 の先の値を v12 seam で書き、vtable[5] seam、m08 を保存 seam。
pub fn f_008fc5d0(m0c: Option<i32>, m10: Option<i32>, m08: i32, events: &mut Vec<String>) {
    events.push("save:2:4".into());
    events.push(format!("v12:{}", m0c.unwrap_or(0)));
    events.push(format!("v12:{}", m10.unwrap_or(0)));
    events.push("vt5".into());
    events.push(format!("save:{m08}:4"));
}
/// 008fc6d0（一部）: type バイトを読み、1 なら型A生成+初期化 seam、2 なら型B生成+初期化 seam。
/// 台帳トレースが case 2 の途中で切れているため、記録のある範囲のみ下書きし、それ以外は 0 を返す。
pub fn f_008fc6d0(type_byte: u8, events: &mut Vec<&'static str>, make: &mut dyn FnMut(u8) -> usize) -> usize {
    match type_byte {
        1 => { let o = make(1); events.push("init_a"); o }
        2 => { let o = make(2); events.push("init_b"); o }
        _ => 0,
    }
}
/// 008fc870 SaveShape: shape があれば型バイトを保存し型ごとに保存 seam、無ければ 0 を保存する。
pub fn f_008fc870(shape_type: Option<i8>, events: &mut Vec<String>) {
    match shape_type {
        Some(t) => {
            events.push(format!("save_type:{t}"));
            match t { 1 => events.push("save_sphere".into()), 2 => events.push("save_box".into()), 3 => events.push("save_capsule".into()), _ => {} }
        }
        None => events.push("save_type:0".into()),
    }
}
/// 008fcaf0: 新規オブジェクト生成 seam の結果を返す。
pub fn f_008fcaf0(make: &mut dyn FnMut() -> usize) -> usize { make() }
/// 008fcc70 UpdateListEntries: 各要素について v51 seam が偽なら v18 seam の結果で要素を置き換え、
/// 最後に対象2つへ基底 seam を呼ぶ。
pub fn f_008fcc70(items: &mut [Option<usize>], a2: i32, check: &mut dyn FnMut(usize, i32) -> bool, resolve: &mut dyn FnMut(usize, i32) -> Option<usize>, base: &mut dyn FnMut(i32, i32), a1: i32) {
    for i in 0..items.len() {
        if let Some(item) = items[i] {
            if !check(item, a2) { items[i] = resolve(item, a2); }
        }
    }
    base(a1, a2);
}
/// 008fcd00 ProcessFileContext: 対象の初期化 seam と読込み seam（行47相当）の後、
/// データ位置が無ければ戻り、バイト 0x1E5 が 1 でなければ共有データで2回の変換 seam、最後に配列読込み seam。
pub fn f_008fcd00(has_data: bool, flag_byte: u8, events: &mut Vec<&'static str>) {
    events.push("init_obj"); events.push("load_obj");
    if !has_data { return; }
    if flag_byte != 1 { events.push("convert:+0x10"); events.push("convert:+4"); }
    events.push("load_array");
}
/// 008fcd80 FillKeyValueArrays: 基底 seam の後、map 件数で keys/values を確保し、
/// イテレータを進めながら key と value を順に埋める。
pub fn f_008fcd80(entries: &[(i32, i32)], out_keys: &mut Vec<i32>, out_values: &mut Vec<i32>, base: &mut dyn FnMut()) {
    base();
    let n = entries.len();
    out_keys.clear(); out_values.clear();
    out_keys.resize(n, 0); out_values.resize(n, 0);
    for i in 0..n { out_keys[i] = entries[i].0; out_values[i] = entries[i].1; }
}
/// 008fceb0 SetListShape: info が無ければ戻る。形状生成 seam、count を arrayCount で頭打ち、
/// slot id 列で登録 seam を繰り返し、SetShape/参照解放/SetListInfo seam の順。
pub fn f_008fceb0(info: Option<(usize, usize, &[i32])>, events: &mut Vec<String>) {
    let (count0, array_count, slot_ids) = match info { None => return, Some(v) => v };
    events.push("make_shape".into());
    let count = if count0 < array_count { count0 } else { array_count };
    for i in 0..count { events.push(format!("register:{}", slot_ids[i])); }
    events.push("set_shape".into()); events.push("remove_ref".into()); events.push("set_list_info".into());
}
/// 008fcfe0 HandleAllEntries: 件数分ループし、各エントリの handler があれば Handle seam、最後に基底 seam。
pub fn f_008fcfe0(handlers: &[Option<usize>], param: usize, events: &mut Vec<String>) {
    for h in handlers { if let Some(h) = h { events.push(format!("handle:{h}:{param}")); } }
    events.push(format!("base:{param}"));
}
/// 008fd050 InvokeCallbacksOnEntries: this/保持体/件数のいずれかが欠ければ戻り、
/// 末尾から先頭へ辿り、対象のあるエントリへ callback seam を呼ぶ。
pub fn f_008fd050(entries: &[Option<usize>], present: bool, call: &mut dyn FnMut(usize)) {
    if !present { return; }
    let mut n = entries.len();
    if n == 0 { return; }
    loop {
        n -= 1;
        if let Some(target) = entries[n] { call(target); }
        if n == 0 { break; }
    }
}
/// 008fd120: b なら callbacks（行102）、そうでなければ解放 seam。その後に行51相当 seam。
pub fn f_008fd120(b: bool, events: &mut Vec<&'static str>) {
    if b { events.push("callbacks"); } else { events.push("release"); }
    events.push("box_link");
}
/// 008fd150: 初期判定 seam が 0 なら即 0。各子形状の slot51 seam 結果を AND し、0 になったら止める。
pub fn f_008fd150(a1: i32, initial: u8, child_results: &[Option<bool>]) -> u8 {
    let mut result = initial;
    if result != 0 {
        for r in child_results {
            if result == 0 { break; }
            if let Some(v) = r { result &= *v as u8; }
            let _ = a1;
        }
    }
    result
}
/// 008fd1e0 ApplyToChildren: 子の数だけ、wrapper があれば Apply seam を呼ぶ。
pub fn f_008fd1e0(children_wrappers: &[Option<usize>], arg: i32, apply: &mut dyn FnMut(usize, i32)) {
    for w in children_wrappers { if let Some(w) = w { apply(*w, arg); } }
}
/// 008fd250 GetSelectedResult: 既定 0x20。子を順に調べ、最初に選択された wrapper の結果で置き換えて止まる。
/// 最後まで 0x20 なら fallback & 0x1f。
pub fn f_008fd250(wrappers: &[Option<Option<i32>>], arg: i32, fallback: i32, select: &mut dyn FnMut(i32) -> i32) -> i32 {
    let mut result = 0x20;
    for w in wrappers {
        if result != 0x20 { break; }
        if let Some(Some(selected)) = w { result = select(*selected + arg * 0); let _ = selected; }
    }
    if result == 0x20 { result = fallback & 0x1f; }
    result
}
/// 008fd250 の選択結果版（wrapper の GetResult を直接受ける形）。
pub fn f_008fd250b(selected_results: &[Option<i32>], fallback: i32) -> i32 {
    let mut result = 0x20;
    for r in selected_results { if result != 0x20 { break; } if let Some(v) = r { result = *v; } }
    if result == 0x20 { result = fallback & 0x1f; }
    result
}
/// 008fd620 LoadShapes の警告判定部: version<17 のとき、全要素が旧型2種のどちらかなら警告文を組み立てる。
pub fn f_008fd620_message(version: i32, filename: &str, all_old: bool) -> Option<String> {
    if version < 17 && all_old {
        Some(format!("HAVOK: {filename} contains an old (Havok 3.3) hkpConvexListShape ({version}) and should be re-exported to 17."))
    } else { None }
}
/// 008fd620 本体: 件数分読み、対象のあるものだけ object を追加する。最後に後処理 seam。
pub fn f_008fd620(objects: &[Option<usize>], list: &mut Vec<usize>, events: &mut Vec<&'static str>) {
    events.push("clear");
    for o in objects { if let Some(o) = o { list.push(*o); } }
    events.push("finish");
}
/// 008fd7e0: 基底 seam、RTTI 名追加 seam、形状数追加 seam、形状数分書式化 seam の順。
pub fn f_008fd7e0(shape_count: i32, events: &mut Vec<String>) {
    events.push("base".into()); events.push("add_rtti_name".into());
    events.push(format!("add_count:{shape_count}"));
    for i in 0..shape_count { events.push(format!("format:{i}")); }
}
/// 008fdb40: 新規オブジェクト生成 seam の結果を返す（008fcaf0 と同型の別行）。
pub fn f_008fdb40(make: &mut dyn FnMut() -> usize) -> usize { make() }
/// 008fe460: 基底 IsEqual seam が真なら値の一致で置き換える。
pub fn f_008fe460(a: i32, b: i32, base: &mut dyn FnMut() -> bool) -> bool {
    let mut eq = base();
    if eq { eq = a == b; }
    eq
}
/// 008fe8b0 CheckAndNotify: Check seam が真なら、リストを辿って各要素へ v15 seam を呼ぶ。
pub fn f_008fe8b0(a: i32, check: &mut dyn FnMut(i32) -> bool, items: &[Option<usize>], notify: &mut dyn FnMut(usize, i32)) -> bool {
    let ok = check(a);
    if ok { for it in items { match it { Some(v) => notify(*v, a), None => break } } }
    ok
}
/// 008fe8f0 GetNodeCount: リンク列を辿り、非 0 の間カウントする。
pub fn f_008fe8f0(chain: &[i32]) -> i32 {
    let mut count = 0;
    for &v in chain { if v == 0 { break; } count += 1; }
    count
}
/// 00901b10: 初期化 seam の後、vtbl を seam 表へ、tab を seam 定数で設定する。
pub fn f_00901b10(vtbl: &mut usize, tab: &mut [i32; 9], vtbl_seam: usize, tab_seam: [i32; 9], init: &mut dyn FnMut()) {
    init(); *vtbl = vtbl_seam; *tab = tab_seam;
}
/// 00901b70: 参照 seam で src を包み、src/this へリセット seam、f1c/f18 を移し、p24 をコピーし、vf8C seam。
pub fn f_00901b70(src: (f32, f32, usize, i32), dst: &mut (f32, f32, usize), events: &mut Vec<String>) {
    events.push("wrap_ref".into()); events.push("reset_src".into()); events.push("reset_dst".into());
    dst.0 = src.0; dst.1 = src.1; dst.2 = src.2;
    events.push(format!("vf8c:{}", src.3));
}
/// 00901c40: clone を生成 seam で作り、コピー seam（行20相当）で移し、matrix をコピーして返す。
pub fn f_00901c40(matrix: [i32; 9], clone_matrix: &mut [i32; 9], events: &mut Vec<&'static str>) -> usize {
    events.push("make_clone"); events.push("copy_rec");
    *clone_matrix = matrix;
    1 // clone id (seam)
}
/// 00901ce0: unk10 があれば UpdateNodeState seam、無ければ unk08 があればその処理 seam。
/// その後 matrix コピーを作り、outer の計算 seam の結果行列を source+0x68 へ 9 要素コピーする。
pub fn f_00901ce0(has10: bool, has08: bool, matrix_result: [i32; 9], dest: &mut [i32; 9], events: &mut Vec<&'static str>) {
    if has10 { events.push("update_node_state"); } else if has08 { events.push("held_call"); }
    events.push("outer_calc");
    *dest = matrix_result;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn save_shape() {
        let mut ev = Vec::new(); f_008fc870(Some(2), &mut ev); assert_eq!(ev, vec!["save_type:2", "save_box"]);
        let mut ev2 = Vec::new(); f_008fc870(None, &mut ev2); assert_eq!(ev2, vec!["save_type:0"]);
        let mut ev3 = Vec::new(); f_008fc870(Some(9), &mut ev3); assert_eq!(ev3, vec!["save_type:9"]);
    }
    #[test] fn factory_switch_partial() {
        let mut ev = Vec::new(); assert_eq!(f_008fc6d0(1, &mut ev, &mut |_| 42), 42); assert_eq!(ev, vec!["init_a"]);
        let mut ev2 = Vec::new(); assert_eq!(f_008fc6d0(7, &mut ev2, &mut |_| 42), 0); assert!(ev2.is_empty());
    }
    #[test] fn update_list_entries() {
        let mut items = [Some(10usize), Some(20), None];
        f_008fcc70(&mut items, 3, &mut |v, _| v == 10, &mut |v, _| Some(v + 100), &mut |_, _| {}, 1);
        assert_eq!(items, [Some(10), Some(120), None]);
    }
    #[test] fn fill_arrays() {
        let (mut k, mut v) = (vec![9], vec![9]);
        f_008fcd80(&[(1, 100), (2, 200)], &mut k, &mut v, &mut || {});
        assert_eq!(k, vec![1, 2]); assert_eq!(v, vec![100, 200]);
    }
    #[test] fn callbacks_reverse() {
        let mut order = Vec::new();
        f_008fd050(&[Some(1), None, Some(3)], true, &mut |t| order.push(t));
        assert_eq!(order, vec![3, 1]);
        let mut order2 = Vec::new(); f_008fd050(&[Some(1)], false, &mut |t| order2.push(t)); assert!(order2.is_empty());
    }
    #[test] fn selected_result() {
        assert_eq!(f_008fd250b(&[None, Some(7), Some(9)], 0x3f), 7);
        assert_eq!(f_008fd250b(&[None, None], 0x3f), 0x1f);
        assert_eq!(f_008fd150(0, 1, &[Some(true), Some(false), Some(true)]), 0);
        assert_eq!(f_008fd150(0, 0, &[Some(true)]), 0);
        assert_eq!(f_008fd150(0, 1, &[None, Some(true)]), 1);
    }
    #[test] fn load_shapes_msg() {
        assert!(f_008fd620_message(16, "a.hk", true).unwrap().contains("hkpConvexListShape (16)"));
        assert_eq!(f_008fd620_message(17, "a.hk", true), None);
        assert_eq!(f_008fd620_message(16, "a.hk", false), None);
        let mut list = Vec::new(); let mut ev = Vec::new();
        f_008fd620(&[Some(1), None, Some(3)], &mut list, &mut ev); assert_eq!(list, vec![1, 3]);
    }
    #[test] fn notify_and_count() {
        let mut got = Vec::new();
        assert!(f_008fe8b0(5, &mut |_| true, &[Some(1), Some(2), None, Some(4)], &mut |v, a| got.push((v, a))));
        assert_eq!(got, vec![(1, 5), (2, 5)]);
        assert_eq!(f_008fe8f0(&[1, 2, 0, 3]), 2); assert_eq!(f_008fe8f0(&[]), 0); assert_eq!(f_008fe8f0(&[7]), 1);
        assert!(f_008fe460(3, 3, &mut || true)); assert!(!f_008fe460(3, 4, &mut || true));
    }
    #[test] fn handle_entries_and_list_shape() {
        let mut ev = Vec::new(); f_008fcfe0(&[Some(7), None], 42, &mut ev);
        assert_eq!(ev, vec!["handle:7:42", "base:42"]);
        let mut ev2 = Vec::new(); f_008fceb0(Some((5, 2, &[10, 20, 30])), &mut ev2);
        assert_eq!(ev2, vec!["make_shape", "register:10", "register:20", "set_shape", "remove_ref", "set_list_info"]);
        let mut ev3 = Vec::new(); f_008fceb0(None, &mut ev3); assert!(ev3.is_empty());
    }
}
