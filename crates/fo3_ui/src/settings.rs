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

// 設定項目リストへの追加と、設定所有者の生成系。

/// 設定項目。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub a1: i32,
    pub id: i32,
    pub packed: u32,
    pub ptr: usize,
}

/// 設定リスト: プール件数と次回 ID を持つ追加専用リスト。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingList {
    pub items: Vec<Setting>,
    pub pool_count: usize,
    pub next_id: i32,
}

/// 色パッキング（両 VA 共通の式）。
fn pack_color(a2: i32, a3: i32, a4: i32) -> u32 {
    ((a2 << 24) | ((a3 & 0xff) << 16) | ((a4 & 0xff) << 8) | 0xff) as u32
}

/// VA 00627510: idx を next_id で下限し、パック済み色で項目を追加する。
pub fn setting_add_7510(l: &mut SettingList, a1: i32, a2: i32, a3: i32, a4: i32, mut idx: i32) {
    if idx < l.next_id {
        idx = l.next_id;
    }
    let o = Setting {
        a1,
        id: idx,
        packed: pack_color(a2, a3, a4),
        ptr: 0,
    };
    l.items.push(o);
    l.pool_count += 1;
    idx += 1;
    l.next_id = idx;
}

/// VA 00627410: ポインタ付き項目の追加。ポインタが無い場合はグローバルシームを 0 にする。
/// 書き込み先ワード（ポインタ先のワード、無い場合はフォールバック先ワード）が 0 のとき、
/// パック済み色を書き込む。トレースでは読み出し後の代入として現れるため書き戻しとして解釈した。
pub fn setting_add_7410(
    l: &mut SettingList,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    p: Option<usize>,
    p_word: Option<&mut u32>,
    fallback_word: &mut u32,
    idx: i32,
    global_zero: &mut u32,
) {
    if p.is_none() {
        *global_zero = 0;
    }
    let word_is_zero = match &p_word {
        Some(w) => **w == 0,
        None => true,
    };
    if p.is_none() || word_is_zero {
        let v = pack_color(a2, a3, a4);
        match p_word {
            Some(w) => *w = v,
            None => *fallback_word = v,
        }
    }
    let o = Setting {
        a1,
        id: idx,
        packed: 0,
        ptr: p.unwrap_or(0),
    };
    l.items.push(o);
    l.pool_count += 1;
    l.next_id = idx + 1;
}

/// VA 0062b540 の所有者フィールド。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Owner246 {
    pub f00c: i32,
    pub f004: i32,
    pub f008: i32,
    pub f018: i32,
    pub f010: i32,
    pub f014: i32,
    pub f039: i32,
    pub f000: i32,
    pub f024: i32,
    pub f038: i32,
    pub f01c: i32,
    pub f02c: i32,
    pub f030: usize,
    pub f034: usize,
    pub f03a: i32,
    pub f03c: i32,
    pub path_zeroed: bool,
    pub object_created: bool,
}

/// VA 0062b540: フィールド初期化。read_setting: 設定読みシーム。
/// g030 / g034: グローバル定数シーム。zero_path: パス領域零化シーム (path, 0, 260)。
pub fn owner246_init<R: FnMut() -> f32, Z: FnMut()>(
    read_setting: &mut R,
    g030: usize,
    g034: usize,
    zero_path: &mut Z,
) -> Owner246 {
    let mut o = Owner246::default();
    o.f00c = 0;
    o.f004 = 0;
    o.f008 = 0;
    o.f018 = 0;
    o.f010 = 0;
    o.f014 = 0;
    o.f039 = 0;
    o.f000 = 0;
    o.f024 = 0;
    o.f038 = 0;
    o.f01c = 0;
    let value = read_setting();
    o.f02c = value as i32 + 3;
    o.f030 = g030;
    o.f034 = g034;
    o.f03a = 0;
    o.f03c = 0;
    zero_path();
    o.path_zeroed = true;
    o
}

/// VA 0062a6e0: オブジェクト生成シームで所有者のオブジェクトを作る。
pub fn owner246_make_object<N: FnMut()>(o: &mut Owner246, new_object: &mut N) {
    new_object();
    o.object_created = true;
}

/// VA 0062b5d0: 未生成かつ create が真なら、確保シーム成功時に初期化＋オブジェクト生成を行う。
/// alloc: 確保シーム（成功で true）。init: 0062b540 相当。new_object: 0062a6e0 の生成シーム。
/// 確保失敗時はトレース上ヌル参照となる（未定義動作）ため、生成呼び出しを行わない。
pub fn owner246_get_or_create<'a, A: FnMut() -> bool, N: FnMut()>(
    slot: &'a mut Option<Owner246>,
    create: bool,
    alloc: &mut A,
    init: &mut dyn FnMut() -> Owner246,
    new_object: &mut N,
) -> Option<&'a mut Owner246> {
    if slot.is_none() && create {
        if alloc() {
            let mut o = init();
            owner246_make_object(&mut o, new_object);
            *slot = Some(o);
        } else {
            *slot = None;
        }
    }
    slot.as_mut()
}
