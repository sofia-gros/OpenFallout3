//! ブレンド補間器の基底状態、単一補間器のトレッド変換更新、複数補間器の
//! 位相累積、および更新ディスパッチの下書き。
//!
//! 補間器オブジェクト自体は名前つきシーム（クロージャ）で表し、重み正規化や
//! 単一／累積の振り分け順序はトレースどおりに再現する。

/// 無効時刻を表す最小値（-3.402823466e+38）。
pub const INVALID_TIME: f32 = -3.402823466e38;

/// 4次元ベクトルとしてのクォータニオン変換値（位置3＋予備1ではなく、
/// ここでは位置・回転・スケールをまとめた変換の最小表現）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct QuatTransform {
    /// 位置 x。
    pub px: f32,
    /// 位置 y。
    pub py: f32,
    /// 位置 z。
    pub pz: f32,
    /// 回転 y 成分（無効判定に使われる）。
    pub rot_y: f32,
    /// スケール。
    pub scale: f32,
}

impl QuatTransform {
    /// 無効値を全対象フィールドへ書く（位置 x、回転 y、スケール）。
    pub fn set_invalid(&mut self) {
        self.px = INVALID_TIME;
        self.rot_y = INVALID_TIME;
        self.scale = INVALID_TIME;
    }
}

/// ブレンド補間器の基底状態。生成時は配列サイズ・補間器数 0、単一インデックス
/// 0xff、優先度は双方 -128、重み閾値 0、時刻系フィールドは無効値で初期化される。
#[derive(Debug, Clone, PartialEq)]
pub struct BlendInterpolatorState {
    /// オブジェクトフラグ。
    pub object_flags: u32,
    /// 配列サイズ。
    pub array_size: u8,
    /// 補間器数。
    pub interp_count: u8,
    /// 単一補間器インデックス（0xff = なし）。
    pub single_idx: u8,
    /// 高優先度。
    pub high_priority: i8,
    /// 次の高優先度。
    pub next_high_priority: i8,
    /// 補間器配列があるか。
    pub has_interp_array: bool,
    /// 単一補間器があるか。
    pub has_single: bool,
    /// 重み閾値。
    pub weight_threshold: f32,
    /// 単一補間器の時刻。
    pub single_time: f32,
    /// 高重み合計。
    pub high_sum_of_weights: f32,
    /// 次の高重み合計。
    pub next_high_sum_of_weights: f32,
    /// 末尾値。
    pub trailing_value: f32,
    /// 最終更新時刻。
    pub last_time: f32,
}

impl BlendInterpolatorState {
    /// 基底コンストラクタの初期値で生成する。
    pub fn new() -> Self {
        Self {
            object_flags: 0,
            array_size: 0,
            interp_count: 0,
            single_idx: 0xff,
            high_priority: -128,
            next_high_priority: -128,
            has_interp_array: false,
            has_single: false,
            weight_threshold: 0.0,
            single_time: INVALID_TIME,
            high_sum_of_weights: INVALID_TIME,
            next_high_sum_of_weights: INVALID_TIME,
            trailing_value: INVALID_TIME,
            last_time: 0.0,
        }
    }
}

impl Default for BlendInterpolatorState {
    fn default() -> Self {
        Self::new()
    }
}

/// トレッド変換ブレンドの所有者。基底状態にオフセット 0x30 の値を持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct TreadBlendOwner {
    /// 基底状態。
    pub base: BlendInterpolatorState,
    /// 複製時に引き継がれる値。
    pub value_at_offset30: f32,
    /// 位相（0..1 に巻き戻される）。
    pub phase: f32,
    /// 単一補間器の差分累積（巻き戻し対象）。
    pub lerp: f32,
    /// 管理フラグ（ビット0で時刻を固定値へ差し替える）。
    pub flags: u32,
    /// フラグ有効時の固定時刻。
    pub managed_time: f32,
}

impl TreadBlendOwner {
    /// 複製する。基底を再構築し、オフセット 0x30 の値は 0 で作ってから
    /// 複製シーム実行後に元の値で上書きする順序を再現する。
    pub fn clone_owner(&self, copy_members: impl FnOnce(&mut Self)) -> Self {
        let mut cloned = Self {
            base: BlendInterpolatorState::new(),
            value_at_offset30: 0.0,
            phase: self.phase,
            lerp: self.lerp,
            flags: self.flags,
            managed_time: self.managed_time,
        };
        copy_members(&mut cloned);
        cloned.value_at_offset30 = self.value_at_offset30;
        cloned
    }

    /// 単一補間器によるトレッド変換更新。
    /// フラグビット0が立っていれば時刻を固定値へ差し替える。時刻が無効値なら
    /// 変換へ無効値を書いて偽を返す。単一補間器の更新が成功すれば差分を位相へ
    /// 加え 0..1 へ巻き戻し、回転 y が無効値でなければ正規化シームを通して真。
    /// 失敗時は無効値を書いて偽。
    pub fn update_tread_transform(
        &mut self,
        mut time: f32,
        single_update: impl FnOnce(f32, &mut QuatTransform) -> Option<f32>,
        normalize_rotation: impl FnOnce(&mut QuatTransform),
        out: &mut QuatTransform,
    ) -> bool {
        if self.flags & 1 != 0 {
            time = self.managed_time;
        }
        if time == INVALID_TIME {
            out.set_invalid();
            return false;
        }
        if let Some(delta) = single_update(time, out) {
            self.lerp += delta;
            if self.lerp > 1.0 {
                self.lerp -= 1.0;
            } else if self.lerp < 0.0 {
                self.lerp += 1.0;
            }
            if out.rot_y != INVALID_TIME {
                normalize_rotation(out);
            }
            return true;
        }
        out.set_invalid();
        false
    }

