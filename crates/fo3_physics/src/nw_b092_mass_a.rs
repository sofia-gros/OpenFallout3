//! B092 ドラフト (質量特性の基礎計算系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_types::*;

/// 3x3 行列 (列優先の 3 列)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mat3 {
    pub cols: [V4; 3],
}

impl Mat3 {
    pub fn zero() -> Self {
        Self {
            cols: [V4::default(); 3],
        }
    }
    pub fn identity() -> Self {
        Self {
            cols: [
                V4::new(1.0, 0.0, 0.0, 0.0),
                V4::new(0.0, 1.0, 0.0, 0.0),
                V4::new(0.0, 0.0, 1.0, 0.0),
            ],
        }
    }
    /// 要素 (r, c)。
    pub fn get(&self, r: usize, c: usize) -> f32 {
        match r {
            0 => self.cols[c].x,
            1 => self.cols[c].y,
            _ => self.cols[c].z,
        }
    }
    pub fn set(&mut self, r: usize, c: usize, v: f32) {
        match r {
            0 => self.cols[c].x = v,
            1 => self.cols[c].y = v,
            _ => self.cols[c].z = v,
        }
    }
    /// 行列積 self * o。
    pub fn mul(&self, o: &Mat3) -> Mat3 {
        let rot = Rot3::from_cols(self.cols[0], self.cols[1], self.cols[2]);
        Mat3 {
            cols: [
                rot.rotate_dir(o.cols[0]),
                rot.rotate_dir(o.cols[1]),
                rot.rotate_dir(o.cols[2]),
            ],
        }
    }
    pub fn add(&self, o: &Mat3) -> Mat3 {
        Mat3 {
            cols: [
                V4::add4(self.cols[0], o.cols[0]),
                V4::add4(self.cols[1], o.cols[1]),
                V4::add4(self.cols[2], o.cols[2]),
            ],
        }
    }
}

/// 質量特性 (体積・質量・重心・慣性テンソル)。
#[derive(Clone, Copy, Debug, Default)]
pub struct MassProperties {
    pub volume: f32,
    pub mass: f32,
    pub center_of_mass: V4,
    pub inertia: Mat3,
}

/// VA 00970ed0: 球状境界の AABB。半径 + 許容を全成分へ広げ、
/// 最小 = 位置 - r、最大 = 位置 + r (w 成分も同じ扱いの原典形)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Aabb {
    pub minimum: V4,
    pub maximum: V4,
}

pub fn sphere_aabb(position: V4, radius: f32, tolerance: f32, out: &mut Aabb) {
    let r = radius + tolerance;
    out.minimum = V4::new(position.x - r, position.y - r, position.z - r, position.w - r);
    out.maximum = V4::new(position.x + r, position.y + r, position.z + r, position.w + r);
}

/// VA 00971020 のレイ出力。
#[derive(Clone, Copy, Debug, Default)]
pub struct SphereRayOutput {
    pub hit_fraction: f32,
    pub normal: V4,
    pub key_set_to_invalid: bool,
}

/// VA 00971020: 原点中心・半径 radius の球へのレイキャスト。
/// B = dir . from が 0 以上なら false。B*B > A * radius2 * 100 なら
/// 中点寄せ分岐 (A < radius2 なら false)、そうでなければ offset=0。
/// 判別式 det <= 0、t が [0, A * hitFraction) の範囲外なら false。
/// 成功時は hitFraction = t / A、法線 = 補間点 / radius、キーを無効化。
pub fn sphere_ray_cast(radius: f32, from: V4, to: V4, out: &mut SphereRayOutput) -> bool {
    let radius2 = radius * radius;
    let dir = V4::sub4(to, from);
    let b = dir.dot3(from);
    if b >= 0.0 {
        return false;
    }
    let a = dir.length_squared3();
    let offset: f32;
    let mid_point: V4;
    if b * b > a * radius2 * 100.0 {
        if a < radius2 {
            return false;
        }
        offset = -b;
        mid_point = V4::interpolate4(from, to, offset / a);
    } else {
        offset = 0.0;
        mid_point = from;
    }
    let c = mid_point.length_squared3() - radius2;
    let det = b * b - a * c;
    if det <= 0.0 {
        return false;
    }
    let sq_det = det.sqrt();
    let t2 = -b - sq_det;
    let t = t2 + offset;
    if t >= a * out.hit_fraction {
        return false;
    }
    if t < 0.0 {
        return false;
    }
    let t = t / a;
    out.hit_fraction = t;
    out.normal = V4::interpolate4(from, to, t).mul4(1.0 / radius);
    out.key_set_to_invalid = true;
    true
}

