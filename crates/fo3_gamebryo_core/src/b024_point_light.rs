//! # 点光源
//!
//! 点光源の等値比較・更新・複製・保存（2 系統）とビューア文字列生成。
//! 減衰係数 3 要素が本体固有のフィールドで、基底処理はシームで明示する。

/// 点光源。
#[derive(Clone, Debug, PartialEq)]
pub struct PointLight {
    /// 減衰係数 3 要素（定数項・線形項・二次項）。
    pub attenuation: [f32; 3],
    /// 更新カウンタ（更新のたびに 1 増える）。
    pub update_counter: i32,
    /// 種別バイト（複製時の初期値 2）。
    pub kind_byte: u8,
}

impl Default for PointLight {
    fn default() -> Self {
        Self {
            attenuation: [0.0, 1.0, 0.0],
            update_counter: 0,
            kind_byte: 2,
        }
    }
}

impl PointLight {
    /// 等値比較。
    ///
    /// 基底の等値判定（シーム引数）が真で、減衰係数 3 要素が
    /// すべて等しい場合に真。
    pub fn is_equal_to(&self, other: &PointLight, base_equal: bool) -> bool {
        if base_equal
            && self.attenuation[0] == other.attenuation[0]
            && self.attenuation[1] == other.attenuation[1]
            && self.attenuation[2] == other.attenuation[2]
        {
            return true;
        }
        false
    }

    /// 更新。
    ///
    /// 順序: 基底のワールドデータ更新（シーム）→ 更新カウンタを 1 増やす。
    pub fn update(&mut self, base_update: &mut dyn FnMut()) {
        base_update();
        self.update_counter += 1;
    }

    /// 複製。
    ///
    /// 順序: 既定値（減衰 0・1・0、種別バイト 2）で構築 →
    /// メンバ複製（シーム）→ 減衰係数 3 要素を自身の値で上書き。
    pub fn clone_point_light(
        &self,
        copy_members: &dyn Fn(&mut PointLight, &PointLight),
    ) -> PointLight {
        let mut clone = PointLight::default();
        copy_members(&mut clone, self);
        clone.attenuation = self.attenuation;
        clone
    }

    /// バイナリストリーム系統への保存。
    ///
    /// 順序: 基底保存（シーム）→ 減衰係数 3 要素を順に書き、
    /// 各書き込み量をストリーム位置へ加算する。
    pub fn save_to_binary_stream(&self, sink: &mut dyn FloatWriteSink) {
        sink.base_save();
        for value in self.attenuation {
            let written = sink.write_f32(value);
            sink.add_position(written);
        }
    }

    /// レンダーターゲット系統への保存（書き込み経路が異なるだけで手順は同じ）。
    pub fn save_to_target_stream(&self, sink: &mut dyn FloatWriteSink) {
        sink.base_save();
        for value in self.attenuation {
            let written = sink.write_f32(value);
            sink.add_position(written);
        }
    }

    /// ビューア文字列を生成する。
    ///
    /// 順序: 効果プロパティの追加（シーム）→ クラス名（シーム引数）→
    /// 減衰係数 3 要素の整形文字列。整形はシームへ委ねる。
    pub fn get_viewer_strings(
        &self,
        sink: &mut dyn PointLightStringSink,
        append_effect_properties: &dyn Fn(&mut dyn PointLightStringSink),
        class_name: &str,
        labels: [&str; 3],
        format_float: &dyn Fn(&str, f32) -> String,
    ) {
        append_effect_properties(sink);
        sink.add(class_name.to_string());
        for (label, value) in labels.iter().zip(self.attenuation.iter()) {
            sink.add(format_float(label, *value));
        }
    }
}

/// 浮動小数書き込みの受け口シーム（書き込み量を返す）。
pub trait FloatWriteSink {
    /// 基底保存。
    fn base_save(&mut self);
    /// 浮動小数を 1 件書き、書き込み量を返す。
    fn write_f32(&mut self, value: f32) -> u32;
    /// ストリーム位置へ加算する。
    fn add_position(&mut self, amount: u32);
}

/// ビューア文字列の受け口シーム。
pub trait PointLightStringSink {
    /// 文字列を 1 件追加する。
    fn add(&mut self, text: String);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(att: [f32; 3]) -> PointLight {
        PointLight {
            attenuation: att,
            ..Default::default()
        }
    }

    #[test]
    fn equality_needs_base_and_attenuation() {
        let a = light([0.0, 1.0, 2.0]);
        assert!(a.is_equal_to(&light([0.0, 1.0, 2.0]), true));
        assert!(!a.is_equal_to(&light([0.0, 1.0, 3.0]), true));
        assert!(!a.is_equal_to(&light([0.0, 1.0, 2.0]), false));
    }

    #[test]
    fn update_increments_counter_after_base() {
        let mut light = light([0.0; 3]);
        let mut order = Vec::new();
        light.update(&mut || order.push("base"));
        assert_eq!(light.update_counter, 1);
        assert_eq!(order, ["base"]);
    }

    #[test]
    fn clone_defaults_then_overwrites_attenuation() {
        let source = PointLight {
            attenuation: [5.0, 6.0, 7.0],
            update_counter: 3,
            kind_byte: 9,
        };
        let clone = source.clone_point_light(&|_, _| {});
        assert_eq!(clone.attenuation, [5.0, 6.0, 7.0]);
        assert_eq!(clone.kind_byte, 2);
    }

    struct FakeSink {
        position: u32,
        values: Vec<f32>,
    }

    impl FloatWriteSink for FakeSink {
        fn base_save(&mut self) {}
        fn write_f32(&mut self, value: f32) -> u32 {
            self.values.push(value);
            4
        }
        fn add_position(&mut self, amount: u32) {
            self.position += amount;
        }
    }

    #[test]
    fn save_writes_three_floats_and_advances_position() {
        let light = light([1.0, 2.0, 3.0]);
        let mut sink = FakeSink {
            position: 0,
            values: Vec::new(),
        };
        light.save_to_binary_stream(&mut sink);
        assert_eq!(sink.values, [1.0, 2.0, 3.0]);
        assert_eq!(sink.position, 12);
        let mut sink2 = FakeSink {
            position: 0,
            values: Vec::new(),
        };
        light.save_to_target_stream(&mut sink2);
        assert_eq!(sink2.values, [1.0, 2.0, 3.0]);
        assert_eq!(sink2.position, 12);
    }
}
