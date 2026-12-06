//! B037 下書き: 剛体モーションの質量・変換アクセサ群。
//!
//! 質量設定（逆質量への変換と仮想関数経由の通知）、逆質量からの質量取得、
//! フィールド +0x10 を指す転送アクセサ群、スイープ変換の評価を扱う。

/// 質量を設定する際の計算結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MassSetting {
    /// 設定された質量。
    pub mass: f32,
    /// 仮想関数へ渡される逆質量（質量 0 のときは 0）。
    pub inverse_mass: f32,
}

/// 質量から逆質量を求める: 質量が 0 なら 0、そうでなければ 1 / 質量。
pub fn inverse_mass_for(mass: f32) -> f32 {
    if mass == 0.0 {
        0.0
    } else {
        1.0 / mass
    }
}

/// 質量設定の中核計算: 逆質量を求める（実際の仮想関数呼び出しはシーム）。
pub fn compute_mass_setting(mass: f32) -> MassSetting {
    MassSetting { mass, inverse_mass: inverse_mass_for(mass) }
}

/// 逆質量から質量へ戻す: 逆質量が 0 なら 0、そうでなければその逆数。
pub fn mass_from_inverse_mass(inverse_mass: f32) -> f32 {
    if inverse_mass == 0.0 {
        0.0
    } else {
        1.0 / inverse_mass
    }
}

/// 慣性・逆質量ベクトルの第 4 成分（逆質量）から質量を読むビュー。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MotionMassView {
    /// 慣性と逆質量を格納した 4 成分。
    pub inertia_and_mass_inverse: [f32; 4],
}

impl MotionMassView {
    /// 現在の質量を返す。
    pub fn mass(&self) -> f32 {
        mass_from_inverse_mass(self.inertia_and_mass_inverse[3])
    }
}

/// 本体先頭から +0x10 にある内部オブジェクトへの転送アクセサ群のシーム。
///
/// 各アクセサは引数をそのまま内部オブジェクト側の処理へ渡すだけであり、
/// 渡し先の実体は統合時に接続する。
pub trait MotionInnerSeam {
    /// 単一引数を取る転送 A。
    fn forward_one(&mut self, arg: usize);
    /// 単一引数を取る転送 B。
    fn forward_two(&mut self, arg: usize);
    /// 2 引数を取る転送（第 3 引数として内部オブジェクトが加わる）。
    fn forward_pair(&mut self, first: usize, second: usize);
    /// モーション状態の設定転送。
    fn set_motion_state(&mut self, arg: usize);
    /// スイープ変換を評価し結果へ書き出す転送。
    fn evaluate_swept_transform(&mut self, value: f32, result: &mut [f32; 4]);
}

/// +0x10 オフセットの内部オブジェクトを持つモーションラッパ。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MotionWrapper<S: MotionInnerSeam> {
    /// 内部オブジェクト（原典の +0x10 フィールド）。
    pub inner: S,
    /// +0xbe の 1 バイトフラグ。
    pub flag_byte: u8,
}

impl<S: MotionInnerSeam> MotionWrapper<S> {
    /// 引数を内部オブジェクトへ転送する（転送 A）。
    pub fn forward_one(&mut self, arg: usize) {
        self.inner.forward_one(arg);
    }
    /// 引数を内部オブジェクトへ転送する（転送 B）。
    pub fn forward_two(&mut self, arg: usize) {
        self.inner.forward_two(arg);
    }
    /// 2 引数を内部オブジェクト付きで転送する。
    pub fn forward_pair(&mut self, first: usize, second: usize) {
        self.inner.forward_pair(first, second);
    }
    /// モーション状態設定を転送する。
    pub fn set_motion_state(&mut self, arg: usize) {
        self.inner.set_motion_state(arg);
    }
    /// +0xbe バイトへ値を格納する。
    pub fn set_flag_byte(&mut self, value: u8) {
        self.flag_byte = value;
    }
    /// スイープ変換の評価を転送する。
    pub fn sweep_transform(&mut self, value: f32, result: &mut [f32; 4]) {
        self.inner.evaluate_swept_transform(value, result);
    }
}

/// デルタ適用のシーム: レジスタ引数由来の第 2 引数（+16 済み）で呼ばれる。
pub trait ApplyDeltaSeam {
    /// デルタを適用し結果を返す。
    fn apply_delta(&mut self, value: i32, base_plus_16: i32) -> u32;
}

/// デルタ適用ラッパ: 第 2 引数は呼び出し側レジスタ値に 16 を加えたもの。
pub fn apply_delta_wrapped<S: ApplyDeltaSeam>(
    seam: &mut S,
    register_arg: u32,
    arg: u32,
) -> u32 {
    seam.apply_delta(arg as i32, (register_arg.wrapping_add(16)) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_mass_cases() {
        assert_eq!(inverse_mass_for(0.0), 0.0);
        assert_eq!(inverse_mass_for(4.0), 0.25);
        assert_eq!(compute_mass_setting(2.0).inverse_mass, 0.5);
    }

    #[test]
    fn mass_round_trip() {
        assert_eq!(mass_from_inverse_mass(0.0), 0.0);
        assert_eq!(mass_from_inverse_mass(0.25), 4.0);
        let view = MotionMassView { inertia_and_mass_inverse: [0.0, 0.0, 0.0, 0.5] };
        assert_eq!(view.mass(), 2.0);
    }

    #[test]
    fn apply_delta_adds_sixteen() {
        struct Rec {
            seen: (i32, i32),
        }
        impl ApplyDeltaSeam for Rec {
            fn apply_delta(&mut self, v: i32, b: i32) -> u32 {
                self.seen = (v, b);
                7
            }
        }
        let mut rec = Rec { seen: (0, 0) };
        assert_eq!(apply_delta_wrapped(&mut rec, 10, 3), 7);
        assert_eq!(rec.seen, (3, 26));
    }
}
