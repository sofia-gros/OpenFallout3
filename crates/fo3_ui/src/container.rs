//! コンテナ / ルートのインタラクションモデル (データ/ロジック層)。
//!
//! 原典ではコンテナ画面 (container_menu.xml) が TESObjectCONT の内容と
//! 参照側の所有権・錠前 (`LockData`) を扱う。ここでは画面描画ではなく
//! 受け渡しの規則だけをモデル化する:
//!
//! - 錠前が掛かったコンテナは解錠されるまで開けない
//!   (解錠判定は [`crate::lockpick`] のゲートを使う)。
//! - 所有権のあるコンテナから、所有者でも味方でもないアクターが
//!   アイテムを取ると窃盗 (crime) になる。
//! - スタック単位の出し入れと全取り。
//!
//! アイテムの価値評価は [`crate::barter`] の価格モデルと共有する。

use crate::lockpick;
use crate::settings::UiSettings;

/// フォーム ID と個数のスタック。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemStack {
    pub form_id: u32,
    pub count: u32,
}

/// コンテナの錠前状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockState {
    /// 錠前なし。
    None,
    /// 施錠中 (錠前レベルは LOCK データの生値)。
    Locked { level: i32 },
    /// 解錠済み。
    Unlocked,
}

/// コンテナモデル。
#[derive(Clone, Debug, Default)]
pub struct Container {
    pub stacks: Vec<ItemStack>,
    pub lock: LockState,
    /// 所有者フォーム ID (NPC/ファクション)。None なら無主。
    pub owner: Option<u32>,
    /// 公共コンテナ (誰でも自由に使える) か。
    pub is_public: bool,
}

/// 受け渡しエラー。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferError {
    /// 施錠中。
    Locked,
    /// 要求数が在庫を超える。
    InsufficientCount,
    /// スキル不足で解錠できない (必要スキル)。
    SkillTooLow { required: i32 },
}

/// 取り出しの結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TakeOutcome {
    /// 実際に移動した個数。
    pub moved: u32,
    /// 窃盗になったか。
    pub crime: bool,
}

impl Container {
    pub fn new() -> Self {
        Self::default()
    }

    /// 在庫数を引く。
    pub fn count_of(&self, form_id: u32) -> u32 {
        self.stacks
            .iter()
            .filter(|s| s.form_id == form_id)
            .map(|s| s.count)
            .sum()
    }

    /// 施錠中か。
    pub fn is_locked(&self) -> bool {
        matches!(self.lock, LockState::Locked { .. })
    }

    /// 解錠を試みる。スキルゲートは lockpick モデルに従う。
    /// 成功したら Unlocked になる。
    pub fn try_unlock(&mut self, skill: i32, settings: &UiSettings) -> Result<(), TransferError> {
        match self.lock {
            LockState::Locked { level } => match lockpick::gate(level, skill, settings) {
                lockpick::LockGate::Allowed { .. } => {
                    self.lock = LockState::Unlocked;
                    Ok(())
                }
                lockpick::LockGate::SkillTooLow { required, .. } => {
                    Err(TransferError::SkillTooLow { required })
                }
            },
            _ => Ok(()),
        }
    }

    /// 強制解錠 (Force Lock) の成否を反映する。
    pub fn force_unlocked(&mut self) {
        if self.is_locked() {
            self.lock = LockState::Unlocked;
        }
    }

    /// アイテムを入れる (常時可能。施錠中でも原典は入れる操作を許す
    /// 画面遷移ではないため、モデルでは在庫操作として扱う)。
    pub fn put(&mut self, form_id: u32, count: u32) {
        if count == 0 {
            return;
        }
        if let Some(s) = self.stacks.iter_mut().find(|s| s.form_id == form_id) {
            s.count += count;
        } else {
            self.stacks.push(ItemStack { form_id, count });
        }
    }

    /// アイテムを取り出す。
    ///
    /// `actor_is_owner_or_friend` が false で所有権がある (かつ公共でない)
    /// コンテナからの取り出しは窃盗になる。
    pub fn take(
        &mut self,
        form_id: u32,
        count: u32,
        actor_is_owner_or_friend: bool,
    ) -> Result<TakeOutcome, TransferError> {
        if self.is_locked() {
            return Err(TransferError::Locked);
        }
        let have = self.count_of(form_id);
        if count > have {
            return Err(TransferError::InsufficientCount);
        }
        self.remove_unchecked(form_id, count);
        let crime = self.owner.is_some() && !self.is_public && !actor_is_owner_or_friend;
        Ok(TakeOutcome {
            moved: count,
            crime,
        })
    }

    /// 全アイテムを取り出す。戻り値は移動したスタック一覧と窃盗フラグ。
    pub fn take_all(&mut self, actor_is_owner_or_friend: bool) -> Result<(Vec<ItemStack>, bool), TransferError> {
        if self.is_locked() {
            return Err(TransferError::Locked);
        }
        let crime = self.owner.is_some() && !self.is_public && !actor_is_owner_or_friend && !self.stacks.is_empty();
        let taken = std::mem::take(&mut self.stacks);
        Ok((taken, crime))
    }

    fn remove_unchecked(&mut self, form_id: u32, count: u32) {
        let mut remaining = count;
        self.stacks.retain_mut(|s| {
            if s.form_id != form_id || remaining == 0 {
                return true;
            }
            let take = s.count.min(remaining);
            s.count -= take;
            remaining -= take;
            s.count > 0
        });
    }
}

impl Default for LockState {
    fn default() -> Self {
        LockState::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> UiSettings {
        UiSettings::with_static_defaults()
    }

    #[test]
    fn locked_container_blocks_take() {
        let mut c = Container {
            lock: LockState::Locked { level: 30 },
            ..Default::default()
        };
        c.put(0xF, 10);
        assert_eq!(c.take(0xF, 1, true), Err(TransferError::Locked));
        // スキル 20 < 必要 50 (バンド 2)
        assert_eq!(
            c.try_unlock(20, &settings()),
            Err(TransferError::SkillTooLow { required: 50 })
        );
        assert_eq!(c.try_unlock(50, &settings()), Ok(()));
        assert_eq!(
            c.take(0xF, 4, true),
            Ok(TakeOutcome {
                moved: 4,
                crime: false
            })
        );
        assert_eq!(c.count_of(0xF), 6);
    }

    #[test]
    fn owned_container_take_is_crime() {
        let mut c = Container {
            owner: Some(0x1234),
            ..Default::default()
        };
        c.put(0xA, 2);
        let out = c.take(0xA, 1, false).unwrap();
        assert!(out.crime);
        let out = c.take(0xA, 1, true).unwrap();
        assert!(!out.crime);
    }

    #[test]
    fn take_all_and_insufficient() {
        let mut c = Container::new();
        c.put(0x1, 3);
        c.put(0x2, 5);
        assert_eq!(c.take(0x1, 4, true), Err(TransferError::InsufficientCount));
        let (taken, crime) = c.take_all(true).unwrap();
        assert_eq!(taken.len(), 2);
        assert!(!crime);
        assert_eq!(c.count_of(0x2), 0);
    }
}
