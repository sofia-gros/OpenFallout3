//! RaceSexMenu のセッション状態と操作 (項目モデル・フォーカス・
//! 値調整・確定)。定義表とカタログは `race_sex` モジュール。
//!
//! 操作の意味論の根拠 (逆コンパイル `f3blk_00660000_o2.cpp`):
//! - リスト切替は `FUN_0066ce10(list)`: ルート user0 = リスト ID。
//!   リスト 5 (髪型) と 8 (目の色) は開く際に遅延構築される
//!   (`FUN_0066c9d0` / `FUN_0066ca90`)。本実装では項目生成時に
//!   同じ条件で引くことで等価にする。
//! - 形状/色調スライダーの毎フレーム書き戻しは `FUN_0066d560`:
//!   整数値 / 10.0 を絶対値とし、NPC 格納値 = 絶対値 − 種族基礎
//!   (FUN_0058e510) を差分として保持する。本状態も差分保持とし、
//!   作業値は 種族基礎 + 差分 (FUN_0058e230) で都度合成する。
//! - 髪色は `FUN_0066e610` (プリセット選択で RGB と表示名を
//!   同期) と `FUN_0066e480` (RGB スライダーから HCLR を合成)。
//!   RGB を触るとプリセット表示は Custom へ戻る。
//! - 顔プリセットの適用は `FUN_0066fce0` の id 0x18 分岐:
//!   FUN_005579a0 で NPC へ複写し、全リストのスライダーを
//!   再読込し、リスト 6 のプリセット表示を Custom へ戻す。

use fo3_esm::{EsmMasterContext, FormId};
use fo3_render::menu_tile::StringTable;

use super::race_sex::{list, EyeChoice, HairChoice, RaceChoice, RaceSexCatalog, HAIR_COLOR_PRESETS};

/// フォーカス位置 (項目列の後ろに Back / Next が続く)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RsmFocus {
    /// 項目 (items() の添字)。
    Item(usize),
    /// Back ボタン。
    Back,
    /// Next ボタン。
    Next,
}

impl Default for RsmFocus {
    fn default() -> Self {
        Self::Item(0)
    }
}

/// 項目の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RsmItemKind {
    /// 性別選択 (0 = 男性、1 = 女性)。
    SexChoice(usize),
    /// 種族選択 (catalog.races の添字)。
    RaceChoice(usize),
    /// 髪型選択 (hair_style_choices() の添字)。
    HairChoice(usize),
    /// 顔の髪選択 (facial_hair_choices() の添字)。
    FacialHairChoice(usize),
    /// 目の色選択 (eye_choices() の添字)。
    EyeChoice(usize),
    /// サブリストへのリンク (遷移先リスト ID)。
    Link(usize),
    /// 顔プリセットスライダー (リスト 2、1..=20)。
    FacePresetSlider,
    /// 髪色プリセットスライダー (リスト 6、0..=15)。
    HairColorPresetSlider,
    /// RGB スライダー (0=R、1=G、2=B)。
    RgbSlider(usize),
    /// 形状スライダー (FGGS インデックス)。
    ShapeSlider(usize),
    /// 色調スライダー (FGTS インデックス)。
    ToneSlider(usize),
    /// Randomize (原典の乱数生成経路は未同定 = シーム)。
    Randomize,
}

/// 提示・入力に使う項目 1 件。
#[derive(Clone, Debug)]
pub struct RsmItem {
    /// 種別。
    pub kind: RsmItemKind,
    /// 表示ラベル。
    pub label: String,
    /// 現在の選択値かどうか (原典の is-current 述語に対応)。
    pub selected: bool,
    /// スライダーの (現在値, 下限, 上限, 表示文字列)。
    /// 表示文字列は原典の user5 供給値 (形状/色調は
    /// DAT_00dc0cd8 = 空白 1 字)。
    pub slider: Option<(i32, i32, i32, String)>,
}

/// activate() の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RsmActivate {
    /// メニュー内に留まる。
    Stay,
    /// 最終 Next (リスト 3) = 確定。呼び出し側が VM へ書き戻す。
    Commit,
}

