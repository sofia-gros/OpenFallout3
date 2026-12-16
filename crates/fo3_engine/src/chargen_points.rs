//! # SPECIAL 配分とタグ選択の状態モデル
//! (SPECIALBookMenu / CharGenMenu のページ mechanics)
//!
//! SPECIALBookMenu と CharGenMenu の SPECIAL ページは、どちらも
//! 「プレイヤーの SPECIAL を合計目標値に一致させる配分」を編集する
//! 同一の mechanics を持つため、本モジュールの
//! [`SpecialDistribution`] を共有する。タグページは
//! [`TagSelection`] が担う。提示 (描画) は殻側とタイルレンダラー
//! (XML 駆動) の管轄で、本モジュールは状態と遷移だけを持つ。
//!
//! 根拠 (出荷データ):
//! - SPECIALBookMenu: `menus\specialbookmenu.xml` (Fallout - Misc.bsa)。
//!   操作子は next_page / previous_page / increase_value /
//!   decrease_value / exit_menu / index_up / index_down で、項目の
//!   文字列と値はエンジンが供給する。メニュー種別は 1060
//!   (fo3_ui `SpecialBookMenuState` の実証定数)。
//! - 発火: CG01SpecialBookSCRIPT (0x0002ECB9) の OnActivate が
//!   `ssbmp 40` を呼ぶ (SCPT 実測)。引数 40 が合計目標値。
//! - CharGenMenu: `menus\chargen\char_gen_menu.xml`。ユーザートレイト
//!   `_CurrPoints` (配分済み) / `_MaxPoints` (配分上限) / `_OnlyAdd`
//!   (真なら基礎値未満へ下げない) を持ち、Done ボタンは
//!   `_CurrPoints == _MaxPoints` のときだけ有効 (XML の eq 条件が
//!   実証)。左矢印 (減少) は `_OnlyAdd` が偽なら基礎値未満も許す。
//!   メニュー種別は 1048 (fo3_ui `CharGenMenuState`)。
//! - 発火: Vault101ExitScript (0x0005CF93) の GameMode が
//!   `SetSPECIALPoints 40` / `SetTagSkills 3` を呼ぶ (SCPT 実測)。
//! - SPECIAL の基礎値は各 5 (CG00 の抽象モデル chargen.rs と同一の
//!   実測前提: 7 項目 × 5 = 35、ssbmp の目標 40 = +5 点の配分)。
//!   範囲は各 1..=10。
//! - AV インデックスとスキル名は fo3_esm::actor_values の
//!   AV_INDEX_TABLE (実 SCDA/SCTX 相関投票で確定) から引く。
//!   タグ効果は同モジュールの TAG_SKILL_BONUS (+15)。

use fo3_esm::actor_values::{AV_INDEX_TABLE, SPECIAL_AV_INDICES};
use fo3_esm::FormId;
use fo3_script::ScriptVm;

/// プレイヤー参照の FormID (AV ストアのキー)。
const PLAYER: FormId = FormId(0x00000014);
/// SPECIAL 基礎値 (未記録時の chargen 基礎)。
const SPECIAL_BASE: i32 = 5;
/// SPECIAL 各項目の下限・上限。
const SPECIAL_MIN: i32 = 1;
const SPECIAL_MAX: i32 = 10;
/// スキル AV インデックスの範囲 (AV_INDEX_TABLE の 32..=45)。
const SKILL_AV_RANGE: std::ops::RangeInclusive<u32> = 32..=45;

/// AV インデックスから表示名 (AVIF 由来の SCTX 表記) を引く。
pub fn av_display_name(av_index: u32) -> Option<&'static str> {
    AV_INDEX_TABLE
        .iter()
        .find(|(_, idx)| *idx == av_index)
        .map(|(name, _)| *name)
}