/// VA 00971350: 計測レコードの全 18 フィールドを 0 にする構築。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MetricsRecord {
    pub fields: [f32; 18],
}

pub fn metrics_record_new() -> MetricsRecord {
    MetricsRecord { fields: [0.0; 18] }
}

/// VA 009715a0 のコピー先サブレコード。
#[derive(Clone, Copy, Debug, Default)]
pub struct StepSubRecord {
    pub dt: f32,
    pub t: [f32; 4],
    pub m: [f32; 12],
}

/// VA 009715a0: dt と 4+12 要素をコピーし、dt / scale を引数に
/// スケール適用シームを呼ぶ。
pub fn step_record_populate(
    scale: f32,
    dt: f32,
    t_in: &[f32; 4],
    m_in: &[f32; 12],
    dst: &mut StepSubRecord,
    mut apply_scale: impl FnMut(f32),
) {
    let q = dt / scale;
    dst.dt = dt;
    dst.t = *t_in;
    dst.m = *m_in;
    apply_scale(q);
}

/// VA 009717b0: スカラフィールドへ scale を掛け、サブオブジェクトへも
/// スケール適用シームを呼ぶ。
pub fn scaled_record_apply(
    unk04: &mut f32,
    scale: f32,
    mut apply_sub: impl FnMut(f32),
) {
    *unk04 *= scale;
    apply_sub(scale);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_aabb_values() {
        let mut out = Aabb::default();
        sphere_aabb(V4::new(10.0, 20.0, 30.0, 40.0), 2.0, 0.5, &mut out);
        assert_eq!(out.minimum, V4::new(7.5, 17.5, 27.5, 37.5));
        assert_eq!(out.maximum, V4::new(12.5, 22.5, 32.5, 42.5));
    }

    #[test]
    fn sphere_ray_hit_and_miss() {
        // from=(0,0,-5) から原点方向: dir=(0,0,10), B=-50, A=100,
        // C=25-1=24, det=2500-2400=100, t=(50-10)/100=0.4。
        let mut out = SphereRayOutput {
            hit_fraction: 1.0,
            ..Default::default()
        };
        let hit = sphere_ray_cast(
            1.0,
            V4::new(0.0, 0.0, -5.0, 0.0),
            V4::new(0.0, 0.0, 5.0, 0.0),
            &mut out,
        );
        assert!(hit);
        assert_eq!(out.hit_fraction, 0.4);
        assert_eq!(out.normal, V4::new(0.0, 0.0, -1.0, 0.0));
        assert!(out.key_set_to_invalid);
        // 逆向きは B >= 0 で false。
        let mut out2 = SphereRayOutput {
            hit_fraction: 1.0,
            ..Default::default()
        };
        assert!(!sphere_ray_cast(
            1.0,
            V4::new(0.0, 0.0, 5.0, 0.0),
            V4::new(0.0, 0.0, 10.0, 0.0),
            &mut out2
        ));
    }

    #[test]
    fn step_record_and_metrics() {
        let mut dst = StepSubRecord::default();
        let mut got = 0.0f32;
        step_record_populate(
            2.0,
            0.5,
            &[1.0, 2.0, 3.0, 4.0],
            &[0.0; 12],
            &mut dst,
            |q| got = q,
        );
        assert_eq!(dst.dt, 0.5);
        assert_eq!(got, 0.25);
        assert_eq!(metrics_record_new().fields, [0.0; 18]);
        let mut unk = 3.0f32;
        let mut sub = 0.0f32;
        scaled_record_apply(&mut unk, 2.0, |s| sub = s);
        assert_eq!(unk, 6.0);
        assert_eq!(sub, 2.0);
    }
}
