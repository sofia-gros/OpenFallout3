//! UI 系 GMST (ゲーム設定) の解決。
//!
//! 原典の設定テーブルは {f32 値, 名前, 説明} の 12 バイト要素で、
//! 値スロットは名前ポインタの 4 バイト前にある (Phase 11c プローブで実測)。
//! 実行時の値はプラグインの GMST レコードが優先され、存在しない設定は
//! exe の静的デフォルトが生きる。本構造はその二層を再現する
//! (`fo3_combat::CombatSettings` と同型)。
//!
//! 静的デフォルトは Fallout3.exe の `.data` テーブル実測値。
//! Fallout3.esm が上書きする設定はコメントで区別する。

use std::collections::HashMap;

use fo3_esm::GmstValue;

/// インタラクション UI 系 GMST の解決済みビュー。
#[derive(Clone, Debug, Default)]
pub struct UiSettings {
    floats: HashMap<String, f32>,
    ints: HashMap<String, i32>,
}

/// exe 静的デフォルト (実測)。
const STATIC_FLOAT_DEFAULTS: &[(&str, f32)] = &[
    // ロックピック (消費者未発見のものは値のみ確定。STATUS の seam S9)
    ("fPickNumBase", 1.0),
    ("fPickNumMult", 0.1),
    ("fPickSpring1", 5.0),
    ("fPickSpring2", 4.0),
    ("fPickSpring3", 3.0),
    ("fPickSpring4", 2.0),
    ("fPickSpring5", 1.0),
    ("fPickLevelBase", 0.0),
    ("fPickLevelMult", 0.0),
    ("fLockSkillBase", 10.0),
    ("fLockSkillMult", 1.0),
    ("fLockLevelBase", 0.0),
    ("fLockLevelMult", -1.0),
    ("fLockPickQualityBase", 1.0),
    ("fLockPickQualityMult", 0.02),
    ("fLockPickBreakBase", 0.05),
    ("fLockPickBreakMult", -0.001),
    ("fLockTrapGoOffBase", 0.02),
    ("fLockTrapGoOffMult", -0.002),
    ("fPickBreakSecs", 1.0),
    ("fLeveledLockMult", 1.5),
    // ハッキング
    ("fHackLevelMult", 0.25),
    // 売買 (exe 静的値。Fallout3.esm が BuyBase 1.55 / SellBase 0.45 /
    // BuyMult -0.45 / SellMult 0.45 を上書きする)
    ("fBarterBuyBase", 1.5),
    ("fBarterSellBase", 0.5),
    ("fBarterBuyMult", -0.5),
    ("fBarterSellMult", 0.5),
    ("fBarterDispBase", 1.5),
    // Haggle 系はテーブルに存在するが原典内に消費者がいない (Oblivion の残滓)
    ("fBarterHaggleDispMult", 0.5),
    ("fBarterHaggleBase", 0.55),
    ("fBarterHaggleMax", 40.0),
    ("fBarterHaggleCurve", 1.0),
    ("fBarterDispositionMod", 0.01),
    // アイテム価値 (コンディション曲線 FUN_005844d0)
    // Fallout3.esm は fItemConditionValueBase を 0.0 に上書きする
    ("fItemConditionValueMult", 0.031599998474121094),
    ("fItemConditionValueBase", 0.25),
    ("fItemConditionValueExp", 1.5),
    // 付呪アイテム価値 (FUN_00585020)
    ("fEnchantmentPointsMult", 0.4000000059604645),
    ("fEnchantmentEffectPointsMult", 0.4000000059604645),
    // スキル導出ベース (Phase 9 の AV 導出と共有する原典設定)
    // Fallout3.esm は両者を 2.0 に上書きする
    ("fAVDSkillBarterBase", 3.0),
    ("fAVDSkillLockpickBase", 3.0),
    // 修理メニュー系 (本レーンの対象外だが同クラスタで実測したため併記)
    ("fRepairSkillBase", 4.0),
    ("fRepairSkillMax", 9.0),
];

