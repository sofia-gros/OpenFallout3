//! 凸形状・レイキャスト・Welzl 球系。
use crate::b097_vec4::V4;

/// VA 009e7960: 転置ブロック群を通常レイアウトへ展開する。
/// remaining=count-1、4 件グループ処理の後、残りを条件付きで処理する原典順序を再現する。
pub struct Block7960 {
    pub x: [f32; 4],
    pub y: [f32; 4],
    pub z: [f32; 4],
}

/// VA 009e7960 本体。
pub fn f009e7960(blocks: &[Block7960], count: i32, weight: f32) -> Vec<V4> {
    let mut out: Vec<V4> = Vec::new();
    let mut remaining = count - 1;
    let mut bi = 0usize;
    if remaining >= 3 {
        let groups = ((remaining + 1) as u32 >> 2) as i32;
        remaining -= groups * 4;
        for _ in 0..groups {
            let b = &blocks[bi];
            for k in 0..4 {
                out.push(V4::new(b.x[k], b.y[k], b.z[k], weight));
            }
            bi += 1;
        }
    }
    if remaining >= 0 {
        let b = &blocks[bi];
        out.push(V4::new(b.x[0], b.y[0], b.z[0], weight));
    }
    if remaining >= 1 {
        let b = &blocks[bi];
        out.push(V4::new(b.x[1], b.y[1], b.z[1], weight));
    }
    if remaining >= 2 {
        let b = &blocks[bi];
        out.push(V4::new(b.x[2], b.y[2], b.z[2], weight));
    }
    out
}

/// VA 009e7b60: 転置頂点群から最大内積の頂点を選ぶ。マスク分岐はトレースの switch を再現する。
pub struct Transposed {
    pub x: V4,
    pub y: V4,
    pub z: V4,
}

/// VA 009e7b60 本体。戻り値: (支持頂点, 頂点 ID を w 相当に埋めた値)。
pub fn f009e7b60(blocks: &[Transposed], dir: V4) -> (V4, i32) {
    let mut best_dot = f32::MIN;
    let mut vertex_id: i32 = 0;
    let num = blocks.len() as i32 * 4;
    let mut i = 0i32;
    while i < num {
        let fv = &blocks[(i / 4) as usize];
        let dot = V4::new(
            dir.x * fv.x.x + dir.y * fv.y.x + dir.z * fv.z.x,
            dir.x * fv.x.y + dir.y * fv.y.y + dir.z * fv.z.y,
            dir.x * fv.x.z + dir.y * fv.y.z + dir.z * fv.z.z,
            dir.x * fv.x.w + dir.y * fv.y.w + dir.z * fv.z.w,
        );
        // bestDot(全成分 = 現在最良) との比較マスク: bit3..0 = 成分0..3 が上回るか
        let mask = (if best_dot < dot.x { 8 } else { 0 })
            | (if best_dot < dot.y { 4 } else { 0 })
            | (if best_dot < dot.z { 2 } else { 0 })
            | (if best_dot < dot.w { 1 } else { 0 });
        if mask != 0 {
            let (best, id) = pick_7b60(mask, dot, i);
            best_dot = best;
            vertex_id = id;
        }
        i += 4;
    }
    let v = &blocks[(vertex_id as u32 >> 2) as usize];
    let k = (vertex_id & 3) as usize;
    let out = V4::new(v.x.get(k), v.y.get(k), v.z.get(k), vertex_id as f32);
    (out, vertex_id)
}

fn pick_7b60(mask: i32, dot: V4, i: i32) -> (f32, i32) {
    match mask {
        0 | 8 => (dot.x, i),
        4 => (dot.y, i + 1),
        2 => (dot.z, i + 2),
        1 => (dot.w, i + 3),
        _ => {
            if dot.x > dot.y {
                if dot.x > dot.z {
                    if dot.x > dot.w { (dot.x, i) } else { (dot.w, i + 3) }
                } else if dot.z > dot.w {
                    (dot.z, i + 2)
                } else {
                    (dot.w, i + 3)
                }
            } else if dot.y > dot.z {
                if dot.y > dot.w { (dot.y, i + 1) } else { (dot.w, i + 3) }
            } else if dot.z > dot.w {
                (dot.z, i + 2)
            } else {
                (dot.w, i + 3)
            }
        }
    }
}

/// レイ入力・結果（009e8450 / 009e6380 共用）。
#[derive(Clone, Copy, Debug)]
pub struct RayIn {
    pub from: V4,
    pub to: V4,
}