/// SPECIAL 配分の状態 (SPECIALBookMenu / CharGenMenu SPECIAL ページ共用)。
#[derive(Clone, Debug, PartialEq)]
pub struct SpecialDistribution {
    /// SPECIAL 7 項目の現在値 (Str, Per, End, Cha, Int, Agi, Luc の順)。
    pub values: [i32; 7],
    /// 合計目標値 (ssbmp / SetSPECIALPoints の引数)。
    pub target_total: i32,
    /// 現在選択中の項目インデックス (0..7)。
    pub selected: usize,
    /// 開始時点の値 (only_add 時の減少下限)。
    pub base_values: [i32; 7],
    /// 真なら開始時点の値未満へ下げない (char_gen_menu.xml の
    /// _OnlyAdd トレイト)。AddSpecialPoints (Intense Training
    /// パーク) のページがこの形: 追加点だけを配る。
    pub only_add: bool,
}

impl SpecialDistribution {
    /// プレイヤーの現在 SPECIAL から初期化する。AV ストア
    /// (SCDA のインデックスキー保存) に記録がある項目はその値を、
    /// 無い項目は chargen 基礎値 5 を使う。
    pub fn from_vm(vm: &ScriptVm, target_total: i32) -> Self {
        let mut values = [SPECIAL_BASE; 7];
        if let Some(map) = vm.actor_values_by_index.get(&PLAYER) {
            for (i, av) in SPECIAL_AV_INDICES.iter().enumerate() {
                if let Some(v) = map.get(&(*av as u16)) {
                    values[i] = (*v as i32).clamp(SPECIAL_MIN, SPECIAL_MAX);
                }
            }
        }
        Self {
            values,
            target_total,
            selected: 0,
            base_values: values,
            only_add: false,
        }
    }

    /// AddSpecialPoints 用: 現在の合計 + extra を目標とし、開始値
    /// 未満へは下げない (only_add)。実スクリプト: クエスト Generic
    /// (0x000038B2) のステージ 101-110 が Intense Training パークの
    /// ランクごとに `AddSpecialPoints 1` を呼ぶ。
    pub fn for_add(vm: &ScriptVm, extra: i32) -> Self {
        let mut dist = Self::from_vm(vm, 0);
        dist.target_total = dist.assigned() + extra.max(0);
        dist.only_add = true;
        dist
    }

    /// 配分済み合計。
    pub fn assigned(&self) -> i32 {
        self.values.iter().sum()
    }

    /// 未配分の点数 (負にはならない: 増加はこの範囲でのみ許可する)。
    pub fn remaining(&self) -> i32 {
        self.target_total - self.assigned()
    }

    /// 全点配分済みか。CharGenMenu の Done 有効条件
    /// (_CurrPoints == _MaxPoints) と同じ意味論。
    pub fn is_complete(&self) -> bool {
        self.remaining() == 0
    }

    /// 選択中の項目を +1 する (上限 10、未配分点がある場合のみ)。
    pub fn increase(&mut self) {
        if self.remaining() > 0 && self.values[self.selected] < SPECIAL_MAX {
            self.values[self.selected] += 1;
        }
    }

    /// 選択中の項目を -1 する (下限 1)。基礎値未満への減少も許す
    /// (char_gen_menu.xml の _OnlyAdd 偽の場合の意味論。SPECIAL
    /// ブック側の XML には _OnlyAdd トレイトが無い)。only_add の
    /// ページでは開始値が下限になる。
    pub fn decrease(&mut self) {
        let floor = if self.only_add {
            self.base_values[self.selected]
        } else {
            SPECIAL_MIN
        };
        if self.values[self.selected] > floor {
            self.values[self.selected] -= 1;
        }
    }

    /// 選択を次の項目へ (ページ送り / index_down 相当)。
    pub fn select_next(&mut self) {
        self.selected = (self.selected + 1) % 7;
    }

    /// 選択を前の項目へ (ページ戻し / index_up 相当)。
    pub fn select_prev(&mut self) {
        self.selected = (self.selected + 6) % 7;
    }

