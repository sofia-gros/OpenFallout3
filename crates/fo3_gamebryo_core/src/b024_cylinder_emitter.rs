//! # 円柱エミッタ
//!
//! 円柱状エミッタの初期位置・速度計算、複製・生成・読み込みと
//! 形状パラメータのビューア文字列生成を実装する。
//! 乱数源は名前つきシーム（クロージャ）として明示する。

/// 3×3 回転行列（行優先）。
pub type Mat3f = [[f32; 3]; 3];
/// 3 成分ベクトル。
pub type Vec3f = [f32; 3];

/// 円周率の 2 倍。
const TWO_PI: f32 = 2.0 * std::f32::consts::PI;

fn rotate(matrix: &Mat3f, v: Vec3f) -> Vec3f {
    [
        matrix[0][0] * v[0] + matrix[0][1] * v[1] + matrix[0][2] * v[2],
        matrix[1][0] * v[0] + matrix[1][1] * v[1] + matrix[1][2] * v[2],
        matrix[2][0] * v[0] + matrix[2][1] * v[1] + matrix[2][2] * v[2],
    ]
}

/// 円柱エミッタ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CylinderEmitter {
    /// 円柱の半径。
    pub radius: f32,
    /// 円柱の高さ。
    pub height: f32,
}

impl CylinderEmitter {
    /// 放出位置と運動速度を計算する。
    ///
    /// 順序: 半径 × 乱数 1 で動径、2π × 乱数 2 で角度を決め sin/cos を取り、
    /// 位置を (動径 cos, 動径 sin, (乱数 3 − 0.5) × 高さ) として回転させる。
    /// 運動速度も同じ回転で変換する。乱数はシームから順に 3 回引く。
    pub fn compute_emission(
        &self,
        rotate_matrix: &Mat3f,
        position: &mut Vec3f,
        motion_velocity: &mut Vec3f,
        next_unit: &mut dyn FnMut() -> f32,
    ) {
        let f_radius = self.radius * next_unit();
        let f_angle = TWO_PI * next_unit();
        let (f_sin, f_cos) = f_angle.sin_cos();
        position[0] = f_radius * f_cos;
        position[1] = f_radius * f_sin;
        position[2] = (next_unit() - 0.5) * self.height;
        *position = rotate(rotate_matrix, *position);
        *motion_velocity = rotate(rotate_matrix, *motion_velocity);
    }

    /// 複製する。
    ///
    /// 順序: 既定値（半径・高さとも 0）で構築 → 基底部分の複製（シーム）→
    /// 半径と高さを自身の値で上書きする。
    pub fn clone_cylinder_emitter(
        &self,
        copy_members: &dyn Fn(&mut CylinderEmitter, &CylinderEmitter),
    ) -> CylinderEmitter {
        let mut clone = CylinderEmitter::default();
        copy_members(&mut clone, self);
        clone.radius = self.radius;
        clone.height = self.height;
        clone
    }

    /// 読み込む。
    ///
    /// 順序: 基底の読み込み（シーム）→ 半径 → 高さの順に読む。
    pub fn load(&mut self, stream: &mut dyn CylinderReadStream) {
        stream.base_load();
        self.radius = stream.read_f32();
        self.height = stream.read_f32();
    }

    /// 形状パラメータをビューア文字列へ追加する。
    ///
    /// 順序: 基底（シーム）→ クラス名（シーム引数）→「Radius」→「Height」。
    /// 追加は容量確認つき追加（`StringArray::push_checked`）で行う。
    pub fn append_shape_params(
        &self,
        array: &mut StringArray,
        base_params: &dyn Fn(&mut StringArray),
        class_name: &str,
        format_float: &dyn Fn(&str, f32) -> String,
    ) {
        base_params(array);
        array.push_checked(class_name.to_string());
        array.push_checked(format_float("Radius", self.radius));
        array.push_checked(format_float("Height", self.height));
    }
}

/// 円柱エミッタを生成する（半径・高さとも 0）。
pub fn create_cylinder_emitter() -> CylinderEmitter {
    CylinderEmitter::default()
}

/// 読み込みストリームのシーム。
pub trait CylinderReadStream {
    /// 基底の読み込み。
    fn base_load(&mut self);
    /// 浮動小数を 1 件読む。
    fn read_f32(&mut self) -> f32;
}

/// 容量と増加量を持つ文字列配列（ビューア文字列用）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StringArray {
    /// 要素列。
    pub items: Vec<String>,
    /// 容量。
    pub capacity: usize,
    /// 不足時の増加量。
    pub growth: usize,
}

impl StringArray {
    /// 容量を確認してから末尾へ追加する。
    ///
    /// 現在の要素数が容量未満でなければ、容量を要素数＋増加量へ広げてから追加する。
    pub fn push_checked(&mut self, text: String) {
        let index = self.items.len();
        if index >= self.capacity {
            self.capacity = index + self.growth;
        }
        self.items.push(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emission_with_identity_rotation() {
        let emitter = CylinderEmitter {
            radius: 2.0,
            height: 4.0,
        };
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut position = [0.0; 3];
        let mut velocity = [1.0, 2.0, 3.0];
        let mut values = [0.5f32, 0.0, 0.75].into_iter();
        emitter.compute_emission(&identity, &mut position, &mut velocity, &mut || {
            values.next().unwrap()
        });
        // 動径 = 2 × 0.5 = 1、角度 0 → (1, 0, (0.75-0.5)×4 = 1)
        assert_eq!(position, [1.0, 0.0, 1.0]);
        assert_eq!(velocity, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn clone_and_create() {
        let source = CylinderEmitter {
            radius: 3.0,
            height: 5.0,
        };
        let clone = source.clone_cylinder_emitter(&|_, _| {});
        assert_eq!(clone, source);
        assert_eq!(
            create_cylinder_emitter(),
            CylinderEmitter {
                radius: 0.0,
                height: 0.0
            }
        );
    }

    struct FakeRead {
        values: Vec<f32>,
    }

    impl CylinderReadStream for FakeRead {
        fn base_load(&mut self) {}
        fn read_f32(&mut self) -> f32 {
            self.values.remove(0)
        }
    }

    #[test]
    fn load_reads_radius_then_height() {
        let mut emitter = CylinderEmitter::default();
        emitter.load(&mut FakeRead {
            values: vec![1.5, 2.5],
        });
        assert_eq!(emitter.radius, 1.5);
        assert_eq!(emitter.height, 2.5);
    }

    #[test]
    fn shape_params_grow_array() {
        let emitter = CylinderEmitter {
            radius: 1.0,
            height: 2.0,
        };
        let mut array = StringArray {
            items: Vec::new(),
            capacity: 0,
            growth: 2,
        };
        emitter.append_shape_params(&mut array, &|_| {}, "NiPSysCylinderEmitter", &|name, v| {
            format!("{name}={v}")
        });
        assert_eq!(
            array.items,
            ["NiPSysCylinderEmitter", "Radius=1", "Height=2"]
        );
        assert_eq!(array.capacity, 4);
    }
}
