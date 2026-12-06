//! B062 カプセル境界体積その2：線分同士の最短距離の二乗。
use crate::b062_capsule_a::Segment;
use crate::vec4::Vec4;

fn dot3(a: Vec4, b: Vec4) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

/// 線分同士の最短距離の二乗を返し、最近点パラメータ s,t を書き込む。
/// 場合分けの順序と各分岐の計算式は台帳トレースの順序どおりに辿る。
pub fn segment_segment_distance_squared(a: &Segment, b: &Segment, s_out: &mut f32, t_out: &mut f32) -> f32 {
    let delta = a.p.sub(b.p);
    let aa = dot3(a.d, a.d);
    let ab = -dot3(b.d, a.d);
    let bb = dot3(b.d, b.d);
    let ad = dot3(a.d, delta);
    let bd = -dot3(b.d, delta);
    let dd = dot3(delta, delta);
    let det = (aa * bb - ab * ab).abs();
    let cross = a.d.cross3(b.d);
    let mut s: f32;
    let mut t: f32;
    let mag = |v: f32| v.abs();
    if dot3(cross, cross) > 0.000001 {
        s = ab * bd - bb * ad;
        t = ab * ad - aa * bd;
        if s >= 0.0 {
            if s <= det {
                if t >= 0.0 {
                    if t <= det {
                        let inv = 1.0 / det;
                        s *= inv;
                        t *= inv;
                        *s_out = s;
                        *t_out = t;
                        return mag(s * (aa * s + ab * t + 2.0 * ad) + t * (ab * s + bb * t + 2.0 * bd) + dd);
                    }
                    t = 1.0;
                    let edge = ab + ad;
                    if edge >= 0.0 {
                        s = 0.0;
                        *s_out = s;
                        *t_out = t;
                        return mag(bb + 2.0 * bd + dd);
                    }
                    if -edge >= aa {
                        s = 1.0;
                        *s_out = s;
                        *t_out = t;
                        return mag(aa + bb + dd + 2.0 * (bd + edge));
                    }
                    s = -edge / aa;
                    *s_out = s;
                    *t_out = t;
                    return mag(edge * s + bb + 2.0 * bd + dd);
                }
                t = 0.0;
                if ad >= 0.0 {
                    s = 0.0;
                    *s_out = s;
                    *t_out = t;
                    return mag(dd);
                }
                if -ad >= aa {
                    s = 1.0;
                    *s_out = s;
                    *t_out = t;
                    return mag(aa + 2.0 * ad + dd);
                }
                s = -ad / aa;
                *s_out = s;
                *t_out = t;
                return mag(ad * s + dd);
            }
            if t >= 0.0 {
                if t <= det {
                    s = 1.0;
                    let edge = ab + bd;
                    if edge >= 0.0 {
                        t = 0.0;
                        *s_out = s;
                        *t_out = t;
                        return mag(aa + 2.0 * ad + dd);
                    }
                    if -edge >= bb {
                        t = 1.0;
                        *s_out = s;
                        *t_out = t;
                        return mag(aa + bb + dd + 2.0 * (ad + edge));
                    }
                    t = -edge / bb;
                    *s_out = s;
                    *t_out = t;
                    return mag(edge * t + aa + 2.0 * ad + dd);
                }
                let mut edge = ab + ad;
                if -edge <= aa {
                    t = 1.0;
                    if edge >= 0.0 {
                        s = 0.0;
                        *s_out = s;
                        *t_out = t;
                        return mag(bb + 2.0 * bd + dd);
                    }
                    s = -edge / aa;
                    *s_out = s;
                    *t_out = t;
                    return mag(edge * s + bb + 2.0 * bd + dd);
                }
                s = 1.0;
                edge = ab + bd;
                if -edge >= bb {
                    t = 1.0;
                    *s_out = s;
                    *t_out = t;
                    return mag(aa + bb + dd + 2.0 * (ad + edge));
                }
                if edge > 0.0 {
                    t = 0.0;
                    *s_out = s;
                    *t_out = t;
                    return mag(aa + 2.0 * ad + dd);
                }
                t = -edge / bb;
                *s_out = s;
                *t_out = t;
                return mag(edge * t + aa + 2.0 * ad + dd);
            }
            if -ad < aa {
                t = 0.0;
                if ad >= 0.0 {
                    s = 0.0;
                    *s_out = s;
                    *t_out = t;
                    return mag(dd);
                }
                s = -ad / aa;
                *s_out = s;
                *t_out = t;
                return mag(ad * s + dd);
            }
            s = 1.0;
            let edge = ab + bd;
            if edge >= 0.0 {
                t = 0.0;
                *s_out = s;
                *t_out = t;
                return mag(aa + 2.0 * ad + dd);
            }
            if -edge >= bb {
                t = 1.0;
                *s_out = s;
                *t_out = t;
                return mag(aa + bb + dd + 2.0 * (ad + edge));
            }
            t = -edge / bb;
            *s_out = s;
            *t_out = t;
            return mag(edge * t + aa + 2.0 * ad + dd);
        }
        // s < 0 の領域
        if t >= 0.0 {
            if t <= det {
                s = 0.0;
                if bd >= 0.0 {
                    t = 0.0;
                    *s_out = s;
                    *t_out = t;
                    return mag(dd);
                }
                if -bd >= bb {
                    t = 1.0;
                    *s_out = s;
                    *t_out = t;
                    return mag(bb + 2.0 * bd + dd);
                }
                t = -bd / bb;
                *s_out = s;
                *t_out = t;
                return mag(bd * t + dd);
            }
            let mut edge = ab + ad;
            if edge < 0.0 {
                t = 1.0;
                if -edge >= aa {
                    s = 1.0;
                    *s_out = s;
                    *t_out = t;
                    return mag(aa + bb + dd + 2.0 * (bd + edge));
                }
                s = -edge / aa;
                *s_out = s;
                *t_out = t;
                return mag(edge * s + bb + 2.0 * bd + dd);
            }
            s = 0.0;
            edge = bb + bd;
            if edge <= 0.0 {
                t = 1.0;
                *s_out = s;
                *t_out = t;
                return mag(bb + 2.0 * bd + dd);
            }
            if bd >= 0.0 {
                t = 0.0;
                *s_out = s;
                *t_out = t;
                return mag(dd);
            }
            t = -bd / bb;
            *s_out = s;
            *t_out = t;
            return mag(bd * t + dd);
        }
        if ad < 0.0 {
            t = 0.0;
            if -ad >= aa {
                s = 1.0;
                *s_out = s;
                *t_out = t;
                return mag(aa + 2.0 * ad + dd);
            }
            s = -ad / aa;
            *s_out = s;
            *t_out = t;
            return mag(ad * s + dd);
        }
        s = 0.0;
        if bd >= 0.0 {
            t = 0.0;
            *s_out = s;
            *t_out = t;
            return mag(dd);
        }
        if -bd >= bb {
            t = 1.0;
            *s_out = s;
            *t_out = t;
            return mag(bb + 2.0 * bd + dd);
        }
        t = -bd / bb;
        *s_out = s;
        *t_out = t;
        mag(bd * t + dd)
    } else {
        // 平行な場合
        if ab > 0.0 {
            if ad >= 0.0 {
                s = 0.0;
                t = 0.0;
                *s_out = s;
                *t_out = t;
                return mag(dd);
            }
            if -ad <= aa {
                s = -ad / aa;
                t = 0.0;
                *s_out = s;
                *t_out = t;
                return mag(ad * s + dd);
            }
            s = 1.0;
            let edge = aa + ad;
            if -edge >= ab {
                t = 1.0;
                *s_out = s;
                *t_out = t;
                return mag(aa + bb + dd + 2.0 * (ab + ad + bd));
            }
            t = -edge / ab;
            *s_out = s;
            *t_out = t;
            return mag(aa + 2.0 * ad + dd + t * (bb * t + 2.0 * (ab + bd)));
        }
        if -ad >= aa {
            s = 1.0;
            t = 0.0;
            *s_out = s;
            *t_out = t;
            return mag(aa + 2.0 * ad + dd);
        }
        if ad <= 0.0 {
            s = -ad / aa;
            t = 0.0;
            *s_out = s;
            *t_out = t;
            return mag(ad * s + dd);
        }
        s = 0.0;
        if ad >= -ab {
            t = 1.0;
            *s_out = s;
            *t_out = t;
            return mag(bb + 2.0 * bd + dd);
        }
        t = -ad / ab;
        *s_out = s;
        *t_out = t;
        mag(dd + t * (2.0 * bd + bb * t))
    }
}

