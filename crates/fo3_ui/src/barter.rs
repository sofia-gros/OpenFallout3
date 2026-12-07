//! 売買 (BarterMenu) と価格計算のモデル。
//!
//! 根拠 (Fallout3.exe v1.7.0.3):
//! - メニューのスキル係数 アドレス 0x005854e0 の関数 (リスティングで確定)
//! - 商人側係数 アドレス 0x00585530 / 0x005855b0 の関数 (リスティングで確定、
//!   アドレス 0x006f7710 / 0x006f76d0 の関数 経由で呼ばれる)
//! - アイテム価値と価格合成 アドレス 0x0047d610 の関数
//! - コンディション曲線 アドレス 0x005844d0 の関数 (リスティングで確定)
//! - 付呪価値 アドレス 0x00585020 の関数、価格丸め アドレス 0x0044a250 の関数
//!
//! 画面描画はビューアのタイル XML 系の領分で、ここでは価格の
//! データ/ロジック層のみを扱う。

use crate::conv;
use crate::settings::UiSettings;

/// メニュー表示用のスキル係数ペア。アドレス 0x005854e0 の関数:
///
/// ```text
/// buy  = fBarterBuyBase  + skill * fBarterBuyMult  / 100
/// sell = fBarterSellBase + skill * fBarterSellMult / 100
/// ```
///
/// 除数 100 は f64 定数 (アドレス 0x00dba730 の定数)。実効値 (Fallout3.esm) では
/// スキル 0 で buy 1.55 / sell 0.45、スキル 100 で buy 1.10 / sell 0.90。
pub fn skill_factors(skill: i32, settings: &UiSettings) -> (f32, f32) {
    let buy = settings.get("fBarterBuyBase") + (skill as f32 * settings.get("fBarterBuyMult")) / 100.0;
    let sell = (settings.get("fBarterSellMult") * skill as f32) / 100.0 + settings.get("fBarterSellBase");
    (buy, sell)
}

/// (disp - 50) / 10 の C 整数除算 (0 方向への切り捨て)。
fn disp_term(disposition: i32) -> i32 {
    (disposition - 50) / 10
}

/// 商人側の購入係数。原典の計算を要素単位で再現する:
///
/// ```text
/// capped = skill > 100 ? 100.0 : skill   (f64 で比較・保持)
/// value  = (f32)(fBarterBuyBase
///          - sqrt(200.0 - capped) * fBarterBuyMult
///          - ((disp - 50) / 10) * fBarterDispBase)
/// result = (f32)((f64)value * 0.01)
/// ```
///
/// 平方根と GMST の積は f64 のまま計算し、整数への切り捨ては
/// 一切入らない (好感度項の / 10 だけが整数除算)。
/// skill は呼び出し側が Barter のアクターバリューから供給し、
/// disp は商人の好感度。どちらのアクターの AV かは逆コンパイル
/// では確定しない (seam S6)。
pub fn merchant_buy_factor(skill: i32, disposition: i32, settings: &UiSettings) -> f32 {
    let capped: f64 = if skill as f64 > 100.0 { 100.0 } else { skill as f64 };
    let base = settings.get("fBarterBuyBase") as f64;
    let value = (base
        - (200.0 - capped).sqrt() * settings.get("fBarterBuyMult") as f64
        - disp_term(disposition) as f64 * settings.get("fBarterDispBase") as f64)
        as f32;
    (value as f64 * 0.01) as f32
}

/// 商人側の売却係数。原典の計算を要素単位で再現する:
///
/// ```text
/// t = skill > 100 ? 100.0 : skill   (f64)
/// t = sqrt(200.0 - t)
/// t = t * fBarterSellMult + fBarterSellBase
/// t = t + ((disp - 50) / 10) * fBarterDispBase
/// result = (f32)((f64)(f32)t * 0.01)
/// ```
///
/// 購入係数とは符号と項の順序が逆で、平方根は f64 のまま
/// 扱い、整数への切り捨ては入らない。
pub fn merchant_sell_factor(skill: i32, disposition: i32, settings: &UiSettings) -> f32 {
    let mut t: f64 = if skill as f64 > 100.0 { 100.0 } else { skill as f64 };
    t = 200.0 - t;
    t = t.sqrt();
    t *= settings.get("fBarterSellMult") as f64;
    t += settings.get("fBarterSellBase") as f64;
    t += disp_term(disposition) as f64 * settings.get("fBarterDispBase") as f64;
    let f = t as f32;
    (f as f64 * 0.01) as f32
}