/// VA 009e8450: 平面集合へのレイキャスト。逆順走査、minT/maxT の原典順序を再現する。
pub fn f009e8450(planes: &[V4], input: &RayIn, hit_fraction: f32) -> Option<(V4, f32)> {
    let mut min_t = -1.0f32;
    let mut max_t = hit_fraction;
    let mut best_normal = V4::default();
    for i in (0..planes.len()).rev() {
        let plane = planes[i];
        let d_from = V4::dot4(plane, V4::new(input.from.x, input.from.y, input.from.z, 1.0));
        let d_to = plane.x * input.to.x + plane.y * input.to.y + plane.z * input.to.z + plane.w;
        if d_from >= 0.0 {
            if d_to >= 0.0 {
                return None;
            }
            let t = d_from / (d_from - d_to);
            if t >= min_t {
                min_t = t;
                best_normal = plane;
            }
        } else {
            if !(d_to >= 0.0) {
                continue;
            }
            let t = d_from / (d_from - d_to);
            if t <= max_t {
                max_t = t;
            }
        }
        if max_t < min_t {
            return None;
        }
    }
    if min_t < 0.0 {
        return None;
    }
    Some((best_normal, min_t))
}

/// VA 009e91d0: 行列検証シームが失敗なら単位基底、成功なら行を取り出し行列式符号で第 3 基底を反転する。
pub fn f009e91d0(matrix: [V4; 3], ok: bool) -> (V4, V4, V4, bool) {
    if !ok {
        return (
            V4::new(1.0, 0.0, 0.0, 0.0),
            V4::new(0.0, 1.0, 0.0, 0.0),
            V4::new(0.0, 0.0, 1.0, 0.0),
            false,
        );
    }
    let first = matrix[0];
    let second = matrix[1];
    let mut third = matrix[2];
    let cross = V4::cross3(first, second);
    let det = V4::dot3(third, cross);
    if det < 0.0 {
        third = third.neg();
    }
    (first, second, third, true)
}

/// VA 009e93b0: 回転行列の各行との内積で min/max を取り、中心と半 extent を求める。
/// min 初期値は +上限シーム、max 初期値は -上限シーム（原典グローバル値）。
pub fn f009e93b0(
    verts: &[f32],
    stride_floats: usize,
    rows: [V4; 3],
    pos_inf_seam: f32,
    neg_inf_seam: f32,
) -> (V4, V4) {
    let mut min_v = V4::new(pos_inf_seam, pos_inf_seam, pos_inf_seam, 0.0);
    let mut max_v = V4::new(neg_inf_seam, neg_inf_seam, neg_inf_seam, 0.0);
    let num_verts = verts.len() / stride_floats.max(1);
    let mut idx = 0usize;
    for _ in 0..num_verts {
        let p = V4::new(verts[idx], verts[idx + 1], verts[idx + 2], 0.0);
        idx += stride_floats;
        let dx = V4::dot3(rows[0], p);
        if dx < min_v.x { min_v.x = dx; }
        if dx > max_v.x { max_v.x = dx; }
        let dy = V4::dot3(rows[1], p);
        if dy < min_v.y { min_v.y = dy; }
        if dy > max_v.y { max_v.y = dy; }
        let dz = rows[2].y as f64 * p.y as f64
            + rows[2].x as f64 * p.x as f64
            + rows[2].z as f64 * p.z as f64;
        if (dz as f32) < min_v.z { min_v.z = dz as f32; }
        if (dz as f32) > max_v.z { max_v.z = dz as f32; }
    }
    let c = V4::new(
        (max_v.x + min_v.x) * 0.5,
        (max_v.y + min_v.y) * 0.5,
        (max_v.z + min_v.z) * 0.5,
        0.0,
    );
    let half = V4::new(
        (max_v.x - min_v.x) * 0.5,
        (max_v.y - min_v.y) * 0.5,
        (max_v.z - min_v.z) * 0.5,
        neg_inf_seam,
    );
    let center = V4::new(
        rows[0].x * c.x + rows[1].x * c.y + rows[2].x * c.z,
        rows[0].y * c.x + rows[1].y * c.y + rows[2].y * c.z,
        rows[0].z * c.x + rows[1].z * c.y + rows[2].z * c.z,
        rows[0].w * c.x + rows[1].w * c.y + rows[2].w * c.z,
    );
    (half, center)
}

/// VA 009e9c60: 2 ベクトルの積分→正規化→直交化→外積で基底を完成させる。
/// Integrate/Reject の詳細は成分式で再現する。
pub fn f009e9c60(source: [V4; 2], delta: [V4; 2], step: f32) -> [V4; 3] {
    let mut out = [V4::default(); 3];
    for i in 0..2 {
        out[i] = V4::add(source[i], delta[i].mul_scalar(step));
    }
    out[0] = out[0].normalize3();
    let proj = V4::dot3(out[1], out[0]);
    out[1] = V4::sub(out[1], out[0].mul_scalar(proj)).normalize3();
    out[2] = V4::cross3(out[0], out[1]).normalize3();
    out
}