/// 点と線分の最短距離の二乗（最近点パラメータを書き込む）。
pub fn point_segment_distance_squared(point: Vec4, seg: &Segment, s_out: &mut f32) -> f32 {
    let d = seg.d;
    let denom = dot3(d, d);
    let rel = point.sub(seg.p);
    let mut t = if denom != 0.0 { dot3(d, rel) / denom } else { 0.0 };
    t = t.clamp(0.0, 1.0);
    *s_out = t;
    let closest = seg.p.add(d.mul(t));
    closest.sub(point).length_squared3()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seg(px: f32, py: f32, pz: f32, dx: f32, dy: f32, dz: f32) -> Segment {
        Segment { p: Vec4::new(px, py, pz, 0.0), d: Vec4::new(dx, dy, dz, 0.0) }
    }
    #[test]
    fn crossing_segments_zero() {
        // 交差する2線分：距離0、s=t=0.5。
        let a = seg(0.0, 0.0, 0.0, 2.0, 0.0, 0.0);
        let b = seg(1.0, -1.0, 0.0, 0.0, 2.0, 0.0);
        let (mut s, mut t) = (0.0, 0.0);
        let d = segment_segment_distance_squared(&a, &b, &mut s, &mut t);
        assert!(d.abs() < 1e-5, "d={d}");
        assert!((s - 0.5).abs() < 1e-5);
        assert!((t - 0.5).abs() < 1e-5);
    }
    #[test]
    fn parallel_segments() {
        // 平行線分：y方向に3離れているので二乗距離9。
        let a = seg(0.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        let b = seg(0.0, 3.0, 0.0, 1.0, 0.0, 0.0);
        let (mut s, mut t) = (0.0, 0.0);
        let d = segment_segment_distance_squared(&a, &b, &mut s, &mut t);
        assert!((d - 9.0).abs() < 1e-4, "d={d}");
    }
    #[test]
    fn point_to_segment() {
        let sg = seg(0.0, 0.0, 0.0, 2.0, 0.0, 0.0);
        let mut s = 0.0;
        let d = point_segment_distance_squared(Vec4::new(1.0, 4.0, 0.0, 0.0), &sg, &mut s);
        assert_eq!(d, 16.0);
        assert_eq!(s, 0.5);
    }
}
