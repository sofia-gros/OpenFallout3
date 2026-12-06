//! 線形パラメトリック曲線: 補間・最近点・接線・上向きベクトルと点列コピー。
//!
//! 根拠: 台帳要素トレース（点列パス制約ファイルの各行）。
//! 座標は 4 成分ベクトルとして扱い、内積・長さは先頭 3 成分で計算する。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 先頭 3 成分の内積。
pub fn dot3(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 差 (先頭 3 成分と第 4 成分すべて)。
pub fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

/// 線形補間 (a + (b − a) * t) を全成分に行う。
pub fn interpolate4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

/// 先頭 3 成分を正規化する（第 4 成分はそのまま）。
pub fn normalize3(v: &mut Vec4) {
    let len = dot3(*v, *v).sqrt();
    if len != 0.0 {
        v[0] /= len;
        v[1] /= len;
        v[2] /= len;
    }
}

/// 浮動小数パラメータの床（トレースの変換呼び出しに対応）。
pub fn floor_to_int(t: f32) -> i32 {
    t.floor() as i32
}

/// 曲線のモデル。
#[derive(Clone, Debug)]
pub struct LinearCurve {
    /// 制御点列。
    pub points: Vec<Vec4>,
    /// 平滑化量（既定 0.01）。
    pub smoothing: f32,
    /// 閉ループか（既定 false）。
    pub closed_loop: bool,
    /// 上向き基準ベクトル（生成時に外部値から入るシーム）。
    pub up_reference: Vec4,
}

impl Default for LinearCurve {
    fn default() -> Self {
        Self { points: Vec::new(), smoothing: 0.01, closed_loop: false, up_reference: [0.0; 4] }
    }
}

impl LinearCurve {
    /// パラメータ位置の点を返す: 負なら索引 0、分数が区間内補間、
    /// 次点が無ければその点自体を返す。
    pub fn point_at(&self, param: f32) -> Vec4 {
        let i = if param < 0.0 { 0 } else { floor_to_int(param) };
        let frac = param - i as f32;
        let next = i + 1;
        if (next as usize) < self.points.len() {
            interpolate4(self.points[i as usize], self.points[next as usize], frac)
        } else {
            self.points[i as usize]
        }
    }

    /// 最近点を探す: パラメータを 0 以上に丸め、区間を前後へずらしながら
    /// 射影分数を評価し、確定区間で補間した点を書き、索引 + 分数を返す。
    /// 閉ループ時は端 0.25 以内の結果を反対端で再評価する。
    pub fn find_nearest_point(&self, t_in: f32, near: Vec4, out: &mut Vec4) -> f32 {
        let mut t = t_in;
        if t < 0.0 {
            t = 0.0;
        }
        let count = self.points.len() as i32;
        let mut ia = floor_to_int(t);
        let mut ib = ia + 1;
        if ib >= count {
            ib = count - 1;
            ia = ib - 1;
        }
        let mut fraction: f32;
        loop {
            let dir = sub4(self.points[ib as usize], self.points[ia as usize]);
            let a = sub4(near, self.points[ia as usize]);
            fraction = dot3(a, dir) / dot3(dir, dir);
            if fraction < 0.0 {
                if ia == 0 {
                    break;
                }
                ia -= 1;
                ib -= 1;
                continue;
            }
            let b = sub4(near, self.points[ib as usize]);
            let ic = ib + 1;
            if !(dot3(b, dir) <= 0.0) && ic < count {
                let dir1 = sub4(self.points[ic as usize], self.points[ib as usize]);
                if dot3(dir1, b) > 0.0 {
                    ia += 1;
                    ib += 1;
                    continue;
                }
                let mut d0 = dir;
                normalize3(&mut d0);
                let mut d1 = dir1;
                normalize3(&mut d1);
                let f_dot0 = dot3(d0, b);
                let f_dot1 = dot3(d1, b);
                if -f_dot1 > f_dot0 {
                    fraction = 0.99;
                } else {
                    fraction = 0.01;
                    ia += 1;
                    ib += 1;
                }
            }
            break;
        }
        *out = interpolate4(self.points[ia as usize], self.points[ib as usize], fraction);
        let mut result = ia as f32 + fraction;
        if self.closed_loop {
            let end = (count - 1) as f32;
            if result < 0.25 {
                result = self.find_nearest_point(end - (1.0 - result), near, out);
            } else if result > end - 0.25 {
                result = self.find_nearest_point(1.0 - (end - result), near, out);
            }
        }
        result
    }

    /// 接線を返す: 区間方向を正規化し、平滑化範囲内では前後の区間方向へ
    /// (平滑化量 − 距離) * 0.5 / 平滑化量 の割合で寄せて再正規化する。
    pub fn tangent_at(&self, t: f32) -> Vec4 {
        let smooth = self.smoothing;
        let inv_smooth = 1.0 / smooth;
        let count = self.points.len() as i32;
        let mut ia = floor_to_int(t);
        let mut ib = ia + 1;
        if ib >= count {
            ib = count - 1;
            ia = ib - 1;
        } else if ia < 0 {
            ia = 0;
            ib = 1;
        }
        let mut tangent = sub4(self.points[ib as usize], self.points[ia as usize]);
        normalize3(&mut tangent);
        let mut dist = t - ia as f32;
        if dist < smooth && ia > 0 {
            ia -= 1;
            ib -= 1;
            let mut prev = sub4(self.points[ib as usize], self.points[ia as usize]);
            normalize3(&mut prev);
            let f = (smooth - dist) * 0.5 * inv_smooth;
            tangent = interpolate4(tangent, prev, f);
            normalize3(&mut tangent);
        }
        dist = ib as f32 - t;
        if dist < smooth && ib < count - 1 {
            let mut next = sub4(self.points[(ib + 1) as usize], self.points[(ia + 1) as usize]);
            normalize3(&mut next);
            let f = (smooth - dist) * 0.5 * inv_smooth;
            tangent = interpolate4(tangent, next, f);
            normalize3(&mut tangent);
        }
        tangent
    }

    /// 上向きベクトル: 接線と基準ベクトルの内積が 0.98 未満なら外積、
    /// そうでなければ直交ベクトル生成（シーム結果）を使い、正規化して返す。
    pub fn up_at(&self, t: f32, reference: Vec4, perpendicular_seam: Vec4) -> Vec4 {
        let tangent = self.tangent_at(t);
        let mut out;
        if dot3(reference, tangent) < 0.98 {
            out = [
                tangent[1] * self.up_reference[2] - tangent[2] * self.up_reference[1],
                tangent[2] * self.up_reference[0] - tangent[0] * self.up_reference[2],
                tangent[0] * self.up_reference[1] - tangent[1] * self.up_reference[0],
                0.0,
            ];
        } else {
            out = perpendicular_seam;
        }
        normalize3(&mut out);
        out
    }

    /// 点列を出力配列へコピーする（容量不足時の再確保はシーム:
    /// ここでは必要容量を返し、コピー自体を最後まで行う）。
    pub fn copy_points(&self, out: &mut Vec<Vec4>) -> usize {
        out.clear();
        out.extend_from_slice(&self.points);
        self.points.len() * 16
    }
}

/// 整数スロット列の補間値: 床索引を範囲で丸め、区間幅を使って
/// (t − i) * 区間幅 + スロット[i] を返す（トレースの式そのまま）。
pub fn interpolated_slot_value(slots: &[i32], t: f32, count: i32) -> f32 {
    let mut i = floor_to_int(t);
    let interval;
    if i >= count - 1 {
        i = count - 1;
        interval = (slots[i as usize] - slots[(i - 1) as usize]) as f32;
    } else if i < 0 {
        i = 0;
        interval = (slots[(i + 1) as usize] - slots[i as usize]) as f32;
    } else {
        interval = (slots[(i + 1) as usize] - slots[i as usize]) as f32;
    }
    (t - i as f32) * interval + slots[i as usize] as f32
}

/// ゼロを返す関数（定数 0.0）。
pub fn zero_float() -> f32 {
    0.0
}

/// 1 バイトを出力先へ書き、出力先を返す。
pub fn store_byte(output: &mut [u8], value: u8) -> usize {
    output[0] = value;
    0
}

/// 整数フィールド（オフセット 0x24）から 1 を引いた値を倍精度で返す。
pub fn count_minus_one_as_double(field_at_0x24: i32) -> f64 {
    (field_at_0x24 - 1) as f64
}

/// 浮動小数配列のコピー（容量不足時は再確保シームを経て全要素コピー）。
/// 容量状態の上位ビット規則（0x80000000 = 所有外、0x3fffffff マスク）は
/// 呼び出し側モデル `FloatArrayCopy` で保持する。
#[derive(Clone, Debug, Default)]
pub struct FloatArrayCopy {
    /// 要素。
    pub data: Vec<f32>,
    /// 容量状態ビット。
    pub capacity_state: u32,
}

impl FloatArrayCopy {
    /// 元配列の内容へ置き換える（要素を先頭から順にコピー）。
    pub fn copy_from(&mut self, src: &[f32]) {
        self.data.clear();
        self.data.extend_from_slice(src);
        self.capacity_state = (self.capacity_state & 0x4000_0000) | (src.len() as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve() -> LinearCurve {
        LinearCurve {
            points: vec![[0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [3.0, 0.0, 0.0, 0.0]],
            ..Default::default()
        }
    }

    #[test]
    fn point_at_interpolates() {
        let c = curve();
        assert_eq!(c.point_at(1.5), [1.5, 0.0, 0.0, 0.0]);
        // トレース: 負なら索引 0、分数は元の値そのまま → 補間係数 -2 で外挿する。
        assert_eq!(c.point_at(-2.0), [-2.0, 0.0, 0.0, 0.0]);
        assert_eq!(c.point_at(3.0), [3.0, 0.0, 0.0, 0.0]);
        assert_eq!(c.smoothing, 0.01);
        assert!(!c.closed_loop);
    }

    #[test]
    fn nearest_point_on_segment() {
        let c = curve();
        let mut out = [0.0; 4];
        // 区間 [1,2] の中点付近: 射影分数 0.5 → 戻り値 1.5。
        let r = c.find_nearest_point(1.2, [1.5, 0.5, 0.0, 0.0], &mut out);
        assert_eq!(r, 1.5);
        assert_eq!(out, [1.5, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn tangent_is_unit_x() {
        let c = curve();
        assert_eq!(c.tangent_at(1.5), [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn slot_value_formula() {
        // (t-i)*区間幅 + スロット[i]: i=1, 区間幅=20-10=10 → 0.5*10+10=15。
        assert_eq!(interpolated_slot_value(&[0, 10, 20], 1.5, 3), 15.0);
        assert_eq!(zero_float(), 0.0);
        assert_eq!(count_minus_one_as_double(5), 4.0);
    }

    #[test]
    fn store_byte_and_copy() {
        let mut buf = [0u8; 2];
        store_byte(&mut buf, 0xAB);
        assert_eq!(buf[0], 0xAB);
        let mut a = FloatArrayCopy::default();
        a.copy_from(&[1.0, 2.0]);
        assert_eq!(a.data, vec![1.0, 2.0]);
        let c = curve();
        let mut out = vec![];
        assert_eq!(c.copy_points(&mut out), 64);
        assert_eq!(out.len(), 4);
    }
}