    /// 複数補間器のブレンド。重みが正の項目だけを走査し、項目フラグで時刻を
    /// 差し替え、無効時刻を除き、更新成功した項目のスケール×重みを合計する。
    /// 合計を位相へ加えて 1.0 を単位に巻き戻し、結果変換の 3 フィールドへ
    /// 無効値を書いて真を返す。
    pub fn blend_interpolators(
        &mut self,
        time: f32,
        items: &mut [BlendItem],
        out: &mut QuatTransform,
    ) -> bool {
        let mut total = 0.0f32;
        for item in items.iter_mut() {
            if item.present && item.weight > 0.0 {
                let mut sample_time = time;
                if item.weight != 0.0 {
                    if self.flags & 1 != 0 {
                        sample_time = item.time;
                    }
                    if sample_time != INVALID_TIME {
                        let mut transform = QuatTransform::default();
                        if item.update(sample_time, &mut transform) {
                            total += item.scale * item.weight;
                        }
                    }
                }
            }
        }
        let mut combined = self.phase;
        combined += total;
        if combined > 1.0 {
            self.phase = combined - 1.0;
        } else if combined < 0.0 {
            self.phase = combined + 1.0;
        } else {
            self.phase = combined;
        }
        out.px = INVALID_TIME;
        out.rot_y = INVALID_TIME;
        out.scale = INVALID_TIME;
        true
    }

    /// 更新ディスパッチ。補間器数が 1 なら単一経路、1より大きければ
    /// 重み正規化シームの後に累積経路を呼ぶ。最後に最終時刻を記録する。
    pub fn update_dispatch(
        &mut self,
        time: f32,
        single: impl FnOnce(&mut Self, f32) -> bool,
        normalize: impl FnOnce(&mut Self),
        accumulated: impl FnOnce(&mut Self, f32) -> bool,
    ) -> bool {
        let mut result = false;
        if self.base.interp_count == 1 {
            result = single(self, time);
        } else if self.base.interp_count > 0 {
            normalize(self);
            result = accumulated(self, time);
        }
        self.base.last_time = time;
        result
    }
}

/// ブレンド項目。補間器の有無、重み、項目時刻、スケールと更新シームを持つ。
pub struct BlendItem {
    /// 補間器が存在するか。
    pub present: bool,
    /// 重み。
    pub weight: f32,
    /// 項目固有の時刻。
    pub time: f32,
    /// 補間器のスケール。
    pub scale: f32,
    /// 更新シーム（成功時真）。
    pub updater: Box<dyn FnMut(f32, &mut QuatTransform) -> bool>,
}

impl BlendItem {
    fn update(&mut self, time: f32, out: &mut QuatTransform) -> bool {
        (self.updater)(time, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_defaults() {
        let s = BlendInterpolatorState::new();
        assert_eq!(s.single_idx, 0xff);
        assert_eq!(s.high_priority, -128);
        assert_eq!(s.next_high_priority, -128);
        assert_eq!(s.weight_threshold, 0.0);
        assert_eq!(s.single_time, INVALID_TIME);
        assert_eq!(s.interp_count, 0);
    }

    #[test]
    fn tread_invalid_time() {
        let mut o = TreadBlendOwner {
            base: BlendInterpolatorState::new(),
            value_at_offset30: 0.0,
            phase: 0.0,
            lerp: 0.0,
            flags: 0,
            managed_time: 0.0,
        };
        let mut out = QuatTransform::default();
        let ok = o.update_tread_transform(INVALID_TIME, |_, _| Some(0.0), |_| {}, &mut out);
        assert!(!ok);
        assert_eq!(out.px, INVALID_TIME);
        assert_eq!(out.scale, INVALID_TIME);
    }

    #[test]
    fn tread_lerp_wraps() {
        let mut o = TreadBlendOwner {
            base: BlendInterpolatorState::new(),
            value_at_offset30: 0.0,
            phase: 0.0,
            lerp: 0.75,
            flags: 0,
            managed_time: 0.0,
        };
        let mut out = QuatTransform {
            rot_y: 0.5,
            ..Default::default()
        };
        let ok = o.update_tread_transform(1.0, |_, _| Some(0.5), |_| {}, &mut out);
        assert!(ok);
        assert_eq!(o.lerp, 0.25);
    }

    #[test]
    fn blend_phase_wraps_and_invalidates() {
        let mut o = TreadBlendOwner {
            base: BlendInterpolatorState::new(),
            value_at_offset30: 0.0,
            phase: 0.9,
            lerp: 0.0,
            flags: 0,
            managed_time: 0.0,
        };
        let mut items = vec![BlendItem {
            present: true,
            weight: 0.5,
            time: 0.0,
            scale: 0.5,
            updater: Box::new(|_, _| true),
        }];
        let mut out = QuatTransform::default();
        assert!(o.blend_interpolators(1.0, &mut items, &mut out));
        assert!((o.phase - 0.15).abs() < 1e-6);
        assert_eq!(out.px, INVALID_TIME);
    }

    #[test]
    fn dispatch_records_last_time() {
        let mut o = TreadBlendOwner {
            base: BlendInterpolatorState::new(),
            value_at_offset30: 0.0,
            phase: 0.0,
            lerp: 0.0,
            flags: 0,
            managed_time: 0.0,
        };
        let ok = o.update_dispatch(2.5, |_, _| false, |_| {}, |_, _| false);
        assert!(!ok);
        assert_eq!(o.base.last_time, 2.5);
    }
}