    /// 確定: プレイヤーの SPECIAL を両 AV ストアへ書く。
    /// SCDA 経路の正本は actor_values_by_index (インデックスキー)。
    /// テキスト経路 (functions/stats.rs の SetActorValue) が
    /// `{fid}.av.{name}` と `{fid}.baseav.{name}` の両キーを書く
    /// 規約に合わせ、locals 側へも同名キーで写す。
    pub fn commit(&self, vm: &mut ScriptVm) {
        for (i, av) in SPECIAL_AV_INDICES.iter().enumerate() {
            let v = self.values[i] as f64;
            vm.actor_values_by_index
                .entry(PLAYER)
                .or_default()
                .insert(*av as u16, v);
            if let Some(name) = av_display_name(*av) {
                let lower = name.to_ascii_lowercase();
                // locals は f32 保存 (ScriptVm の規約)。
                vm.locals
                    .insert(format!("{:08X}.av.{}", PLAYER.0, lower), v as f32);
                vm.locals
                    .insert(format!("{:08X}.baseav.{}", PLAYER.0, lower), v as f32);
            }
        }
        println!(
            "[ChargenPoints] SPECIAL 確定: {:?} (合計 {})",
            self.values,
            self.assigned()
        );
    }
}

/// タグスキル選択の状態 (CharGenMenu タグページ)。
#[derive(Clone, Debug, PartialEq)]
pub struct TagSelection {
    /// 選択肢のスキル AV インデックス列 (AV_INDEX_TABLE 順)。
    pub skills: Vec<u32>,
    /// タグ指定済みのスキル AV インデックス列。
    pub selected: Vec<u32>,
    /// タグ指定すべき個数 (SetTagSkills の引数)。
    pub required: usize,
    /// 現在のカーソル行 (0..skills.len() がスキル行、skills.len() が
    /// [DONE] 行。RaceSex モードの [DONE] 行と同じ提示規約)。
    pub cursor: usize,
}

impl TagSelection {
    /// VM の現在のタグ指定を引き継いで初期化する。
    pub fn from_vm(vm: &ScriptVm, required: usize) -> Self {
        let skills: Vec<u32> = AV_INDEX_TABLE
            .iter()
            .map(|(_, idx)| *idx)
            .filter(|idx| SKILL_AV_RANGE.contains(idx))
            .collect();
        let selected: Vec<u32> = vm
            .player_tag_skills
            .iter()
            .copied()
            .filter(|av| skills.contains(av))
            .take(required)
            .collect();
        Self {
            skills,
            selected,
            required,
            cursor: 0,
        }
    }

    /// カーソルが [DONE] 行にあるか。
    pub fn cursor_on_done(&self) -> bool {
        self.cursor >= self.skills.len()
    }

    /// カーソルを上へ (スキル行と [DONE] 行の間を循環)。
    pub fn cursor_up(&mut self) {
        let rows = self.skills.len() + 1;
        self.cursor = (self.cursor + rows - 1) % rows;
    }

    /// カーソルを下へ。
    pub fn cursor_down(&mut self) {
        let rows = self.skills.len() + 1;
        self.cursor = (self.cursor + 1) % rows;
    }

    /// カーソル行のスキルのタグ指定を反転する。指定数が上限に
    /// 達している場合は追加しない (解除は常時可能)。
    pub fn toggle_current(&mut self) {
        if self.cursor_on_done() {
            return;
        }
        let av = self.skills[self.cursor];
        if let Some(pos) = self.selected.iter().position(|&s| s == av) {
            self.selected.remove(pos);
        } else if self.selected.len() < self.required {
            self.selected.push(av);
        }
    }

    /// 指定数が満たされたか (CharGenMenu の Done 有効条件)。
    pub fn is_complete(&self) -> bool {
        self.selected.len() == self.required
    }