/// 球（009eab50）。
#[derive(Clone, Copy, Debug)]
pub struct Sphere {
    pub center: V4,
    pub radius: f32,
}

/// VA 009eab50: Welzl 再帰の骨格。レベル別基本球はシーム群で与える。
pub fn f009eab50(
    pts: &mut [V4],
    level: u32,
    t: f32,
    base: &dyn Fn(&[V4], u32, f32) -> Sphere,
) -> Sphere {
    let n = pts.len();
    let mut s = base(pts, level, t);
    for i in 0..n {
        if V4::sub(pts[i], s.center).len3() > s.radius {
            for j in (1..=i).rev() {
                pts.swap(j, j - 1);
            }
            let sub = f009eab50(&mut pts[1..=i], level + 1, t, base);
            s = sub;
        }
    }
    s
}

/// VA 009eab50 のレベル 0/1 基本球。空スライスは再帰端（先行要素参照のモデル化限界）として零中心で受ける。
pub fn f009eab50_base(pts: &[V4], level: u32, t: f32) -> Sphere {
    if pts.is_empty() {
        return Sphere { center: V4::default(), radius: t };
    }
    match level {
        0 => Sphere { center: V4::new(0.0, 0.0, 0.0, 0.0), radius: -1.0 },
        1 => Sphere { center: pts[pts.len() - 1], radius: t },
        _ => Sphere { center: pts[pts.len() - 1], radius: t },
    }
}

/// VA 009eb790: ストライド変換の分岐。16 かつ 16 整列なら直接経路、それ以外は展開経路。
pub fn f009eb790(stride_bytes: i32, aligned16: bool, data: &[f32], stride_floats: usize) -> Vec<V4> {
    if stride_bytes == 16 && aligned16 {
        return Vec::new(); // 直接経路はシーム側で処理（展開なし）
    }
    let stride = (stride_bytes / 4) as usize;
    let _ = stride_floats;
    let count = if stride == 0 { 0 } else { data.len() / stride };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(V4::new(
            data[i * stride],
            data[i * stride + 1],
            data[i * stride + 2],
            0.0,
        ));
    }
    out
}

/// VA 009ec660 の凸構成パラメータ（固定値群）。
#[derive(Clone, Copy, Debug)]
pub struct ConvexCfg {
    pub f04: f32,
    pub f08: f32,
    pub b02: bool,
    pub f0c: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub b00: u8,
    pub f20: f32,
    pub f24: f32,
    pub f28: f32,
    pub f2c: f32,
    pub f30: f32,
}

/// VA 009ec660 本体（パラメータ構築部分）。
pub fn f009ec660_cfg(a4: i32) -> ConvexCfg {
    ConvexCfg {
        f04: 2.0e-5,
        f08: 4.0e-6,
        b02: a4 == 2,
        f0c: 1.0e-6,
        f10: 1.0e-5,
        f14: 0.05,
        f18: 1.0e-6,
        f1c: 1.0e-6,
        b00: 1,
        f20: 1.0e-8,
        f24: 1.0e-6,
        f28: 1.0e-4,
        f2c: 1.0e-5,
        f30: 2.0e-5,
    }
}

/// VA 009ec800: 容量フラグに 0x80000000 が無い場合のみ解放対象になる判定。
pub fn f009ec800_should_free(cap_flags: u32) -> Option<u32> {
    if cap_flags & 0x8000_0000 == 0 {
        Some(cap_flags & 0x3fff_ffff)
    } else {
        None
    }
}

/// VA 009e9a70: 有限差分勾配の骨格。体積関数はシーム。
pub fn f009e9a70(
    p: [V4; 2],
    d: f32,
    volume: &dyn Fn([V4; 2]) -> f32,
) -> [V4; 2] {
    let first = volume(p);
    let inv = 1.0 / d;
    let mut out = [V4::default(); 2];
    let mut t = p;
    for j in 0..2 {
        for k in 0..3 {
            let cur = t[j].get(k);
            t[j].set(k, d + cur);
            let vol = volume(t);
            out[j].set(k, (vol - first) * inv);
            t[j].set(k, p[j].get(k));
        }
        out[j] = out[j].neg();
    }
    let len = out[0].len_sq3() + out[1].len_sq3();
    if len > 1.0 {
        let scale = 1.0 / len.sqrt();
        out[0] = out[0].mul_scalar(scale);
        out[1] = out[1].mul_scalar(scale);
    }
    out
}
