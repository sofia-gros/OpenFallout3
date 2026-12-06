//! # 箱エミッタとエミッタ共通パラメータ
//!
//! 箱状エミッタの初期位置計算、複製・生成・読み込み、ビューア文字列と、
//! エミッタ共通パラメータの初期化を実装する。
//! 乱数源は名前つきシーム（クロージャ）として明示する。

/// 3×3 回転行列（行がベクトル）。
pub type Mat3Rows = [[f32; 3]; 3];
/// 3 成分ベクトル。
pub type Vec3f = [f32; 3];

fn dot(a: Vec3f, b: Vec3f) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn rotate_rows(matrix: &Mat3Rows, v: Vec3f) -> Vec3f {
    [dot(matrix[0], v), dot(matrix[1], v), dot(matrix[2], v)]
}

/// エミッタ共通パラメータ。
#[derive(Clone, Debug, PartialEq)]
pub struct EmitterParams {
    /// 速度。
    pub speed: f32,
    /// 速度のばらつき。
    pub speed_var: f32,
    /// 偏角。
    pub declination: f32,
    /// 偏角のばらつき。
    pub declination_var: f32,
    /// 平面角。
    pub planar_angle: f32,
    /// 平面角のばらつき。
    pub planar_angle_var: f32,
    /// 色（初期色は大域値のためシーム引数で受ける）。
    pub color: [f32; 4],
    /// 半径。
    pub radius: f32,
    /// 半径のばらつき。
    pub radius_var: f32,
    /// 寿命。
    pub lifespan: f32,
    /// 寿命のばらつき。
    pub lifespan_var: f32,
    /// 未知フィールド（1.0 で初期化される）。
    pub unknown: f32,
}

impl EmitterParams {
    /// 共通パラメータを初期化する。
    ///
    /// 初期値: 速度・ばらつき・偏角・平面角はすべて 0、色は引数の初期色、
    /// 半径は 1、寿命は 0、未知フィールドは 1。
    pub fn new(initial_color: [f32; 4]) -> Self {
        Self {
            speed: 0.0,
            speed_var: 0.0,
            declination: 0.0,
            declination_var: 0.0,
            planar_angle: 0.0,
            planar_angle_var: 0.0,
            color: initial_color,
            radius: 1.0,
            radius_var: 0.0,
            lifespan: 0.0,
            lifespan_var: 0.0,
            unknown: 1.0,
        }
    }
}

/// 箱エミッタ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoxEmitter {
    /// 幅。
    pub width: f32,
    /// 高さ。
    pub height: f32,
    /// 奥行き。
    pub depth: f32,
}

impl BoxEmitter {
    /// 初期位置を計算する。
    ///
    /// 順序: 乱数を 3 回引いて fX・fY・fZ とし、位置を
    /// ((fZ − 0.5) × 幅, (fY − 0.5) × 高さ, (fX − 0.5) × 奥行き) として
    /// 回転させる。ワールド位置は回転行列の各行との内積で置き換える。
    /// 乱数は「乱数 / 除数」の正規化済み値を返すシームから引く。
    pub fn initialize_position(
        &self,
        rotate: &Mat3Rows,
        position: &mut Vec3f,
        world_position: &mut Vec3f,
        next_normalized: &mut dyn FnMut() -> f32,
    ) {
        let f_x = next_normalized();
        let f_y = next_normalized();
        let f_z = next_normalized();
        *position = [
            (f_z - 0.5) * self.width,
            (f_y - 0.5) * self.height,
            (f_x - 0.5) * self.depth,
        ];
        *position = rotate_rows(rotate, *position);
        *world_position = rotate_rows(rotate, *world_position);
    }

    /// 複製する。
    ///
    /// 順序: 既定値（幅・高さ・奥行きとも 0）で構築 → 基底部分の複製
    /// （シーム）→ 幅・高さ・奥行きを自身の値で上書きする。
    pub fn clone_box_emitter(
        &self,
        copy_members: &dyn Fn(&mut BoxEmitter, &BoxEmitter),
    ) -> BoxEmitter {
        let mut clone = BoxEmitter::default();
        copy_members(&mut clone, self);
        clone.width = self.width;
        clone.height = self.height;
        clone.depth = self.depth;
        clone
    }

