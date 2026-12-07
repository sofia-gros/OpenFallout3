//! B075 下書き (続き): MOPP の OBB 入口とキャスト準備。
//!
//! 検証は後段フェーズで行う。

use crate::b075_gsk::Vec4;
use crate::b075_mopp::MoppQueryFloat;

/// MOPP 命令コード (原典の命令表の並びと値)。
pub mod op {
    /// 復帰。
    pub const RETURN: u8 = 0;
    /// スケール 1。
    pub const SCALE1: u8 = 1;
    /// スケール 4 (SCALE1 + 3)。
    pub const SCALE4: u8 = 4;
    /// 8 ビット相対ジャンプ。
    pub const JUMP8: u8 = 5;
    /// 16 ビット相対ジャンプ。
    pub const JUMP16: u8 = 6;
    /// 24 ビット相対ジャンプ。
    pub const JUMP24: u8 = 7;
    /// 終端オフセット再設定 8。
    pub const TERM_REOFFSET8: u8 = 9;
    /// 終端オフセット再設定 16。
    pub const TERM_REOFFSET16: u8 = 10;
    /// 終端オフセット再設定 32 (代入)。
    pub const TERM_REOFFSET32: u8 = 11;
    /// チャンクジャンプ。
    pub const JUMP_CHUNK: u8 = 12;
    /// データオフセット (読み飛ばし)。
    pub const DATA_OFFSET: u8 = 13;
    /// 単軸分割 X。
    pub const SPLIT_X: u8 = 0x10;
    /// 2 軸和分割の先頭 (YZ)。
    pub const SPLIT_YZ: u8 = 0x13;
    /// 3 軸和分割の先頭 (XYZ)。
    pub const SPLIT_XYZ: u8 = 0x19;
    /// 3 軸和分割の末尾 (XMYMZ)。
    pub const SPLIT_XMYMZ: u8 = 0x1C;
    /// 単独分割 X。
    pub const SINGLE_SPLIT_X: u8 = 0x20;
    /// ジャンプ付き分割 X。
    pub const SPLIT_JUMP_X: u8 = 0x23;
    /// 二重切断 X。
    pub const DOUBLE_CUT_X: u8 = 0x26;
    /// 二重切断 24 ビット X。
    pub const DOUBLE_CUT24_X: u8 = 0x29;
    /// 終端 4 ビット系列の先頭。
    pub const TERM4_0: u8 = 0x30;
    /// 終端 8。
    pub const TERM8: u8 = 0x50;
    /// 終端 16。
    pub const TERM16: u8 = 0x51;
    /// 終端 24。
    pub const TERM24: u8 = 0x52;
    /// 終端 32。
    pub const TERM32: u8 = 0x53;
    /// プロパティ 8 ビット系列の先頭。
    pub const PROPERTY8_0: u8 = 0x60;
    /// プロパティ 16 ビット系列の先頭。
    pub const PROPERTY16_0: u8 = 0x64;
    /// プロパティ 32 ビット系列の先頭。
    pub const PROPERTY32_0: u8 = 0x68;
}


/// OBB 仮想機械の入口シーム。
pub trait ObbVmSeams {
    /// 出力配列の初期化。
    fn init_query(&mut self);
    /// ノードから問い合わせを生成する。
    fn generate_query(&mut self) -> MoppQueryFloat;
    /// 本体の実行。
    fn run(&mut self, query: &MoppQueryFloat, pc: usize);
}

/// OBB 仮想機械の入口: コードを保持し、出力を初期化し、問い合わせを
/// 生成して、本体を先頭から実行する。再配置マスクは先頭バイトが
/// 0x0D のとき全ビット、それ以外は 0。
pub fn run_obb_vm<S: ObbVmSeams>(seams: &mut S, code: &[u8]) -> u32 {
    seams.init_query();
    let query = seams.generate_query();
    let mask = if code[0] == 0x0D { u32::MAX } else { 0 };
    seams.run(&query, 0);
    mask
}

/// キャスト準備の結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct CastSetup {
    /// ヒットしたかどうか (呼び出し後にシーム側で確定)。
    pub hit: bool,
    /// 中心の w の逆数。
    pub inverse: f32,
    /// 許容距離 (中心 w × 2^-16)。
    pub tolerance: f32,
    /// 中心を引いた始点。
    pub delta_a: Vec4,
    /// 中心を引いて許容距離を掛けた終点。
    pub delta_b: Vec4,
    /// 形状種別 13 のときの開始インデックス (-1)、それ以外 0。
    pub index: i32,
}

/// MOPP キャストの木探索シーム (ロングレイ解釈系)。
pub trait MoppCastSeam {
    /// 準備済みの問い合わせで木を探索し、ヒットしたかどうかを返す。
    fn run_tree(&mut self, setup: &CastSetup) -> bool;
}

