//! 回転パーティクル修飾子まわりの下書き。
//! 外部定数（既定軸まわりの 3 ワード）や乱数・高速三角関数は名前つきシームで受ける。

use crate::Vec4;

/// 円周率。
pub const PI: f32 = 3.1415927;
/// 1 回転のラジアン数（2π）。
pub const RADIANS_PER_REVOLUTION: f32 = 2.0 * PI;

/// 回転修飾子の設定一式。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RotationModifierSettings {
    /// 初期回転速度
    pub initial_rotation_speed: f32,
    /// 初期回転速度のばらつき
    pub initial_rotation_speed_variation: f32,
    /// 初期回転速度の符号をランダムにするか
    pub random_initial_rotation_speed_sign: bool,
    /// 初期回転角度
    pub initial_rotation_angle: f32,
    /// 初期回転角度のばらつき
    pub initial_rotation_angle_variation: f32,
    /// 回転軸をランダムにするか
    pub use_random_rotation_axis: bool,
    /// 固定回転軸
    pub rotation_axis: Vec4,
}

impl RotationModifierSettings {
    /// 基底側コピーを呼んだ後、自クラス分 7 項目を順にコピーする。
    pub fn copy_member_data_to(&self, dest: &mut Self, base_copy: impl FnOnce()) {
        base_copy();
        dest.initial_rotation_speed = self.initial_rotation_speed;
        dest.initial_rotation_speed_variation = self.initial_rotation_speed_variation;
        dest.random_initial_rotation_speed_sign = self.random_initial_rotation_speed_sign;
        dest.initial_rotation_angle = self.initial_rotation_angle;
        dest.initial_rotation_angle_variation = self.initial_rotation_angle_variation;
        dest.use_random_rotation_axis = self.use_random_rotation_axis;
        dest.rotation_axis = self.rotation_axis;
    }
    /// 基底等価かつ全項目が一致すれば真。軸比較は `axis_differs` シーム（真＝異なる）。
    pub fn is_equal(&self, other: &Self, base_equal: bool, axis_differs: impl Fn(&Vec4, &Vec4) -> bool) -> bool {
        base_equal
            && other.initial_rotation_speed == self.initial_rotation_speed
            && other.initial_rotation_speed_variation == self.initial_rotation_speed_variation
            && other.random_initial_rotation_speed_sign == self.random_initial_rotation_speed_sign
            && other.initial_rotation_angle == self.initial_rotation_angle
            && other.initial_rotation_angle_variation == self.initial_rotation_angle_variation
            && other.use_random_rotation_axis == self.use_random_rotation_axis
            && !axis_differs(&other.rotation_axis, &self.rotation_axis)
    }
    /// バイナリ保存の書込列（f32×4、bool×2 を各 1 バイト、軸 xyz 各 f32）をバイト列で返す。
    pub fn save_binary_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for v in [
            self.initial_rotation_speed,
            self.initial_rotation_speed_variation,
            self.initial_rotation_angle,
            self.initial_rotation_angle_variation,
        ] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.push(self.random_initial_rotation_speed_sign as u8);
        out.push(self.use_random_rotation_axis as u8);
        for v in [self.rotation_axis.x, self.rotation_axis.y, self.rotation_axis.z] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out
    }
}

/// 位置修飾子の新規インスタンスの初期値（既定 3 ワードはシーム定数）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionModifierDraft {
    /// オフセット 0x18 の値
    pub field_18: f32,
    /// オフセット 0x1c の値
    pub field_1c: f32,
    /// オフセット 0x20 の値
    pub field_20: f32,
    /// オフセット 0x24 の値
    pub field_24: f32,
    /// オフセット 0x28 の既定ワード
    pub default_word_28: i32,
    /// オフセット 0x2c の既定ワード
    pub default_word_2c: i32,
    /// オフセット 0x30 の既定ワード
    pub default_word_30: i32,
    /// オフセット 0x34 のフラグ
    pub flag_34: u8,
    /// オフセット 0x35 のフラグ
    pub flag_35: u8,
}

/// 位置修飾子を生成する。既定ワード 3 つは呼び出し側シームから受ける。
pub fn create_position_modifier(default_words: [i32; 3]) -> PositionModifierDraft {
    PositionModifierDraft {
        field_18: 0.0,
        field_1c: 0.0,
        field_20: 0.0,
        field_24: 0.0,
        default_word_28: default_words[0],
        default_word_2c: default_words[1],
        default_word_30: default_words[2],
        flag_34: 1,
        flag_35: 0,
    }
}

