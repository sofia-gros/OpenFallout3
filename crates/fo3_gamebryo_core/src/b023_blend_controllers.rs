//! B023 ドラフト: 色ブレンド補間器と追加データコントローラ
//! (色の取得・重み付き合成・等価判定・対象設定) の関数群。
//!
//! 各関数は原典の計算トレースをそのまま写す。未モデル化の被呼び出し
//! は継ぎ目 (クロージャ引数) とする。大域既定色は引数で受け取る。

/// RGBA 色 (各成分は浮動小数)。
pub type RgbaColorValue = [f32; 4];

/// 色ブレンド補間器の状態。
#[derive(Debug, Clone, PartialEq)]
pub struct BlendColorInterpolator {
    /// 現在色。
    pub color_value: RgbaColorValue,
    /// 値が有効かどうか。
    pub value_valid: bool,
    /// 補間器の個数 (オフセット 0x0e 相当)。
    pub interp_count: u8,
    /// 前回評価時刻 (オフセット 0x08 相当)。
    pub last_time: f32,
    /// 単一時刻フラグ (オフセット 0x0c 相当の第 1 ビット)。
    pub single_time_flag: bool,
    /// 単一時刻値 (オフセット 0x20 相当)。
    pub single_time: f32,
}

impl BlendColorInterpolator {
    /// 構築: 基底へ (真偽, 浮動小数, バイト) を渡し、既定色と
    /// 無効フラグを設定する。
    pub fn new(_managed: bool, _weight: f32, _max: u8, default_color: RgbaColorValue) -> Self {
        Self {
            color_value: default_color,
            value_valid: false,
            interp_count: 0,
            last_time: 0.0,
            single_time_flag: false,
            single_time: 0.0,
        }
    }

    /// 生成: 既定色と無効フラグで構築した補間器を返す。
    pub fn create(default_color: RgbaColorValue) -> Self {
        Self::new(false, 0.0, 0, default_color)
    }

    /// 複製: 構築→基底複写→色と有効フラグを複写する。
    pub fn create_clone<BaseCopy>(
        &self,
        default_color: RgbaColorValue,
        mut base_copy: BaseCopy,
    ) -> Self
    where
        BaseCopy: FnMut(&Self, &mut Self),
    {
        let mut dest = Self::create(default_color);
        base_copy(self, &mut dest);
        dest.color_value = self.color_value;
        dest.value_valid = self.value_valid;
        dest
    }

    /// 単一補間器経路の色取得: 単一時刻フラグがあれば時刻を置換し、
    /// 無効時刻なら偽。対象からの取得に成功したら色を書いて真、
    /// 失敗したら既定色を出力へ書き戻して偽を返す。
    pub fn get_color_at_time<Get>(
        &self,
        mut time: f32,
        invalid_time: f32,
        default_color: RgbaColorValue,
        out: &mut RgbaColorValue,
        mut get: Get,
    ) -> bool
    where
        Get: FnMut(f32, &mut RgbaColorValue) -> bool,
    {
        if self.single_time_flag {
            time = self.single_time;
        }
        if time == invalid_time {
            return false;
        }
        let mut color = self.color_value;
        if get(time, &mut color) {
            *out = color;
            return true;
        }
        *out = default_color;
        false
    }

    /// 重み付き合成の更新: 有効フラグを落とし色をゼロにし、総重み 1
    /// から始めて各要素を処理する。更新時刻が取れない要素と失敗した
    /// 要素は重みを差し引く。何も有効でなければ既定色を書いて偽、
    /// そうでなければ総重みで割って真を返す。
    pub fn update_blend<ItemTime, ItemUpdate>(
        &mut self,
        time: f32,
        default_color: RgbaColorValue,
        items: &mut [BlendItem],
        out: &mut RgbaColorValue,
        mut item_time: ItemTime,
        mut item_update: ItemUpdate,
    ) -> bool
    where
        ItemTime: FnMut(f32, &BlendItem, &mut f32) -> bool,
        ItemUpdate: FnMut(f32, &mut RgbaColorValue) -> bool,
    {
        self.value_valid = false;
        self.color_value = [0.0; 4];
        let mut total_weight = 1.0f32;
        for item in items.iter() {
            if item.present && item.normalized_weight > 0.0 {
                let mut update_time = 0.0f32;
                if !item_time(time, item, &mut update_time) {
                    total_weight -= item.normalized_weight;
                    continue;
                }
                let mut temp = [0.0f32; 4];
                if item_update(update_time, &mut temp) {
                    for i in 0..4 {
                        self.color_value[i] += temp[i] * item.normalized_weight;
                    }
                    self.value_valid = true;
                } else {
                    total_weight -= item.normalized_weight;
                }
            }
        }
        if !self.value_valid {
            self.color_value = default_color;
            *out = self.color_value;
            return false;
        }
        for i in 0..4 {
            self.color_value[i] /= total_weight;
        }
        *out = self.color_value;
        true
    }

