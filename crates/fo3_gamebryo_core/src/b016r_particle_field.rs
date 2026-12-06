//! # パーティクル場モディファイアと回転速度コントローラ
//!
//! 場モディファイアの等価判定・読み込み・保存・ビューア文字列、
//! 回転速度変化コントローラの生成・値生成、種別情報の取得と
//! ビューア文字列を扱う。ストリーム等は名前つきシームとして分離し、
//! 読み取り順序と派生値の計算を再現する。

/// オブジェクト識別子（0 は無し）。
pub type ObjectHandle = u32;

/// 場モディファイア。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FieldModifier {
    /// 場オブジェクト（識別子）。
    pub field_object: ObjectHandle,
    /// 係数A（オフセット 0x1c 相当）。
    pub coefficient_a: f32,
    /// 係数B（オフセット 0x20 相当）。
    pub coefficient_b: f32,
    /// フラグ（オフセット 0x24 相当）。
    pub flag: bool,
    /// 係数C（オフセット 0x28 相当）。
    pub coefficient_c: f32,
    /// 派生値（係数Cの2乗、オフセット 0x2c 相当）。
    pub derived_c_squared: f32,
    /// 影響度。
    pub influence: f32,
    /// 場の減衰。
    pub field_attenuation: f32,
    /// 最大距離を有効にするか。
    pub enable_max_distance: bool,
    /// 距離上限。
    pub distance_limit: f32,
}

impl FieldModifier {
    /// 等価判定。基底等価シームが偽なら偽。場オブジェクトの有無の
    /// 食い違い、または両方あって基底等価でない場合は偽。
    /// 係数A・B、フラグ、係数Cのいずれかが異なれば偽、
    /// すべて等しければ真を返す。
    pub fn is_field_modifier_equal(
        &self,
        other: &FieldModifier,
        base_equal: &dyn Fn(&FieldModifier, &FieldModifier) -> bool,
        object_equal: &dyn Fn(ObjectHandle, ObjectHandle) -> bool,
    ) -> bool {
        if !base_equal(self, other) {
            return false;
        }
        let mine = self.field_object;
        let theirs = other.field_object;
        if (mine != 0 && theirs == 0)
            || (mine == 0 && theirs != 0)
            || (mine != 0 && theirs != 0 && !object_equal(mine, theirs))
        {
            return false;
        }
        if other.coefficient_a != self.coefficient_a
            || other.coefficient_b != self.coefficient_b
            || other.flag != self.flag
            || other.coefficient_c != self.coefficient_c
        {
            return false;
        }
        true
    }
}

/// 場モディファイア読み込みのシーム。
pub trait FieldLoadStream {
    /// 基底部分の読み込み。
    fn load_base(&mut self, data: &mut FieldModifier);
    /// リンク識別子を解決する。
    fn resolve_link(&mut self);
    /// 32ビット浮動小数を読み込む。
    fn read_f32(&mut self) -> f32;
    /// 1バイトを読み込む。
    fn read_u8(&mut self) -> u8;
}

/// 場モディファイアを読み込む。
///
/// 基底読み込みとリンク解決の後、係数A、係数B、フラグ（1バイト、
/// 非ゼロで真）、係数Cの順に読み込み、最後に派生値として
/// 係数Cの2乗を計算する。
pub fn load_field_modifier(data: &mut FieldModifier, stream: &mut dyn FieldLoadStream) {
    stream.load_base(data);
    stream.resolve_link();
    data.coefficient_a = stream.read_f32();
    data.coefficient_b = stream.read_f32();
    let flag = stream.read_u8();
    data.flag = flag != 0;
    data.coefficient_c = stream.read_f32();
    data.derived_c_squared = data.coefficient_c * data.coefficient_c;
}

/// 場モディファイア保存のシーム。
pub trait FieldSaveSeams {
    /// 基底部分の保存。
    fn save_base(&mut self, data: &FieldModifier);
    /// リンク識別子を保存する。
    fn save_link_id(&mut self, object: ObjectHandle);
    /// 浮動小数値を保存する。
    fn save_f32(&mut self, value: f32);
    /// 1バイト値を保存する。
    fn save_u8(&mut self, value: u8);
}

/// 場モディファイアを保存する。基底保存の後、場オブジェクトの
/// リンク識別子、影響度、減衰、最大距離有効フラグ（1バイト）、
/// 距離上限の順に保存する。
pub fn save_field_modifier(data: &FieldModifier, seams: &mut dyn FieldSaveSeams) {
    seams.save_base(data);
    seams.save_link_id(data.field_object);
    seams.save_f32(data.influence);
    seams.save_f32(data.field_attenuation);
    seams.save_u8(data.enable_max_distance as u8);
    seams.save_f32(data.distance_limit);
}

