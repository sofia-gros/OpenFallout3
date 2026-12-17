//! RaceSexMenu の項目生成と操作 (race_sex_state の impl 続き)。
//!
//! キー経路の意味論は既存の 4 操作 (上下 = フォーカス移動、
//! 左右 = 値調整、決定 = activate) に載せる。原典のマウス
//! 操作 (スライダーのバー位置クリック等) はキー経路の対象外。

use super::race_sex::{
    back_target, list, tone_label_key, MORPH_MAX, MORPH_MIN, SHAPE_SLIDERS, SLIDER_SCALE,
    TONE_ORDER, TOP_CHAIN,
};
use super::race_sex_state::{RaceSexState, RsmActivate, RsmFocus, RsmItem, RsmItemKind};

impl RaceSexState {
    /// 現在のリストの項目列を構築する (原典のリスト構築 +
    /// 遅延構築と同条件・同順序)。
    pub fn items(&self) -> Vec<RsmItem> {
        let plain = |kind, label: String, selected: bool| RsmItem {
            kind,
            label,
            selected,
            slider: None,
        };
        let slider = |kind, label: String, v: (i32, i32, i32), display: String| RsmItem {
            kind,
            label,
            selected: false,
            slider: Some((v.0, v.1, v.2, display)),
        };
        let morph = |work: f32, min: f32, max: f32| {
            let lo = (min * SLIDER_SCALE).round() as i32;
            let hi = (max * SLIDER_SCALE).round() as i32;
            let v = (work * SLIDER_SCALE).round() as i32;
            (v.clamp(lo, hi), lo, hi)
        };
        match self.active_list {
            list::SEX => vec![
                plain(RsmItemKind::SexChoice(0), self.label("sMale"), !self.is_female),
                plain(RsmItemKind::SexChoice(1), self.label("sFemale"), self.is_female),
            ],
            list::RACE => self
                .catalog
                .races
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    plain(
                        RsmItemKind::RaceChoice(i),
                        r.full_name.clone(),
                        i == self.race_index,
                    )
                })
                .collect(),
            list::FACE => vec![
                slider(
                    RsmItemKind::FacePresetSlider,
                    self.label("sRSMPreset"),
                    (self.face_preset_slider, 1, 20),
                    self.face_preset_slider.to_string(),
                ),
                plain(
                    RsmItemKind::Link(list::CUSTOMIZE),
                    self.label("sRSMCustomize"),
                    false,
                ),
                plain(
                    RsmItemKind::Randomize,
                    self.label("sRSMRandomize"),
                    false,
                ),
            ],
            list::HAIR => {
                let mut v = vec![
                    plain(
                        RsmItemKind::Link(list::HAIR_STYLE),
                        self.label("sRSMHairStyle"),
                        false,
                    ),
                    plain(
                        RsmItemKind::Link(list::HAIR_COLOR),
                        self.label("sRSMHairColor"),
                        false,
                    ),
                ];
                // 顔の髪リンクは男性のみ (FUN_0066cb10 が性別で
                // リンクを出し分ける)。
                if !self.is_female {
                    v.push(plain(
                        RsmItemKind::Link(list::FACIAL_HAIR),
                        self.label("sRSMFacialHair"),
                        false,
                    ));
                }
                v
            }
            list::CUSTOMIZE => vec![
                plain(RsmItemKind::Link(list::SHAPE), self.label("sShape"), false),
                plain(RsmItemKind::Link(list::TONE), self.label("sTone"), false),
                plain(
                    RsmItemKind::Link(list::EYE_COLOR),
                    self.label("sRSMEyeColor"),
                    false,
                ),
            ],
            list::HAIR_STYLE => self
                .hair_style_choices()
                .iter()
                .enumerate()
                .map(|(i, h)| {
                    plain(
                        RsmItemKind::HairChoice(i),
                        h.full_name.clone(),
                        Some(h.form_id) == self.hair,
                    )
                })
                .collect(),
            list::HAIR_COLOR => {
                let display = if self.hair_preset_named {
                    self.catalog
                        .hair_color_names
                        .get(self.hair_preset_slider as usize)
                        .cloned()
                        .unwrap_or_default()
                } else {
                    self.label("sRSMCustom")
                };
                let mut v = vec![slider(
                    RsmItemKind::HairColorPresetSlider,
                    self.label("sRSMPreset"),
                    (self.hair_preset_slider, 0, 15),
                    display,
                )];
                for (ch, key) in ["sRSMRedAbbrev", "sRSMGreenAbbrev", "sRSMBlueAbbrev"]
                    .iter()
                    .enumerate()
                {
                    v.push(slider(
                        RsmItemKind::RgbSlider(ch),
                        self.label(key),
                        (self.hair_color[ch] as i32, 0, 255),
                        self.hair_color[ch].to_string(),
                    ));
                }
                v
            }
            list::FACIAL_HAIR => self
                .facial_hair_choices()
                .iter()
                .enumerate()
                .map(|(i, h)| {
                    plain(
                        RsmItemKind::FacialHairChoice(i),
                        h.full_name.clone(),
                        Some(h.form_id) == self.facial_hair,
                    )
                })
                .collect(),
            list::EYE_COLOR => self
                .eye_choices()
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    plain(
                        RsmItemKind::EyeChoice(i),
                        e.full_name.clone(),
                        Some(e.form_id) == self.eyes,
                    )
                })
                .collect(),
            list::SHAPE => [list::GENERAL, list::FOREHEAD, list::BROW, list::EYES, list::NOSE, list::MOUTH, list::CHEEKS, list::JAW, list::CHIN]
                .iter()
                .map(|&t| {
                    plain(
                        RsmItemKind::Link(t),
                        self.list_title(t),
                        false,
                    )
                })
                .collect(),
            list::TONE => TONE_ORDER
                .iter()
                .map(|&i| {
                    slider(
                        RsmItemKind::ToneSlider(i),
                        self.label(tone_label_key(i).unwrap_or("")),
                        morph(self.tone_work(i), MORPH_MIN, MORPH_MAX),
                        " ".to_string(),
                    )
                })
                .collect(),
            l if (list::GENERAL..=list::CHIN).contains(&l) => SHAPE_SLIDERS
                .iter()
                .enumerate()
                .filter_map(|(i, def)| {
                    let (group, key, min, max) = def.as_ref()?;
                    if *group != l || i >= 50 {
                        return None;
                    }
                    Some(slider(
                        RsmItemKind::ShapeSlider(i),
                        self.label(key),
                        morph(self.shape_work(i), *min, *max),
                        " ".to_string(),
                    ))
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Back ボタンが存在するか。
    pub fn has_back(&self) -> bool {
        back_target(self.active_list).is_some()
    }

    /// Next ボタンが存在するか (トップ連鎖のリストのみ)。
    pub fn has_next(&self) -> bool {
        TOP_CHAIN.contains(&self.active_list)
    }

    /// フォーカス列の長さ (項目 + Back + Next)。
    fn focus_len(&self) -> usize {
        self.items().len() + self.has_back() as usize + self.has_next() as usize
    }

    fn focus_at(&self, pos: usize) -> RsmFocus {
        let n = self.items().len();
        if pos < n {
            RsmFocus::Item(pos)
        } else if pos == n && self.has_back() {
            RsmFocus::Back
        } else {
            RsmFocus::Next
        }
    }

    fn focus_pos(&self) -> usize {
        let n = self.items().len();
        match self.focus {
            RsmFocus::Item(i) => i.min(n.saturating_sub(1).max(0)),
            RsmFocus::Back => n,
            RsmFocus::Next => n + self.has_back() as usize,
        }
    }

    /// フォーカスを指定項目へ直接移す (マウス経路用)。
    pub fn focus_item(&mut self, row: usize) {
        let n = self.items().len();
        if n == 0 {
            return;
        }
        let row = row.min(n - 1);
        self.focus = RsmFocus::Item(row);
        self.item_cursors[self.active_list] = row;
    }

    /// フォーカスを上下へ (原典のリスト内移動、端で循環)。
    pub fn move_focus(&mut self, dir: i32) {
        let len = self.focus_len();
        if len == 0 {
            return;
        }
        let cur = self.focus_pos() as i32;
        let next = (cur + dir).rem_euclid(len as i32) as usize;
        self.focus = self.focus_at(next);
        if let RsmFocus::Item(i) = self.focus {
            self.item_cursors[self.active_list] = i;
        }
    }

    /// リストへ入る (フォーカスは選択中項目を初期位置にする)。
    pub(crate) fn enter_list(&mut self, target: usize) {
        self.active_list = target;
        let items = self.items();
        let selected = items.iter().position(|it| it.selected);
        let pos = selected.unwrap_or(self.item_cursors[target]);
        self.focus = if items.is_empty() {
            if self.has_back() {
                RsmFocus::Back
            } else {
                RsmFocus::Next
            }
        } else {
            RsmFocus::Item(pos.min(items.len() - 1))
        };
        if let RsmFocus::Item(i) = self.focus {
            self.item_cursors[target] = i;
        }
    }
}
