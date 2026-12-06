//! 衝突フィルタの選択マスク／レイヤ色まわりの下書き群。
/// 選択マスク初期化が触るグローバル表一式。
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionGlobals {
    pub mask_a: [u32; 32],
    pub mask_b: [u64; 43],
    pub mask_c: [u32; 43],
    pub selected: [u64; 64],
}
impl Default for SelectionGlobals {
    fn default() -> Self { Self { mask_a: [0; 32], mask_b: [0; 43], mask_c: [0; 43], selected: [0; 64] } }
}
/// 008f4400 SetSelectionMask: selected なら両方向にビットを立て、そうでなければ両方向に落とす。
pub fn set_selection_mask(selected: &mut [u64; 64], a: u32, b: u32, is_selected: bool) {
    if is_selected {
        selected[a as usize] |= 1u64 << b;
        selected[b as usize] |= 1u64 << a;
    } else {
        selected[a as usize] &= !(1u64 << b);
        selected[b as usize] &= !(1u64 << a);
    }
}
/// 008f4400 の単独関数形（台帳シグネチャ）。
pub fn f_008f4400(a: u32, b: u32, is_selected: bool, selected: &mut [u64; 64]) { set_selection_mask(selected, a, b, is_selected); }

/// RGB 色。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color { pub r: f32, pub g: f32, pub b: f32 }
/// 008f6020 GetLayerColor: layer & 0x7f の switch で色を決める（default は変更なし）。
pub fn f_008f6020(layer: u32, color: &mut Color) {
    let c = match layer & 0x7f {
        1 => (1.0, 0.0, 0.0),
        2 | 10 => (0.9, 0.24, 0.92),
        3 => (0.96, 0.8, 0.8),
        4 => (0.27, 0.41, 0.94),
        5 => (0.85, 0.61, 0.16),
        6 => (0.9, 0.73, 0.42),
        7 => (0.23, 0.97, 0.9),
        8 => (0.0, 1.0, 0.0),
        9 => (0.8, 0.62, 0.45),
        11 => (0.51, 0.98, 0.98),
        12 | 14 => (0.73, 0.76, 0.75),
        16 => (0.73, 0.78, 0.7),
        13 | 17 => (0.96, 0.97, 0.52),
        18 => (0.0, 0.7, 0.0),
        30 => (1.0, 1.0, 0.0),
        31 => (1.0, 0.8, 0.0),
        24 => (0.45, 0.6, 0.1),
        _ => return,
    };
    *color = Color { r: c.0, g: c.1, b: c.2 };
}
/// 008f62d0: 2つのフィルタ値の衝突可否。mask135 / group-check は seam。
#[allow(clippy::too_many_arguments)]
pub fn f_008f62d0(a: u32, b: u32, selected: &[u64; 64], mask135: &mut dyn FnMut(u32, u32) -> bool, group_check: &mut dyn FnMut(u32) -> bool) -> bool {
    let cached_a = a; let cached_b = b;
    let layer_a = cached_a & 0x7f;
    if layer_a != 40 && (((cached_a >> 14) as u8 & 1) != 0 || ((cached_b >> 14) as u8 & 1) != 0) { return false; }
    if (cached_a & 0xffff_0000) == 0 || (cached_b & 0xffff_0000) == 0 { return true; }
    let different = (cached_a ^ cached_b) & 0xffff_0000;
    let layer_b = cached_b & 0x7f;
    if layer_a == 8 && layer_b == layer_a && different == 0 { return mask135(cached_a, cached_b); }
    if layer_a == 8 && layer_b == layer_a { return false; }
    if different != 0 { return (selected[layer_a as usize] & (1u64 << layer_b)) != 0; }
    if (cached_a & cached_b) & 0x8000 != 0 {
        if (selected[layer_a as usize] & (1u64 << layer_b)) == 0 { return false; }
        let d = ((cached_a >> 8) & 31) as i32 - ((cached_b >> 8) & 31) as i32; return d.abs() != 1;
    }
    if !group_check(cached_a) || !group_check(cached_b) { return false; }
    mask135(cached_a, cached_b)
}
/// チェーン節点（末尾値と次ポインタ）。
#[derive(Clone, Debug, PartialEq)]
pub struct ChainNode { pub next: Option<Box<ChainNode>>, pub tail_value: u32 }
pub fn chain_tail(node: &ChainNode) -> u32 { let mut p = node; while let Some(n) = &p.next { p = n; } p.tail_value }
/// 008f6410: p2/p3 の保持値同士を 008f62d0 で判定し p1 のフラグへ書く。保持値は引数 seam で受ける。
pub fn f_008f6410(flag: &mut bool, value_b: u32, value_a: u32, selected: &[u64; 64], mask135: &mut dyn FnMut(u32, u32) -> bool, group_check: &mut dyn FnMut(u32) -> bool) {
    *flag = f_008f62d0(value_b, value_a, selected, mask135, group_check);
}
/// 008f6440: 両チェーンの末尾値を判定して結果バイトへ書く（B 側を先に辿る）。
pub fn f_008f6440(result: &mut u8, chain_a: &ChainNode, chain_b: &ChainNode, selected: &[u64; 64], mask135: &mut dyn FnMut(u32, u32) -> bool, group_check: &mut dyn FnMut(u32) -> bool) {
    let tail_b = chain_tail(chain_b);
    let tail_a = chain_tail(chain_a);
    *result = f_008f62d0(tail_a, tail_b, selected, mask135, group_check) as u8;
}
/// 008f6490: caller seam の結果と object の field20 を判定して出力へ書く。
pub fn f_008f6490(output: &mut u8, field20: u32, caller: &mut dyn FnMut(u32) -> u32, value: u32, selected: &[u64; 64], mask135: &mut dyn FnMut(u32, u32) -> bool, group_check: &mut dyn FnMut(u32) -> bool) {
    let result = caller(value);
    *output = f_008f62d0(field20, result, selected, mask135, group_check) as u8;
}
/// 008f64c0: NodeB の値と NodeA の値を判定する。
pub fn f_008f64c0(result: &mut u8, value_a: u32, value_b: u32, selected: &[u64; 64], mask135: &mut dyn FnMut(u32, u32) -> bool, group_check: &mut dyn FnMut(u32) -> bool) {
    *result = f_008f62d0(value_a, value_b, selected, mask135, group_check) as u8;
}
/// 008f64f0: 008f6440 と同じ末尾判定（A 側を先に辿る順序だけが違う）。
pub fn f_008f64f0(result: &mut u8, chain_a: &ChainNode, chain_b: &ChainNode, selected: &[u64; 64], mask135: &mut dyn FnMut(u32, u32) -> bool, group_check: &mut dyn FnMut(u32) -> bool) {
    let tail_a = chain_tail(chain_a);
    let tail_b = chain_tail(chain_b);
    *result = f_008f62d0(tail_a, tail_b, selected, mask135, group_check) as u8;
}
/// 008f6540 AppendToViewerStrings: フィルタ情報の文字列列を組み立てる。
/// 書式化・名前表は seam（add へ完成文字列を渡す順序のみ正典どおり）。
pub struct FilterInfo { pub filter_info: u32, pub group: u32, pub layer: u32, pub link: i32, pub part: usize, pub no_col: i32, pub scaled: i32 }
pub fn f_008f6540(info: &FilterInfo, layer_names: &[&str], part_names: &[&str], add: &mut dyn FnMut(String)) {
    add(format!("COLFILTER: 0x{:08X}", info.filter_info));
    add(format!("-GROUP: 0x{:X}", info.group));
    add(format!("-LAYER: {}", layer_names[info.layer as usize]));
    add(format!("-LINK: {}", info.link));
    if info.layer == 8 || info.layer == 0x1d {
        add(format!("-PART: {}", part_names[info.part]));
    } else if info.link != 0 {
        add(format!("-PART: {}", info.part));
    }
    add(format!("-NOCOL: {}", info.no_col));
    add(format!("-SCALED: {}", info.scaled));
}
/// 008f7460: グローバル表（seam slice）から index*3 の 3 int を出力へコピーする。
pub fn f_008f7460(table: &[i32], index: i32, out: &mut [i32; 3]) {
    let p = (index * 3) as usize;
    out[0] = table[p]; out[1] = table[p + 1]; out[2] = table[p + 2];
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn selection_mask_both_ways() {
        let mut s = [0u64; 64]; f_008f4400(2, 5, true, &mut s);
        assert_eq!(s[2], 1 << 5); assert_eq!(s[5], 1 << 2);
        f_008f4400(2, 5, false, &mut s); assert_eq!(s[2], 0); assert_eq!(s[5], 0);
    }
    #[test] fn layer_colors() {
        let mut c = Color { r: 9.0, g: 9.0, b: 9.0 }; f_008f6020(1, &mut c); assert_eq!(c, Color { r: 1.0, g: 0.0, b: 0.0 });
        f_008f6020(10, &mut c); assert_eq!(c, Color { r: 0.9, g: 0.24, b: 0.92 });
        f_008f6020(0x80 | 30, &mut c); assert_eq!(c, Color { r: 1.0, g: 1.0, b: 0.0 });
        let keep = c; f_008f6020(99, &mut c); assert_eq!(c, keep);
    }
    #[test] fn collide_early_paths() {
        let s = [0u64; 64];
        // bit14 set -> false
        assert!(!f_008f62d0(1 << 14 | 3, 3, &s, &mut |_, _| true, &mut |_| true));
        // high words zero -> true
        assert!(f_008f62d0(3, 4, &s, &mut |_, _| false, &mut |_| false));
        // layer 8 same layer, different high -> false
        assert!(!f_008f62d0(8 | 0x1_0000, 8 | 0x2_0000, &s, &mut |_, _| true, &mut |_| true));
    }
    #[test] fn chain_tail_and_wrappers() {
        let a = ChainNode { next: Some(Box::new(ChainNode { next: None, tail_value: 7 })), tail_value: 1 };
        assert_eq!(chain_tail(&a), 7);
        let mut r = 0u8; let s = [0u64; 64];
        f_008f64c0(&mut r, 3, 4, &s, &mut |_, _| false, &mut |_| false); assert_eq!(r, 1);
    }
    #[test] fn filter_info_strings() {
        let info = FilterInfo { filter_info: 0x2a, group: 3, layer: 8, link: 0, part: 1, no_col: 0, scaled: 1 };
        let layers: Vec<&str> = (0..32).map(|_| "L").collect(); let parts = vec!["P0", "P1"];
        let mut got = Vec::new(); f_008f6540(&info, &layers, &parts, &mut |s| got.push(s));
        assert_eq!(got.len(), 7); assert_eq!(got[0], "COLFILTER: 0x0000002A"); assert_eq!(got[4], "-PART: P1");
    }
    #[test] fn table_triple() { let mut out = [0; 3]; f_008f7460(&[0, 1, 2, 3, 4, 5], 1, &mut out); assert_eq!(out, [3, 4, 5]); }
}