/// 場モディファイアのビューア文字列を生成する。基底文字列の後、
/// 種別名、場オブジェクト名（無ければ「None」）、大きさ、減衰、
/// 最大距離使用、最大距離を順に加える。
pub fn collect_field_viewer_strings(
    data: &FieldModifier,
    out: &mut Vec<String>,
    base_strings: &mut dyn FnMut(&mut Vec<String>),
    type_name: &str,
    field_object_name: Option<&str>,
) {
    base_strings(out);
    out.push(type_name.to_string());
    out.push(format!("Field Object: {}", field_object_name.unwrap_or("None")));
    out.push(format!("Magnitude: {}", data.coefficient_a));
    out.push(format!("Attenuation: {}", data.coefficient_b));
    out.push(format!("Use Max Distance: {}", data.flag));
    out.push(format!("Max Distance: {}", data.coefficient_c));
}

/// 回転速度変化コントローラ。生成時に種別印が設定される。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InitialRotSpeedVarController {
    /// 種別印が設定済みか（仮想テーブル設定相当）。
    pub kind_set: bool,
}

impl InitialRotSpeedVarController {
    /// 新規生成する。基底生成の後に種別印を設定する。
    pub fn new_controller() -> InitialRotSpeedVarController {
        InitialRotSpeedVarController { kind_set: true }
    }

    /// 生成用の浮動小数オブジェクトを作る。値取得シームで現在値を
    /// 取り、その値を保持する生成物として返す。引数の未使用値は
    /// 計算に使われない。
    pub fn create_spawned_float(&self, fetch_value: &mut dyn FnMut() -> f32) -> f32 {
        let _unused = 0.0f32;
        fetch_value()
    }
}

/// 種別情報オブジェクト（全体で1つの共有物）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeDescriptor {
    /// 種別識別番号。
    pub id: u32,
}

/// 回転速度変化コントローラの共有種別情報。
pub static ROT_SPEED_TYPE_DESCRIPTOR: TypeDescriptor = TypeDescriptor { id: 1 };

/// 共有種別情報への参照を返す。
pub fn rot_speed_type_descriptor() -> &'static TypeDescriptor {
    &ROT_SPEED_TYPE_DESCRIPTOR
}

/// 文字列列のシーム（種別情報のビューア文字列用）。
pub trait TypeStringArray {
    /// 現在の件数を返す。
    fn count(&self) -> usize;
    /// 容量側の件数を返す。
    fn capacity_count(&self) -> usize;
    /// 件数＋容量で列を拡張する。
    fn grow(&mut self, amount: usize);
    /// 指定位置へ文字列を設定する。
    fn set_at(&mut self, index: usize, text: String);
}

/// 種別情報のビューア文字列を登録する。基底登録シームの後、
/// 種別名文字列を用意し、件数が容量以上なら拡張してから
/// 現在位置へ設定する。
pub fn register_rot_speed_viewer_strings(
    array: &mut dyn TypeStringArray,
    base_register: &mut dyn FnMut(&mut dyn TypeStringArray),
    type_name: &str,
) {
    base_register(array);
    let item = type_name.to_string();
    let count = array.count();
    if count >= array.capacity_count() {
        array.grow(count + array.capacity_count());
    }
    array.set_at(count, item);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_equal_cases() {
        let base = |_: &FieldModifier, _: &FieldModifier| true;
        let obj_eq = |a: ObjectHandle, b: ObjectHandle| a == b;
        let a = FieldModifier { field_object: 3, coefficient_a: 1.0, ..Default::default() };
        let b = FieldModifier { field_object: 3, coefficient_a: 1.0, ..Default::default() };
        let c = FieldModifier { field_object: 0, coefficient_a: 1.0, ..Default::default() };
        let d = FieldModifier { field_object: 3, coefficient_a: 2.0, ..Default::default() };
        assert!(a.is_field_modifier_equal(&b, &base, &obj_eq));
        assert!(!a.is_field_modifier_equal(&c, &base, &obj_eq));
        assert!(!a.is_field_modifier_equal(&d, &base, &obj_eq));
    }

    struct FakeFieldStream {
        floats: std::collections::VecDeque<f32>,
        byte: u8,
    }

    impl FieldLoadStream for FakeFieldStream {
        fn load_base(&mut self, _d: &mut FieldModifier) {}
        fn resolve_link(&mut self) {}
        fn read_f32(&mut self) -> f32 { self.floats.pop_front().unwrap_or(0.0) }
        fn read_u8(&mut self) -> u8 { self.byte }
    }

    #[test]
    fn load_field_modifier_derives_square() {
        let mut data = FieldModifier::default();
        let mut stream = FakeFieldStream { floats: [2.0, 3.0, 4.0].into_iter().collect(), byte: 1 };
        load_field_modifier(&mut data, &mut stream);
        assert_eq!(data.coefficient_a, 2.0);
        assert_eq!(data.coefficient_b, 3.0);
        assert!(data.flag);
        assert_eq!(data.coefficient_c, 4.0);
        assert_eq!(data.derived_c_squared, 16.0);
    }

    #[test]
    fn spawned_float_uses_fetched_value() {
        let controller = InitialRotSpeedVarController::new_controller();
        assert!(controller.kind_set);
        let value = controller.create_spawned_float(&mut || 7.5);
        assert_eq!(value, 7.5);
    }

    #[test]
    fn type_descriptor_is_shared() {
        assert!(std::ptr::eq(rot_speed_type_descriptor(), rot_speed_type_descriptor()));
    }
}
