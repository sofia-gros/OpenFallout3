//! クォータニオン用ブレンド補間器の生成・複製・単一経路・複数項目ブレンド・
//! 更新ディスパッチの下書き。基底状態は b019_blend_interp のものを共有する。

use crate::b019_blend_interp::{BlendInterpolatorState, INVALID_TIME};

/// クォータニオン（x, y, z, w）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

impl Quaternion {
    /// 単位クォータニオン（0, 0, 0, 1）。
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// 内積。
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    /// 符号反転。
    pub fn negate(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: -self.w,
        }
    }

    /// スカラー倍。
    pub fn scale(self, s: f32) -> Self {
        Self {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
            w: self.w * s,
        }
    }

    /// 成分ごとの加算。
    pub fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
            w: self.w + other.w,
        }
    }

    /// 正規化する。長さ 0 の場合はそのまま。
    pub fn normalize(self) -> Self {
        let len = self.dot(self).sqrt();
        if len != 0.0 {
            self.scale(1.0 / len)
        } else {
            self
        }
    }
}

/// クォータニオンブレンド補間器。基底状態＋現在値クォータニオンを持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct QuatBlendInterpolator {
    /// 基底状態。
    pub base: BlendInterpolatorState,
    /// 現在値（オフセット 0x30 のクォータニオン）。
    pub value: Quaternion,
    /// 管理フラグ（ビット0で単一時刻へ差し替え）。
    pub flags: u32,
    /// 単一補間器の固定時刻。
    pub single_time: f32,
}

impl QuatBlendInterpolator {
    /// 生成する。基底を構築し、現在値は単位クォータニオン。
    pub fn new() -> Self {
        Self {
            base: BlendInterpolatorState::new(),
            value: Quaternion::IDENTITY,
            flags: 0,
            single_time: 0.0,
        }
    }

    /// 複製する。基底再構築＋単位クォータニオンで作り、メンバ複製シームの後に
    /// 現在値クォータニオンを元からコピーする。
    pub fn clone_interpolator(&self, copy_members: impl FnOnce(&mut Self)) -> Self {
        let mut cloned = Self::new();
        copy_members(&mut cloned);
        cloned.value = self.value;
        cloned
    }

    /// 単一補間器経路。フラグビット0で時刻を固定値へ差し替える。時刻が無効値
    /// なら単位クォータニオンを出力と現在値へ書いて偽。単一補間器の更新が
    /// 失敗した場合も同様。成功時は現在値を出力へコピーして真。
    pub fn update_single(
        &mut self,
        mut time: f32,
        single_update: impl FnOnce(f32, &mut Quaternion) -> bool,
        out: &mut Quaternion,
    ) -> bool {
        if self.flags & 1 != 0 {
            time = self.single_time;
        }
        if time == INVALID_TIME {
            *out = Quaternion::IDENTITY;
            self.value = *out;
            return false;
        }
        if !single_update(time, &mut self.value) {
            *out = Quaternion::IDENTITY;
            self.value = *out;
            return false;
        }
        *out = self.value;
        true
    }

    /// 複数項目ブレンド。現在値をゼロで初期化し、正規化重みが正の項目を順に
    /// 処理する：項目時刻の取得に失敗したら次へ、更新成功時は累積重みが正なら
    /// 内積の符号で反転を揃え、項目クォータニオンを重み倍、現在値を累積重み倍
    /// して加算し正規化する。何も変更されなければ単位クォータニオンを書いて
    /// 偽、変更があれば現在値を出力して真。
    pub fn blend_items(
        &mut self,
        items: &mut [QuatBlendItem],
        out: &mut Quaternion,
    ) -> bool {
        self.value = Quaternion {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        };
        let mut modified = false;
        let mut total_weight = 0.0f32;
        for item in items.iter_mut() {
            if item.present && item.normalized_weight > 0.0 {
                let update_time = match (item.time_for_item)() {
                    Some(t) => t,
                    None => continue,
                };
                let mut q = Quaternion::IDENTITY;
                if (item.updater)(update_time, &mut q) {
                    if total_weight > 0.0 {
                        let cos = self.value.dot(q);
                        if cos < 0.0 {
                            q = q.negate();
                        }
                    }
                    let scaled_item = q.scale(item.normalized_weight);
                    let scaled_accum = self.value.scale(total_weight);
                    self.value = scaled_accum.add(scaled_item).normalize();
                    modified = true;
                    total_weight += item.normalized_weight;
                }
            }
        }
        if !modified {
            self.value = Quaternion::IDENTITY;
            *out = self.value;
            return false;
        }
        *out = self.value;
        true
    }

