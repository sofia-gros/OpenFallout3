//! OBB 同士の移動を伴う分離軸判定の下書き：真偽のみを返す版と、
//! 最も早い接触時刻と接触点を返す版。
//!
//! 15本の分離軸（自他の面軸6本＋交軸9本）を順に試し、射影区間が現在と
//! 終端の双方で分離していれば不一致とする計算順序を再現する。

use crate::b019_obb::Vec3;

/// スイープ判定用の OBB 入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SweepBox {
    /// ワールド中心。
    pub center: Vec3,
    /// ワールド軸（3本、単位ベクトル）。
    pub axes: [Vec3; 3],
    /// ワールド拡がり。
    pub extents: [f32; 3],
    /// 移動速度。
    pub velocity: Vec3,
}

/// 軸同士の内積表 c[i][j] = a_i · b_j を作る。
fn dot_table(a: &[Vec3; 3], b: &[Vec3; 3]) -> [[f32; 3]; 3] {
    let mut c = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            c[i][j] = a[i].dot(b[j]);
        }
    }
    c
}

/// 区間分離の共通判定。開始射影が半径合計を超え、終端も超えていれば分離。
/// 開始が負側で超え、終端も負側なら分離。それ以外は分離していない。
fn separated(start: f32, end: f32, radius: f32) -> bool {
    (start > radius && end > radius) || (start < -radius && end < -radius)
}

/// 真偽版の移動分離軸判定。面軸6本、交軸9本、最後に速度と変位の外積を
/// 使う6本の追加軸を順に試し、分離軸が1本でもあれば 0、全て通れば 1。
pub fn obb_sweep_test(a: &SweepBox, b: &SweepBox, time_step: f32) -> i32 {
    let c = dot_table(&a.axes, &b.axes);
    let delta = b.center.sub(a.center);
    let motion = b.velocity.sub(a.velocity);
    let mut start_proj = [0.0f32; 3];
    let mut end_proj = [0.0f32; 3];
    // 自分の面軸3本
    for i in 0..3 {
        start_proj[i] = a.axes[i].dot(delta);
        end_proj[i] = start_proj[i] + time_step * a.axes[i].dot(motion);
        let own = a.extents[i].abs();
        let other = (b.extents[0] * c[i][0]).abs()
            + (b.extents[1] * c[i][1]).abs()
            + (b.extents[2] * c[i][2]).abs();
        if separated(start_proj[i], end_proj[i], own + other) {
            return 0;
        }
    }
    // 相手の面軸3本
    for j in 0..3 {
        let own = (a.extents[0] * c[0][j]).abs()
            + (a.extents[1] * c[1][j]).abs()
            + (a.extents[2] * c[2][j]).abs();
        let other = b.extents[j].abs();
        let start = b.axes[j].dot(delta);
        let end = start + time_step * b.axes[j].dot(motion);
        if separated(start, end, own + other) {
            return 0;
        }
    }
    // 交軸9本（開始・終端の双方で判定）
    for i in 0..3 {
        let i1 = (i + 1) % 3;
        let i2 = (i + 2) % 3;
        for j in 0..3 {
            let j1 = (j + 1) % 3;
            let j2 = (j + 2) % 3;
            let own = (a.extents[i1] * c[i2][j]).abs() + (a.extents[i2] * c[i1][j]).abs();
            let other = (b.extents[j1] * c[i][j2]).abs() + (b.extents[j2] * c[i][j1]).abs();
            let radius = own + other;
            let start = start_proj[i2] * c[i1][j] - start_proj[i1] * c[i2][j];
            if start > radius {
                let end = end_proj[i2] * c[i1][j] - end_proj[i1] * c[i2][j];
                if end > radius {
                    return 0;
                }
            } else if start < -radius {
                let end = end_proj[i2] * c[i1][j] - end_proj[i1] * c[i2][j];
                if end < -radius {
                    return 0;
                }
            }
        }
    }
    // 速度×変位の追加軸6本
    let sweep = motion.cross(delta);
    let va = [
        motion.dot(a.axes[0]),
        motion.dot(a.axes[1]),
        motion.dot(a.axes[2]),
    ];
    let vb = [
        motion.dot(b.axes[0]),
        motion.dot(b.axes[1]),
        motion.dot(b.axes[2]),
    ];
    // 自分の軸まわり3本
    for axis in 0..3 {
        let distance = a.axes[axis].dot(sweep).abs();
        let others: Vec<usize> = (0..3).filter(|&k| k != axis).collect();
        let own_radius =
            a.extents[others[0]] * va[others[1]].abs() + a.extents[others[1]] * va[others[0]].abs();
        let mut other_radius = 0.0f32;
        for j in 0..3 {
            other_radius += b.extents[j]
                * (c[others[0]][j] * va[others[1]] - c[others[1]][j] * va[others[0]]).abs();
        }
        if distance > own_radius + other_radius {
            return 0;
        }
    }
    // 相手の軸まわり3本
    for axis in 0..3 {
        let distance = b.axes[axis].dot(sweep).abs();
        let others: Vec<usize> = (0..3).filter(|&k| k != axis).collect();
        let mut own_radius = 0.0f32;
        for i in 0..3 {
            own_radius += a.extents[i]
                * (c[i][others[0]] * vb[others[1]] - c[i][others[1]] * vb[others[0]]).abs();
        }
        let other_radius =
            b.extents[others[0]] * vb[others[1]].abs() + b.extents[others[1]] * vb[others[0]].abs();
        if distance > own_radius + other_radius {
            return 0;
        }
    }
    1
}

