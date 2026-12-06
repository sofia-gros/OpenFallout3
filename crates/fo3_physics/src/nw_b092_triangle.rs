//! B092 ドラフト (三角形距離キャッシュ / 重心座標系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。
//! 全行が純粋計算のためシームなしで実装する。

use crate::nw_b092_types::*;

/// VA 0096fa60: 点 p に最も近い線分 a-b 上の点を out に書き、状態コード
/// を返す (t <= 0 で 8、l <= t で 4、それ以外は 0)。
pub fn closest_point_on_segment(p: V4, a: V4, b: V4, out: &mut V4) -> i32 {
    let ap = V4::sub4(p, a);
    let ab = V4::sub4(b, a);
    let t = ab.dot3(ap);
    let l = ab.dot3(ab);
    if t <= 0.0 {
        *out = a;
        return 8;
    }
    if l <= t {
        *out = V4::add4(a, ab);
        return 4;
    }
    *out = a;
    *out = out.add_mul4(t / l, ab);
    0
}

/// VA 0096fbc0 のキャッシュ。
#[derive(Clone, Copy, Debug, Default)]
pub struct TriCache {
    pub qq: f32,
    pub rr: f32,
    pub qr: f32,
    pub inv_tri_normal: f32,
}

/// VA 0096fbc0: 三角形 (頂点列) から Q=t0-t1, R=t2-t1 の二乗長と内積を
/// 行列式で割り、法線長の逆数をキャッシュする。
pub fn build_tri_cache(tri: &[V4; 3], cache: &mut TriCache) {
    let q = V4::sub4(tri[0], tri[1]);
    let r = V4::sub4(tri[2], tri[1]);
    let qq = q.length_squared3();
    let rr = r.length_squared3();
    let qr = r.dot3(q);
    let det = qq * rr - qr * qr;
    let inv_det = 1.0 / det;
    cache.qq = qq * inv_det;
    cache.rr = rr * inv_det;
    cache.qr = qr * inv_det;
    let tri_normal = V4::cross(q, r);
    let len = tri_normal.length3();
    cache.inv_tri_normal = 1.0 / len;
}

/// VA 0096fd30 のキャッシュ。
#[derive(Clone, Copy, Debug, Default)]
pub struct PointTriangleCache {
    pub inv_edge_len: [f32; 3],
    pub inv_normal_len: f32,
    pub normal_len: f32,
}

/// VA 0096fd30: 辺ベクトル E0=t2-t1, E1=t0-t2, E2=t1-t0 と法線の
/// 二乗長をまとめて逆平方根し、逆辺長・逆法線長・法線長を格納する。
pub fn build_point_triangle_cache(tri: &[V4; 3], cache: &mut PointTriangleCache) {
    let e0 = V4::sub4(tri[2], tri[1]);
    let e1 = V4::sub4(tri[0], tri[2]);
    let e2 = V4::sub4(tri[1], tri[0]);
    let tri_normal = V4::cross(e0, e1);
    let dots = [
        e0.dot3(e0),
        e1.dot3(e1),
        e2.dot3(e2),
        tri_normal.dot3(tri_normal),
    ];
    let inv_sqrt = [
        1.0 / dots[0].sqrt(),
        1.0 / dots[1].sqrt(),
        1.0 / dots[2].sqrt(),
        1.0 / dots[3].sqrt(),
    ];
    cache.inv_edge_len = [inv_sqrt[0], inv_sqrt[1], inv_sqrt[2]];
    cache.inv_normal_len = inv_sqrt[3];
    cache.normal_len = inv_sqrt[3] * dots[3];
}