    /// 更新ディスパッチ。補間器数が 1 なら単一経路、1より大きければ重み
    /// 正規化シームの後に複数項目経路を呼ぶ。最後に最終時刻を記録する。
    pub fn update(
        &mut self,
        time: f32,
        single: impl FnOnce(&mut Self, f32, &mut Quaternion) -> bool,
        normalize: impl FnOnce(&mut Self),
        multi: impl FnOnce(&mut Self, &mut Quaternion) -> bool,
        out: &mut Quaternion,
    ) -> bool {
        let mut result = false;
        if self.base.interp_count == 1 {
            result = single(self, time, out);
        } else if self.base.interp_count > 0 {
            normalize(self);
            result = multi(self, out);
        }
        self.base.last_time = time;
        result
    }
}

impl Default for QuatBlendInterpolator {
    fn default() -> Self {
        Self::new()
    }
}

/// クォータニオンブレンド項目。
pub struct QuatBlendItem {
    /// 補間器が存在するか。
    pub present: bool,
    /// 正規化重み。
    pub normalized_weight: f32,
    /// 項目の更新時刻を取得するシーム（失敗時は None）。
    pub time_for_item: Box<dyn FnMut() -> Option<f32>>,
    /// 更新シーム。
    pub updater: Box<dyn FnMut(f32, &mut Quaternion) -> bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_and_clone() {
        let a = QuatBlendInterpolator::new();
        assert_eq!(a.value, Quaternion::IDENTITY);
        let mut b_owner = QuatBlendInterpolator::new();
        b_owner.value = Quaternion {
            x: 0.5,
            y: 0.5,
            z: 0.5,
            w: 0.5,
        };
        let c = b_owner.clone_interpolator(|_| {});
        assert_eq!(c.value, b_owner.value);
    }

    #[test]
    fn single_invalid_time() {
        let mut o = QuatBlendInterpolator::new();
        let mut out = Quaternion::IDENTITY;
        let ok = o.update_single(INVALID_TIME, |_, _| true, &mut out);
        assert!(!ok);
        assert_eq!(out, Quaternion::IDENTITY);
        assert_eq!(o.value, Quaternion::IDENTITY);
    }

    #[test]
    fn blend_two_items_normalizes() {
        let mut o = QuatBlendInterpolator::new();
        let mut items = vec![
            QuatBlendItem {
                present: true,
                normalized_weight: 1.0,
                time_for_item: Box::new(|| Some(0.0)),
                updater: Box::new(|_, q| {
                    *q = Quaternion::IDENTITY;
                    true
                }),
            },
            QuatBlendItem {
                present: true,
                normalized_weight: 1.0,
                time_for_item: Box::new(|| Some(0.0)),
                updater: Box::new(|_, q| {
                    *q = Quaternion {
                        x: 1.0,
                        y: 0.0,
                        z: 0.0,
                        w: 0.0,
                    };
                    true
                }),
            },
        ];
        let mut out = Quaternion::IDENTITY;
        assert!(o.blend_items(&mut items, &mut out));
        let s = std::f32::consts::FRAC_1_SQRT_2;
        assert!((out.x - s).abs() < 1e-6);
        assert!((out.w - s).abs() < 1e-6);
    }

    #[test]
    fn blend_no_items_is_identity_false() {
        let mut o = QuatBlendInterpolator::new();
        let mut out = Quaternion::IDENTITY;
        assert!(!o.blend_items(&mut [], &mut out));
        assert_eq!(out, Quaternion::IDENTITY);
    }
}
