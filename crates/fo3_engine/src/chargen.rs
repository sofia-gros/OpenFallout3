//! # キャラクター生成 (chargen) フロー状態機械 (Phase 9)
//!
//! 原典のキャラクター生成シーケンスを状態レベルでモデル化する。
//! 描画やメニュー操作は既存の `chargen_menu` (名前入力 / ShowRaceMenu) が
//! 担い、本モジュールは「どの段階で何が確定し、最終能力値がどう決まるか」
//! の遷移規則だけを持つ。
//!
//! 原典シーケンス:
//! 1. 誕生〜幼児期: 名前・性別・種族・容姿の確定 (プロローグ)。
//! 2. 1 歳: 絵本「You're S.P.E.C.I.A.L.」— 全能力 5 を基礎に 5 点を配分
//!    (各 1..10、合計 40 点)。
//! 3. 16 歳: G.O.A.T. — タグスキル 3 つを選択 (各 +15)。
//! 4. 19 歳: Vault 脱出直前の最終確認 — 名前/種族/SPECIAL/タグを
//!    やり直せる (原典の脱出時編集)。
//! 5. 確定: レベル 1 のキャラクターシートが能力値システムへ渡る。

use fo3_esm::actor_values::{derive_player_health, derive_skill_base, TAG_SKILL_BONUS};
use fo3_esm::FormId;

/// S.P.E.C.I.A.L. の基礎値 (全能力 5)。
pub const SPECIAL_BASE: u8 = 5;
/// 絵本で配分できる追加ポイント。
pub const SPECIAL_POINTS: u8 = 5;
/// タグスキルの選択数。
pub const TAG_COUNT: usize = 3;

/// chargen の段階。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChargenStage {
    /// 名前・性別・種族・容姿 (プロローグ)
    Identity,
    /// S.P.E.C.I.A.L. 配分 (1 歳の絵本)
    SpecialBook,
    /// G.O.A.T. タグ選択 (16 歳)
    Goat,
    /// 脱出直前の最終確認 (19 歳)。ここからのみ過去段階へ戻れる。
    FinalReview,
    /// 確定済み
    Complete,
}

/// chargen のエラー。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChargenError {
    /// ポイント不足 / 範囲外の配分
    InvalidSpecial,
    /// タグが上限を超えた
    TooManyTags,
    /// その段階では許可されない操作
    WrongStage,
    /// 前提が満たされず次へ進めない
    Incomplete,
}

/// 確定したキャラクターシート (レベル 1)。
#[derive(Clone, Debug, PartialEq)]
pub struct CharacterSheet {
    pub name: String,
    pub female: bool,
    pub race: FormId,
    /// S.P.E.C.I.A.L. (Str, Per, End, Cha, Int, Agi, Luc)
    pub special: [u8; 7],
    /// スキル値 14 種 (AV インデックス 32..45 順)
    pub skills: [u8; 14],
    /// タグスキル (AV インデックス)
    pub tag_skills: Vec<u32>,
    /// 基礎体力 (プレイヤー式で導出)
    pub health: f32,
    /// レベル (確定時点では 1)
    pub level: u32,
}

/// キャラクター生成の状態機械。
#[derive(Clone, Debug)]
pub struct ChargenState {
    pub stage: ChargenStage,
    pub name: String,
    pub female: bool,
    pub race: FormId,
    /// S.P.E.C.I.A.L. (Str, Per, End, Cha, Int, Agi, Luc)
    pub special: [u8; 7],
    /// 未配分の SPECIAL ポイント
    pub points_remaining: u8,
    /// 選択済みタグスキル (AV インデックス 32..45)
    pub tag_skills: Vec<u32>,
}

impl Default for ChargenState {
    fn default() -> Self {
        Self {
            stage: ChargenStage::Identity,
            name: String::new(),
            female: false,
            race: FormId(0),
            special: [SPECIAL_BASE; 7],
            points_remaining: SPECIAL_POINTS,
            tag_skills: Vec::new(),
        }
    }
}