/// 生成後に初期化引数を適用した修飾子を返す（生成→初期化呼出の順序を保持）。
pub fn create_modifier_with_arg(default_words: [i32; 3], arg: i32, init: impl Fn(&mut PositionModifierDraft, i32)) -> PositionModifierDraft {
    let mut m = create_position_modifier(default_words);
    init(&mut m, arg);
    m
}

/// 全粒子の回転角度を更新する。角度配列が無ければ何もしない。
/// 上限（10π）を超えた粒子は 0 に戻し、それ以外は 2π を繰り返し引く。
pub fn update_rotation_angles(time: f32, angles: Option<&mut [f32]>, speeds: &[f32], z_values: &[f32]) {
    let Some(angles) = angles else { return };
    let max_angle = 10.0f32 * PI;
    for us in 0..angles.len() {
        let elapsed = time - z_values[us];
        let diff = angles[us] + elapsed * speeds[us];
        angles[us] = diff;
        if diff > max_angle {
            angles[us] = 0.0;
        } else {
            while angles[us] > RADIANS_PER_REVOLUTION {
                angles[us] -= RADIANS_PER_REVOLUTION;
            }
        }
    }
}

/// 新粒子の回転軸・角度・速度を初期化する。
/// 乱数は `unit`（[0,1]）と `symmetric`（[-1,1]）のシーム、高速余弦は `fast_cos` シーム。
pub fn update_particle_rotation(
    settings: &RotationModifierSettings,
    axes: Option<&mut [Vec4]>,
    angles: Option<&mut [f32]>,
    speeds: &mut [f32],
    index: usize,
    unit: &mut impl FnMut() -> f32,
    symmetric: &mut impl FnMut() -> f32,
    fast_cos: impl Fn(f32) -> f32,
    fast_sin_cos: impl Fn(f32) -> (f32, f32),
) {
    if let Some(axes) = axes {
        if settings.use_random_rotation_axis {
            let z_angle = unit() * PI;
            let cos_z = fast_cos(z_angle);
            let r = (1.0f32 - cos_z * cos_z).sqrt();
            let diff = unit() * RADIANS_PER_REVOLUTION;
            let (cos, sin) = fast_sin_cos(diff);
            axes[index].x = r * sin;
            axes[index].y = r * cos;
            axes[index].z = cos_z;
        } else {
            axes[index] = settings.rotation_axis;
        }
    }
    if let Some(angles) = angles {
        angles[index] = settings.initial_rotation_angle + settings.initial_rotation_angle_variation * symmetric();
        let mut speed = settings.initial_rotation_speed + settings.initial_rotation_speed_variation * symmetric();
        if settings.random_initial_rotation_speed_sign && !(unit() > 0.5) {
            speed = -speed;
        }
        speeds[index] = speed;
    }
}

/// リンク後処理：ストリーム版数が上限未満なら、全粒子速度を自値で埋める。
pub fn link_fill_rotation_speeds(stream_version: u32, particle_speeds: Option<&mut [f32]>, own_speed: f32) {
    if stream_version < 0x1400_0002 {
        if let Some(speeds) = particle_speeds {
            for s in speeds.iter_mut() {
                *s = own_speed;
            }
        }
    }
}

/// バイナリ入力カーソル（シーム）。
pub struct ByteReader<'a> {
    /// 残りバイト
    pub data: &'a [u8],
    /// 読取位置
    pub pos: usize,
    /// ファイル版数
    pub file_version: u32,
}
impl<'a> ByteReader<'a> {
    /// f32 を 1 つ読む。
    pub fn read_f32(&mut self) -> f32 {
        let b = &self.data[self.pos..self.pos + 4];
        self.pos += 4;
        f32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    /// u8 を 1 つ読む。
    pub fn read_u8(&mut self) -> u8 {
        let v = self.data[self.pos];
        self.pos += 1;
        v
    }
}

/// フィールド修飾子の読込結果。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FieldModifierDraft {
    /// 影響度
    pub influence: f32,
    /// 減衰
    pub field_attenuation: f32,
    /// 距離上限
    pub distance_limit: f32,
    /// 距離上限の二乗
    pub max_distance_squared: f32,
    /// ワールド整列フラグ
    pub field_flag: bool,
    /// 距離上限を使うか
    pub enable_max_distance: bool,
    /// 光ベクトル
    pub light_vector: Vec4,
}

