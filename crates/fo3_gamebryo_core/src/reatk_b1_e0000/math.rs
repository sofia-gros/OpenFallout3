//! 数値計算系の下書き群。

/// 0x004e7c90: 3x3 行列を丸ごとコピーする (戻りはコピー先そのもの)。
pub fn copy_matrix3(dst: &mut [[f32; 3]; 3], src: &[[f32; 3]; 3]) {
    *dst = *src;
}

/// 床関数 (原典の内部ヘルパ): 切り捨てした整数部 fi に対し、
/// v - fi >= 0 なら fi、そうでなければ fi - 1 を返す。
fn floor_part(v: f32) -> f32 {
    let fi = v as i32 as f32;
    if v - fi >= 0.0 {
        return fi;
    }
    fi - 1.0
}

/// 0x004fc8d0: x と y の床を 16 ビットずつ詰めて返す。
pub fn pack_floor_pair(x: f32, y: f32) -> i32 {
    let hx = floor_part(x) as i32;
    let hy = floor_part(y) as i32;
    (hx << 16) | (hy & 0xffff)
}

/// 0x004e5c20: クォータニオン [x, y, z, w] の正規化。
/// 長さ二乗は y*y + x*x + z*z + w*w の順で加算する (原典の加算順)。
/// 長さが 0 でなければ逆平方根を掛け、0 なら係数 0 で全成分 0 のまま。
pub fn normalize_quat(q: &mut [f32; 4]) {
    let len = q[1] * q[1] + q[0] * q[0] + q[2] * q[2] + q[3] * q[3];
    let inv = if len != 0.0 {
        (1.0f64 / (len as f64).sqrt()) as f32
    } else {
        0.0f32
    };
    q[0] *= inv;
    q[1] *= inv;
    q[2] *= inv;
    q[3] *= inv;
}

/// 0x004e9330: フィールドがある場合はその 3 成分、無い場合は既定大域の 3 成分を、
/// 定数 6.999040126800537 (倍精度) で倍して書き出す。
/// フィールド側の読み取り位置 (バイトずらし 0x1a0) はレイアウト側の seam として
/// 解決済みの 3 成分を受け取る形にした。
pub fn scaled_triple(field: Option<[f32; 3]>, default_global: [f32; 3]) -> [f32; 3] {
    let src = match field {
        Some(v) => v,
        None => default_global,
    };
    let k = 6.999040126800537f64;
    [
        (src[0] as f64 * k) as f32,
        (src[1] as f64 * k) as f32,
        (src[2] as f64 * k) as f32,
    ]
}

/// 0x004e6580: 3 成分の各々に大域定数 (倍精度、seam) を掛けて 4 成分にし、
/// sink seam へ渡す。原典では第 4 成分は未初期化のまま渡される
/// (定義された結果を持たないため一致対象外。ここでは 0.0 を置く)。
pub fn scale_to_vec4(input: [f32; 3], global_scale: f64, sink: &dyn Fn([f32; 4])) {
    let output = [
        (input[0] as f64 * global_scale) as f32,
        (input[1] as f64 * global_scale) as f32,
        (input[2] as f64 * global_scale) as f32,
        0.0,
    ];
    sink(output);
}