/// コンディションによる価値調整。アドレス 0x005844d0 の関数 のリスティングそのまま:
///
/// ```text
/// cond = (f32)(cond_raw / 10.0)   (除数は f64 定数。double 除算後に f32 化)
/// if cond < 0 { cond = 10.0 }     (f32 定数)
/// cond = (f32)pow(cond, Exp)      (pow は double 演算後に f32 化)
/// adjusted = value * Base + value * (1 - Base) * Mult * cond   (f32 左結合)
/// if |adjusted| >= 1 { adjusted = round_mul(adjusted, 1.0) }
/// ```
///
/// `cond_raw` は アドレス 0x0047cf30 の関数 が返すコンディション値 (パーセント尺度)。
/// 体力を持たないアイテムでは負値が返り、その場合は上限の 10.0
/// (= 100% 相当) に置き換わって全額評価になる。ちょうど 0 の場合は
/// cond = 0 のまま (Base 項のみ) になる点も原典通り。
/// value <= 0 のときは曲線を適用せず入力をそのまま返す。
pub fn condition_adjusted_value(value: f32, cond_raw: f32, settings: &UiSettings) -> f32 {
    let mut result = value;
    if value > 0.0 {
        // 原典: scale = (float)(level / 10.0) — double 除算後に float 化。
        let mut cond = ((cond_raw as f64) / 10.0) as f32;
        if cond < 0.0 {
            cond = 10.0;
        }
        // 原典: scale = (float)pow(scale, 1.5f) — double pow 後に float 化。
        let cond_pow = ((cond as f64).powf(settings.get("fItemConditionValueExp") as f64)) as f32;
        let base = settings.get("fItemConditionValueBase");
        // 原典の結合順: value*Base + ((value*(1-Base))*Mult)*scale (全段 f32)。
        result = value * base
            + value * (1.0 - base) * settings.get("fItemConditionValueMult") * cond_pow;
    }
    // 原典: r = fabsf(result); if (r >= 1.0f) r = round_mul(result, 1.0)。
    if result.abs() >= 1.0 {
        result = conv::round_mul(result, 1.0);
    }
    result
}

/// 付呪アイテムの価値。アドレス 0x00585020 の関数:
/// base が 0 なら 0、そうでなければ
/// `base + fEnchantmentPointsMult * points + fEnchantmentEffectPointsMult * effect_points`。
pub fn enchanted_value(base: f32, points: f32, effect_points: f32, settings: &UiSettings) -> f32 {
    if base == 0.0 {
        return 0.0;
    }
    settings.get("fEnchantmentEffectPointsMult") * effect_points
        + settings.get("fEnchantmentPointsMult") * points
        + base
}

/// 価格の丸め。アドレス 0x0044a250 の関数:
/// `i = trunc(x)` とし、`i - x < 0` なら `i + 1` を float で返す
/// (正の非整数では切り上げ、整数ではそのまま)。
pub fn round_price(x: f32) -> f32 {
    let mut i = conv::ftol_trunc(x);
    if (i as f32 - x) < 0.0 {
        i += 1;
    }
    i as f32
}

/// 価格合成の分岐 (アドレス 0x0047d610 の関数 の param_4)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceBranch {
    /// param_4 != 0: 係数はアドレス 0x006f7710 の関数 (→ 0x00585530 の関数)。
    /// コンディション調整は掛からず、価格は素の価値を下回らない。
    A,
    /// param_4 == 0: 係数はアドレス 0x006f76d0 の関数 (→ 0x005855b0 の関数)。
    /// コンディション調整が掛かり、価格は素の価値と商人の所持金を上回らない。
    B,
}

/// アドレス 0x0047d610 の関数 の価格合成入力。
#[derive(Clone, Copy, Debug)]
pub struct PriceInput {
    /// アイテムの素の価値 (TESValueForm / 付呪込み)。
    pub value: f32,
    /// コンディション生値 (アドレス 0x0047cf30 の関数 相当、パーセント尺度)。
    /// 価値のみモードと分岐 B で使われる。
    pub cond_raw: f32,
    /// 係数関数へ渡す Barter スキル (seam S6)。
    pub factor_skill: i32,
    /// 好感度 (係数関数の disp 引数)。
    pub disposition: i32,
    /// 商人の所持金 (分岐 B の上限)。
    pub merchant_gold: i32,
}

/// 価値のみ (取引なし) の評価: コンディション調整後の価値。
pub fn appraised_value(value: f32, cond_raw: f32, settings: &UiSettings) -> f32 {
    condition_adjusted_value(value, cond_raw, settings)
}

/// 取引価格。アドレス 0x0047d610 の関数 の合成を再現する。
/// スクリプトイベントフック (アドレス 0x00543420 の関数, 引数 0x11) は seam S7
/// として未適用 (価格はフック前の値)。
pub fn barter_price(input: &PriceInput, branch: PriceBranch, settings: &UiSettings) -> f32 {
    let value = input.value;
    let price = match branch {
        PriceBranch::A => {
            let factor = merchant_buy_factor(input.factor_skill, input.disposition, settings);
            let mut p = round_price(factor * value);
            if p < value {
                p = value;
            }
            p
        }
        PriceBranch::B => {
            let factor = merchant_sell_factor(input.factor_skill, input.disposition, settings);
            let mut p = condition_adjusted_value(factor * value, input.cond_raw, settings);
            p = round_price(p);
            if p > value {
                p = value;
            }
            if (input.merchant_gold as f32) < p {
                p = input.merchant_gold as f32;
            }
            p
        }
    };
    if price <= 0.0 {
        0.0
    } else {
        price
    }
}

