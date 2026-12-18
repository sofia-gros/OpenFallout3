//! RaceSexMenu の値調整と決定 (race_sex_state の impl 続き)。
//!
//! 左右キーの調整 (FUN_0066d560 の書き戻し意味論)、プリセット
//! 適用 (FUN_005579a0)、決定キーの遷移を担う。

use super::race_sex::{
    back_target, list, HAIR_COLOR_PRESETS, MORPH_MAX, MORPH_MIN, SHAPE_SLIDERS, SLIDER_SCALE,
    TOP_CHAIN,
};
use super::race_sex_state::{RaceSexState, RsmActivate, RsmFocus, RsmItemKind};

impl RaceSexState {
    /// 左右キー: 選択項目の巡回、またはスライダーの値調整。
    pub fn adjust(&mut self, dir: i32) {
        let RsmFocus::Item(pos) = self.focus else {
            return;
        };
        let items = self.items();
        let Some(item) = items.get(pos) else { return };
        match item.kind {
            RsmItemKind::SexChoice(_) => {
                let cur = self.is_female as i32;
                let next = (cur + dir).rem_euclid(2);
                self.apply_sex(next == 1);
            }
            RsmItemKind::RaceChoice(_) => {
                let n = self.catalog.races.len() as i32;
                if n > 0 {
                    let next = (self.race_index as i32 + dir).rem_euclid(n) as usize;
                    self.apply_race(next);
                }
            }
            RsmItemKind::HairChoice(_) => {
                let choices = self.hair_style_choices();
                if let Some(next) = cycle(&choices, |h| h.form_id, self.hair, dir) {
                    self.hair = Some(next);
                    self.face_revision += 1;
                }
            }
            RsmItemKind::FacialHairChoice(_) => {
                let choices = self.facial_hair_choices();
                if let Some(next) = cycle(&choices, |h| h.form_id, self.facial_hair, dir) {
                    self.facial_hair = Some(next);
                    self.face_revision += 1;
                }
            }
            RsmItemKind::EyeChoice(_) => {
                let choices = self.eye_choices();
                if let Some(next) = cycle(&choices, |e| e.form_id, self.eyes, dir) {
                    self.eyes = Some(next);
                    self.face_revision += 1;
                }
            }
            RsmItemKind::FacePresetSlider => {
                self.face_preset_slider = (self.face_preset_slider + dir).clamp(1, 20);
                self.apply_face_preset();
            }
            RsmItemKind::HairColorPresetSlider => {
                self.hair_preset_slider = (self.hair_preset_slider + dir).clamp(0, 15);
                self.hair_color = HAIR_COLOR_PRESETS[self.hair_preset_slider as usize];
                self.hair_preset_named = true;
                self.face_revision += 1;
            }
            RsmItemKind::RgbSlider(ch) => {
                let v = (self.hair_color[ch] as i32 + dir).clamp(0, 255);
                self.hair_color[ch] = v as u8;
                // RGB を触ると表示は Custom へ (FUN_0066e610)。
                self.hair_preset_named = false;
                self.face_revision += 1;
            }
            RsmItemKind::ShapeSlider(i) => {
                self.adjust_morph(i, dir, true);
            }
            RsmItemKind::ToneSlider(i) => {
                self.adjust_morph(i, dir, false);
            }
            RsmItemKind::Link(_) | RsmItemKind::Randomize => {}
        }
    }

    /// 形状/色調スライダーの 1 目盛り調整 (整数空間で 1 =
    /// 係数 0.1)。書き戻しは FUN_0066d560 と同じく
    /// 差分 = 絶対値 − 種族基礎。
    fn adjust_morph(&mut self, index: usize, dir: i32, shape: bool) {
        let (min, max) = if shape {
            SHAPE_SLIDERS[index]
                .as_ref()
                .map(|(_, _, mn, mx)| (*mn, *mx))
                .unwrap_or((MORPH_MIN, MORPH_MAX))
        } else {
            (MORPH_MIN, MORPH_MAX)
        };
        let work = if shape {
            self.shape_work(index)
        } else {
            self.tone_work(index)
        };
        let cur = (work * SLIDER_SCALE).round() as i32;
        let lo = (min * SLIDER_SCALE).round() as i32;
        let hi = (max * SLIDER_SCALE).round() as i32;
        let next = (cur + dir).clamp(lo, hi);
        if next == cur {
            return;
        }
        let absolute = next as f32 / SLIDER_SCALE;
        let base = if shape {
            self.shape_base(index)
        } else {
            self.tone_base(index)
        };
        let delta = absolute - base;
        if shape {
            if self.delta_shape.len() <= index {
                self.delta_shape.resize(index + 1, 0.0);
            }
            self.delta_shape[index] = delta;
        } else {
            if self.delta_tone.len() <= index {
                self.delta_tone.resize(index + 1, 0.0);
            }
            self.delta_tone[index] = delta;
        }
        self.face_revision += 1;
    }

    fn shape_base(&self, index: usize) -> f32 {
        self.current_race()
            .map(|r| {
                if self.is_female {
                    &r.facegen_female
                } else {
                    &r.facegen_male
                }
            })
            .and_then(|b| b.geometry_symmetric.as_ref())
            .and_then(|v| v.get(index).copied())
            .unwrap_or(0.0)
    }

    fn tone_base(&self, index: usize) -> f32 {
        self.current_race()
            .map(|r| {
                if self.is_female {
                    &r.facegen_female
                } else {
                    &r.facegen_male
                }
            })
            .and_then(|b| b.texture_symmetric.as_ref())
            .and_then(|v| v.get(index).copied())
            .unwrap_or(0.0)
    }

