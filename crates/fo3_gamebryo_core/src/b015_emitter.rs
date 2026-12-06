//! 粒子エミッタのリセット処理。残量に応じて個数を切り詰め、
//! バッチ量と総数を再計算し、粒子の初期位置を振り分ける。
//!
//! 乱数範囲ヘルパと切り上げヘルパは本体に内蔵されていたもので、
//! 計算手順（32767.0 で割る、範囲の半分を引く）をそのまま再現する。
//! 利用可能量の取得は名前つきシームとして残す。

/// 切り上げ。(float)ceil(value) を返す。
pub fn rounded_ceil(value: f32) -> f32 {
    value.ceil()
}

/// 範囲乱数。乱数源シームの値を 32767.0 で割り、範囲を掛けて
/// 範囲の半分を引く。
pub fn random_range(range: f32, mut next_rand: impl FnMut() -> i32) -> f32 {
    let fraction = next_rand() as f32 / 32767.0;
    range * fraction - range * 0.5
}

/// エミッタの状態。
#[derive(Clone, Debug, Default)]
pub struct EmitterState {
    /// 経過時間。
    pub elapsed: f32,
    /// 稼働中かどうか。
    pub active: bool,
    /// 粒子数。
    pub count: i32,
    /// 1 粒子あたりの要素数。
    pub stride: i32,
    /// バッチ量。
    pub batch: i32,
    /// 総要素数。
    pub total: i32,
    /// 中心配置かどうか。
    pub centered: bool,
    /// 配置範囲。
    pub range: f32,
    /// 粒子位置列。
    pub positions: Vec<[f32; 3]>,
    /// 現在位置カウンタ。
    pub current: i32,
    /// 放出済みカウンタ。
    pub emitted: i32,
}

impl EmitterState {
    /// リセットする。
    ///
    /// 手順: 利用可能量（シーム）を取得し、経過を 0・稼働を false に
    /// 戻す。利用可能量が count*stride 未満なら、不足分を stride で
    /// 割って切り上げた件数だけ count を減らす。バッチは stride が
    /// 4 を超えれば 4、そうでなければ stride。総数は count*stride。
    /// 各粒子の位置は、中心配置なら全成分 0、そうでなければ成分ごと
    /// に範囲乱数で決める。最後に現在位置と放出済みを 0 に戻す。
    pub fn reset(&mut self, available: i32, mut next_rand: impl FnMut() -> i32) {
        self.elapsed = 0.0;
        self.active = false;
        if available < self.count * self.stride {
            let deficit = (self.count * self.stride - available) as f32 / self.stride as f32;
            let removed = rounded_ceil(deficit);
            self.count -= removed as i32;
        }
        self.batch = if self.stride > 4 { 4 } else { self.stride };
        self.total = self.count * self.stride;
        let count = self.count.max(0) as usize;
        if self.positions.len() < count {
            self.positions.resize(count, [0.0; 3]);
        }
        for i in 0..count {
            if self.centered {
                self.positions[i] = [0.0, 0.0, 0.0];
            } else {
                let range = self.range;
                self.positions[i][0] = random_range(range, &mut next_rand);
                self.positions[i][1] = random_range(range, &mut next_rand);
                self.positions[i][2] = random_range(range, &mut next_rand);
            }
        }
        self.current = 0;
        self.emitted = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_ceil_matches_ceil() {
        assert_eq!(rounded_ceil(1.2), 2.0);
        assert_eq!(rounded_ceil(3.0), 3.0);
        assert_eq!(rounded_ceil(-0.5), 0.0);
    }

    #[test]
    fn random_range_scales_and_centers() {
        assert_eq!(random_range(10.0, || 0), -5.0);
        assert_eq!(random_range(10.0, || 32767), 5.0);
    }

    #[test]
    fn reset_trims_count_by_ceiled_deficit() {
        // count 10 × stride 4 = 40 に対し利用可能 25 → 不足 15/4=3.75 → 切上 4 → count 6
        let mut e = EmitterState {
            count: 10,
            stride: 4,
            centered: true,
            ..Default::default()
        };
        e.reset(25, || 0);
        assert_eq!(e.count, 6);
        assert_eq!(e.batch, 4);
        assert_eq!(e.total, 24);
        assert_eq!(e.positions.len(), 6);
        assert!(e.positions.iter().all(|p| *p == [0.0, 0.0, 0.0]));
        assert_eq!((e.current, e.emitted, e.active), (0, 0, false));
    }

    #[test]
    fn reset_batch_caps_at_four_for_wide_stride() {
        let mut e = EmitterState {
            count: 2,
            stride: 9,
            centered: true,
            ..Default::default()
        };
        e.reset(100, || 0);
        assert_eq!(e.batch, 4);
        assert_eq!(e.total, 18);
    }
}
