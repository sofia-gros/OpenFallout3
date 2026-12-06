//! 四元数（クォータニオン）の基本演算群。
//!
//! 根拠: 台帳要素トレース（四元数本体ファイルの各行）と原典バイナリ実測の定数。
//! 計算トレース（条件評価順・反復順・代入順・定数）を一致対象とする。
//! 成分の格納順は原典どおり (w, x, y, z)。

/// 四元数。成分順は (w, x, y, z)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quaternion {
    /// スカラー部 w。
    pub w: f32,
    /// ベクトル部 x。
    pub x: f32,
    /// ベクトル部 y。
    pub y: f32,
    /// ベクトル部 z。
    pub z: f32,
}

impl Quaternion {
    /// 単位四元数 (1, 0, 0, 0)。
    pub const IDENTITY: Quaternion = Quaternion { w: 1.0, x: 0.0, y: 0.0, z: 0.0 };

    /// 成分を指定して作る。
    pub fn new(w: f32, x: f32, y: f32, z: f32) -> Self {
        Quaternion { w, x, y, z }
    }

    /// ハミルトン積 `self * other`。
    pub fn multiply(&self, other: &Quaternion) -> Quaternion {
        Quaternion {
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
            x: self.x * other.w + self.w * other.x + self.y * other.z - self.z * other.y,
            y: self.y * other.w + self.w * other.y + self.z * other.x - self.x * other.z,
            z: self.z * other.w + self.w * other.z + self.x * other.y - self.y * other.x,
        }
    }

    /// 共役 (w, -x, -y, -z)。
    pub fn conjugate(&self) -> Quaternion {
        Quaternion { w: self.w, x: -self.x, y: -self.y, z: -self.z }
    }

    /// 全成分が完全一致するか。
    pub fn components_equal(&self, other: &Quaternion) -> bool {
        self.w == other.w && self.x == other.x && self.y == other.y && self.z == other.z
    }

    /// 正確な平方根による単位長化（長さで割る）。
    pub fn make_unit_length(&mut self) {
        let norm = self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z;
        let scale = 1.0f32 / norm.sqrt();
        self.w *= scale;
        self.x *= scale;
        self.y *= scale;
        self.z *= scale;
    }

    /// 逆平方根の線形近似。中心 0.9590659737586975 の近傍でのみ精度が出る。
    fn inverse_sqrt_approx(s: f32) -> f32 {
        (1.0214351415634155f64 + (-0.5325155854225159f64) * (s as f64 - 0.9590659737586975)) as f32
    }

    /// 近似逆平方根による正規化。大きさに応じて近似を最大 2 回まで追加適用する。
    pub fn normalize_approx(&mut self) {
        let s = self.z * self.z + self.y * self.y + self.w * self.w + self.x * self.x;
        let mut scale = Self::inverse_sqrt_approx(s);
        if (s as f64) <= 0.9152119755744934 {
            scale *= Self::inverse_sqrt_approx(scale * scale * s);
            if s <= 0.6521197f32 {
                scale *= Self::inverse_sqrt_approx(scale * scale * s);
            }
        }
        self.x = self.x * scale;
        self.y = scale * self.y;
        self.z = self.z * scale;
        self.w = self.w * scale;
    }

    /// 対数写像: 単位四元数を (0, θ/2 方向のベクトル) へ写す。
    /// 角度は w の逆余弦（-1 以下で π、1 以上で 0 にクランプ）。
    pub fn log(&self) -> Quaternion {
        let angle_difference = clamped_acos(self.w);
        let sin = angle_difference.sin();
        let coeff = if sin.abs() < 1.0e-3f32 { 1.0 } else { angle_difference / sin };
        Quaternion { w: 0.0, x: coeff * self.x, y: coeff * self.y, z: coeff * self.z }
    }

