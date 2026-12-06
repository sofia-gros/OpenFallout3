//! 小さな単体関数の下書き群: 破棄子、転送、ゼロ初期化ループ、
//! 大域配列のクリア、インポート転送。

/// 破棄: テーブルトークンを設定し、大域カウンタを 1 減らす（原子操作シーム）。
pub fn destroy_with_counter(counter: &mut i32, events: &mut Vec<String>) {
    events.push("set_vtable".into());
    *counter -= 1;
}

/// 転送: 2 引数をそのままに、フラグ 1 を付けて先行関数シームへ渡す。
pub fn forward_with_flag(a: u64, b: u64, target: &mut dyn FnMut(u64, u64, i32) -> u64) -> u64 {
    target(a, b, 1)
}

/// 3 フィールドを 0 にして自身を返す構築。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TripleZero {
    /// フィールド c。
    pub c: i32,
    /// フィールド a。
    pub a: i32,
    /// フィールド b。
    pub b: i32,
}

impl TripleZero {
    /// 構築: c, a, b の順に 0 を入れる。
    pub fn new() -> Self {
        Self { c: 0, a: 0, b: 0 }
    }
}

/// 12 バイト確保シーム。確保できたら 3 番目の要素を 0 にして返し、
/// できなければ 0（None）を返す。
pub fn alloc_triple(alloc: &mut dyn FnMut(u32) -> Option<[i32; 3]>) -> Option<[i32; 3]> {
    let mut p = alloc(12)?;
    p[2] = 0;
    Some(p)
}

/// 文字列参照の取得。内部シームが返したポインタトークンから 4 を引いた値を返し、
/// 無ければ 0 を返す。
pub fn string_ref_offset(raw: Option<u64>) -> u64 {
    match raw {
        Some(r) => r.wrapping_sub(4),
        None => 0,
    }
}

/// 24 個の大域浮動小数値を 0 にする（トレースで列挙された代入の件数分）。
pub fn clear_global_floats(values: &mut [f32; 24]) {
    for v in values.iter_mut() {
        *v = 0.0;
    }
}

/// 4 成分ベクトル。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec4f {
    /// x。
    pub x: f32,
    /// y。
    pub y: f32,
    /// z。
    pub z: f32,
    /// w。
    pub w: f32,
}

/// 164 要素のベクトル配列を末尾から先頭へ走査して全成分を 0 にする（163 から 0 まで）。
pub fn clear_vec_array_164(values: &mut [Vec4f; 164]) {
    let mut i: i32 = 163;
    while i >= 0 {
        values[i as usize] = Vec4f::default();
        i -= 1;
    }
}

/// 63 要素の 4 成分組配列を末尾から先頭へ走査して全成分を 0 にする（62 から 0 まで）。
pub fn clear_quad_array_63(values: &mut [[f32; 4]; 63]) {
    let mut i: i32 = 62;
    while i >= 0 {
        values[i as usize] = [0.0; 4];
        i -= 1;
    }
}

/// 16 要素の 4 成分組配列を末尾から先頭へ走査して全成分を 0 にする（15 から 0 まで）。
pub fn clear_quad_array_16(values: &mut [[f32; 4]; 16]) {
    let mut i: i32 = 15;
    while i >= 0 {
        values[i as usize] = [0.0; 4];
        i -= 1;
    }
}

/// インポート転送 A: 大域トークンを引数にインポートシームを呼ぶ。
pub fn import_forward_a(token: u64, import: &mut dyn FnMut(u64)) {
    import(token);
}

/// インポート転送 B: 大域トークンを引数に別インポートシームを呼ぶ。
pub fn import_forward_b(token: u64, import: &mut dyn FnMut(u64)) {
    import(token);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_decrements() {
        let mut c = 5;
        let mut ev = Vec::new();
        destroy_with_counter(&mut c, &mut ev);
        assert_eq!(c, 4);
    }

    #[test]
    fn forward_adds_flag_one() {
        let r = forward_with_flag(10, 20, &mut |a, b, f| a + b + f as u64);
        assert_eq!(r, 31);
    }

    #[test]
    fn alloc_triple_zeroes_third() {
        assert_eq!(alloc_triple(&mut |_| Some([1, 2, 9])), Some([1, 2, 0]));
        assert_eq!(alloc_triple(&mut |_| None), None);
    }

    #[test]
    fn string_ref_subtracts_four() {
        assert_eq!(string_ref_offset(Some(104)), 100);
        assert_eq!(string_ref_offset(None), 0);
    }

    #[test]
    fn clear_arrays() {
        let mut v = [Vec4f { x: 1.0, y: 2.0, z: 3.0, w: 4.0 }; 164];
        clear_vec_array_164(&mut v);
        assert!(v.iter().all(|e| *e == Vec4f::default()));
        let mut q = [[1.0f32; 4]; 63];
        clear_quad_array_63(&mut q);
        assert!(q.iter().all(|e| *e == [0.0; 4]));
        let mut q16 = [[2.0f32; 4]; 16];
        clear_quad_array_16(&mut q16);
        assert!(q16.iter().all(|e| *e == [0.0; 4]));
        let mut f = [3.0f32; 24];
        clear_global_floats(&mut f);
        assert!(f.iter().all(|e| *e == 0.0));
    }
}