/// RaceSexMenu のセッション状態 (全リスト・全スライダー)。
#[derive(Clone, Debug, Default)]
pub struct RaceSexState {
    /// 実データカタログ (begin_session で構築)。
    pub catalog: RaceSexCatalog,
    /// セッション開始済みか。
    pub session_started: bool,
    /// 文字列テーブル (ラベル解決用、開始時に読み込む)。
    pub strings: StringTable,
    /// 現在のリスト ID (原典のルート user0)。
    pub active_list: usize,
    /// フォーカス。
    pub focus: RsmFocus,
    /// リストごとの項目カーソル記憶。
    pub item_cursors: [usize; 20],
    /// 女性か。
    pub is_female: bool,
    /// 選択中の種族 (catalog.races の添字)。
    pub race_index: usize,
    /// 選択中の髪 (HAIR FormID)。
    pub hair: Option<FormId>,
    /// 選択中の顔の髪 (HAIR FormID、リスト 7)。
    pub facial_hair: Option<FormId>,
    /// 選択中の目 (EYES FormID)。
    pub eyes: Option<FormId>,
    /// 頭部パーツ列 (プリセット複写時のみ変わる)。
    pub head_parts: Vec<FormId>,
    /// 髪の長さ (プリセット複写時のみ変わる)。
    pub hair_length: Option<f32>,
    /// 髪色 (HCLR の RGB)。
    pub hair_color: [u8; 3],
    /// 髪色プリセットスライダーの現在値 (0..=15)。
    pub hair_preset_slider: i32,
    /// プリセット表示が有効か (false = Custom 表示)。
    pub hair_preset_named: bool,
    /// 顔プリセットスライダーの現在値 (1..=20)。
    pub face_preset_slider: i32,
    /// FGGS 差分 (NPC 格納値 = 絶対値 − 種族基礎、50 件)。
    pub delta_shape: Vec<f32>,
    /// FGGA 差分 (30 件、スライダー対象外・プリセット複写のみ)。
    pub delta_asym: Vec<f32>,
    /// FGTS 差分 (50 件)。
    pub delta_tone: Vec<f32>,
    /// 顔プレビューの再構築キー (値が変わるたびに増える)。
    pub face_revision: u64,
    /// セッション識別子 (begin_session のたびに単調増加。
    /// face_revision はセッション内でのみ一意なため、提示器の
    /// 再構築キーは (session_id, face_revision) の組で見る)。
    pub session_id: u64,
}

