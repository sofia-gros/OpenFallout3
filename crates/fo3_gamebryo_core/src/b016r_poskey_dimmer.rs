//! # 位置キー補間データの等価判定とライトディマー制御
//!
//! 位置キー補間用データの等価判定、対象ライトのディマー値取得、
//! コントローラ補間によるディマー更新、参照カウント付きコントローラの
//! 破棄と生成を扱う。外部オブジェクトへの依存は名前つきシーム
//! （トレイト）として分離し、中核の計算と制御順序を再現する。

/// 3次元ベクトル値（位置キー補間の値要素）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3Value {
    /// X 成分。
    pub x: f32,
    /// Y 成分。
    pub y: f32,
    /// Z 成分。
    pub z: f32,
}

/// 補間データの等価判定に使う浮動小数比較のシーム。
pub trait FloatDataCompare {
    /// 2つのデータの浮動小数要素がすべて等しいかを返す。
    fn are_floats_equal(&self, other: &Self) -> bool;
}

/// 位置キー補間データ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PositionKeyData {
    /// キー値。
    pub value: Point3Value,
}

impl FloatDataCompare for PositionKeyData {
    fn are_floats_equal(&self, other: &Self) -> bool {
        self.value.x == other.value.x
            && self.value.y == other.value.y
            && self.value.z == other.value.z
    }
}

/// 2つの補間データが等しいかを判定する。
///
/// まず浮動小数要素の比較を行い、異なれば即座に偽を返す。
/// 等しければキー値そのものの等価を返す。
pub fn are_position_key_data_equal(a: &PositionKeyData, b: &PositionKeyData) -> bool {
    if !a.are_floats_equal(b) {
        return false;
    }
    a.value == b.value
}

/// ディマー値を持つライトのモデル。
#[derive(Clone, Copy, Debug, Default)]
pub struct LightDimmerTarget {
    /// 現在のディマー値。
    pub dimmer: f32,
}

/// ライトディマーコントローラ。
#[derive(Default)]
pub struct LightDimmerController<'a> {
    /// 対象ライト（無い場合は何もしない）。
    pub target_light: Option<&'a LightDimmerTarget>,
}

impl LightDimmerController<'_> {
    /// 対象ライトのディマー値を取得する。
    ///
    /// 対象ライトが存在する場合のみ、そのディマー値を出力へ書く。
    pub fn get_light_dimmer(&self, value: &mut f32) {
        if let Some(light) = self.target_light {
            *value = light.dimmer;
        }
    }
}

/// ディマー更新の外部依存シーム。
pub trait DimmerUpdateSeams {
    /// 管理者制御かどうか。
    fn is_manager_controlled(&self) -> bool;
    /// 管理者制御時の共通時刻（グローバル時刻の読み取り）。
    fn manager_time(&self) -> f32;
    /// 時刻の有効性チェックが通るか。
    fn time_check_passes(&self, time: f32) -> bool;
    /// 補間器が存在するか。
    fn has_interpolator(&self) -> bool;
    /// 補間器が常時更新型か。
    fn interpolator_always_update(&self) -> bool;
    /// 補間器を更新し、成功時に値を返す。
    fn update_interpolator(&mut self, time: f32) -> Option<f32>;
    /// 対象が存在するか。
    fn has_target(&self) -> bool;
    /// 対象をライトとして解決し、ディマーを設定する。
    fn set_target_dimmer(&mut self, value: f32);
}

/// 補間コントローラ付きディマーコントローラの更新処理。
pub struct DimmerControllerCore {
    /// コントローラ時刻。
    pub controller_time: f32,
}

impl DimmerControllerCore {
    /// ディマーを更新する。
    ///
    /// 管理者制御ならコントローラ時刻を共通時刻で置き換える。そうでなく、
    /// 時刻チェックが通り、かつ補間器が無いか常時更新型でない場合は
    /// 何もせず戻る。補間器があれば更新し、成功し対象が存在すれば
    /// 対象ライトへ値を設定する。
    pub fn update_dimmer(&mut self, seams: &mut dyn DimmerUpdateSeams, time: f32) {
        if seams.is_manager_controlled() {
            self.controller_time = seams.manager_time();
        } else if seams.time_check_passes(time)
            && (!seams.has_interpolator() || !seams.interpolator_always_update())
        {
            return;
        }
        if seams.has_interpolator() {
            if let Some(value) = seams.update_interpolator(self.controller_time) {
                if seams.has_target() {
                    seams.set_target_dimmer(value);
                }
            }
        }
    }
}

