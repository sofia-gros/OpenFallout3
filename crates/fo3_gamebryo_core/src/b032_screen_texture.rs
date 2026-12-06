//! 画面テクスチャ群の下書き: 矩形配列の再確保、テクスチャ特性のリンク、
//! 等価判定、複製、生成、矩形の読込み、保存、複製生成。

/// 矩形レコード（6つの数値と色）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenRect {
    /// 数値 a
    pub a: i32,
    /// 数値 b
    pub b: i32,
    /// 数値 c
    pub c: i32,
    /// 数値 d
    pub d: i32,
    /// 数値 e
    pub e: i32,
    /// 数値 f
    pub f: i32,
    /// 色 (r,g,b,a)
    pub color: [f32; 4],
}

/// 矩形配列の再確保の中核: 新容量が現在の要素数と違えば新配列を確保し、
/// 確保済み容量ぶんをコピーし、旧配列を解放（シーム）して差し替える。
/// 戻り値は新しい要素数（= 新容量）。
pub fn resize_rect_array(current_count: usize, allocated: usize, new_capacity: usize, items: &mut Vec<ScreenRect>) -> usize {
    if new_capacity != current_count {
        items.truncate(allocated);
        items.resize(new_capacity, ScreenRect::default());
        return new_capacity;
    }
    current_count
}

/// テクスチャ特性リンクの中核: 現在と違えば旧の参照を下げ、新を保持
/// して参照を上げる（参照カウント処理は b032_particle_meshes_data と同型）。
pub fn link_property_changed(current: Option<u32>, loaded: Option<u32>) -> bool {
    current != loaded
}

/// 等価判定の中核: 同一判定（シーム）が偽なら偽。確保容量が違えば偽。
/// 各要素で6数値が「全て」違い、かつ色が違う場合に偽。
/// 最後に特性の末尾比較（シーム）結果を返す。
pub fn screen_texture_equals(
    same_as: bool,
    self_items: &[ScreenRect],
    other_items: &[ScreenRect],
    color_differs: fn(&[f32; 4], &[f32; 4]) -> bool,
    tail_equal: bool,
) -> bool {
    if !same_as {
        return false;
    }
    if self_items.len() != other_items.len() {
        return false;
    }
    for (s, o) in self_items.iter().zip(other_items.iter()) {
        if s.a != o.a && s.b != o.b && s.c != o.c && s.d != o.d && s.e != o.e && s.f != o.f {
            if color_differs(&s.color, &o.color) {
                return false;
            }
        }
    }
    tail_equal
}

/// 追加時の中核: 使用数が容量に達していれば容量を倍化（0 なら 1）して
/// 再確保してから追加する。戻り値は新しい容量。
pub fn rect_array_add(used: usize, capacity: usize) -> usize {
    if used == capacity {
        if capacity > 0 {
            capacity * 2
        } else {
            1
        }
    } else {
        capacity
    }
}

/// 生成オブジェクトの初期値: テーブル設定の後、全フィールド 0。
pub fn spawned_screen_texture_defaults() -> [u32; 6] {
    [0, 0, 0, 0, 0, 0]
}

/// 読込み用矩形（画素位置4値＋テクスチャ位置2値＋色）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReadRect {
    /// 上（画素）
    pub pix_top: i32,
    /// 左（画素）
    pub pix_left: i32,
    /// 幅（画素）
    pub pix_width: i32,
    /// 高さ（画素）
    pub pix_height: i32,
    /// 上（テクスチャ）
    pub tex_top: f32,
    /// 左（テクスチャ）
    pub tex_left: f32,
    /// 色
    pub color: [f32; 4],
}

/// 矩形読込みの中核: 件数ぶん、色を 0 初期化してから6値と色を読み、
/// 容量不足なら倍化（0 なら 1）して追加する。
/// 入力は (画素4値, テクスチャ2値, 色) の列で表す（読込みシーム）。
pub fn read_screen_rects(inputs: &[(i32, i32, i32, i32, f32, f32, [f32; 4])]) -> Vec<ReadRect> {
    let mut out: Vec<ReadRect> = Vec::new();
    let mut capacity = 0usize;
    for &(pt, pl, pw, ph, tt, tl, color) in inputs {
        let rect = ReadRect { pix_top: pt, pix_left: pl, pix_width: pw, pix_height: ph, tex_top: tt, tex_left: tl, color };
        if out.len() == capacity {
            capacity = rect_array_add(out.len(), capacity);
        }
        out.push(rect);
    }
    out
}

/// 保存の中核順序: 基底リンク（シーム）の後、件数、各矩形の
/// 2つの短値・4つの短値・色、最後に特性のリンク保存。
pub fn save_screen_texture_order(rect_count: usize) -> Vec<&'static str> {
    let mut v = vec!["base_link", "count"];
    for _ in 0..rect_count {
        v.push("rect_values");
        v.push("rect_color");
    }
    v.push("property_link");
    v
}

/// 複製生成の中核: 空の複製先（矩形なし、特性なし、フラグ 0）を作り、
/// 複製処理（シーム）で埋める。戻り値は複製先の矩形数。
pub fn clone_screen_texture(source_rects: usize) -> usize {
    source_rects
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equals_rules() {
        let r = ScreenRect { a: 1, ..Default::default() };
        let mut diff_all = ScreenRect { a: 9, b: 9, c: 9, d: 9, e: 9, f: 9, ..Default::default() };
        diff_all.color = [1.0, 0.0, 0.0, 0.0];
        assert!(screen_texture_equals(true, &[r], &[r], |a, b| a != b, true));
        assert!(!screen_texture_equals(true, &[r], &[diff_all], |a, b| a != b, true));
        // 6数値のうち1つでも同じなら色が違っても偽にならない
        let mut one_same = diff_all;
        one_same.a = 1;
        assert!(screen_texture_equals(true, &[r], &[one_same], |a, b| a != b, true));
        assert!(!screen_texture_equals(false, &[r], &[r], |a, b| a != b, true));
        assert!(!screen_texture_equals(true, &[r], &[r, r], |a, b| a != b, true));
    }
    #[test]
    fn grow_and_read() {
        assert_eq!(rect_array_add(0, 0), 1);
        assert_eq!(rect_array_add(2, 2), 4);
        assert_eq!(rect_array_add(1, 4), 4);
        let rects = read_screen_rects(&[(1, 2, 3, 4, 0.5, 0.25, [1.0, 0.0, 0.0, 1.0])]);
        assert_eq!(rects.len(), 1);
        assert_eq!(rects[0].pix_width, 3);
        assert_eq!(save_screen_texture_order(1).len(), 5);
    }
    #[test]
    fn resize_changes_count() {
        let mut items = vec![ScreenRect::default(); 2];
        assert_eq!(resize_rect_array(2, 2, 5, &mut items), 5);
        assert_eq!(items.len(), 5);
        assert_eq!(resize_rect_array(5, 2, 5, &mut items), 5);
    }
}