impl RaceSexState {
    /// セッションを開始する (メニューを開く際)。
    /// 選択の初期値はプレイヤーベース NPC (0x00000007) の
    /// 格納値と、VM が保持する現在の性別・種族から引く。
    /// 原典では編集対象 NPC そのものが初期状態になる。
    pub fn begin_session(
        &mut self,
        ctx: &EsmMasterContext,
        is_female: bool,
        race: FormId,
    ) {
        {
            static NEXT_SESSION: std::sync::atomic::AtomicU64 =
                std::sync::atomic::AtomicU64::new(1);
            self.session_id =
                NEXT_SESSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        if self.catalog.races.is_empty() {
            self.catalog = RaceSexCatalog::build(ctx);
        }
        if self.strings.as_map().is_empty() {
            self.strings = crate::menu_strings::load_string_table();
        }
        self.session_started = true;
        self.is_female = is_female;
        self.race_index = self
            .catalog
            .races
            .iter()
            .position(|r| r.form_id == race)
            .unwrap_or(0);
        let npc = ctx.npc_map.get(&FormId(0x00000007));
        let race_choice = self.current_race().cloned();
        self.hair = npc.and_then(|n| n.hair).or_else(|| {
            race_choice
                .as_ref()
                .and_then(|r| r.default_hair.map(|d| d[is_female as usize]))
        });
        // プレイヤー NPC は男性テンプレートであり、その髪・目は
        // 女性セッションの選択肢に含まれないことがある (実測:
        // 髪 0x00014B90 flags=5)。セッションの (種族, 性別) で
        // 再検証してから使う。
        self.revalidate_hair();
        self.facial_hair = None;
        self.eyes = npc.and_then(|n| n.eyes).or_else(|| {
            self.eye_choices().first().map(|e| e.form_id)
        });
        self.revalidate_eyes();
        self.head_parts = npc.map(|n| n.head_parts.clone()).unwrap_or_default();
        self.hair_length = npc.and_then(|n| n.hair_length);
        self.hair_color = npc.and_then(|n| n.hair_color).unwrap_or_else(|| {
            let idx = race_choice
                .as_ref()
                .and_then(|r| r.default_hair_color.map(|d| d[is_female as usize]))
                .unwrap_or(0) as usize;
            HAIR_COLOR_PRESETS[idx.min(15)]
        });
        let zeros = |v: &Option<Vec<f32>>, len: usize| -> Vec<f32> {
            let mut out = v.clone().unwrap_or_default();
            out.resize(len, 0.0);
            out
        };
        self.delta_shape = zeros(
            &npc.and_then(|n| n.facegen_geometry_symmetric.clone()),
            50,
        );
        self.delta_asym = zeros(
            &npc.and_then(|n| n.facegen_geometry_asymmetric.clone()),
            30,
        );
        self.delta_tone = zeros(
            &npc.and_then(|n| n.facegen_texture_symmetric.clone()),
            50,
        );
        // 髪色プリセット表示は原典の構築時つねに Custom
        // (FUN_0066ffc0)。スライダー値は現在色と一致する
        // プリセットがあればその番号、無ければ 0。
        self.hair_preset_named = false;
        self.hair_preset_slider = HAIR_COLOR_PRESETS
            .iter()
            .position(|p| *p == self.hair_color)
            .map(|i| i as i32)
            .unwrap_or(0);
        self.face_preset_slider = 1;
        self.active_list = list::SEX;
        self.focus = RsmFocus::Item(0);
        self.item_cursors = [0; 20];
        self.face_revision += 1;
    }

    /// 現在の種族の選択肢。
    pub fn current_race(&self) -> Option<&RaceChoice> {
        self.catalog.races.get(self.race_index)
    }

    /// 現在の種族基礎 (性別で切替)。
    fn race_base(&self) -> Option<&fo3_esm::RaceFaceGen> {
        let race = self.current_race()?;
        Some(if self.is_female {
            &race.facegen_female
        } else {
            &race.facegen_male
        })
    }

    /// 髪型の選択肢 (種族所属 ∩ プレイ可能 ∩ 性別適性、
    /// レコード順)。FUN_0066c9d0 の遅延構築と同条件
    /// (FUN_005524e0 = DATA bit0、FUN_00552510 = 種族リスト
    /// 所属 + 性別ビット)。HAIR DATA は bit0 = プレイ可能
    /// (実測: HairDefaultF = 0x03、HairCurly = 0x05。
    /// hair.rs の「bit0 = プレイ不可」の注記は誤りで、
    /// 報告書に是正事項として記載)。
    pub fn hair_style_choices(&self) -> Vec<&HairChoice> {
        let Some(race) = self.current_race() else {
            return Vec::new();
        };
        race.hair_ids
            .iter()
            .filter_map(|id| self.catalog.hairs.iter().find(|h| h.form_id == *id))
            .filter(|h| h.flags & 1 != 0)
            .filter(|h| {
                if self.is_female {
                    h.flags & 4 == 0
                } else {
                    h.flags & 2 == 0
                }
            })
            .collect()
    }

    /// 現在の髪選択を (種族, 性別) の選択肢で再検証する。
    /// 選択肢に無い髪は保持されず、種族の性別既定髪
    /// (選択肢に無ければ先頭) へ移る。根拠: 髪の選択肢は
    /// HAIR DATA の性別ビットで決まる (実測: 男性既定
    /// 0x00014B90 は flags=5 = プレイ可能+女性不可で、女性の
    /// 選択肢に含まれない) ため、原典のリスト再構築
    /// (FUN_0066c9d0: 述語で再構築し、現選択が残らなければ
    /// 既定へ) では男性髪のまま女性セッションは成立しない。
    /// 種族既定は default_hair[性別] (実測 Caucasian:
    /// 男 0x00014B90 / 女 0x0005DC6B)。
    pub fn revalidate_hair(&mut self) {
        let (valid, fallback) = {
            let choices = self.hair_style_choices();
            let valid = self
                .hair
                .is_some_and(|h| choices.iter().any(|c| c.form_id == h));
            let fallback = self
                .current_race()
                .and_then(|r| r.default_hair.map(|d| d[self.is_female as usize]))
                .filter(|id| choices.iter().any(|c| c.form_id == *id))
                .or_else(|| choices.first().map(|c| c.form_id));
            (valid, fallback)
        };
        if !valid {
            self.hair = fallback;
        }
    }

    /// 現在の目選択を (種族, 性別) の選択肢で再検証する。
    /// EYES も HAIR と同じ性別ビットで選択肢が決まるため、
    /// 選択肢に無ければ先頭へ移る (髪と同じ再構築規則)。
    pub fn revalidate_eyes(&mut self) {
        let (valid, fallback) = {
            let choices = self.eye_choices();
            let valid = self
                .eyes
                .is_some_and(|e| choices.iter().any(|c| c.form_id == e));
            (valid, choices.first().map(|c| c.form_id))
        };
        if !valid {
            self.eyes = fallback;
        }
    }

    /// 顔の髪の選択肢 (大域のプレイ可能 HAIR 全件)。
    /// FUN_0066ffc0 リスト 7 の構築条件 (FUN_00544680 の
    /// プレイ可能述語 = DATA bit0 のみ、種族・性別
    /// フィルタなし)。
    pub fn facial_hair_choices(&self) -> Vec<&HairChoice> {
        self.catalog
            .hairs
            .iter()
            .filter(|h| h.flags & 1 != 0)
            .collect()
    }

    /// 目の色の選択肢 (種族所属 ∩ プレイ可能 ∩ 性別適性、
    /// レコード順)。FUN_0066ca90 の遅延構築と同条件
    /// (FUN_00551130: 種族リスト所属 + 性別フラグ判定)。
    pub fn eye_choices(&self) -> Vec<&EyeChoice> {
        let Some(race) = self.current_race() else {
            return Vec::new();
        };
        race.eye_ids
            .iter()
            .filter_map(|id| self.catalog.eyes.iter().find(|e| e.form_id == *id))
            .filter(|e| e.flags & 1 != 0)
            .filter(|e| {
                if self.is_female {
                    e.flags & 4 == 0
                } else {
                    e.flags & 2 == 0
                }
            })
            .collect()
    }

    /// 選択中の髪の選択肢データ。
    pub fn hair_choice(&self) -> Option<&HairChoice> {
        let id = self.hair?;
        self.catalog.hairs.iter().find(|h| h.form_id == id)
    }

    /// 選択中の目の選択肢データ。
    pub fn eye_choice(&self) -> Option<&EyeChoice> {
        let id = self.eyes?;
        self.catalog.eyes.iter().find(|e| e.form_id == id)
    }

    /// 形状係数の作業値 (種族基礎 + 差分、FUN_0058e230)。
    pub fn shape_work(&self, index: usize) -> f32 {
        let base = self
            .race_base()
            .and_then(|b| b.geometry_symmetric.as_ref())
            .and_then(|v| v.get(index).copied())
            .unwrap_or(0.0);
        base + self.delta_shape.get(index).copied().unwrap_or(0.0)
    }

    /// 色調係数の作業値 (種族基礎 + 差分)。
    pub fn tone_work(&self, index: usize) -> f32 {
        let base = self
            .race_base()
            .and_then(|b| b.texture_symmetric.as_ref())
            .and_then(|v| v.get(index).copied())
            .unwrap_or(0.0);
        base + self.delta_tone.get(index).copied().unwrap_or(0.0)
    }

    /// プレビュー用の作業 FaceGen 一式 (絶対値):
    /// (FGGS, FGGA, FGTS)。種族基礎 + セッション差分の合成。
    pub fn working_facegen(&self) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
        let compose = |base: &Option<Vec<f32>>, delta: &[f32], len: usize| -> Vec<f32> {
            let base = base.clone().unwrap_or_default();
            (0..len.max(base.len()))
                .map(|i| {
                    base.get(i).copied().unwrap_or(0.0)
                        + delta.get(i).copied().unwrap_or(0.0)
                })
                .collect()
        };
        let base = self.race_base();
        (
            compose(
                &base.and_then(|b| b.geometry_symmetric.clone()),
                &self.delta_shape,
                50,
            ),
            compose(
                &base.and_then(|b| b.geometry_asymmetric.clone()),
                &self.delta_asym,
                30,
            ),
            compose(
                &base.and_then(|b| b.texture_symmetric.clone()),
                &self.delta_tone,
                50,
            ),
        )
    }

    /// リストタイトル (chargen では先頭 4 リストに「N. 」接頭辞、
    /// FUN_0066ffc0 の書式 `N. %s`)。
    pub fn list_title(&self, id: usize) -> String {
        let key = super::race_sex::LIST_TITLE_KEYS[id];
        let name = self.strings.get(key).unwrap_or(key);
        if id < 4 {
            format!("{}. {}", id + 1, name)
        } else {
            name.to_string()
        }
    }

    /// 文字列テーブルからラベルを引く。
    pub fn label(&self, key: &str) -> String {
        self.strings.get(key).unwrap_or(key).to_string()
    }
}
