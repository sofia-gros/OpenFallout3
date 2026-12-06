//! B110 幾何ユーティリティ群その3（円弧・角度・小型式）。
//! 正典トレースの計算順序をそのまま写した下書き。検証は後段フェーズ。

use crate::b110_geom::{Pt2, Pt3};

/// 球と円弧の重なり判定に使う球。
#[derive(Clone, Copy, Debug)]
pub struct SphereArc {
    pub pos: Pt3,
    pub r: f32,
}

/// 台帳 G013:328 — 2球が円弧上で重なるか。円弧内包判定はシーム
/// （角度包含チェック G013:57 の結果を渡す）。
pub fn sphere_arc_overlap(
    a: SphereArc,
    b: SphereArc,
    arc_contains: &dyn Fn(Pt2) -> bool,
) -> bool {
    if a.r == 0.0f32 {
        return true;
    }
    if b.r == 0.0f32 {
        return true;
    }
    let d = Pt3::new(b.pos.x - a.pos.x, b.pos.y - a.pos.y, b.pos.z - a.pos.z);
    let d2 = d.x * d.x + d.y * d.y + d.z * d.z;
    let sum_xy = d.x * d.x + d.y * d.y;
    if sum_xy == 0.0f32 {
        return false;
    }
    let s = a.r + b.r;
    if s * s < sum_xy {
        return true;
    }
    if d2 > s * s {
        return true;
    }
    let dd = a.r - b.r;
    if dd * dd > sum_xy {
        return true;
    }
    if dd * dd > d2 {
        return true;
    }
    let a2 = a.r * a.r;
    let rs = sum_xy.sqrt();
    let irs = 1.0f32 / rs;
    let ia = 1.0f32 / a.r;
    let b2 = b.r * b.r;
    let x = (a2 - b2 + sum_xy) * 0.5 * irs;
    let h = (a2 - x * x).sqrt();
    let p1 = Pt2::new((d.x * x + d.y * h) * ia * irs, (d.y * x - d.x * h) * ia * irs);
    let p2 = Pt2::new((d.x * x - d.y * h) * ia * irs, (d.y * x + d.x * h) * ia * irs);
    if arc_contains(p1) {
        return false;
    }
    !arc_contains(p2)
}

/// 台帳 G013:55 — 象限順序による点比較。象限番号と y 座標で決まる。
pub fn quadrant_compare(own_quadrant: i32, other_quadrant: i32, y: f32, other_y: f32) -> bool {
    if own_quadrant < other_quadrant {
        return true;
    }
    if own_quadrant > other_quadrant {
        return false;
    }
    if own_quadrant == 0 || own_quadrant == 3 {
        return y <= other_y;
    }
    y >= other_y
}

/// (cos, sin) ペアの象限番号。+x軸から反時計回りを 0,1,2,3 とするモデル。
pub fn quadrant_of(c: f32, s: f32) -> i32 {
    match (c >= 0.0, s >= 0.0) {
        (true, true) => 0,
        (false, true) => 1,
        (false, false) => 2,
        (true, false) => 3,
    }
}

/// 台帳 G013:57 — 円弧が角度を含むか。角度は (cos, sin) を作れるラジアン値で受ける。
pub fn arc_contains_angle(dir_reversed: bool, start: f32, end: f32, angle: f32) -> bool {
    let from = if !dir_reversed { start } else { end };
    let to = if !dir_reversed { end } else { start };
    let span = Pt2::new((to - from).cos(), (to - from).sin());
    let offset = Pt2::new((angle - from).cos(), (angle - from).sin());
    quadrant_compare(
        quadrant_of(offset.x, offset.y),
        quadrant_of(span.x, span.y),
        offset.y,
        span.y,
    )
}

/// 台帳 G013:58 — 角度のスケール変換。full_turn は未特定定数のシーム引数。
pub fn angle_scale(angle: f32, wrapped: bool, scale: f32, full_turn: f32) -> f32 {
    if !wrapped {
        if angle < 0.0f32 {
            return (angle + full_turn) * scale;
        }
        return angle * scale;
    }
    if angle < 0.0f32 {
        return -angle * scale;
    }
    (full_turn - angle) * scale
}

/// 台帳 G013:205 — スケール済みカウントの丸め。base は全域定数のシーム引数。
pub fn scaled_count_round(base: f32, scale: f32, floor_mode: bool, round_quarter: bool) -> u32 {
    let p = base * scale;
    let mut result: u32 = if round_quarter {
        let f = p.floor();
        let d = p - f;
        if d < 0.25f32 {
            f as u32
        } else {
            p.ceil() as u32
        }
    } else if floor_mode {
        p.floor() as u32
    } else {
        p.ceil() as u32
    };
    if result > 15 {
        result = 15;
    }
    result
}

/// 台帳 G013:128 — 座標合計からバケット番号（最大19）。
pub fn bucket_index(x: f32, y: f32, base: f32) -> u32 {
    let total = x + y;
    if total >= base {
        return 19;
    }
    (total * 19.0 / base) as u32
}

/// 台帳 G013:26 — サイズ式その1。u32 のラップ演算で trace の順序通り。
pub fn size_formula_a(field30: u32, field20: u32) -> u32 {
    let mut eax = field30;
    let ecx = field20;
    eax = ecx.wrapping_add(eax.wrapping_mul(2));
    eax = eax.wrapping_add(eax.wrapping_mul(2));
    eax = eax.wrapping_add(eax).wrapping_add(0x1c);
    eax
}

/// 台帳 G013:262 — サイズ式その2。
pub fn size_formula_b(a: u32, b: u32, c: u32) -> u32 {
    (a.wrapping_add(b).wrapping_add(c)).wrapping_mul(4).wrapping_add(0xc)
}

