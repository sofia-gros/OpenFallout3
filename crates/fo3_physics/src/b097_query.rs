//! 境界クエリ・平面変換・メッシュ検索系。
use crate::b097_vec4::V4;

/// AABB（min/max とも V4）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Aabb {
    pub min: V4,
    pub max: V4,
}

/// VA 009e1c10 のクリップ部分: r=16777216/origin.w、upper=origin+r、min は成分 max、max は成分 min。
/// ワールド照会呼び出しはシーム。
pub fn f009e1c10_clip(origin: V4, input: &Aabb) -> Aabb {
    let r = 16777216.0 / origin.w;
    let upper = V4::new(origin.x + r, origin.y + r, origin.z + r, r + origin.w);
    Aabb {
        min: V4::max_comp(origin, input.min),
        max: V4::min_comp(upper, input.max),
    }
}

/// VA 009e2090 の記述子・クリップ部分。照会実行と解放はシーム側。
#[derive(Clone, Copy, Debug)]
pub struct Desc2090 {
    pub origin: V4,
    pub data_tag: i32,
    pub count: i32,
    pub capacity: i32,
}

/// VA 009e2090: scale=16777216/w、limit=origin+scale、clipped を作る。
pub fn f009e2090(origin: V4, count: i32, bounds_lo: V4, bounds_hi: V4) -> (Desc2090, Aabb) {
    let scale = 16777216.0 / origin.w;
    let limit = V4::new(
        origin.x + scale,
        origin.y + scale,
        origin.z + scale,
        origin.w + scale,
    );
    let clipped = Aabb {
        min: V4::max_comp(origin, bounds_lo),
        max: V4::min_comp(limit, bounds_hi),
    };
    (
        Desc2090 { origin, data_tag: 0, count, capacity: count },
        clipped,
    )
}

/// 平面（009e2c60）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Plane {
    pub v: V4,
}

/// VA 009e2c60: 逆順に走査し、out.w = (in.xyz・p.xyz + p.w) - in.w とする平面変換。
/// `p` は呼び出し側の現在平面（トレースの p）を各要素で与えるシーム。
pub fn f009e2c60(src: &[Plane], p_of: &dyn Fn(usize) -> V4, out: &mut [Plane]) {
    let n = src.len();
    for i in (0..n).rev() {
        let p = p_of(i);
        let inp = src[i].v;
        let mut o = p;
        let d = inp.x * p.x + inp.y * p.y + inp.z * p.z + p.w;
        o.w = d - inp.w;
        out[i].v = o;
    }
}

/// 009e2a20 の引数。
#[derive(Clone, Copy, Debug)]
pub struct Arg2a20 {
    pub r: f32,
    pub v1: V4,
    pub v2: V4,
    pub lim: f32,
}

/// 009e2a20 の出力レコード。
#[derive(Clone, Copy, Debug)]
pub struct Out2a20 {
    pub t: f32,
    pub i14: i32,
    pub nx: f32,
    pub i20: i32,
    pub ny: f32,
    pub nz: f32,
    pub d: f32,
    pub i40: i32,
}

/// VA 009e2a20: 平面クリップ判定。通過時のみ出力レコードを返す。
pub fn f009e2a20(n: V4, c: V4, e: V4, arg: &Arg2a20) -> Option<Out2a20> {
    let s0 = V4::dot4(n, arg.v1) - arg.r;
    let s1 = V4::dot4(n, arg.v2) - arg.r;
    if s1 >= 0.0 {
        return None;
    }
    if s0 - s1 < arg.lim {
        return None;
    }
    let t = if s0 <= 0.0 { 0.0 } else { s0 / (s0 - s1) };
    let mut out = V4::interpolate(arg.v1, arg.v2, t);
    out = V4::sub(out, c);
    out = V4::new(out.x.abs(), out.y.abs(), out.z.abs(), out.w.abs());
    let m = (if out.x <= e.x { 8 } else { 0 })
        | (if out.y <= e.y { 4 } else { 0 })
        | (if out.z <= e.z { 2 } else { 0 })
        | (if out.w <= e.w { 1 } else { 0 });
    if (m & 0xe) != 0xe {
        return None;
    }
    Some(Out2a20 { t, i14: -1, nx: n.x, i20: -1, ny: n.y, nz: n.z, d: n.w, i40: 0 })
}