impl ChargenState {
    pub fn new() -> Self {
        Self::default()
    }

    /// SPECIAL を 1 増減する。基礎 5 未満への引き下げでポイントを回収し、
    /// 上限 10 / 下限 1 / 残ポイントの範囲でのみ成功する。
    pub fn adjust_special(&mut self, attr: usize, delta: i32) -> Result<(), ChargenError> {
        if self.stage != ChargenStage::SpecialBook && self.stage != ChargenStage::FinalReview {
            return Err(ChargenError::WrongStage);
        }
        if attr >= 7 {
            return Err(ChargenError::InvalidSpecial);
        }
        let cur = self.special[attr] as i32;
        let next = cur + delta;
        if !(1..=10).contains(&next) {
            return Err(ChargenError::InvalidSpecial);
        }
        if delta > 0 && (delta as u8) > self.points_remaining {
            return Err(ChargenError::InvalidSpecial);
        }
        self.special[attr] = next as u8;
        if delta > 0 {
            self.points_remaining -= delta as u8;
        } else {
            self.points_remaining += (-delta) as u8;
        }
        Ok(())
    }

    /// タグスキルの選択/解除 (32..45 のみ、最大 3 つ)。
    pub fn toggle_tag(&mut self, skill_av: u32) -> Result<(), ChargenError> {
        if self.stage != ChargenStage::Goat && self.stage != ChargenStage::FinalReview {
            return Err(ChargenError::WrongStage);
        }
        if !(32..=45).contains(&skill_av) {
            return Err(ChargenError::InvalidSpecial);
        }
        if let Some(pos) = self.tag_skills.iter().position(|t| *t == skill_av) {
            self.tag_skills.remove(pos);
            return Ok(());
        }
        if self.tag_skills.len() >= TAG_COUNT {
            return Err(ChargenError::TooManyTags);
        }
        self.tag_skills.push(skill_av);
        Ok(())
    }

    /// 次段階へ進めるか。
    pub fn can_advance(&self) -> bool {
        match self.stage {
            ChargenStage::Identity => !self.name.is_empty() && self.race.0 != 0,
            ChargenStage::SpecialBook => self.points_remaining == 0,
            ChargenStage::Goat => self.tag_skills.len() == TAG_COUNT,
            ChargenStage::FinalReview => true,
            ChargenStage::Complete => false,
        }
    }

    /// 次段階へ進む。
    pub fn advance(&mut self) -> Result<(), ChargenError> {
        if !self.can_advance() {
            return Err(ChargenError::Incomplete);
        }
        self.stage = match self.stage {
            ChargenStage::Identity => ChargenStage::SpecialBook,
            ChargenStage::SpecialBook => ChargenStage::Goat,
            ChargenStage::Goat => ChargenStage::FinalReview,
            ChargenStage::FinalReview => ChargenStage::Complete,
            ChargenStage::Complete => return Err(ChargenError::WrongStage),
        };
        Ok(())
    }

    /// 脱出時編集: FinalReview からのみ過去段階へ戻れる (原典仕様)。
    pub fn return_to(&mut self, stage: ChargenStage) -> Result<(), ChargenError> {
        if self.stage != ChargenStage::FinalReview {
            return Err(ChargenError::WrongStage);
        }
        match stage {
            ChargenStage::Identity
            | ChargenStage::SpecialBook
            | ChargenStage::Goat
            | ChargenStage::FinalReview => {
                self.stage = stage;
                Ok(())
            }
            ChargenStage::Complete => Err(ChargenError::WrongStage),
        }
    }

    /// 編集段階から最終確認へ戻る (脱出時編集の往復)。
    pub fn finish_editing(&mut self) -> Result<(), ChargenError> {
        if self.stage == ChargenStage::FinalReview || self.stage == ChargenStage::Complete {
            return Err(ChargenError::WrongStage);
        }
        if !self.can_advance() {
            return Err(ChargenError::Incomplete);
        }
        self.stage = ChargenStage::FinalReview;
        Ok(())
    }