/// 参照カウント付きコントローラの破棄処理シーム。
pub trait CountedReleaseSeams {
    /// 参照カウントを原子的に減らし、新しい値を返す。
    fn decrement_ref_count(&mut self) -> i32;
    /// カウントが 0 になったときの解放処理。
    fn release_counted(&mut self);
    /// 基底部分の後片付け。
    fn base_cleanup(&mut self);
    /// 削除フラグ付きの場合のメモリ解放。
    fn delete_memory(&mut self);
}

/// 参照カウント付きコントローラ本体のモデル。
#[derive(Default)]
pub struct CountedController {
    /// 破棄済みかどうか。
    pub destroyed: bool,
}

impl CountedController {
    /// 破棄処理を行う。
    ///
    /// カウント付き部分があれば参照カウントを減らし、0 になれば解放
    /// する。次に基底の後片付けを行い、削除フラグ（ビット0）が立って
    /// いればメモリを解放する。最後に自分自身を返す想定の処理であり、
    /// ここでは破棄済み印を付ける。
    pub fn destroy(&mut self, seams: &mut dyn CountedReleaseSeams, has_counted: bool, flags: u8) {
        if has_counted {
            if seams.decrement_ref_count() == 0 {
                seams.release_counted();
            }
        }
        seams.base_cleanup();
        if flags & 1 != 0 {
            seams.delete_memory();
        }
        self.destroyed = true;
    }
}

/// 浮動小数補間コントローラの生成シーム。
pub trait ControllerAllocator {
    /// 指定サイズのメモリを確保し、成功したら識別子を返す。
    fn allocate(&mut self, size: usize) -> Option<u32>;
}

/// 浮動小数補間コントローラを生成する。
///
/// 0x38 バイトを確保し、成功すればコントローラ識別子を返す。
/// 確保に失敗した場合は無しを返す。
pub fn create_float_interp_controller(allocator: &mut dyn ControllerAllocator) -> Option<u32> {
    allocator.allocate(0x38)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_equal_requires_floats_and_value() {
        let a = PositionKeyData { value: Point3Value { x: 1.0, y: 2.0, z: 3.0 } };
        let b = PositionKeyData { value: Point3Value { x: 1.0, y: 2.0, z: 3.0 } };
        let c = PositionKeyData { value: Point3Value { x: 1.0, y: 2.0, z: 4.0 } };
        assert!(are_position_key_data_equal(&a, &b));
        assert!(!are_position_key_data_equal(&a, &c));
    }

    #[test]
    fn get_dimmer_reads_target_only_when_present() {
        let light = LightDimmerTarget { dimmer: 0.25 };
        let with = LightDimmerController { target_light: Some(&light) };
        let mut v = 9.0;
        with.get_light_dimmer(&mut v);
        assert_eq!(v, 0.25);
        let without = LightDimmerController { target_light: None };
        without.get_light_dimmer(&mut v);
        assert_eq!(v, 0.25);
    }

    struct Seams {
        manager: bool,
        check: bool,
        has_interp: bool,
        always: bool,
        updated: Option<f32>,
        target: bool,
        set: Option<f32>,
    }

    impl DimmerUpdateSeams for Seams {
        fn is_manager_controlled(&self) -> bool { self.manager }
        fn manager_time(&self) -> f32 { 42.0 }
        fn time_check_passes(&self, _t: f32) -> bool { self.check }
        fn has_interpolator(&self) -> bool { self.has_interp }
        fn interpolator_always_update(&self) -> bool { self.always }
        fn update_interpolator(&mut self, _t: f32) -> Option<f32> { self.updated }
        fn has_target(&self) -> bool { self.target }
        fn set_target_dimmer(&mut self, v: f32) { self.set = Some(v); }
    }

    #[test]
    fn update_dimmer_early_out_and_set() {
        let mut core = DimmerControllerCore { controller_time: 0.0 };
        let mut s = Seams { manager: false, check: true, has_interp: true, always: false, updated: Some(0.5), target: true, set: None };
        core.update_dimmer(&mut s, 1.0);
        assert_eq!(s.set, None);
        let mut s2 = Seams { manager: true, check: false, has_interp: true, always: false, updated: Some(0.5), target: true, set: None };
        core.update_dimmer(&mut s2, 1.0);
        assert_eq!(core.controller_time, 42.0);
        assert_eq!(s2.set, Some(0.5));
    }
}