/// VA 009e34d0: ハッシュインデックス計算と分岐選択を再現する。
/// 戻り値は (参照先が shapes 側か, バイトオフセット)。実メモリ参照はシーム。
pub fn f009e34d0_index(k: i32, bits: u32, count: i32) -> Option<(bool, u32)> {
    let ku = k as u32;
    let mut index = (ku & 0x7fff_ffff) >> (32 - bits);
    if (ku & 0x8000_0000) == 0 {
        if count == 1 {
            return None; // single を直接返す分岐
        }
        index <<= 6;
        Some((false, index + 12))
    } else {
        index <<= 6;
        Some((true, index + 12))
    }
}

/// VA 009e3520: 外側検索の結果ポインタを辿る（None なら 0）。
pub fn f009e3520(found: Option<i32>) -> i32 {
    found.unwrap_or(0)
}

/// VA 009e3630: 子形状 AABB の和集合。子 AABB 取得はシーム。
pub fn f009e3630(child_aabbs: &[Aabb]) -> Aabb {
    let mut out = Aabb { min: V4::set_all(3.40282e38), max: V4::set_all(-3.40282e38) };
    for c in child_aabbs {
        out.min = V4::min_comp(out.min, c.min);
        out.max = V4::max_comp(out.max, c.max);
    }
    out
}

/// VA 009e37e0: 三角形群＋複合群の境界から halfExtents と center を求める。
/// 三角形境界・複合境界の取得はシーム（半径分は三角形境界にのみ拡縮する）。
pub fn f009e37e0(
    radius: f32,
    tri_bounds: &[Aabb],
    compound_bounds: &[Aabb],
    init_min_seam: f32,
    init_max_seam: f32,
) -> (V4, V4) {
    let mut minimum = V4::set_all(init_min_seam);
    let mut maximum = V4::set_all(init_max_seam);
    for b in tri_bounds {
        let lo = b.min.mul_scalar(1.0);
        let lo = V4::sub(lo, V4::set_all(radius));
        let hi = V4::add(b.max, V4::set_all(radius));
        minimum = V4::min_comp(minimum, lo);
        maximum = V4::max_comp(maximum, hi);
    }
    for b in compound_bounds {
        minimum = V4::min_comp(minimum, b.min);
        maximum = V4::max_comp(maximum, b.max);
    }
    let half = V4::sub(maximum, minimum).mul_scalar(0.5);
    let center = V4::add(maximum, minimum).mul_scalar(0.5);
    (half, center)
}

/// VA 009e3b50: オフセット累積とキー生成。キー符号化はシーム。
pub fn f009e3b50(
    counts: &[i32],
    shift: u32,
    a: i32,
    mode: i32,
    encode: &dyn Fn(u32, i32, bool) -> i32,
) -> (Vec<i32>, Vec<i32>, bool, i8) {
    let mut offsets = Vec::with_capacity(counts.len());
    let mut total = 0i32;
    for c in counts {
        offsets.push(total);
        total += c;
    }
    let mut keys = Vec::with_capacity(total as usize);
    for (i, c) in counts.iter().enumerate() {
        for j in 0..*c {
            let key = ((i as u32) << (32 - shift)) | (j as u32);
            keys.push(encode(key, a, mode != 5));
        }
    }
    (offsets, keys, true, mode as i8)
}

/// VA 009e41f0: 転送呼び出しの引数束をそのまま表す（実呼び出しはシーム）。
#[derive(Clone, Copy, Debug)]
pub struct Call41f0 {
    pub v: f32,
    pub n: i32,
}

/// VA 009e41f0 本体（引数束の構築のみ、委譲先は配置先で接続）。
pub fn f009e41f0(v: f32, n: i32) -> Call41f0 {
    Call41f0 { v, n }
}