/// exe 静的デフォルト (整数 GMST、実測)。
const STATIC_INT_DEFAULTS: &[(&str, i32)] = &[
    ("iLockLevelMaxVeryEasy", 0),
    ("iLockLevelMaxEasy", 25),
    ("iLockLevelMaxAverage", 50),
    ("iLockLevelMaxHard", 75),
    ("iLockLevelMaxVeryHard", 100),
    ("iLockLevelMaxImpossible", 255),
    // 鍵開けスイートスポット形状 (FUN_0065b860 が参照する 4 配列の
    // 実体)。exe .rdata のポインタ表 0x00f6aeb8/0x00f6aecc/
    // 0x00f6aee0/0x00f6aef4 が指す GameSetting スロットを、各設定の
    // 初期化関数 (0x00cd5bc0〜0x00cd5e34、ctor 0x0043b7f0 へ名前と
    // 値を push) から同定した実測値 (2026-12-17、exe 直接解析)。
    // pair_a = (iSweetSpotLengthMin/Max{band})、
    // pair_b = (iConcentricLengthMin/Max{band})。
    // 全帯域で Min == Max のためスキル割合の補間は定数になる。
    // Fallout3.esm に同名 GMST は存在しない (文字列全数調査済み)
    // ため exe 既定値がそのまま実効値。
    ("iSweetSpotLengthMinVeryEasy", 400),
    ("iSweetSpotLengthMaxVeryEasy", 400),
    ("iSweetSpotLengthMinEasy", 200),
    ("iSweetSpotLengthMaxEasy", 200),
    ("iSweetSpotLengthMinAverage", 100),
    ("iSweetSpotLengthMaxAverage", 100),
    ("iSweetSpotLengthMinHard", 50),
    ("iSweetSpotLengthMaxHard", 50),
    ("iSweetSpotLengthMinVeryHard", 25),
    ("iSweetSpotLengthMaxVeryHard", 25),
    ("iConcentricLengthMinVeryEasy", 200),
    ("iConcentricLengthMaxVeryEasy", 200),
    ("iConcentricLengthMinEasy", 200),
    ("iConcentricLengthMaxEasy", 200),
    ("iConcentricLengthMinAverage", 200),
    ("iConcentricLengthMaxAverage", 200),
    ("iConcentricLengthMinHard", 200),
    ("iConcentricLengthMaxHard", 200),
    ("iConcentricLengthMinVeryHard", 200),
    ("iConcentricLengthMaxVeryHard", 200),
    // Fallout3.esm は 20 に上書きする
    ("iXPRewardPickLock", 10),
    ("iHackingMinWords", 5),
    ("iHackingMaxWords", 20),
    ("iHackingInputRate", 20),
    ("iHackingOutputRate", 67),
    ("iHackingDumpRate", 500),
    ("iHackingFlashOnDuration", 750),
    ("iHackingFlashOffDuration", 500),
    // Fallout3.esm は 20 に上書きする
    ("iXPRewardHackComputer", 10),
    ("iBarterDispositionPenalty", -1),
    ("iPerkExtraBarterGoldMaster", 200),
];

impl UiSettings {
    /// GMST マップ (EDID -> 値) から構築する。マップに無い設定は静的デフォルト。
    pub fn from_gmst_map(map: &HashMap<String, GmstValue>) -> Self {
        let mut floats = HashMap::new();
        let mut ints = HashMap::new();
        for (name, value) in map {
            // EDID キーは大文字正規化して保持する (fo3_combat と同じ規約)。
            let key = name.to_ascii_uppercase();
            match value {
                GmstValue::Float(f) => {
                    floats.insert(key, *f);
                }
                GmstValue::Int(i) => {
                    ints.insert(key.clone(), *i);
                    floats.insert(key, *i as f32);
                }
                GmstValue::Bool(b) => {
                    floats.insert(key.clone(), if *b { 1.0 } else { 0.0 });
                    ints.insert(key, if *b { 1 } else { 0 });
                }
                GmstValue::String(_) => {}
            }
        }
        Self { floats, ints }
    }

    /// 空マップ = 静的デフォルトのみで構築する (原典の ESM 未読込状態に相当)。
    pub fn with_static_defaults() -> Self {
        Self::default()
    }

    /// 浮動小数点設定を取得する (マップ優先、無ければ静的デフォルト、最後は 0.0)。
    pub fn get(&self, name: &str) -> f32 {
        let key = name.to_ascii_uppercase();
        if let Some(v) = self.floats.get(&key) {
            return *v;
        }
        STATIC_FLOAT_DEFAULTS
            .iter()
            .find(|(n, _)| n.to_ascii_uppercase() == key)
            .map(|(_, v)| *v)
            .unwrap_or(0.0)
    }

    /// 整数設定を取得する。
    pub fn get_int(&self, name: &str) -> i32 {
        let key = name.to_ascii_uppercase();
        if let Some(v) = self.ints.get(&key) {
            return *v;
        }
        STATIC_INT_DEFAULTS
            .iter()
            .find(|(n, _)| n.to_ascii_uppercase() == key)
            .map(|(_, v)| *v)
            .unwrap_or(0)
    }

    /// テスト用: 値を直接上書きする。
    pub fn set(&mut self, name: &str, value: f32) {
        self.floats.insert(name.to_ascii_uppercase(), value);
    }

    /// テスト用: 整数値を直接上書きする。
    pub fn set_int(&mut self, name: &str, value: i32) {
        self.ints.insert(name.to_ascii_uppercase(), value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_defaults_match_exe_measurements() {
        let s = UiSettings::with_static_defaults();
        assert_eq!(s.get("fLockSkillBase"), 10.0);
        assert_eq!(s.get("fPickBreakSecs"), 1.0);
        assert_eq!(s.get("fHackLevelMult"), 0.25);
        assert_eq!(s.get("fBarterBuyBase"), 1.5);
        assert_eq!(s.get_int("iLockLevelMaxEasy"), 25);
        assert_eq!(s.get_int("iLockLevelMaxImpossible"), 255);
        assert_eq!(s.get_int("iHackingMaxWords"), 20);
    }

    #[test]
    fn esm_value_overrides_static_default() {
        let mut map = HashMap::new();
        map.insert("fBarterBuyBase".to_string(), GmstValue::Float(1.55));
        map.insert("iXPRewardPickLock".to_string(), GmstValue::Int(20));
        let s = UiSettings::from_gmst_map(&map);
        assert_eq!(s.get("fBarterBuyBase"), 1.55);
        assert_eq!(s.get_int("iXPRewardPickLock"), 20);
        // マップに無い設定は静的デフォルトのまま
        assert_eq!(s.get("fBarterSellBase"), 0.5);
    }
}