    /// 指数写像: ベクトル部のみを持つ四元数を単位四元数へ戻す。
    pub fn exp(&self) -> Quaternion {
        let scale_multiplier = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        let angle_difference = scale_multiplier;
        let (sin, cos) = angle_difference.sin_cos();
        let scale = if sin.abs() < 1.0e-3f32 { 1.0 } else { sin / angle_difference };
        Quaternion { w: cos, x: self.x * scale, y: self.y * scale, z: self.z * scale }
    }

    /// 球面線形補間の重み付け（チェビシェフ近似）。
    pub fn slerp_weight(t: f32, cos: f32) -> f32 {
        let mut factor = (1.0f64 - 0.8227968811988831 * cos as f64) as f32;
        factor *= factor;
        let k = (0.5854921936988831 * factor as f64) as f32;
        (t as f64 * (k as f64 * t as f64 * (2.0 * t as f64 - 3.0) + 1.0 + k as f64)) as f32
    }

    /// 球面線形補間。t が 0.5 以下なら直接、超過なら反対側から重みを反転する。
    /// 末尾で近似正規化を行う。
    pub fn slerp(&mut self, t: f32, a: &Quaternion, b: &Quaternion) {
        let cosine = a.w * b.w + a.x * b.x + a.y * b.y + a.z * b.z;
        let warped = if t <= 0.5f32 {
            Self::slerp_weight(t, cosine)
        } else {
            1.0f32 - Self::slerp_weight(1.0f32 - t, cosine)
        };
        let start = a.w;
        self.w = start + warped * (b.w - start);
        let start = a.x;
        self.x = start + warped * (b.x - start);
        let start = a.y;
        self.y = start + warped * (b.y - start);
        let start = a.z;
        self.z = start + warped * (b.z - start);
        self.normalize_approx();
    }

    /// 二組の補間結果のあいだを 2t(1-t) でさらに補間する（区間内挿）。
    pub fn squad_intermediate(
        &mut self,
        time: f32,
        start: &Quaternion,
        start2: &Quaternion,
        end2: &Quaternion,
        end: &Quaternion,
    ) {
        let mut q1 = Quaternion::default();
        let mut q2 = Quaternion::default();
        q1.slerp(time, start, end);
        q2.slerp(time, start2, end2);
        self.slerp(2.0f32 * time * (1.0f32 - time), &q1, &q2);
    }

    /// 球面二次補間（Squad）: 前後キーの対数和を -0.25 倍して指数写像し、現在キーへ掛ける。
    pub fn squad(previous: &Quaternion, current: &Quaternion, next: &Quaternion) -> Quaternion {
        let mut inverse = Quaternion { w: current.w, x: -current.x, y: -current.y, z: -current.z };
        let log_next = inverse.multiply(next).log();
        let log_prev = inverse.multiply(previous).log();
        inverse = Quaternion {
            w: log_next.w + log_prev.w,
            x: log_next.x + log_prev.x,
            y: log_next.y + log_prev.y,
            z: log_next.z + log_prev.z,
        };
        let scaled = Quaternion {
            w: (-0.25f64 * inverse.w as f64) as f32,
            x: (-0.25f64 * inverse.x as f64) as f32,
            y: (-0.25f64 * inverse.y as f64) as f32,
            z: (-0.25f64 * inverse.z as f64) as f32,
        };
        let exponential = scaled.exp();
        current.multiply(&exponential)
    }

    /// 回転角と回転軸を取り出す。ベクトル部が微小なら角 0・軸 0 を返す。
    pub fn angle_and_axis(&self) -> (f32, [f32; 3]) {
        let squared_length = self.x * self.x + self.y * self.y + self.z * self.z;
        let length = squared_length.sqrt();
        if length < 0.001f32 {
            return (0.0, [0.0, 0.0, 0.0]);
        }
        let w = self.w;
        let half_angle = if w > -1.0f64 as f32 {
            if w < 1.0f32 { w.acos() } else { 0.0 }
        } else {
            std::f32::consts::PI
        };
        let angle = half_angle + half_angle;
        let inv_length = 1.0f32 / length;
        (angle, [inv_length * self.x, inv_length * self.y, inv_length * self.z])
    }