/// MOPP キャストの準備と実行: 割合を 1 に戻し、中心の逆数と許容距離を
/// 作り、両端を中心基準へ写して許容距離を掛け、種別 13 なら開始
/// インデックスを -1 にし、木探索の結果をヒットとして返す。
pub fn prepare_mopp_cast<S: MoppCastSeam>(
    seam: &mut S,
    center: &Vec4,
    bound_a: &Vec4,
    bound_b: &Vec4,
    shape_type: i32,
) -> CastSetup {
    let inverse = 1.0 / center.w;
    // 許容距離の倍率: 倍精度定数 2^-16 = 1.52587890625e-05 (ビット列
    // 3ef0000000000000 で確定)。原典は倍精度で掛けてから単精度へ落とす。
    const TOLERANCE_SCALE: f64 = 1.52587890625e-05;
    let tolerance = (center.w as f64 * TOLERANCE_SCALE) as f32;
    let delta_a = bound_a.sub4(center).mul4(tolerance);
    let delta_b = bound_b.sub4(center).mul4(tolerance);
    let mut setup = CastSetup {
        hit: false,
        inverse,
        tolerance,
        delta_a,
        delta_b,
        index: if shape_type == 13 { -1 } else { 0 },
    };
    setup.hit = seam.run_tree(&setup);
    setup
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b075_mopp::{op, run_long_ray_vm, MoppQueryInt, MoppSeams};

    struct TestSeams {
        hits: Vec<u32>,
    }
    impl MoppSeams for TestSeams {
        fn add_hit(&mut self, key: u32, _properties: &[u32; 4]) {
            self.hits.push(key);
        }
        fn process_flying_colors(&mut self, _n: i32) -> bool {
            true
        }
        fn run_split_child(&mut self, _q: &MoppQueryInt, _pc: usize, _f: &MoppQueryFloat, _c: i32) -> bool {
            false
        }
        fn early_out_fraction(&self) -> f32 {
            1.0
        }
    }

    /// 終端 4 ビット系列: 命令値そのものがオフセットになる。
    #[test]
    fn term4_hit() {
        let mut seams = TestSeams { hits: Vec::new() };
        let code = [op::TERM4_0 + 5, 0, 0];
        let mut done = false;
        run_long_ray_vm(
            &mut seams,
            &code,
            &MoppQueryInt::default(),
            &MoppQueryFloat::default(),
            0,
            0,
            0,
            1.0,
            &Vec4::default(),
            &Vec4::default(),
            &Vec4::default(),
            &mut done,
        );
        assert_eq!(seams.hits, vec![5]);
    }

    /// ジャンプ 8: 飛んだ先の終端が登録される。
    #[test]
    fn jump8_then_term() {
        let mut seams = TestSeams { hits: Vec::new() };
        let code = [op::JUMP8, 1, op::RETURN, op::TERM8, 9];
        let mut done = false;
        run_long_ray_vm(
            &mut seams,
            &code,
            &MoppQueryInt::default(),
            &MoppQueryFloat::default(),
            0,
            0,
            0,
            1.0,
            &Vec4::default(),
            &Vec4::default(),
            &Vec4::default(),
            &mut done,
        );
        assert_eq!(seams.hits, vec![9]);
    }

    struct NoHitSeam;
    impl MoppCastSeam for NoHitSeam {
        fn run_tree(&mut self, _setup: &CastSetup) -> bool {
            false
        }
    }

    /// キャスト準備: w=4 の中心では許容距離は 4 × 2^-16。
    #[test]
    fn cast_setup_values() {
        let s = prepare_mopp_cast(
            &mut NoHitSeam,
            &Vec4::new(0.0, 0.0, 0.0, 4.0),
            &Vec4::new(1.0, 0.0, 0.0, 0.0),
            &Vec4::new(2.0, 0.0, 0.0, 0.0),
            13,
        );
        assert_eq!(s.inverse, 0.25);
        assert!((s.tolerance - 6.103515625e-5).abs() < 1e-12);
        assert_eq!(s.index, -1);
    }

    /// キャスト準備: 倍率 2^-16 は倍精度で掛けるため、w=1 では
    /// 許容距離がちょうど 2^-16、w=0.5 ではちょうど 2^-17 になる。
    #[test]
    fn cast_setup_tolerance_exact_scale() {
        for (w, expected) in [(1.0f32, 1.52587890625e-5f32), (0.5, 7.62939453125e-6)] {
            let s = prepare_mopp_cast(
                &mut NoHitSeam,
                &Vec4::new(0.0, 0.0, 0.0, w),
                &Vec4::new(1.0, 0.0, 0.0, 0.0),
                &Vec4::new(2.0, 0.0, 0.0, 0.0),
                0,
            );
            assert_eq!(s.tolerance, expected);
            assert_eq!(s.index, 0);
        }
    }
}