/// 商人の所持金への Master Trader パーク加算 (iPerkExtraBarterGoldMaster)。
/// パーク所持は呼び出し側が判定する。
pub fn merchant_gold_with_master_trader(base_gold: i32, has_perk: bool, settings: &UiSettings) -> i32 {
    if has_perk {
        base_gold + settings.get_int("iPerkExtraBarterGoldMaster")
    } else {
        base_gold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live_settings() -> UiSettings {
        // Fallout3.esm の実効値を反映した設定
        let mut s = UiSettings::with_static_defaults();
        s.set("fBarterBuyBase", 1.55);
        s.set("fBarterSellBase", 0.45);
        s.set("fBarterBuyMult", -0.45);
        s.set("fBarterSellMult", 0.45);
        s.set("fItemConditionValueBase", 0.0);
        s
    }

    #[test]
    fn skill_factors_match_known_game_values() {
        let s = live_settings();
        let (buy, sell) = skill_factors(0, &s);
        assert!((buy - 1.55).abs() < 1e-6);
        assert!((sell - 0.45).abs() < 1e-6);
        let (buy, sell) = skill_factors(100, &s);
        assert!((buy - 1.10).abs() < 1e-6);
        assert!((sell - 0.90).abs() < 1e-6);
        let (buy, sell) = skill_factors(50, &s);
        assert!((buy - 1.325).abs() < 1e-6);
        assert!((sell - 0.675).abs() < 1e-6);
    }

    #[test]
    fn merchant_factors_follow_listing() {
        let s = live_settings();
        // skill 0, disp 50: buy = 0.01 * (1.55 - sqrt(200) * -0.45 - 0)
        assert!((merchant_buy_factor(0, 50, &s) - 0.07913961).abs() < 1e-6);
        // skill 100, disp 50: buy = 0.01 * (1.55 - sqrt(100) * -0.45) = 0.0605
        assert!((merchant_buy_factor(100, 50, &s) - 0.0605).abs() < 1e-6);
        // sell skill 0 disp 50: 0.01 * (sqrt(200) * 0.45 + 0.45)
        assert!((merchant_sell_factor(0, 50, &s) - 0.06813961).abs() < 1e-6);
        // disp term: disp 100 -> (100-50)/10 = 5 -> buy -= 5 * 1.5 * 0.01
        assert!((merchant_buy_factor(0, 100, &s) - (0.07913961 - 0.075)).abs() < 1e-6);
    }

    #[test]
    fn condition_curve_live_values() {
        let s = live_settings();
        // cond_raw 100 -> cond 10 -> 10^1.5 * 0.0316 ~= 0.9993 -> ~full value
        let v = condition_adjusted_value(100.0, 100.0, &s);
        assert!((v - 100.0).abs() < 1.5, "got {v}");
        // cond_raw -1 (体力なし) -> cond 10 -> same
        let v2 = condition_adjusted_value(100.0, -1.0, &s);
        assert!((v2 - v).abs() < 1e-4);
        // cond_raw 0 -> cond 0 -> Base(0) のみ -> 0
        assert_eq!(condition_adjusted_value(100.0, 0.0, &s), 0.0);
        // cond_raw 50 -> cond 5 -> 5^1.5 * 0.0316 = 0.3533 -> 35 (丸め)
        assert_eq!(condition_adjusted_value(100.0, 50.0, &s), 35.0);
    }

    #[test]
    fn condition_curve_uses_double_div_and_pow() {
        // 005844d0: cond は double 除算→f32 化、pow は double→f32 化。
        // cond_raw = 0.097449906 (bits 0x3dc793d1), value=1, Base=0.25,
        // Mult=0.03162, Exp=1.5 では全段 f32 だと 0x3e8002fe になるが、
        // 正典の精度チェーンでは 0x3e8002fd になる (結果 < 1 で丸め無し)。
        let mut s = UiSettings::with_static_defaults();
        s.set("fItemConditionValueMult", 0.03162);
        let v = condition_adjusted_value(1.0, f32::from_bits(0x3dc793d1), &s);
        assert_eq!(v.to_bits(), 0x3e8002fd);
    }

    #[test]
    fn round_price_is_ceiling_for_fractions() {
        assert_eq!(round_price(46.55), 47.0);
        assert_eq!(round_price(46.0), 46.0);
        assert_eq!(round_price(0.4), 1.0);
        assert_eq!(round_price(0.0), 0.0);
        assert_eq!(round_price(-2.3), -2.0);
    }

    #[test]
    fn branch_b_caps_at_value_and_gold() {
        let s = live_settings();
        let input = PriceInput {
            value: 100.0,
            cond_raw: 100.0,
            factor_skill: 0,
            disposition: 50,
            merchant_gold: 5,
        };
        // sell factor 0.06813961 * 100 = 6.81 -> cond adj ~6.8 -> round 7 -> gold cap 5
        assert_eq!(barter_price(&input, PriceBranch::B, &s), 5.0);
    }
}