    /// 3x3 回転行列から四元数を構築する（トレース分岐／最大対角分岐）。
    pub fn from_rotation_matrix(&mut self, m: &[[f32; 3]; 3]) {
        let mut root = m[0][0] + m[1][1] + m[2][2];
        if root > 0.0f32 {
            root = (root + 1.0f32).sqrt();
            self.w = root * 0.5;
            root = 0.5 / root;
            self.x = (m[2][1] - m[1][2]) * root;
            self.y = (m[0][2] - m[2][0]) * root;
            self.z = (m[1][0] - m[0][1]) * root;
        } else {
            let mut axis = 0usize;
            if m[1][1] > m[0][0] {
                axis = 1;
            }
            if m[2][2] > m[axis][axis] {
                axis = 2;
            }
            const NEXT_AXIS: [usize; 3] = [1, 2, 0];
            let next_axis = NEXT_AXIS[axis];
            let last_axis = NEXT_AXIS[next_axis];
            root = (m[axis][axis] - m[next_axis][next_axis] - m[last_axis][last_axis] + 1.0f32).sqrt();
            let components = [&mut self.x, &mut self.y, &mut self.z];
            *components[axis] = root * 0.5;
            root = 0.5 / root;
            self.w = (m[last_axis][next_axis] - m[next_axis][last_axis]) * root;
            let v_next = (m[axis][next_axis] + m[next_axis][axis]) * root;
            let v_last = (m[axis][last_axis] + m[last_axis][axis]) * root;
            let components = [&mut self.x, &mut self.y, &mut self.z];
            *components[next_axis] = v_next;
            *components[last_axis] = v_last;
        }
    }

    /// 絶対値が 1e-8 以下の非ゼロ成分を 0 に丸める（x, y, z, w の順）。
    pub fn snap_small_components_to_zero(&mut self) {
        const EPSILON: f32 = 1.0e-8f32;
        if self.x.abs() <= EPSILON && self.x != 0.0 {
            self.x = 0.0;
        }
        if self.y.abs() <= EPSILON && self.y != 0.0 {
            self.y = 0.0;
        }
        if self.z.abs() <= EPSILON && self.z != 0.0 {
            self.z = 0.0;
        }
        if self.w.abs() <= EPSILON && self.w != 0.0 {
            self.w = 0.0;
        }
    }

    /// オイラー角 (x, y, z) から設定する。x と z は符号反転して半角にする。
    pub fn set_from_euler_angles(&mut self, x_angle: f32, y_angle: f32, z_angle: f32) {
        let hx = -x_angle * 0.5;
        let cx = hx.cos();
        let hy = y_angle * 0.5;
        let cy = hy.cos();
        let hz = -z_angle * 0.5;
        let cz = hz.cos();
        let sx = hx.sin();
        let sy = hy.sin();
        let sz = hz.sin();
        let cycz = cy * cz;
        let sysz = sy * sz;
        self.w = cx * cycz + sx * sysz;
        self.x = sx * cycz - cx * sysz;
        self.y = cx * sy * cz + sx * cy * sz;
        self.z = cx * cy * sz - sx * sy * cz;
    }

    /// 小さい成分を丸めてから 4 成分をリトルエンディアンで書き出す。
    pub fn save_binary(&mut self, out: &mut Vec<u8>) {
        self.snap_small_components_to_zero();
        for value in [self.w, self.x, self.y, self.z] {
            out.extend_from_slice(&value.to_le_bytes());
        }
    }

    /// 表示用文字列 `接頭辞: (w=…,x=…,y=…,z=…)`（%g 形式）。
    pub fn to_formatted_string(&self, prefix: &str) -> String {
        format!(
            "{}: (w={},x={},y={},z={})",
            prefix,
            g_format(self.w),
            g_format(self.x),
            g_format(self.y),
            g_format(self.z)
        )
    }
}