    /// 更新の振り分け: 補間器が 1 個なら単一経路、1 個より多ければ
    /// 重みの正規化後に合成経路を呼ぶ。最後に時刻を記録し、経路の
    /// 結果を返す (0 個なら初期値の偽)。
    #[allow(clippy::too_many_arguments)]
    pub fn update_dispatch<Single, Normalize, Blend>(
        &mut self,
        time: f32,
        out: &mut RgbaColorValue,
        mut single: Single,
        mut normalize: Normalize,
        mut blend: Blend,
    ) -> bool
    where
        Single: FnMut(f32, &mut RgbaColorValue) -> bool,
        Normalize: FnMut(),
        Blend: FnMut(f32, &mut RgbaColorValue) -> bool,
    {
        let mut result = false;
        if self.interp_count == 1 {
            result = single(time, out);
        } else if self.interp_count > 0 {
            normalize();
            result = blend(time, out);
        }
        self.last_time = time;
        result
    }
}

/// ブレンド要素。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendItem {
    /// 補間器があるかどうか。
    pub present: bool,
    /// 正規化済み重み。
    pub normalized_weight: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_create_clone_and_single() {
        let default = [0.25, 0.5, 0.75, 1.0];
        let mut interp = BlendColorInterpolator::create(default);
        assert_eq!(interp.color_value, default);
        assert!(!interp.value_valid);
        interp.color_value = [1.0, 0.0, 0.0, 1.0];
        interp.value_valid = true;
        let cloned = interp.create_clone(default, |_, _| {});
        assert_eq!(cloned.color_value, [1.0, 0.0, 0.0, 1.0]);
        assert!(cloned.value_valid);
        let mut out = [0.0; 4];
        assert!(
            interp.get_color_at_time(2.0, -1.0, default, &mut out, |t, c| {
                assert_eq!(t, 2.0);
                *c = [0.5; 4];
                true
            })
        );
        assert_eq!(out, [0.5; 4]);
        assert!(
            !interp.get_color_at_time(-1.0, -1.0, default, &mut out, |_, _| panic!("invalid time"))
        );
        assert!(!interp.get_color_at_time(2.0, -1.0, default, &mut out, |_, _| false));
        assert_eq!(out, default);
    }

    #[test]
    fn blend_update_weights() {
        let default = [9.0, 9.0, 9.0, 9.0];
        let mut interp = BlendColorInterpolator::create(default);
        let mut items = [
            BlendItem {
                present: true,
                normalized_weight: 0.5,
            },
            BlendItem {
                present: true,
                normalized_weight: 0.5,
            },
        ];
        let mut out = [0.0; 4];
        // 第 1 要素は成功 (値 2)、第 2 要素は更新失敗で重みが落ちる。
        let mut call = 0;
        let ok = interp.update_blend(
            1.0,
            default,
            &mut items,
            &mut out,
            |_, _, t| {
                *t = 1.0;
                true
            },
            |_, v| {
                call += 1;
                if call == 1 {
                    *v = [2.0; 4];
                    true
                } else {
                    false
                }
            },
        );
        assert!(ok);
        // (2 * 0.5) / (1 - 0.5) = 2
        assert_eq!(out, [2.0; 4]);
        let mut none_items = [BlendItem {
            present: false,
            normalized_weight: 1.0,
        }];
        let ok2 = interp.update_blend(
            1.0,
            default,
            &mut none_items,
            &mut out,
            |_, _, _| true,
            |_, _| true,
        );
        assert!(!ok2);
        assert_eq!(out, default);
    }

    #[test]
    fn blend_dispatch() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let mut interp = BlendColorInterpolator::create([0.0; 4]);
        interp.interp_count = 1;
        let mut out = [0.0; 4];
        assert!(interp.update_dispatch(3.0, &mut out, |_, _| true, || panic!(), |_, _| panic!()));
        assert_eq!(interp.last_time, 3.0);
        interp.interp_count = 2;
        let order = Rc::new(RefCell::new(Vec::new()));
        let (o1, o2) = (order.clone(), order.clone());
        assert!(interp.update_dispatch(
            4.0,
            &mut out,
            |_, _| panic!(),
            move || o1.borrow_mut().push("norm"),
            move |_, _| {
                o2.borrow_mut().push("blend");
                true
            }
        ));
        assert_eq!(*order.borrow(), vec!["norm", "blend"]);
        interp.interp_count = 0;
        assert!(!interp.update_dispatch(
            5.0,
            &mut out,
            |_, _| panic!(),
            || panic!(),
            |_, _| panic!()
        ));
    }
}
