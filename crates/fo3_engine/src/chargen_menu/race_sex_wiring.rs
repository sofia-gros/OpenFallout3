//! ChargenMenu と RaceSexMenu 完全状態の接続 (委譲判定・
//! 同期投影・確定書き戻し)。

use fo3_script::ScriptVm;

use super::race_sex_state::{RsmActivate, RsmFocus};
use super::ChargenMode;

/// ChargenMenu への完全状態の接続 (委譲判定・同期投影・確定)。
/// 本体ファイルの行数制約のため、impl はここへ分ける。
impl super::ChargenMenu {
    /// RaceSex の完全状態が有効か (RaceSex モードかつ
    /// セッション開始済み)。
    pub(crate) fn racesex_active(&self) -> bool {
        matches!(self.mode, ChargenMode::RaceSex { .. }) && self.racesex.session_started
    }

    /// 完全状態から従来フィールドへの同期投影 (従来提示と
    /// テスト互換のため)。
    pub(crate) fn sync_racesex_projection(&mut self) {
        let st = &self.racesex;
        let hair_index = st
            .hair_style_choices()
            .iter()
            .position(|h| Some(h.form_id) == st.hair)
            .unwrap_or(0);
        let item_count = st.items().len();
        let cursor = match st.focus {
            RsmFocus::Item(i) => i,
            RsmFocus::Back => item_count,
            RsmFocus::Next => item_count + 1,
        };
        let (is_female, race_index) = (st.is_female, st.race_index);
        if let ChargenMode::RaceSex {
            cursor: c,
            is_female: f,
            race_index: r,
            hair_index: h,
        } = &mut self.mode
        {
            *c = cursor;
            *f = is_female;
            *r = race_index;
            *h = hair_index;
        }
    }

    /// RaceSex の確定: 性別・種族・容姿一式を VM へ書き戻す。
    /// 原典では編集対象 NPC の格納値への書き戻しであり、
    /// 容姿は PlayerFaceData として保持する (ワールド側
    /// プレイヤー構築への適用は S-GUI-4 (a) の管轄)。
    pub(crate) fn commit_racesex(&mut self, vm: &mut ScriptVm) {
        let st = &self.racesex;
        vm.player_is_female = st.is_female;
        if let Some(race) = st.current_race() {
            if race.form_id != vm.player_race {
                vm.player_race = race.form_id;
                vm.race_change_requests.push(race.form_id);
            }
        }
        vm.player_face = Some(fo3_script::PlayerFaceData {
            hair: st.hair,
            facial_hair: st.facial_hair,
            hair_length: st.hair_length,
            eyes: st.eyes,
            hair_color: st.hair_color,
            head_parts: st.head_parts.clone(),
            fg_geometry_symmetric: st.delta_shape.clone(),
            fg_geometry_asymmetric: st.delta_asym.clone(),
            fg_texture_symmetric: st.delta_tone.clone(),
        });
        println!(
            "[ChargenMenu] キャラメイク完了 (完全状態): sex={}, race={}",
            if st.is_female { "Female" } else { "Male" },
            st.current_race()
                .map(|r| r.full_name.as_str())
                .unwrap_or("?"),
        );
        self.mode = ChargenMode::None;
    }
}