/// 逆余弦。-1 以下で π、1 以上で 0 にクランプする。
pub fn clamped_acos(value: f32) -> f32 {
    if value <= -1.0f32 {
        std::f32::consts::PI
    } else if value >= 1.0f32 {
        0.0
    } else {
        value.acos()
    }
}

/// C の %g（有効数字 6 桁）相当の整形。
pub fn g_format(value: f32) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    if !value.is_finite() {
        return format!("{}", value);
    }
    let exponent = value.abs().log10().floor() as i32;
    if (-4..6).contains(&exponent) {
        let decimals = (5 - exponent).max(0) as usize;
        let mut text = format!("{:.*}", decimals, value);
        if text.contains('.') {
            while text.ends_with('0') {
                text.pop();
            }
            if text.ends_with('.') {
                text.pop();
            }
        }
        text
    } else {
        let mantissa = value / 10f32.powi(exponent);
        let mut text = format!("{:.5}", mantissa);
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
        format!("{}e{}{:02}", text, if exponent < 0 { "-" } else { "+" }, exponent.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slerp_weight_endpoints() {
        // t=0 では重み 0、t=1 では重み 1（トレース式の直接評価）。
        assert_eq!(Quaternion::slerp_weight(0.0, 0.5), 0.0);
        assert!((Quaternion::slerp_weight(1.0, 0.5) - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn log_of_identity_is_zero() {
        let q = Quaternion::IDENTITY.log();
        assert_eq!(q, Quaternion::new(0.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn exp_of_zero_is_identity() {
        assert_eq!(Quaternion::default().exp(), Quaternion::IDENTITY);
    }

    #[test]
    fn make_unit_length_scales() {
        let mut q = Quaternion::new(2.0, 0.0, 0.0, 0.0);
        q.make_unit_length();
        assert_eq!(q, Quaternion::IDENTITY);
    }

    #[test]
    fn angle_and_axis_quarter_turn() {
        // w = cos(45°), x = sin(45°) → 角は 90°、軸は +x。
        let half = std::f32::consts::FRAC_PI_4;
        let q = Quaternion::new(half.cos(), half.sin(), 0.0, 0.0);
        let (angle, axis) = q.angle_and_axis();
        assert!((angle - std::f32::consts::FRAC_PI_2).abs() < 1.0e-5);
        assert!((axis[0] - 1.0).abs() < 1.0e-5);
        assert_eq!(axis[1], 0.0);
        assert_eq!(axis[2], 0.0);
    }

    #[test]
    fn from_rotation_matrix_identity() {
        let mut q = Quaternion::default();
        q.from_rotation_matrix(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(q, Quaternion::IDENTITY);
    }

    #[test]
    fn euler_zero_is_identity() {
        let mut q = Quaternion::default();
        q.set_from_euler_angles(0.0, 0.0, 0.0);
        assert_eq!(q, Quaternion::IDENTITY);
    }

    #[test]
    fn snap_zeroes_tiny_components() {
        let mut q = Quaternion::new(1.0, 1.0e-9, -1.0e-9, 0.5);
        q.snap_small_components_to_zero();
        assert_eq!(q.x, 0.0);
        assert_eq!(q.y, 0.0);
        assert_eq!(q.z, 0.5);
    }

    #[test]
    fn g_format_values() {
        assert_eq!(g_format(0.0), "0");
        assert_eq!(g_format(1.5), "1.5");
        assert_eq!(g_format(0.25), "0.25");
    }

    #[test]
    fn slerp_midpoint_stays_unit() {
        let a = Quaternion::IDENTITY;
        let b = Quaternion::new(0.0, 1.0, 0.0, 0.0);
        let mut q = Quaternion::default();
        q.slerp(0.5, &a, &b);
        let len = (q.w * q.w + q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
        assert!((len - 1.0).abs() < 0.01);
    }
}