/// 接触点のケース種別から接触点を計算する補助。
/// 種別1-3: 相手の面、4-6: 自分の面、7-15: 辺同士。
fn hit_point(
    kind: i32,
    side: i32,
    c: &[[f32; 3]; 3],
    a: &SweepBox,
    b: &SweepBox,
    diff: Vec3,
    vel: Vec3,
    hit_time: f32,
) -> Vec3 {
    let s = side as f32;
    if (1..=3).contains(&kind) {
        let i = (kind - 1) as usize;
        let mut y = [0.0f32; 3];
        for j in 0..3 {
            y[j] = if c[i][j] > 0.0 {
                -s * b.extents[j]
            } else if c[i][j] < 0.0 {
                s * b.extents[j]
            } else {
                0.0
            };
        }
        return b
            .center
            .add(b.velocity.scale(hit_time))
            .add(b.axes[0].scale(y[0]))
            .add(b.axes[1].scale(y[1]))
            .add(b.axes[2].scale(y[2]));
    }
    if (4..=6).contains(&kind) {
        let j = (kind - 4) as usize;
        let mut x = [0.0f32; 3];
        for i in 0..3 {
            x[i] = if c[i][j] > 0.0 {
                s * a.extents[i]
            } else if c[i][j] < 0.0 {
                -s * a.extents[i]
            } else {
                0.0
            };
        }
        return a
            .center
            .add(a.velocity.scale(hit_time))
            .add(a.axes[0].scale(x[0]))
            .add(a.axes[1].scale(x[1]))
            .add(a.axes[2].scale(x[2]));
    }
    // 辺同士: 種別7-15 → i=(kind-7)/3, j=(kind-7)%3
    let idx = (kind - 7) as usize;
    let i = idx / 3;
    let j = idx % 3;
    let i1 = (i + 1) % 3;
    let i2 = (i + 2) % 3;
    let j1 = (j + 1) % 3;
    let j2 = (j + 2) % 3;
    let mut x = [0.0f32; 3];
    let mut y = [0.0f32; 3];
    x[i1] = if c[i2][j] > 0.0 {
        -s * a.extents[i1]
    } else if c[i2][j] < 0.0 {
        s * a.extents[i1]
    } else {
        0.0
    };
    x[i2] = if c[i1][j] > 0.0 {
        s * a.extents[i2]
    } else if c[i1][j] < 0.0 {
        -s * a.extents[i2]
    } else {
        0.0
    };
    y[j1] = if c[i][j2] > 0.0 {
        -s * b.extents[j1]
    } else if c[i][j2] < 0.0 {
        s * b.extents[j1]
    } else {
        0.0
    };
    y[j2] = if c[i][j1] > 0.0 {
        s * b.extents[j2]
    } else if c[i][j1] < 0.0 {
        -s * b.extents[j2]
    } else {
        0.0
    };
    let denom = 1.0 - c[i][j] * c[i][j];
    if denom.abs() > 1.0e-6 {
        let dtw = diff.add(vel.scale(hit_time));
        let proj_a = a.axes[i].dot(dtw);
        let proj_b = b.axes[j].dot(dtw);
        let tmp = c[i1][j] * x[i1] + c[i2][j] * x[i2] - proj_b;
        x[i] = (proj_a + c[i][j] * tmp + c[i][j1] * y[j1] + c[i][j2] * y[j2]) / denom;
    } else {
        x[i] = 0.0;
    }
    a.center
        .add(a.velocity.scale(hit_time))
        .add(a.axes[0].scale(x[0]))
        .add(a.axes[1].scale(x[1]))
        .add(a.axes[2].scale(x[2]))
}