    /// レベル 1 のスキル値を導出する (基礎式 + タグ +15)。
    pub fn derived_skills(&self) -> [u8; 14] {
        let mut out = [0u8; 14];
        for (i, v) in out.iter_mut().enumerate() {
            let base = derive_skill_base(i, &self.special);
            let tagged = self.tag_skills.contains(&(32 + i as u32));
            *v = if tagged {
                base.saturating_add(TAG_SKILL_BONUS as u8)
            } else {
                base
            };
        }
        out
    }

    /// 確定してキャラクターシートを生成する。
    pub fn finalize(&self) -> Result<CharacterSheet, ChargenError> {
        if self.stage != ChargenStage::FinalReview && self.stage != ChargenStage::Complete {
            return Err(ChargenError::Incomplete);
        }
        Ok(CharacterSheet {
            name: self.name.clone(),
            female: self.female,
            race: self.race,
            special: self.special,
            skills: self.derived_skills(),
            tag_skills: self.tag_skills.clone(),
            health: derive_player_health(100, self.special[2], 1),
            level: 1,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready_state() -> ChargenState {
        let mut s = ChargenState::new();
        s.name = "Albert".to_string();
        s.race = FormId(0x0000_0019);
        s.advance().unwrap();
        // 全ポイントを Strength へ (5 -> 10)
        s.adjust_special(0, 5).unwrap();
        s.advance().unwrap();
        s.toggle_tag(41).unwrap(); // SmallGuns
        s.toggle_tag(36).unwrap(); // Lockpick
        s.toggle_tag(39).unwrap(); // Repair
        s.advance().unwrap();
        s
    }

    #[test]
    fn full_flow_produces_sheet() {
        let mut s = ready_state();
        assert_eq!(s.stage, ChargenStage::FinalReview);
        let sheet = s.finalize().unwrap();
        assert_eq!(sheet.special[0], 10);
        // SmallGuns: 支配能力 Agility 5 -> 2 + 10 + ceil(5/2)=3 -> 15、タグ +15 = 30
        assert_eq!(sheet.skills[9], 30);
        // Barter (非タグ): Cha 5 -> 15
        assert_eq!(sheet.skills[0], 15);
        // 体力: 100 + 20*End(5) + 10*0 = 200
        assert_eq!(sheet.health, 200.0);
        s.advance().unwrap();
        assert_eq!(s.stage, ChargenStage::Complete);
    }

    #[test]
    fn special_pool_enforced() {
        let mut s = ChargenState::new();
        s.name = "X".to_string();
        s.race = FormId(0x19);
        s.advance().unwrap();
        assert!(s.adjust_special(0, 5).is_ok());
        // プール枯渇後の増加は不可
        assert_eq!(s.adjust_special(1, 1), Err(ChargenError::InvalidSpecial));
        // 上限 10 を超える増加は不可
        assert_eq!(s.adjust_special(0, 1), Err(ChargenError::InvalidSpecial));
        // 引き下げで回収できる
        assert!(s.adjust_special(0, -2).is_ok());
        assert_eq!(s.points_remaining, 2);
        // 未配分では次へ進めない
        assert_eq!(s.advance(), Err(ChargenError::Incomplete));
    }

    #[test]
    fn tag_limit_and_exit_edit() {
        let mut s = ready_state();
        // FinalReview から G.O.A.T. へ戻れる
        s.return_to(ChargenStage::Goat).unwrap();
        assert_eq!(s.toggle_tag(32), Err(ChargenError::TooManyTags));
        s.toggle_tag(41).unwrap(); // 解除
        s.toggle_tag(32).unwrap(); // Barter を代わりに選択
        s.finish_editing().unwrap();
        assert_eq!(s.stage, ChargenStage::FinalReview);
        // Complete 後は戻れない
        s.advance().unwrap();
        assert_eq!(s.return_to(ChargenStage::Goat), Err(ChargenError::WrongStage));
    }
}
