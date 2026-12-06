//! B061 staging系（G352）: テクスチャ読込の検証部、インデックス列の生成、
//! 重心座標、三角形の逆行列要素、乱数ヘルパ、支持点、クリップ平面、
//! インデックス源、三頂点平面、木走査、凸包面歩行。

use crate::b061_vec_inertia::{cross, dot3, length3, sub4, Vec4};

/// テクスチャ拡張子が許可されるか（G352:19 の検証部）。
pub fn texture_extension_allowed(ext: &str) -> bool {
    ext == ".bmp" || ext == ".tga" || ext == ".dds"
}

/// 優先画素レイアウト4のとき許可される形式集合（G352:19）。
pub fn texture_format_allowed_for_layout4(format: i32) -> bool {
    matches!(format, 0x3c | 0x3f | 0x40 | 0x6e | 0x75 | 0x3d | 0x3e | 0x43)
}

/// 読込検証の結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextureLoadCheck {
    /// 描画側が無い。
    NoRenderer,
    /// 描画装置が無い。
    NoDevice,
    /// 拡張子が許可されない。
    BadExtension,
    /// ファイル大きさ0。
    EmptyFile,
    /// 形式が許可されない。
    BadFormat,
    /// 検証を通過。
    Ok,
}

/// テクスチャ読込の検証順序（G352:19 の前半中核）。
/// 実際の生成部は名前つきシーム（後段）。
pub fn check_texture_load(
    has_renderer: bool,
    has_device: bool,
    ext: &str,
    file_size: u32,
    preferred_layout: i32,
    format: i32,
) -> TextureLoadCheck {
    if !has_renderer {
        return TextureLoadCheck::NoRenderer;
    }
    if !has_device {
        return TextureLoadCheck::NoDevice;
    }
    if !texture_extension_allowed(ext) {
        return TextureLoadCheck::BadExtension;
    }
    if file_size == 0 {
        return TextureLoadCheck::EmptyFile;
    }
    if preferred_layout == 4 && !texture_format_allowed_for_layout4(format) {
        return TextureLoadCheck::BadFormat;
    }
    TextureLoadCheck::Ok
}

/// 種別から三角形化段数への変換（G352:358）:
/// 0->0, 1->1, 2->2, 3/4->3, その他->0。
pub fn primitive_step(a: i32) -> i32 {
    match a {
        0 => 0,
        1 => 1,
        2 => 2,
        3 | 4 => 3,
        _ => 0,
    }
}

/// 演算子の適用（G352:359）: 1->そのまま, 2->/2, 3->/3, 4->-2, その他->0。
pub fn apply_operator(op: i32, val: i32) -> i32 {
    match op {
        1 => val,
        2 => val / 2,
        3 => val / 3,
        4 => val - 2,
        _ => 0,
    }
}

/// ストリップ／ファンの三角形化で追加される添字列を作る中核。
/// 種別4（ファン系）: i=2..count で (start+i-2, 偶数なら i-1,i の順、
/// 奇数なら i,i-1 の順) を追加。種別3: start..start+count を追加。
fn append_sequence_core(seq_type: i32, count: i32, start: i32, out: &mut Vec<u16>) {
    match seq_type {
        4 => {
            for i in 2..count {
                out.push((start + i - 2) as u16);
                if i & 1 == 0 {
                    out.push((start + i - 1) as u16);
                    out.push((start + i) as u16);
                } else {
                    out.push((start + i) as u16);
                    out.push((start + i - 1) as u16);
                }
            }
        }
        3 => {
            for i in 0..count {
                out.push((start + i) as u16);
            }
        }
        _ => {}
    }
}

/// 添字列の追加（G352:360）。
pub fn append_index_sequence(seq_type: i32, count: i32, start: i32, out: &mut Vec<u16>) {
    append_sequence_core(seq_type, count, start, out);
}

/// 開始添字からの列生成（G352:361）。種別3/4の規則は中核と同一。
pub fn generate_index_sequence(seq_type: i32, count: i32, start: i32, out: &mut Vec<u16>) {
    append_sequence_core(seq_type, count, start, out);
}