/// フィールド修飾子を読込む。版数 0x14000002 以上でのみ中間 4 項目＋フラグを読む。
pub fn load_field_modifier(reader: &mut ByteReader, base_load: impl FnOnce(&mut ByteReader)) -> FieldModifierDraft {
    base_load(reader);
    let mut out = FieldModifierDraft::default();
    out.influence = reader.read_f32();
    if reader.file_version >= 0x1400_0002 {
        out.field_attenuation = reader.read_f32();
        out.distance_limit = reader.read_f32();
        out.max_distance_squared = reader.read_f32();
        out.field_flag = reader.read_u8() != 0;
    }
    out.enable_max_distance = reader.read_u8() != 0;
    out.light_vector = Vec4::new(reader.read_f32(), reader.read_f32(), reader.read_f32(), 0.0);
    out
}

/// ビューア文字列を追加する。ラベル文字列そのものはシーム（アドレス依存文字列）。
pub fn add_rotation_viewer_strings(
    settings: &RotationModifierSettings,
    strings: &mut Vec<String>,
    base: impl FnOnce(&mut Vec<String>),
    labels: [&str; 8],
    axis_label: impl Fn(&Vec4) -> String,
) {
    base(strings);
    strings.push(labels[0].to_string());
    strings.push(format!("{} = {}", labels[1], settings.initial_rotation_speed));
    strings.push(format!("{} = {}", labels[2], settings.initial_rotation_speed_variation));
    strings.push(format!("{} = {}", labels[3], settings.random_initial_rotation_speed_sign));
    strings.push(format!("{} = {}", labels[4], settings.initial_rotation_angle));
    strings.push(format!("{} = {}", labels[5], settings.initial_rotation_angle_variation));
    strings.push(format!("{} = {}", labels[6], settings.use_random_rotation_axis));
    strings.push(axis_label(&settings.rotation_axis));
    let _ = labels[7];
}

/// RTTI シングルトン参照を返すシーム（実体は統合側の静的オブジェクト）。
pub fn rotation_rtti_singleton<T>(singleton: &'static T) -> &'static T {
    singleton
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn angle_wrap_and_reset() {
        // 期待値: elapsed=2, speed=1 → +2。 3π+2 は 2π を引いて π+2 相当…数値で検証
        let mut angles = vec![3.0 * PI, 1.0];
        let speeds = vec![1.0, 0.0];
        let z = vec![0.0, 0.0];
        update_rotation_angles(2.0, Some(&mut angles), &speeds, &z);
        assert!((angles[0] - (PI + 2.0)).abs() < 1e-5);
        assert_eq!(angles[1], 1.0);
        // 上限超えは 0
        let mut a2 = vec![11.0 * PI];
        update_rotation_angles(0.0, Some(&mut a2), &[0.0], &[0.0]);
        assert_eq!(a2[0], 0.0);
        // None は無操作
        update_rotation_angles(1.0, None, &[], &[]);
    }
    #[test]
    fn save_bytes_layout() {
        let s = RotationModifierSettings { initial_rotation_speed: 1.0, random_initial_rotation_speed_sign: true, ..Default::default() };
        let b = s.save_binary_bytes();
        assert_eq!(b.len(), 4 * 4 + 2 + 12);
        assert_eq!(&b[0..4], &1.0f32.to_le_bytes());
        assert_eq!(b[16], 1);
        assert_eq!(b[17], 0);
    }
    #[test]
    fn create_defaults() {
        let m = create_position_modifier([7, 8, 9]);
        assert_eq!((m.field_18, m.flag_34, m.flag_35), (0.0, 1, 0));
        assert_eq!((m.default_word_28, m.default_word_2c, m.default_word_30), (7, 8, 9));
    }
    #[test]
    fn field_load_version_gate() {
        let mut data = Vec::new();
        data.extend(2.0f32.to_le_bytes()); // influence
        data.extend(3.0f32.to_le_bytes());
        data.extend(4.0f32.to_le_bytes());
        data.extend(5.0f32.to_le_bytes());
        data.push(1);
        data.push(0);
        data.extend(6.0f32.to_le_bytes());
        data.extend(7.0f32.to_le_bytes());
        data.extend(8.0f32.to_le_bytes());
        let mut r = ByteReader { data: &data, pos: 0, file_version: 0x1400_0002 };
        let out = load_field_modifier(&mut r, |_| {});
        assert_eq!(out.influence, 2.0);
        assert!(out.field_flag);
        assert!(!out.enable_max_distance);
        assert_eq!(out.light_vector.z, 8.0);
    }
}