/// 接触時刻版。15本の分離軸を順に試し、分離すれば 0。分離軸ごとに
/// 接触候補時刻を計算し、最も遅い候補を保持する。全て通れば接触時刻と
/// 接触点を書き込んで 1。
pub fn obb_sweep_hit(
    a: &SweepBox,
    b: &SweepBox,
    time_step: f32,
    hit_time_out: &mut f32,
    hit_point_out: &mut Vec3,
) -> i32 {
    let c = dot_table(&a.axes, &b.axes);
    let diff = b.center.sub(a.center);
    let vel = b.velocity.sub(a.velocity);
    let mut d0 = [0.0f32; 3];
    let mut d1 = [0.0f32; 3];
    for i in 0..3 {
        d0[i] = a.axes[i].dot(diff);
        d1[i] = d0[i] + time_step * vel.dot(a.axes[i]);
    }
    let mut earliest = 0.0f32;
    let mut kind: i32 = 0;
    let mut side: i32 = 0;
    // 1軸分の共通処理
    macro_rules! check_axis {
        ($now:expr, $end:expr, $radius:expr, $k:expr) => {
            let now: f32 = $now;
            let end: f32 = $end;
            let radius: f32 = $radius;
            if now > radius {
                if end > radius {
                    return 0;
                }
                let hit = time_step * (radius - now) / (end - now);
                if hit > earliest {
                    earliest = hit;
                    kind = $k;
                    side = 1;
                }
            } else if now < -radius {
                if end < -radius {
                    return 0;
                }
                let hit = time_step * (-radius - now) / (end - now);
                if hit > earliest {
                    earliest = hit;
                    kind = $k;
                    side = -1;
                }
            }
        };
    }
    // 自分の面軸（種別1-3）
    for i in 0..3 {
        let radius_a = a.extents[i].abs();
        let radius_b = (b.extents[0] * c[i][0]).abs()
            + (b.extents[1] * c[i][1]).abs()
            + (b.extents[2] * c[i][2]).abs();
        check_axis!(d0[i], d1[i], radius_a + radius_b, (i + 1) as i32);
    }
    // 相手の面軸（種別4-6）
    for j in 0..3 {
        let radius_a = (a.extents[0] * c[0][j]).abs()
            + (a.extents[1] * c[1][j]).abs()
            + (a.extents[2] * c[2][j]).abs();
        let radius_b = b.extents[j].abs();
        let now = b.axes[j].dot(diff);
        let end = now + time_step * b.axes[j].dot(vel);
        check_axis!(now, end, radius_a + radius_b, (j + 4) as i32);
    }
    // 交軸（種別7-15）
    for i in 0..3 {
        let i1 = (i + 1) % 3;
        let i2 = (i + 2) % 3;
        for j in 0..3 {
            let j1 = (j + 1) % 3;
            let j2 = (j + 2) % 3;
            let radius_a = (a.extents[i1] * c[i2][j]).abs() + (a.extents[i2] * c[i1][j]).abs();
            let radius_b = (b.extents[j1] * c[i][j2]).abs() + (b.extents[j2] * c[i][j1]).abs();
            let now = d0[i2] * c[i1][j] - d0[i1] * c[i2][j];
            let end = d1[i2] * c[i1][j] - d1[i1] * c[i2][j];
            check_axis!(now, end, radius_a + radius_b, (7 + i * 3 + j) as i32);
        }
    }
    *hit_time_out = earliest;
    // 種別が立っていない（既に重なっている）場合は接触点を書き換えない
    if kind != 0 {
        *hit_point_out = hit_point(kind, side, &c, a, b, diff, vel, earliest);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b019_obb::Vec3;

    fn unit_box(center: Vec3, velocity: Vec3) -> SweepBox {
        SweepBox {
            center,
            axes: [
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
            extents: [1.0, 1.0, 1.0],
            velocity,
        }
    }

    #[test]
    fn separated_stays_zero() {
        let a = unit_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        let b = unit_box(Vec3::new(10.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(obb_sweep_test(&a, &b, 1.0), 0);
        let mut ht = 0.0;
        let mut hp = Vec3::default();
        assert_eq!(obb_sweep_hit(&a, &b, 1.0, &mut ht, &mut hp), 0);
    }

    #[test]
    fn overlapping_is_one() {
        let a = unit_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        let b = unit_box(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(obb_sweep_test(&a, &b, 1.0), 1);
        let mut ht = 0.0;
        let mut hp = Vec3::default();
        assert_eq!(obb_sweep_hit(&a, &b, 1.0, &mut ht, &mut hp), 1);
        assert_eq!(ht, 0.0);
    }

    #[test]
    fn approaching_hit_time() {
        // 中心間距離5、半径合計2、相対速度 -4/ステップ → 接触は (2-5)/(-9-(-5))... 
        // now=5, end=5+1*(-4)=1, hit = 1*(2-5)/(1-5) = 0.75
        let a = unit_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        let b = unit_box(Vec3::new(5.0, 0.0, 0.0), Vec3::new(-4.0, 0.0, 0.0));
        let mut ht = 0.0;
        let mut hp = Vec3::default();
        assert_eq!(obb_sweep_hit(&a, &b, 1.0, &mut ht, &mut hp), 1);
        assert_eq!(ht, 0.75);
        // 種別1（自分の面軸x）: 接触点は相手中心 + 0.75*速度 + x軸 -1
        // （内積が 0 の軸は寄与 0）
        assert_eq!(hp, Vec3::new(1.0, 0.0, 0.0));
    }
}