    /// 性別の適用 (女性では顔の髪リストへ入れない)。
    fn apply_sex(&mut self, female: bool) {
        if self.is_female == female {
            return;
        }
        self.is_female = female;
        if female && self.active_list == list::FACIAL_HAIR {
            self.active_list = list::HAIR;
            self.focus = RsmFocus::Item(0);
        }
        // 髪・目は性別で選択肢が変わるため再検証する
        // (race_sex_state::revalidate_hair の根拠を参照)。
        self.revalidate_hair();
        self.revalidate_eyes();
        self.face_revision += 1;
    }

    /// 種族の適用。
    fn apply_race(&mut self, index: usize) {
        if self.race_index == index {
            return;
        }
        self.race_index = index;
        // 髪・目の選択肢は種族所属でも決まるため再検証する
        // (性別切替と同じ再構築規則の周辺監査)。
        self.revalidate_hair();
        self.revalidate_eyes();
        self.face_revision += 1;
    }

    /// 顔プリセットの適用 (FUN_005579a0 の複写)。候補が
    /// 無い番号では何もしない (原典も選択列が空なら
    /// スライダーは不発)。
    fn apply_face_preset(&mut self) {
        let Some(race) = self.current_race() else {
            return;
        };
        let presets = self.catalog.presets_for(race.form_id, self.is_female);
        let Some(preset) = presets.get((self.face_preset_slider - 1) as usize) else {
            return;
        };
        let preset = (*preset).clone();
        self.hair = preset.hair;
        self.hair_length = preset.hair_length;
        self.eyes = preset.eyes;
        if let Some(color) = preset.hair_color {
            self.hair_color = color;
        }
        self.head_parts = preset.head_parts.clone();
        let zeros = |v: &Option<Vec<f32>>, len: usize| -> Vec<f32> {
            let mut out = v.clone().unwrap_or_default();
            out.resize(len, 0.0);
            out
        };
        self.delta_shape = zeros(&preset.fg_geometry_symmetric, 50);
        self.delta_asym = zeros(&preset.fg_geometry_asymmetric, 30);
        self.delta_tone = zeros(&preset.fg_texture_symmetric, 50);
        // 適用後、髪色プリセット表示は Custom へ戻り、その
        // スライダーは下限へ (FUN_0066fce0 の末尾処理)。
        self.hair_preset_named = false;
        self.hair_preset_slider = 0;
        self.face_revision += 1;
    }

    /// 決定キー: リンク遷移 / 選択の適用 / Back / Next。
    pub fn activate(&mut self) -> RsmActivate {
        match self.focus {
            RsmFocus::Back => {
                if let Some(target) = back_target(self.active_list) {
                    self.enter_list(target);
                }
                RsmActivate::Stay
            }
            RsmFocus::Next => {
                let pos = TOP_CHAIN.iter().position(|&l| l == self.active_list);
                match pos {
                    Some(i) if i + 1 < TOP_CHAIN.len() => {
                        self.enter_list(TOP_CHAIN[i + 1]);
                        RsmActivate::Stay
                    }
                    Some(_) => RsmActivate::Commit,
                    None => RsmActivate::Stay,
                }
            }
            RsmFocus::Item(pos) => {
                let items = self.items();
                let Some(item) = items.get(pos) else {
                    return RsmActivate::Stay;
                };
                match item.kind {
                    RsmItemKind::Link(target) => self.enter_list(target),
                    RsmItemKind::SexChoice(i) => self.apply_sex(i == 1),
                    RsmItemKind::RaceChoice(i) => self.apply_race(i),
                    RsmItemKind::HairChoice(i) => {
                        let choices = self.hair_style_choices();
                        if let Some(h) = choices.get(i) {
                            self.hair = Some(h.form_id);
                            self.face_revision += 1;
                        }
                    }
                    RsmItemKind::FacialHairChoice(i) => {
                        let choices = self.facial_hair_choices();
                        if let Some(h) = choices.get(i) {
                            self.facial_hair = Some(h.form_id);
                            self.face_revision += 1;
                        }
                    }
                    RsmItemKind::EyeChoice(i) => {
                        let choices = self.eye_choices();
                        if let Some(e) = choices.get(i) {
                            self.eyes = Some(e.form_id);
                            self.face_revision += 1;
                        }
                    }
                    RsmItemKind::Randomize => {
                        // 原典の乱数生成経路は未同定 (シーム
                        // S-GUI-4 (b))。発明せず記録のみ。
                        println!(
                            "[RaceSex] Randomize は原典経路未同定のため未実行 (シーム)"
                        );
                    }
                    _ => {}
                }
                RsmActivate::Stay
            }
        }
    }
}

/// 選択肢列の中で現在値から dir 方向へ 1 つ進めた FormID
/// (端で循環)。現在値が列に無い場合は先頭/末尾から入る。
fn cycle<T>(
    choices: &[&T],
    id_of: impl Fn(&T) -> fo3_esm::FormId,
    current: Option<fo3_esm::FormId>,
    dir: i32,
) -> Option<fo3_esm::FormId> {
    if choices.is_empty() {
        return None;
    }
    let n = choices.len() as i32;
    let cur = current
        .and_then(|c| choices.iter().position(|h| id_of(h) == c))
        .map(|p| p as i32)
        .unwrap_or(if dir >= 0 { -1 } else { 0 });
    let next = (cur + dir).rem_euclid(n) as usize;
    Some(id_of(choices[next]))
}