/// 台帳 G013:259 — 任意要素つきサイズ。要素サイズはシーム。
pub fn size_with_optional(has_extra: bool, extra_size: u32) -> u32 {
    let mut size = 0x1cu32;
    if has_extra {
        size = size.wrapping_add(extra_size);
    }
    size + 4
}

/// 台帳 G013:331 — 値の無効判定。
pub fn value_is_invalid(first: u16, second: u16, kind: u32) -> bool {
    if first == 0xffff {
        return true;
    }
    if second == 0xffff && kind != 1 && kind != 3 && kind != 4 {
        return true;
    }
    false
}

/// 台帳 G013:333 — 3フィールド一致比較（一致で1）。
pub fn record_equal_3(a: &[i32; 3], b: &[i32; 3]) -> i32 {
    if a[0] == b[0] && a[1] == b[1] && a[2] == b[2] {
        return 1;
    }
    0
}

/// 台帳 G013:64 — ポインタ先フィールド（+8 の先の先頭 int）が 4 か。
pub fn pointed_field_is_4(value: i32) -> bool {
    value == 4
}

/// 台帳 G013:208 — 同上が 3 か。
pub fn pointed_field_is_3(value: i32) -> bool {
    value == 3
}

/// 台帳 G013:272 — 型バイト判定。+4 バイトが 0x43 なら true、それ以外はシーム。
pub fn type_byte_is_43(byte4: u8, fallback: &dyn Fn() -> bool) -> bool {
    if byte4 == 0x43 {
        return true;
    }
    fallback()
}

/// 台帳 G013:292 — フィールド等値比較（bool を int で返す元の形を bool 化）。
pub fn field_equals(stored: i32, arg_field: i32) -> bool {
    arg_field == stored
}


/// 台帳 G013:320 — 線分同士の交点、交わらない場合は近い端点を返す。
pub fn segment_segment_closest_endpoint(a: Pt3, b: Pt3, c: Pt3, d: Pt3) -> Pt3 {
    if a.x == b.x && a.y == b.y && a.z == b.z {
        return a;
    }
    let first = (c.x - b.x) * (d.y - b.y) - (c.y - b.y) * (d.x - b.x);
    let second = (d.y - a.y) * (c.x - a.x) - (c.y - a.y) * (d.x - a.x);
    let ratio = second / (second - first);
    let point = Pt3::new(
        a.x + (b.x - a.x) * ratio,
        a.y + (b.y - a.y) * ratio,
        a.z + (b.z - a.z) * ratio,
    );
    if first * second > 0.0f32 {
        let da = Pt3::new(point.x - a.x, point.y - a.y, point.z - a.z);
        let db = Pt3::new(point.x - b.x, point.y - b.y, point.z - b.z);
        let dist_a = da.x * da.x + da.y * da.y + da.z * da.z;
        let dist_b = db.x * db.x + db.y * db.y + db.z * db.z;
        if dist_a < dist_b {
            return a;
        }
        return b;
    }
    point
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn angle_scale_cases() {
        assert!(close(angle_scale(-1.0, false, 2.0, 6.0), 10.0));
        assert!(close(angle_scale(1.0, false, 2.0, 6.0), 2.0));
        assert!(close(angle_scale(-1.0, true, 2.0, 6.0), 2.0));
        assert!(close(angle_scale(1.0, true, 2.0, 6.0), 10.0));
    }

    #[test]
    fn closest_endpoint_cases() {
        // 交わる線分: 交点 (2,0,0)
        let p = segment_segment_closest_endpoint(
            Pt3::new(0.0, 0.0, 0.0),
            Pt3::new(4.0, 0.0, 0.0),
            Pt3::new(2.0, -2.0, 0.0),
            Pt3::new(2.0, 2.0, 0.0),
        );
        assert!(close(p.x, 2.0) && close(p.y, 0.0));
        // 退化線分は a を返す
        let q = segment_segment_closest_endpoint(
            Pt3::new(1.0, 1.0, 1.0),
            Pt3::new(1.0, 1.0, 1.0),
            Pt3::new(2.0, -2.0, 0.0),
            Pt3::new(2.0, 2.0, 0.0),
        );
        assert_eq!(q, Pt3::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn invalid_and_equal() {
        assert!(value_is_invalid(0xffff, 0, 0));
        assert!(value_is_invalid(1, 0xffff, 2));
        assert!(!value_is_invalid(1, 0xffff, 1));
        assert!(!value_is_invalid(1, 2, 2));
        assert_eq!(record_equal_3(&[1, 2, 3], &[1, 2, 3]), 1);
        assert_eq!(record_equal_3(&[1, 2, 3], &[1, 2, 4]), 0);
    }


    #[test]
    fn size_formulas() {
        assert_eq!(size_formula_a(3, 5), 94);
        assert_eq!(size_formula_b(1, 2, 3), 36);
        assert_eq!(size_with_optional(false, 10), 0x20);
        assert_eq!(size_with_optional(true, 10), 0x20 + 10);
    }
    #[test]
    fn scaled_round_cases() {
        assert_eq!(scaled_count_round(10.0, 1.55, false, true), 15);
        assert_eq!(scaled_count_round(10.0, 1.55, true, false), 15);
        assert_eq!(scaled_count_round(10.0, 0.5, false, true), 5);
        assert_eq!(scaled_count_round(10.0, 0.24, false, false), 3);
    }
    #[test]
    fn bucket_cases() {
        assert_eq!(bucket_index(1.0, 2.0, 10.0), 5);
        assert_eq!(bucket_index(6.0, 5.0, 10.0), 19);
    }
}