/// 既存添字列＋オフセットの追加（G352:362）。
/// 種別3: そのまま（オフセット加算）コピー。
/// 種別4: (i-2, 偶数なら i-1,i／奇数なら i,i-1) の順で追加。
pub fn append_indices_with_offset(prim_type: i32, indices: &[i32], offset: i32, out: &mut Vec<i32>) {
    match prim_type {
        3 => {
            for v in indices {
                out.push(v + offset);
            }
        }
        4 => {
            for i in 2..indices.len() {
                out.push(indices[i - 2] + offset);
                if i & 1 == 0 {
                    out.push(indices[i - 1] + offset);
                    out.push(indices[i] + offset);
                } else {
                    out.push(indices[i] + offset);
                    out.push(indices[i - 1] + offset);
                }
            }
        }
        _ => {}
    }
}

/// u16添字列の追加（G352:363）。規則は append_indices_with_offset と同一。
pub fn append_indices_u16(prim_type: i32, src: &[u16], offset: u16, out: &mut Vec<u16>) {
    match prim_type {
        3 => {
            for v in src {
                out.push(v.wrapping_add(offset));
            }
        }
        4 => {
            for i in 2..src.len() {
                out.push(src[i - 2].wrapping_add(offset));
                if i & 1 == 0 {
                    out.push(src[i - 1].wrapping_add(offset));
                    out.push(src[i].wrapping_add(offset));
                } else {
                    out.push(src[i].wrapping_add(offset));
                    out.push(src[i - 1].wrapping_add(offset));
                }
            }
        }
        _ => {}
    }
}

/// 添字生成のディスパッチ（G352:364）。
/// mode 0: 開始添字からの列生成。mode 1: 種別が3/4のとき既存列を
/// オフセット0で追加。
pub fn dispatch_index_build(mode: i32, prim_type: i32, count: i32, start: i32, indices_u16: &[u16], out_seq: &mut Vec<u16>) {
    match mode {
        0 => append_index_sequence(prim_type, count, start, out_seq),
        1 => {
            if (3..=4).contains(&prim_type) {
                append_indices_u16(prim_type, indices_u16, 0, out_seq);
            }
        }
        _ => {}
    }
}

/// インデックス配列の構築（G352:366）。
/// mode 0: 開始添字生成。mode 1: 三角形種別なら一時列へ追加し
/// 先頭 count 個を出力へ移す。mode 2: 三角形種別なら i32列として追加。
pub fn build_index_array(
    mode: i32,
    prim_type: i32,
    count: i32,
    start: i32,
    indices_u16: &[u16],
    indices_i32: &[i32],
    out: &mut Vec<i32>,
) {
    let is_tri = (3..=4).contains(&prim_type);
    match mode {
        0 => {
            let mut tmp = Vec::new();
            generate_index_sequence(prim_type, count, start, &mut tmp);
            out.extend(tmp.iter().map(|v| *v as i32));
        }
        1 => {
            if is_tri {
                let mut tmp = Vec::new();
                append_indices_u16(prim_type, indices_u16, 0, &mut tmp);
                for i in 0..(count as usize) {
                    out.push(tmp[i] as i32);
                }
            }
        }
        2 => {
            if is_tri {
                append_indices_with_offset(prim_type, indices_i32, 0, out);
            }
        }
        _ => {}
    }
}