    /// 読み込む。
    ///
    /// 順序: 基底の読み込み（シーム）→ 幅 → 高さ → 奥行きの順に読む。
    pub fn load(&mut self, stream: &mut dyn BoxReadStream) {
        stream.base_load();
        self.width = stream.read_f32();
        self.height = stream.read_f32();
        self.depth = stream.read_f32();
    }

    /// ビューア文字列を生成する。
    ///
    /// 順序: 基底（シーム）→ クラス名（シーム引数）→ 幅・高さ・奥行きの
    /// 整形文字列（ラベルはシーム引数）。
    pub fn get_viewer_strings(
        &self,
        sink: &mut dyn BoxStringSink,
        base_strings: &dyn Fn(&mut dyn BoxStringSink),
        class_name: &str,
        labels: [&str; 3],
        format_float: &dyn Fn(&str, f32) -> String,
    ) {
        base_strings(sink);
        sink.add(class_name.to_string());
        sink.add(format_float(labels[0], self.width));
        sink.add(format_float(labels[1], self.height));
        sink.add(format_float(labels[2], self.depth));
    }
}

/// 箱エミッタを生成する（幅・高さ・奥行きとも 0）。
pub fn create_box_emitter() -> BoxEmitter {
    BoxEmitter::default()
}

/// 読み込みストリームのシーム。
pub trait BoxReadStream {
    /// 基底の読み込み。
    fn base_load(&mut self);
    /// 浮動小数を 1 件読む。
    fn read_f32(&mut self) -> f32;
}

/// ビューア文字列の受け口シーム。
pub trait BoxStringSink {
    /// 文字列を 1 件追加する。
    fn add(&mut self, text: String);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emitter_params_defaults() {
        let params = EmitterParams::new([1.0, 1.0, 1.0, 1.0]);
        assert_eq!(params.speed, 0.0);
        assert_eq!(params.declination_var, 0.0);
        assert_eq!(params.color, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(params.radius, 1.0);
        assert_eq!(params.radius_var, 0.0);
        assert_eq!(params.lifespan, 0.0);
        assert_eq!(params.unknown, 1.0);
    }

    #[test]
    fn initialize_position_with_identity() {
        let emitter = BoxEmitter {
            width: 2.0,
            height: 4.0,
            depth: 6.0,
        };
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut position = [0.0; 3];
        let mut world = [7.0, 8.0, 9.0];
        // fX = 1.0, fY = 0.5, fZ = 0.0 の順に引く
        let mut values = [1.0f32, 0.5, 0.0].into_iter();
        emitter.initialize_position(&identity, &mut position, &mut world, &mut || {
            values.next().unwrap()
        });
        // ((0-0.5)*2, (0.5-0.5)*4, (1-0.5)*6) = (-1, 0, 3)
        assert_eq!(position, [-1.0, 0.0, 3.0]);
        assert_eq!(world, [7.0, 8.0, 9.0]);
    }

    #[test]
    fn clone_and_create() {
        let source = BoxEmitter {
            width: 1.0,
            height: 2.0,
            depth: 3.0,
        };
        assert_eq!(source.clone_box_emitter(&|_, _| {}), source);
        assert_eq!(create_box_emitter(), BoxEmitter::default());
    }

    struct FakeRead {
        values: Vec<f32>,
    }

    impl BoxReadStream for FakeRead {
        fn base_load(&mut self) {}
        fn read_f32(&mut self) -> f32 {
            self.values.remove(0)
        }
    }

    #[test]
    fn load_reads_width_height_depth() {
        let mut emitter = BoxEmitter::default();
        emitter.load(&mut FakeRead {
            values: vec![1.0, 2.0, 3.0],
        });
        assert_eq!(
            emitter,
            BoxEmitter {
                width: 1.0,
                height: 2.0,
                depth: 3.0
            }
        );
    }
}
