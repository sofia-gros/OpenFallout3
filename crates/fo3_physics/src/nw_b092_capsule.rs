//! B092 ドラフト (カプセル同士の衝突判定)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。
//! 線分同士の最接近 (原典アドレス 0096f780) と垂直方向の計算はシーム。

use crate::nw_b092_types::*;

/// 線分同士の最接近結果 (シームの戻り値)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SegmentClosest {
    pub distance_squared: f32,
    pub closest_point_a: V4,
    pub closest_a_minus_closest_b: V4,
}

/// VA 0096e0d0 の接触出力。
#[derive(Clone, Copy, Debug, Default)]
pub struct CapsuleContact {
    pub separating_normal: V4,
    pub position: V4,
    pub distance: f32,
}

/// VA 0096e0d0: 2 カプセル (線分 + 半径) の衝突判定。軸方向 dA / dB を
/// 作り線分最接近シームを呼ぶ。参照距離 (半径和 + 許容) の二乗を超え
/// れば 1 を返す。最接近点が使えない場合は分離方向をそのまま、使える
/// 場合は軸同士の外積を代替法線として向きを合わせ、どちらも駄目なら
/// 垂直方向シームで法線を作る。最後に法線を正規化し (normalize ラベル)、
/// 位置 = closestPointA + normal * (capsBRadius - dist)、
/// 距離 = dist - 半径和 として 0 を返す。
pub fn capsule_capsule_collide(
    caps_a: [V4; 2],
    caps_a_radius: f32,
    caps_b: [V4; 2],
    caps_b_radius: f32,
    collision_tolerance: f32,
    segment_closest: impl Fn(V4, V4, V4, V4) -> (SegmentClosest, bool),
    calc_perp: impl Fn(V4, &mut V4),
    contact: &mut CapsuleContact,
) -> i32 {
    let da = V4::sub4(caps_a[1], caps_a[0]);
    let db = V4::sub4(caps_b[1], caps_b[0]);
    let (result, points_not_used) = segment_closest(caps_a[0], da, caps_b[0], db);
    let radius_sum = caps_a_radius + caps_b_radius;
    let ref_dist = radius_sum + collision_tolerance;
    if result.distance_squared > ref_dist * ref_dist {
        return 1;
    }
    let dist = result.distance_squared.sqrt();
    let mut normalized = false;
    if points_not_used {
        if result.distance_squared > 0.0 {
            contact.separating_normal = result.closest_a_minus_closest_b;
            normalized = true;
        }
    } else {
        let mut alt_normal = V4::cross(da, db);
        let alt_len2 = alt_normal.length_squared3();
        if alt_len2 > 1.19209290e-07 {
            if alt_normal.dot3(result.closest_a_minus_closest_b) < 0.0 {
                alt_normal = V4::new(-alt_normal.x, -alt_normal.y, -alt_normal.z, -alt_normal.w);
            }
            contact.separating_normal = alt_normal;
            normalized = true;
        }
    }
    if !normalized {
        calc_perp(da, &mut contact.separating_normal);
        contact.separating_normal = contact.separating_normal.normalize3();
    } else {
        contact.separating_normal = contact.separating_normal.normalize3();
    }
    let shift = caps_b_radius - dist;
    contact.position = V4::add_mul_of(result.closest_point_a, contact.separating_normal, shift);
    contact.distance = dist - radius_sum;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_capsules_return_one() {
        let mut contact = CapsuleContact::default();
        let r = capsule_capsule_collide(
            [V4::new(0.0, 0.0, 0.0, 0.0), V4::new(0.0, 1.0, 0.0, 0.0)],
            0.5,
            [V4::new(10.0, 0.0, 0.0, 0.0), V4::new(10.0, 1.0, 0.0, 0.0)],
            0.5,
            0.0,
            |_a, _da, _b, _db| {
                (
                    SegmentClosest {
                        distance_squared: 100.0,
                        ..Default::default()
                    },
                    false,
                )
            },
            |_d, _n| {},
            &mut contact,
        );
        assert_eq!(r, 1);
    }

    #[test]
    fn near_capsules_contact_values() {
        let mut contact = CapsuleContact::default();
        let r = capsule_capsule_collide(
            [V4::new(0.0, 0.0, 0.0, 0.0), V4::new(0.0, 1.0, 0.0, 0.0)],
            0.5,
            [V4::new(0.75, 0.0, 0.0, 0.0), V4::new(0.75, 1.0, 0.0, 0.0)],
            0.5,
            0.0,
            |_a, _da, _b, _db| {
                (
                    SegmentClosest {
                        distance_squared: 0.5625,
                        closest_point_a: V4::new(0.0, 0.0, 0.0, 0.0),
                        closest_a_minus_closest_b: V4::new(-0.75, 0.0, 0.0, 0.0),
                    },
                    true,
                )
            },
            |_d, _n| {},
            &mut contact,
        );
        assert_eq!(r, 0);
        // 法線は (-0.75,0,0,0) を正規化して (-1,0,0,0)。
        assert_eq!(contact.separating_normal, V4::new(-1.0, 0.0, 0.0, 0.0));
        // shift = 0.5 - 0.75 = -0.25, position = (0,0,0,0) + n * -0.25。
        assert_eq!(contact.position, V4::new(0.25, 0.0, 0.0, 0.0));
        // distance = 0.75 - 1.0 = -0.25。
        assert_eq!(contact.distance, -0.25);
    }
}