    /// 確定: タグ指定を VM へ書く。
    pub fn commit(&self, vm: &mut ScriptVm) {
        vm.player_tag_skills = self.selected.clone();
        println!(
            "[ChargenPoints] タグスキル確定: {:?}",
            self.selected
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vm_with_special(values: [i32; 7]) -> ScriptVm {
        let mut vm = ScriptVm::default();
        let mut map = std::collections::HashMap::new();
        for (i, av) in SPECIAL_AV_INDICES.iter().enumerate() {
            map.insert(*av as u16, values[i] as f64);
        }
        vm.actor_values_by_index.insert(PLAYER, map);
        vm
    }

    #[test]
    fn fresh_player_starts_at_base_five() {
        let vm = ScriptVm::default();
        let dist = SpecialDistribution::from_vm(&vm, 40);
        assert_eq!(dist.values, [5; 7]);
        assert_eq!(dist.assigned(), 35);
        assert_eq!(dist.remaining(), 5);
        assert!(!dist.is_complete());
    }

    #[test]
    fn distribution_respects_bounds_and_total() {
        let vm = ScriptVm::default();
        let mut dist = SpecialDistribution::from_vm(&vm, 40);
        // 5 点を 1 項目へ集中: 5 -> 10 で上限に達し、それ以上増えない
        for _ in 0..8 {
            dist.increase();
        }
        assert_eq!(dist.values[0], 10);
        assert_eq!(dist.assigned(), 40);
        assert!(dist.is_complete());
        // 満配分では他項目も増やせない
        dist.select_next();
        dist.increase();
        assert_eq!(dist.values[1], 5);
        // 減少は基礎値未満も許し、下限 1 で止まる
        for _ in 0..8 {
            dist.decrease();
        }
        assert_eq!(dist.values[1], 1);
        assert_eq!(dist.remaining(), 4);
    }

    #[test]
    fn commit_writes_both_av_stores() {
        let mut vm = vm_with_special([5; 7]);
        let mut dist = SpecialDistribution::from_vm(&vm, 40);
        dist.values = [10, 4, 6, 5, 7, 3, 5];
        dist.commit(&mut vm);
        let map = &vm.actor_values_by_index[&PLAYER];
        assert_eq!(map[&5], 10.0); // Strength
        assert_eq!(map[&11], 5.0); // Luck
        assert_eq!(vm.locals["00000014.av.strength"], 10.0);
        assert_eq!(vm.locals["00000014.baseav.luck"], 5.0);
    }

    #[test]
    fn add_points_page_is_only_add() {
        let vm = vm_with_special([7, 5, 5, 5, 5, 5, 8]);
        let mut dist = SpecialDistribution::for_add(&vm, 1);
        assert_eq!(dist.target_total, 41);
        assert_eq!(dist.remaining(), 1);
        // 開始値未満へは下げられない
        dist.decrease();
        assert_eq!(dist.values[0], 7);
        // 追加点は上限 10 の範囲で増やせる
        dist.increase();
        assert_eq!(dist.values[0], 8);
        assert!(dist.is_complete());
        dist.increase();
        assert_eq!(dist.values[0], 8, "満配分後は増えない");
    }

    #[test]
    fn tag_selection_caps_at_required() {
        let vm = ScriptVm::default();
        let mut tags = TagSelection::from_vm(&vm, 3);
        assert_eq!(tags.skills.len(), 14);
        tags.toggle_current();
        tags.cursor_down();
        tags.toggle_current();
        tags.cursor_down();
        tags.toggle_current();
        assert!(tags.is_complete());
        // 上限到達後は 4 つ目を追加できない
        tags.cursor_down();
        let fourth = tags.skills[tags.cursor];
        tags.toggle_current();
        assert!(!tags.selected.contains(&fourth));
        // 解除は常時可能
        tags.cursor = 0;
        tags.toggle_current();
        assert_eq!(tags.selected.len(), 2);
        assert!(!tags.is_complete());
    }
}
