//! 小物オブジェクト群 C（行 47–66）。
/// 008f7490: 対象を stream へ書く seam の後、出力先の値を取り、対象フラグ !=1 ならバイトスワップ、
/// 0x20 以上なら 0 にし、m10 へ保存して出力先を 0 にする。
pub fn f_008f7490(m10: &mut u32, out_cell: &mut u32, target_flag: u8, load: &mut dyn FnMut()) {
    load();
    let p = out_cell;
    if target_flag != 1 { *p = p.swap_bytes(); }
    if *p >= 0x20 { *p = 0; }
    *m10 = *p; *p = 0;
}
/// 008f74e0: 結果セルへ flags&0x1f を書き、対象フラグ !=1 の間はスワップして保存 seam、
/// 保存後に再度スワップして戻す。最後に v41 seam。
pub fn f_008f74e0(flags: u32, target_flag: u8, result_cell: &mut u32, events: &mut Vec<&'static str>, save: &mut dyn FnMut(&mut u32)) {
    let value = flags & 0x1f;
    *result_cell = value;
    if target_flag != 1 { *result_cell = result_cell.swap_bytes(); }
    save(result_cell); events.push("save");
    if target_flag != 1 { *result_cell = result_cell.swap_bytes(); }
    events.push("v41");
}
/// 008f7550: 基底比較 seam が真なら (param.m10 ^ self.m10) & 0x1f == 0 を返す。
pub fn f_008f7550(self_m10: u32, param_m10: u32, base: &mut dyn FnMut() -> bool) -> bool {
    let mut b = base();
    if b { let x = param_m10 ^ self_m10; b = (x & 0x1f) == 0; }
    b
}
/// 008f7580: 基底 seam の後、first.m10 = self.m10 & 0x1f。
pub fn f_008f7580(self_m10: u32, first_m10: &mut u32, base: &mut dyn FnMut()) { base(); *first_m10 = self_m10 & 0x1f; }
/// 008f75e0: next があれば next の next を (b ? self : 0) にし、基底の参照更新 seam を呼ぶ。
pub fn f_008f75e0(self_id: usize, next_next: &mut Option<usize>, has_next: bool, b: bool, update_ref: &mut dyn FnMut(bool)) {
    if has_next { *next_next = if b { Some(self_id) } else { None }; }
    update_ref(b);
}
/// 008f7610: 自身と next があれば pData[1] の float で seam を呼ぶ（結果 0）、無ければ結果 1。
pub fn f_008f7610(present: bool, has_next: bool, data: &[f32], call: &mut dyn FnMut(f32, &[f32])) -> i32 {
    let mut result = 0;
    if present && has_next { call(data[1], data); } else { result = 1; }
    result
}
/// 008f7650: 対象 +0x10 の 3 float が seam 定数と全て一致すれば 1、そうでなければ 0。
pub fn f_008f7650(point: [f32; 3], constant: [f32; 3]) -> i32 { if point == constant { 1 } else { 0 } }
/// 008f76a0: a != -1 で対象 seam があればその結果、無ければ m_i10 & 0x1f。
pub fn f_008f76a0(a: i32, m_i10: i32, target: Option<&mut dyn FnMut(i32) -> i32>) -> i32 {
    if a != -1 { if let Some(t) = target { return t(a); } }
    m_i10 & 0x1f
}
/// 008f7c30: 対象が変わる場合だけ slot36(false)、代入、slot36(true) の順に呼ぶ。
pub fn f_008f7c30(current: &mut usize, new_object: usize, slot36: &mut dyn FnMut(bool)) {
    if *current != new_object { slot36(false); *current = new_object; slot36(true); }
}
/// 008f7e50: バッファ生成 seam、仮想呼び出し seam の結果を対象へ渡し、最後に vfA4(1) seam。
pub fn f_008f7e50(events: &mut Vec<String>) {
    events.push("create".into()); events.push("vfB4->vfB0".into()); events.push("vfA4:1".into());
}
/// 008f7ea0 LoadBinary: 基底 LoadBinary の後、vtable[43] seam を呼ぶ。
pub fn f_008f7ea0(events: &mut Vec<&'static str>) { events.push("base_load"); events.push("vt43"); }
/// 008f7ec0: 基底 LinkObject の後、field があれば vtable[44] seam を呼ぶ。
pub fn f_008f7ec0(has_field: bool, events: &mut Vec<&'static str>) { events.push("link"); if has_field { events.push("vt44"); } }
/// 008f7f20 TailOne: 引数を無視して Tail(1) seam を呼ぶ。
pub fn f_008f7f20(tail: &mut dyn FnMut(i32)) { tail(1); }
/// 008f7f40: データがあればサイズを取得して BinaryRead seam、サイズを返す。無ければ 0。
pub fn f_008f7f40(has_data: bool, data_size: u32, read: &mut dyn FnMut(u32)) -> u32 {
    let mut size = 0;
    if has_data { size = data_size; read(size); }
    size
}
/// 008f7fa0 SetObject: 現在と異なる場合だけ、状態があれば通知 seam、その後に対象設定 seam（行55）を呼ぶ。
pub fn f_008f7fa0(current: usize, replacement: usize, state_nonzero: bool, events: &mut Vec<&'static str>, set_object: &mut dyn FnMut(usize)) {
    if replacement != current {
        if current != 0 && state_nonzero { events.push("notify"); }
        set_object(replacement);
    }
}
/// 008f8060 SaveSerializeData: 基底保存の後、データがあれば保存 seam と解放 seam。
pub fn f_008f8060(has_data: bool, events: &mut Vec<&'static str>) {
    events.push("base_save");
    if has_data { events.push("save_data"); events.push("free_data"); }
}
/// 008f8190: this と保持ポインタがあればその filter 値、無ければ 0 を *result へ書く。
pub fn f_008f8190(result: &mut u32, present: bool, filter_value: Option<u32>) { *result = if present { filter_value.unwrap_or(0) } else { 0 }; }
/// 008f81c0: this と保持ポインタがあれば対象の userData を (b ? self : 0) にし、参照更新 seam を呼ぶ。
pub fn f_008f81c0(self_id: usize, target_user_data: &mut Option<usize>, present: bool, has_pointer: bool, b: bool, update_ref: &mut dyn FnMut(bool)) {
    if present && has_pointer { *target_user_data = if b { Some(self_id) } else { None }; }
    update_ref(b);
}
/// 008f81f0: this と unk08 があれば unk08+8 のポインタ（seam 値）、無ければ 0。
pub fn f_008f81f0(present: bool, inner: Option<usize>) -> usize { if present { inner.unwrap_or(0) } else { 0 } }
/// 008f8210: 保持ポインタがあり、相手がある場合は相手の保持値と自分の仮想結果が
/// 異なれば切替 seam 列を呼んで true、相手が無ければ切替 seam のみ。保持が無ければ false。
pub fn f_008f8210(has_held: bool, other: Option<(usize, usize)>, self_virtual: usize, events: &mut Vec<&'static str>) -> bool {
    let mut r = false;
    if has_held {
        match other {
            Some((other_held, _)) => { if self_virtual != other_held { events.push("v28"); events.push("other_call"); r = true; } }
            None => { events.push("v28"); }
        }
    }
    r
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn load_value_clamp() {
        let (mut m, mut cell) = (0u32, 0x40u32);
        f_008f7490(&mut m, &mut cell, 1, &mut || {}); assert_eq!(m, 0); assert_eq!(cell, 0);
        let (mut m2, mut cell2) = (0u32, 0x10u32);
        f_008f7490(&mut m2, &mut cell2, 1, &mut || {}); assert_eq!(m2, 0x10);
        let (mut m3, mut cell3) = (0u32, 0x10u32);
        f_008f7490(&mut m3, &mut cell3, 0, &mut || {}); assert_eq!(m3, 0); // swap_bytes(0x10)=0x10000000 >= 0x20 なので 0
    }
    #[test] fn compare_and_link() {
        assert!(f_008f7550(0x21, 0x01, &mut || true)); assert!(!f_008f7550(0x21, 0x02, &mut || true)); assert!(!f_008f7550(0x21, 0x01, &mut || false));
        let mut first = 0; f_008f7580(0xff, &mut first, &mut || {}); assert_eq!(first, 0x1f);
        let mut nn = Some(9usize); f_008f75e0(5, &mut nn, true, true, &mut |_| {}); assert_eq!(nn, Some(5));
        f_008f75e0(5, &mut nn, true, false, &mut |_| {}); assert_eq!(nn, None);
    }
    #[test] fn next_and_point() {
        assert_eq!(f_008f7610(true, true, &[0.0, 2.5], &mut |_, _| {}), 0);
        assert_eq!(f_008f7610(true, false, &[0.0, 2.5], &mut |_, _| {}), 1);
        assert_eq!(f_008f7650([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]), 1);
        assert_eq!(f_008f7650([1.0, 2.0, 3.0], [1.0, 2.0, 4.0]), 0);
        assert_eq!(f_008f76a0(-1, 0x3f, None), 0x1f);
        let mut t = |a: i32| a + 100; assert_eq!(f_008f76a0(5, 0x3f, Some(&mut t)), 105);
    }
    #[test] fn set_object_and_stream() {
        let mut cur = 10usize; let mut seq = Vec::new();
        f_008f7c30(&mut cur, 10, &mut |_| seq.push(1)); assert!(seq.is_empty());
        f_008f7c30(&mut cur, 20, &mut |b| seq.push(if b { 2 } else { 1 })); assert_eq!(seq, vec![1, 2]); assert_eq!(cur, 20);
        let mut ev = Vec::new(); f_008f7ea0(&mut ev); assert_eq!(ev, vec!["base_load", "vt43"]);
        assert_eq!(f_008f7f40(false, 99, &mut |_| {}), 0);
        let mut read = 0; assert_eq!(f_008f7f40(true, 12, &mut |s| read = s), 12); assert_eq!(read, 12);
    }
    #[test] fn serialize_and_filter() {
        let mut ev = Vec::new(); f_008f8060(true, &mut ev); assert_eq!(ev, vec!["base_save", "save_data", "free_data"]);
        let mut r = 9u32; f_008f8190(&mut r, true, Some(77)); assert_eq!(r, 77);
        f_008f8190(&mut r, true, None); assert_eq!(r, 0); f_008f8190(&mut r, false, Some(77)); assert_eq!(r, 0);
        let mut ud = None; f_008f81c0(5, &mut ud, true, true, true, &mut |_| {}); assert_eq!(ud, Some(5));
        assert_eq!(f_008f81f0(true, Some(3)), 3); assert_eq!(f_008f81f0(false, Some(3)), 0);
    }
    #[test] fn attach_logic() {
        let mut ev = Vec::new();
        assert!(f_008f8210(true, Some((1, 0)), 2, &mut ev)); assert_eq!(ev, vec!["v28", "other_call"]);
        let mut ev2 = Vec::new(); assert!(!f_008f8210(true, Some((2, 0)), 2, &mut ev2)); assert!(ev2.is_empty());
        assert!(!f_008f8210(false, None, 0, &mut Vec::new()));
    }
}