/// VA 00970190: 点 pos の三角形 (t0, t1, t2) に対する重心座標を
/// result[0..3] に書く。行列式が正なら内部形、そうでなければ最も
/// 長い辺への射影形 (辺の選択は QQ / RR / SS の大小比較の原典順)。
pub fn barycentric_coords(pos: V4, t0: V4, t1: V4, t2: V4, result: &mut [f32; 3]) {
    let q = V4::sub4(t0, t1);
    let r = V4::sub4(t2, t1);
    let qq = q.dot3(q);
    let rr = r.dot3(r);
    let qr = r.dot3(q);
    let det = qq * rr - qr * qr;
    if det > 0.0 {
        let inv_det = 1.0 / det;
        let rel_pos = V4::sub4(t1, pos);
        let sq = rel_pos.dot3(q);
        let sr = rel_pos.dot3(r);
        let bq = sr * qr - rr * sq;
        let br = sq * qr - qq * sr;
        result[0] = inv_det * bq;
        result[1] = inv_det * (det - bq - br);
        result[2] = inv_det * br;
        return;
    }
    let s = V4::sub4(t0, t2);
    let ss = s.dot3(s);
    if qq >= rr {
        if ss >= qq {
            result[1] = 0.0;
            if ss > 0.0 {
                let rel_pos = V4::sub4(pos, t2);
                let t = rel_pos.dot3(s) / ss;
                result[0] = t;
                result[2] = 1.0 - t;
            } else {
                result[0] = 0.0;
                result[2] = 0.0;
            }
        } else {
            let rel_pos = V4::sub4(pos, t1);
            let t = rel_pos.dot3(q) / qq;
            result[0] = t;
            result[1] = 1.0 - t;
            result[2] = 0.0;
        }
    } else if ss >= rr {
        let rel_pos = V4::sub4(pos, t2);
        let t = rel_pos.dot3(s) / ss;
        result[0] = t;
        result[1] = 0.0;
        result[2] = 1.0 - t;
    } else {
        let rel_pos = V4::sub4(pos, t1);
        result[0] = 0.0;
        let t = rel_pos.dot3(r) / rr;
        result[2] = t;
        result[1] = 1.0 - t;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_closest_codes() {
        let a = V4::new(0.0, 0.0, 0.0, 0.0);
        let b = V4::new(4.0, 0.0, 0.0, 0.0);
        let mut out = V4::default();
        // t = ab . ap = 4 * -1 = -4 <= 0 -> 8, out = a。
        assert_eq!(
            closest_point_on_segment(V4::new(-1.0, 5.0, 0.0, 0.0), a, b, &mut out),
            8
        );
        assert_eq!(out, a);
        // t = 4*9=36, l=16 <= t -> 4, out = a + ab = b。
        assert_eq!(
            closest_point_on_segment(V4::new(9.0, 0.0, 0.0, 0.0), a, b, &mut out),
            4
        );
        assert_eq!(out, b);
        // 中央: t=8, l=16, out = a + 0.5*ab = (2,0,0,0), 戻り 0。
        assert_eq!(
            closest_point_on_segment(V4::new(2.0, 3.0, 0.0, 0.0), a, b, &mut out),
            0
        );
        assert_eq!(out, V4::new(2.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn tri_cache_values() {
        // t0=(1,0,0), t1=(0,0,0), t2=(0,1,0): Q=(1,0,0), R=(0,1,0),
        // QQ=RR=1, QR=0, Det=1, 法線=(0,0,1) 長さ1。
        let tri = [
            V4::new(1.0, 0.0, 0.0, 0.0),
            V4::new(0.0, 0.0, 0.0, 0.0),
            V4::new(0.0, 1.0, 0.0, 0.0),
        ];
        let mut cache = TriCache::default();
        build_tri_cache(&tri, &mut cache);
        assert_eq!(cache.qq, 1.0);
        assert_eq!(cache.rr, 1.0);
        assert_eq!(cache.qr, 0.0);
        assert_eq!(cache.inv_tri_normal, 1.0);
        let mut pc = PointTriangleCache::default();
        build_point_triangle_cache(&tri, &mut pc);
        // E0=(0,1,0) 長さ1, E1=(1,-1,0) 長さ sqrt2, E2=(0,0,0) ではなく
        // E2 = t1 - t0 = (-1,0,0) 長さ1。法線長は 1。
        assert_eq!(pc.inv_edge_len[0], 1.0);
        assert!((pc.inv_edge_len[1] - 0.70710678).abs() < 1e-6);
        assert_eq!(pc.inv_edge_len[2], 1.0);
        assert_eq!(pc.normal_len, 1.0);
    }

    #[test]
    fn barycentric_centroid_and_degenerate() {
        let t0 = V4::new(0.0, 0.0, 0.0, 0.0);
        let t1 = V4::new(3.0, 0.0, 0.0, 0.0);
        let t2 = V4::new(0.0, 3.0, 0.0, 0.0);
        let mut result = [0.0f32; 3];
        barycentric_coords(V4::new(1.0, 1.0, 0.0, 0.0), t0, t1, t2, &mut result);
        for v in result {
            assert!((v - 1.0 / 3.0).abs() < 1e-6);
        }
        // 退化 (同一直線): Q=(2,0,0) QQ=4, R=(1,0,0) RR=1, S=(1,0,0) SS=1。
        // QQ>=RR かつ SS<QQ なので t1-t0 辺形: pos=(1,0,0) は t=0.5。
        let d0 = V4::new(2.0, 0.0, 0.0, 0.0);
        let d1 = V4::new(0.0, 0.0, 0.0, 0.0);
        let d2 = V4::new(1.0, 0.0, 0.0, 0.0);
        barycentric_coords(V4::new(1.0, 0.0, 0.0, 0.0), d0, d1, d2, &mut result);
        assert_eq!(result, [0.5, 0.5, 0.0]);
    }
}
