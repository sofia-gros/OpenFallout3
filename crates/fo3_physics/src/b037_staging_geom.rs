//! B037 下書き: ステージング領域の幾何計算群。
//!
//! 三角形に対する点の軸判定、浮動小数のクイックソート、
//! クォータニオンの圧縮／展開、形状処理への委譲を扱う。

/// 3 次元ドット積（4 成分ベクトルの上位 3 成分）。
fn dot3(a: [f32; 4], b: [f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

/// 点が三角形のどの軸側にあるか判定する。
/// `out` は符号フラグ配列で、負になった成分が判定に使われる。
/// 戻り値: 最初に正である成分の番号、すべて非正なら -1。
pub fn point_triangle_axis(point: [f32; 4], verts: &[[f32; 4]; 4], out: &mut [f32; 3]) -> i32 {
    let zero = 0.0f32;
    let one = -1.0f32;
    let mut b = 2usize;
    let mut a = 1usize;
    for i in 0..3usize {
        if out[i] >= zero && out[a] >= zero {
            let o = verts[b];
            let va = sub(verts[i], o);
            let vb = sub(verts[a], verts[b]);
            let p = sub(point, o);
            let c = sub(verts[3], o);
            let d_pa = dot3(p, va);
            let d_pb = dot3(p, vb);
            let d_ca = dot3(c, va);
            let d_cb = dot3(c, vb);
            let r = d_pa * d_cb - d_pb * d_ca;
            if r < 0.0 {
                out[a] = one;
            } else {
                out[i] = one;
            }
        }
        a = b;
        b = i;
    }
    if out[0] > zero {
        return 0;
    }
    if out[1] > zero {
        return 1;
    }
    if out[2] > zero {
        return 2;
    }
    -1
}

/// 浮動小数配列のクイックソート（中央値ピボット、末尾側は反復）。
pub fn quicksort_floats(values: &mut [f32], less: &dyn Fn(f32, f32) -> bool) {
    if values.len() < 2 {
        return;
    }
    quicksort_range(values, 0, values.len() - 1, less);
}

fn quicksort_range(values: &mut [f32], mut low: usize, mut high: usize, less: &dyn Fn(f32, f32) -> bool) {
    loop {
        let mut i = high as i32;
        let mut j = low as i32;
        let pivot = values[(low + high) >> 1];
        while less(values[j as usize], pivot) {
            j += 1;
        }
        while less(pivot, values[i as usize]) {
            i -= 1;
        }
        if j <= i {
            if i != j {
                values.swap(i as usize, j as usize);
            }
            i -= 1;
            j += 1;
        }
        while j <= i {
            // 内側ループは上記の分割処理を繰り返す
            while less(values[j as usize], pivot) {
                j += 1;
            }
            while less(pivot, values[i as usize]) {
                i -= 1;
            }
            if j <= i {
                if i != j {
                    values.swap(i as usize, j as usize);
                }
                i -= 1;
                j += 1;
            }
        }
        if (low as i32) < i {
            quicksort_range(values, low, i as usize, less);
        }
        if (j as usize) < high {
            low = j as usize;
            continue;
        }
        break;
    }
    let _ = &mut high;
}

/// クォータニオンを 3 バイトへ圧縮する（最大成分方式）。
/// 係数は sqrt(2) * 63、バイアスは 0x3f。符号は第 3 バイト最上位へ入る。
pub fn pack_quaternion(q: [f32; 4]) -> [u8; 3] {
    let scale = (2.0f64.sqrt() * 63.0) as f32;
    let abs = [q[0].abs(), q[1].abs(), q[2].abs(), q[3].abs()];
    let mut idx = 0usize;
    if abs[1] > abs[0] {
        idx = 1;
    }
    if abs[2] > abs[idx] {
        idx = 2;
    }
    if abs[3] > abs[idx] {
        idx = 3;
    }
    let mut i = (idx == 0) as usize;
    let mut c = [0u8; 3];
    c[0] = ((q[i] * scale) as i32 + 0x3f) as u8;
    i += 1;
    i += (i == idx) as usize;
    c[1] = ((q[i] * scale) as i32 + 0x3f) as u8;
    i += (i == idx) as usize;
    c[2] = ((q[i] * scale) as i32 + 0x3f) as u8;
    let mut out = [0u8; 3];
    out[0] = ((idx << 7) as u8) | c[0];
    out[1] = (((idx & !1) << 6) as u8) | c[1];
    out[2] = c[2];
    out[2] = (((q[idx] < 0.0) as u8) << 7) | c[2];
    out
}

/// 16 ビット 3 件からクォータニオンを展開する。
/// 係数は 1 / (sqrt(2) * 16383)、バイアスは 0x3fff。
/// 欠けた成分は 1 - 二乗和の平方根（符号は第 3 入力の最上位）。
pub fn unpack_quaternion(input: [u16; 3]) -> [f32; 4] {
    let scale = (1.0 / (2.0f64.sqrt() * 16383.0)) as f32;
    let a = (input[0] & 0x7fff) as i32;
    let b = (input[1] & 0x7fff) as i32;
    let c = (input[2] & 0x7fff) as i32;
    let missing = (((input[1] & 0x8000) | (input[0] >> 1)) >> 14) as usize;
    let mut out = [0.0f32; 4];
    let mut i = (missing == 0) as usize;
    out[i] = (a - 0x3fff) as f32 * scale;
    i += 1;
    i += (i == missing) as usize;
    out[i] = (b - 0x3fff) as f32 * scale;
    i += 1;
    out[i + (i == missing) as usize] = (c - 0x3fff) as f32 * scale;
    let sum: f32 = out.iter().map(|v| v * v).sum();
    out[missing] = (1.0 - sum).sqrt();
    if input[2] & 0x8000 != 0 {
        out[missing] = -out[missing];
    }
    out
}

/// 形状処理への委譲シーム群。
pub trait ShapeProcessSeam {
    /// 形状を構築して処理し、先頭バイトが非ゼロか返す対象。
    fn setup_and_process(&mut self, arg: usize, a: i32, b: i32, c: i32) -> bool;
    /// 3 整数を取る処理への委譲。
    fn process_three(&mut self, a: i32, b: i32, c: i32);
    /// ブロック処理への委譲。
    fn process_block(&mut self, first: i32, second: i32, third: i32);
    /// 汎用解釈処理への委譲。
    fn interpret(&mut self, a: usize, p: &[u8], f: usize);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quicksort_orders() {
        let mut v = vec![3.0, 1.0, 4.0, 1.5, 2.0, 0.5];
        quicksort_floats(&mut v, &|a, b| a < b);
        assert_eq!(v, vec![0.5, 1.0, 1.5, 2.0, 3.0, 4.0]);
        let mut w = vec![5.0, 4.0, 3.0, 2.0, 1.0];
        quicksort_floats(&mut w, &|a, b| a < b);
        assert_eq!(w, vec![1.0, 2.0, 3.0, 4.0, 5.0]);
    }

    #[test]
    fn pack_identity_quaternion() {
        // q = (0,0,0,1): 最大成分 idx=3、残りは 0*scale+0x3f=63
        let out = pack_quaternion([0.0, 0.0, 0.0, 1.0]);
        assert_eq!(out[0], (3 << 7) as u8 | 63);
        assert_eq!(out[1], ((3 & !1) << 6) as u8 | 63);
        assert_eq!(out[2], 63);
    }

    #[test]
    fn unpack_zero_bias() {
        // 全成分バイアスちょうど (0x3fff) のとき既知成分は 0、欠落は 1
        let out = unpack_quaternion([0x3fff, 0x3fff, 0x3fff]);
        let missing = (((0x3fffu16 & 0x8000) | (0x3fff >> 1)) >> 14) as usize;
        assert_eq!(out[missing], 1.0);
        for (i, v) in out.iter().enumerate() {
            if i != missing {
                assert_eq!(*v, 0.0);
            }
        }
    }

    #[test]
    fn triangle_axis_all_negative() {
        let verts = [[0.0; 4]; 4];
        let mut out = [-1.0, -1.0, -1.0];
        assert_eq!(point_triangle_axis([0.0; 4], &verts, &mut out), -1);
    }
}