/// 重心座標（G352:368）。
/// ab=a-b, cb=c-b とし、abLen=|ab|^2, cbLen=|cb|^2, ac=ab・cb。
/// det = abLen*cbLen - ac^2 > 0 なら逆行列式で (u,v,w) を求め、
/// そうでなければ最も長い辺への射影へ切り替える（トレースの3分岐）。
/// 戻り値 (u, v, w) は頂点 (a, c, b) への重み付け順
/// （u が a 側、v が b 側、w が c 側のトレース上の代入順）。
pub fn barycentric(point: Vec4, a: Vec4, b: Vec4, c: Vec4) -> (f32, f32, f32) {
    let ab = sub4(a, b);
    let cb = sub4(c, b);
    let ab_len = dot3(ab, ab);
    let cb_len = dot3(cb, cb);
    let ac = dot3(ab, cb);
    let determinant = ab_len * cb_len - ac * ac;
    if determinant > 0.0 {
        let reciprocal = 1.0 / determinant;
        let bp = sub4(b, point);
        let ap = dot3(bp, ab);
        let cp = dot3(bp, cb);
        let s = ac * cp - cb_len * ap;
        let t = ac * ap - ab_len * cp;
        return (s * reciprocal, (determinant - s - t) * reciprocal, t * reciprocal);
    }
    let ca = sub4(a, c);
    let ca_len = dot3(ca, ca);
    if ab_len >= cb_len {
        if ca_len >= ab_len {
            if ca_len > 0.0 {
                let s = dot3(sub4(point, c), ca) / ca_len;
                (s, 0.0, 1.0 - s)
            } else {
                (0.0, 0.0, 0.0)
            }
        } else {
            let s = dot3(sub4(point, b), ab) / ab_len;
            (s, 1.0 - s, 0.0)
        }
    } else if ca_len >= cb_len {
        let s = dot3(sub4(point, c), ca) / ca_len;
        (s, 0.0, 1.0 - s)
    } else {
        let t = dot3(sub4(point, b), cb) / cb_len;
        (0.0, 1.0 - t, t)
    }
}

/// 三角形の逆グラム要素（G352:369）。
/// e0=v0-v1, e1=v2-v1、a=|e0|^2, b=|e1|^2, c=e1・e0、
/// det=a*b-c^2、out = (a/det, b/det, c/det, 1/|e1 x e0|)。
pub fn triangle_inverse_gram(tri: &[Vec4; 3]) -> [f32; 4] {
    let e0 = sub4(tri[0], tri[1]);
    let e1 = sub4(tri[2], tri[1]);
    let a = dot3(e0, e0);
    let b = dot3(e1, e1);
    let c = dot3(e1, e0);
    let det = a * b - c * c;
    let cc = 1.0 / det;
    let cr = cross(e1, e0);
    let len = length3(cr);
    [a * cc, b * cc, c * cc, 1.0 / len]
}

/// 乱数ヘルパの整数部（G352:370）:
/// (0x3039 - seed * 0x3e39b193) を 0x7fffffff でマスクする。
/// 浮動小数への倍率は原典データ定数（名前つきシーム引数 scale）。
pub fn seeded_random_value(seed: u32, scale_seam: f32) -> f32 {
    let result = (0x3039i64 - (seed.wrapping_mul(0x3e39b193) as i32 as i64)) & 0x7fff_ffff;
    result as f32 * scale_seam
}

/// ヘルパ値からのベクトル設定（G352:371）:
/// v = (b - a) * (r + a) を全成分へ書く。r はヘルパ（シーム引数）。
pub fn set_vec3_from_helper(a: f32, b: f32, r_seam: f32) -> [f32; 3] {
    let v = (b - a) * (r_seam + a);
    [v, v, v]
}

/// 支持関数の符号反転（G352:372/373 で使う方向反転）。
/// 元は符号マスクとの xor であり、全成分の符号反転として表す
/// （マスク値そのものは未検証のため部分扱い）。
pub fn negate_direction(d: Vec4) -> Vec4 {
    [-d[0], -d[1], -d[2], -d[3]]
}

/// クリップ平面の区間更新（G352:374）。
/// t = (point - origin)・normal。結果コードと区間 (lo, hi) を返す。
/// ずらし量は原典データ定数（名前つきシーム引数 shift_seam）。
pub fn clip_plane_interval(
    point: Vec4,
    origin: Vec4,
    normal: Vec4,
    lo: f32,
    hi: f32,
    shift_seam: f64,
) -> (i32, f32, f32) {
    let t = dot3(sub4(point, origin), normal);
    let mut result = 1i32;
    let (mut lo, mut hi) = (lo, hi);
    if lo < t {
        if t < hi {
            hi = t;
        } else {
            let t2 = t + shift_seam as f32;
            if lo < t2 {
                lo = t2;
                result = 2;
            }
        }
    }
    if lo >= hi {
        return (4, lo, hi);
    }
    (result, lo, hi)
}

