//! # RaceSexMenu の完全な状態モデル (全リスト・全スライダー)
//!
//! 原典 RaceSexMenu (種別 1036) のリスト構造とスライダー意味論を
//! 実測カノンで再現する。従来の簡略形 (Sex / Race / Hair の 3 項目
//! のみ、シーム S-GUI-4 (b)) を置き換える。
//!
//! 根拠 (逆コンパイル `f3blk_00660000_o2.cpp` / `f3blk_00580000_o2.cpp`
//! および Fallout3.exe / Fallout3.esm 実測):
//! - リスト構築は `MenuInit::FUN_0066ffc0(mode)`: 20 リストを
//!   生成し、タイトルは文字列テーブル (chargen では先頭 4 件に
//!   「1. 」等の番号接頭辞)。項目の色 ID が種別を兼ねる
//!   (21/22 = 性別、23 = 種族、24 = 顔プリセットスライダー、
//!   25 = Randomize、27 = 髪、28 = 髪色プリセット、29/30/31 =
//!   R/G/B、0x21 = 形状スライダー、0x22 = 色調スライダー)。
//! - 形状/色調スライダー構築は `FaceControls1523::FUN_0066e7b0`:
//!   shapes[55] / colors[32] の定義表 (グループ = リスト番号、
//!   ラベル = 文字列テーブルスロット、範囲) に従い、値域の
//!   整数化は `int(10.0 × 係数)` (DAT_00dc2d10 = 10.0)、
//!   増分 0.25 (DAT_00dbea4c)。
//! - スライダー書き戻しは `FUN_0066d560`: 絶対値 (種族基礎 +
//!   NPC 差分) を読み、NPC 格納値 = 絶対値 − 種族基礎 として
//!   差分を書き戻す (FUN_0058e510 は [2][2] 行列集合の差分)。
//!   合成は `FUN_0058e230` (種族基礎 + NPC 差分の要素和)。
//! - 顔への適用は `FUN_0066d910`: 形状は EGM モーフ差分の適用、
//!   色調は FaceGen テクスチャ合成で、移植側の
//!   `apply_geometry_morph` / `synthesize_head_diffuse` と対。
//! - プリセット適用は `TESNPC::FUN_005579a0`: 頭部パーツ列・
//!   髪 (NPC+0x198)・髪の長さ (+0x19C)・目 (+0x1A0)・髪色
//!   (+0x1B8)・FaceGen データ一式を複写元の NPC から複写する。
//!   プリセット候補の列挙は `FUN_005595d0` (同種族・同性別・
//!   プリセットフラグ付き NPC_、プレイヤーベース自身を除外)。
//! - 髪色プリセットは設定 `iHairColor%02d` (exe 内蔵既定値、
//!   下表は exe バイナリ実測) と表示名 `sHairColor%d`
//!   (Fallout3.esm の GMST)。RGB スライダー変更時は表示が
//!   `sRSMCustom` へ戻る (`FUN_0066e610`)。色の合成は
//!   `FUN_0066e480`: HCLR = (B<<16)|(G<<8)|R。
//!
//! 範囲グローバル DAT_01076e44 / DAT_01076e74 (形状・色調の
//! 既定 min/max) は BSS 上にあり exe ファイル内には初期値が
//! 無い。同表内の特例 (形状 21/23 は ±2.0、形状 49/53 の
//! max は .rdata 定数 DAT_00db886c = 3.0) との整合から
//! −3.0..3.0 を採用する。出荷データの係数実測範囲は全数
//! ±1.0 内 (2026-12-18 センサス)。詳細は SEAMS.md S-GUI-4 (b)。

use fo3_esm::{EsmMasterContext, FormId, RaceFaceGen};
use fo3_script::ScriptVm;

/// 従来の簡略提示が使っていた種族表示名 (互換のため残置。
/// 完全な状態モデルはカタログの FULL を正とする)。
pub const RACES: &[&str] = &["Caucasian", "African American", "Asian", "Hispanic"];
/// 従来の種族 EDID 一覧 (RACES と同順)。実測 (Fallout3.esm):
/// Caucasian 0x00000019 / AfricanAmerican 0x0000424A /
/// Asian 0x000038E6 / Hispanic 0x000038E5。
pub const RACE_EDIDS: &[&str] = &["Caucasian", "AfricanAmerican", "Asian", "Hispanic"];
/// 従来の髪型表示名 (互換のため残置。実データの HAIR FULL
/// とは一致しないものが含まれるため、完全モデルでは使わない)。
pub const HAIRS: &[&str] = &["Default", "Wasteland", "Clean Cut", "Rough", "Ponytail"];

/// プレイヤーの現在種族に対応する RACES のインデックスを引く
/// (従来提示用)。未初期化・未解決の場合は先頭 (Caucasian =
/// プレイヤーベース NPC の実測種族)。
pub fn race_index_of(vm: &ScriptVm) -> usize {
    if vm.player_race == FormId(0) {
        return 0;
    }
    for (i, edid) in RACE_EDIDS.iter().enumerate() {
        if matches!(vm.resolve_form_id(edid), Ok(r) if r == vm.player_race) {
            return i;
        }
    }
    0
}

/// リスト総数 (原典の controls[20])。
pub const LIST_COUNT: usize = 20;
/// リスト ID (原典のリスト番号 = ルート user0)。
pub mod list {
    pub const SEX: usize = 0;
    pub const RACE: usize = 1;
    pub const FACE: usize = 2;
    pub const HAIR: usize = 3;
    pub const CUSTOMIZE: usize = 4;
    pub const HAIR_STYLE: usize = 5;
    pub const HAIR_COLOR: usize = 6;
    pub const FACIAL_HAIR: usize = 7;
    pub const EYE_COLOR: usize = 8;
    pub const SHAPE: usize = 9;
    pub const GENERAL: usize = 10;
    pub const FOREHEAD: usize = 11;
    pub const BROW: usize = 12;
    pub const EYES: usize = 13;
    pub const NOSE: usize = 14;
    pub const MOUTH: usize = 15;
    pub const CHEEKS: usize = 16;
    pub const JAW: usize = 17;
    pub const CHIN: usize = 18;
    pub const TONE: usize = 19;
}

/// トップレベルリストの Next 連鎖 (原典 FUN_0066b050 の接続:
/// 0 → 1 → 2 → 3)。リスト 3 の Next が確定 (Done)。
pub const TOP_CHAIN: [usize; 4] = [list::SEX, list::RACE, list::FACE, list::HAIR];

/// リストタイトルの文字列テーブルキー (原典 names[20] の
/// スロット解決結果)。chargen 形態では先頭 4 件に「N. 」接頭辞が
/// 付く (書式文字列 `1. %s` 等、exe 実測)。
pub const LIST_TITLE_KEYS: [&str; LIST_COUNT] = [
    "sRSMSex",
    "sRSMRace",
    "sRSMFace",
    "sRSMHair",
    "sRSMCustomize",
    "sRSMHairStyle",
    "sRSMHairColor",
    "sRSMFacialHair",
    "sRSMEyeColor",
    "sShape",
    "sRSMGeneral",
    "sForehead",
    "sBrow",
    "sEyes",
    "sNose",
    "sMouth",
    "sCheeks",
    "sJaw",
    "sChin",
    "sTone",
];

/// サブリストの親 (原典 FUN_0066c7c0 のリンク接続先)。
/// トップレベル (0..3) と到達不能リストは None。
pub fn parent_list(id: usize) -> Option<usize> {
    match id {
        list::HAIR_STYLE | list::HAIR_COLOR | list::FACIAL_HAIR => Some(list::HAIR),
        list::CUSTOMIZE => Some(list::FACE),
        list::SHAPE | list::EYE_COLOR | list::TONE => Some(list::CUSTOMIZE),
        list::GENERAL
        | list::FOREHEAD
        | list::BROW
        | list::EYES
        | list::NOSE
        | list::MOUTH
        | list::CHEEKS
        | list::JAW
        | list::CHIN => Some(list::SHAPE),
        _ => None,
    }
}

/// Back の戻り先: サブリストは親、トップレベルは連鎖の前段。
pub fn back_target(id: usize) -> Option<usize> {
    if let Some(p) = parent_list(id) {
        return Some(p);
    }
    match id {
        list::RACE => Some(list::SEX),
        list::FACE => Some(list::RACE),
        list::HAIR => Some(list::FACE),
        _ => None,
    }
}

pub use super::race_sex_tables::{
    tone_label_key, HAIR_COLOR_PRESETS, MORPH_MAX, MORPH_MIN, SHAPE_SLIDERS, SLIDER_SCALE,
    TONE_ORDER,
};

/// 種族の選択肢 (プレイ可能種族)。
#[derive(Clone, Debug, PartialEq)]
pub struct RaceChoice {
    pub form_id: FormId,
    pub edid: String,
    pub full_name: String,
    /// この種族で選べる髪 (RACE の HNAM 列、レコード順)。
    pub hair_ids: Vec<FormId>,
    /// この種族で選べる目 (RACE の ENAM 列、レコード順)。
    pub eye_ids: Vec<FormId>,
    /// 種族の既定髪 [男性, 女性] (RACE の既定髪 FormID)。
    pub default_hair: Option<[FormId; 2]>,
    /// 種族の既定髪色プリセット番号 [男性, 女性] (0..15)。
    pub default_hair_color: Option<[u8; 2]>,
    /// 男性の FaceGen 種族基礎 (FGGS/FGGA/FGTS)。
    pub facegen_male: RaceFaceGen,
    /// 女性の FaceGen 種族基礎。
    pub facegen_female: RaceFaceGen,
}

/// 髪 (HAIR レコード) の選択肢。
#[derive(Clone, Debug, PartialEq)]
pub struct HairChoice {
    pub form_id: FormId,
    pub full_name: String,
    pub model: String,
    /// HAIR DATA フラグ (bit0=プレイ可能、bit1=男性非対応、
    /// bit2=女性非対応。逆コンパイル FUN_005524e0 /
    /// FUN_00552510 と ESM 生データ実測で確定)。
    pub flags: u8,
}

/// 目 (EYES レコード) の選択肢。
#[derive(Clone, Debug, PartialEq)]
pub struct EyeChoice {
    pub form_id: FormId,
    pub full_name: String,
    pub icon: Option<String>,
    /// EYES DATA フラグ (bit0=プレイ可能、bit1=男性非対応、
    /// bit2=女性非対応。FUN_00551130 の判定と同位置)。
    pub flags: u8,
}

/// 顔プリセット NPC の複写データ (FUN_005579a0 の複写対象)。
#[derive(Clone, Debug, PartialEq)]
pub struct PresetFace {
    pub form_id: FormId,
    pub race: FormId,
    pub is_female: bool,
    pub hair: Option<FormId>,
    pub hair_length: Option<f32>,
    pub eyes: Option<FormId>,
    pub hair_color: Option<[u8; 3]>,
    pub head_parts: Vec<FormId>,
    /// 種族基礎からの差分 (NPC 格納値そのまま)。
    pub fg_geometry_symmetric: Option<Vec<f32>>,
    pub fg_geometry_asymmetric: Option<Vec<f32>>,
    pub fg_texture_symmetric: Option<Vec<f32>>,
}

/// メニューのカタログ (実データから構築する選択肢一式)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaceSexCatalog {
    pub races: Vec<RaceChoice>,
    /// 全 HAIR レコード (フラグ付き)。利用側が種族所属・
    /// プレイ可能・性別適性で引く (FUN_0066c9d0 / FUN_0066ffc0
    /// リスト 7 の条件に対応)。
    pub hairs: Vec<HairChoice>,
    pub eyes: Vec<EyeChoice>,
    pub presets: Vec<PresetFace>,
    /// 髪色プリセットの表示名 (GMST sHairColor0..15)。
    pub hair_color_names: Vec<String>,
}

impl RaceSexCatalog {
    /// マスター実データからカタログを構築する。
    ///
    /// - 種族: RACE DATA フラグ bit0 (プレイ可能) を持つもの。
    ///   原典は大域の Choice 列 (FUN_0066ffc0、unk70 & 1) を
    ///   そのまま列挙する。順序はマスター格納順。
    /// - 髪: HAIR DATA bit0 = プレイ可能 (逆コンパイル
    ///   FUN_005524e0 と生データ実測で確定。hair.rs の従来
    ///   注記は誤り)。性別適性は bit1 (男性非対応) /
    ///   bit2 (女性非対応) で提示時に引く。
    /// - 目: EYES DATA bit0 = プレイ可能 (eyes.rs の実測)。
    /// - プリセット: FUN_005595d0 の条件 (NPC_ かつ種族・性別
    ///   一致かつプリセットフラグ) は利用側で引くため、ここでは
    ///   フラグ付き NPC を全件保持する (フラグの同定は
    ///   build_catalog の注記参照)。
    pub fn build(ctx: &EsmMasterContext) -> Self {
        let mut races: Vec<RaceChoice> = ctx
            .race_map
            .values()
            .filter(|r| r.data.as_ref().map_or(false, |d| d.flags & 1 != 0))
            .map(|r| RaceChoice {
                form_id: r.form_id,
                edid: r.edid.clone(),
                full_name: r
                    .full_name
                    .clone()
                    .unwrap_or_else(|| r.edid.clone()),
                hair_ids: r.hairs.clone(),
                eye_ids: r.eyes.clone(),
                default_hair: r.default_hair,
                default_hair_color: r.default_hair_color,
                facegen_male: r.facegen_male.clone(),
                facegen_female: r.facegen_female.clone(),
            })
            .collect();
        races.sort_by_key(|r| r.form_id.0);

        let mut hairs: Vec<HairChoice> = ctx
            .hair_map
            .values()
            .map(|h| HairChoice {
                form_id: h.form_id,
                full_name: h
                    .full_name
                    .clone()
                    .unwrap_or_else(|| h.edid.clone()),
                model: h.model.clone(),
                flags: h.flags,
            })
            .collect();
        hairs.sort_by_key(|h| h.form_id.0);

        let mut eyes: Vec<EyeChoice> = ctx
            .eyes_map
            .values()
            .map(|e| EyeChoice {
                form_id: e.form_id,
                full_name: e
                    .full_name
                    .clone()
                    .unwrap_or_else(|| e.edid.clone()),
                icon: e.icon.clone(),
                flags: e.flags,
            })
            .collect();
        eyes.sort_by_key(|e| e.form_id.0);

        let mut presets: Vec<PresetFace> = ctx
            .npc_map
            .values()
            .filter(|n| {
                n.base_data
                    .as_ref()
                    .map_or(false, |b| b.flags & PRESET_FLAG != 0)
            })
            .map(|n| PresetFace {
                form_id: n.form_id,
                race: n.race,
                is_female: n.is_female,
                hair: n.hair,
                hair_length: n.hair_length,
                eyes: n.eyes,
                hair_color: n.hair_color,
                head_parts: n.head_parts.clone(),
                fg_geometry_symmetric: n.facegen_geometry_symmetric.clone(),
                fg_geometry_asymmetric: n.facegen_geometry_asymmetric.clone(),
                fg_texture_symmetric: n.facegen_texture_symmetric.clone(),
            })
            .collect();
        presets.sort_by_key(|p| p.form_id.0);

        let hair_color_names: Vec<String> = (0..16)
            .map(|i| {
                let key = format!("SHAIRCOLOR{}", i);
                match ctx.gmst_map.get(&key) {
                    Some(fo3_esm::GmstValue::String(s)) => s.clone(),
                    _ => String::new(),
                }
            })
            .collect();

        Self {
            races,
            hairs,
            eyes,
            presets,
            hair_color_names,
        }
    }

    /// 現在の種族・性別に適用できるプリセット列
    /// (FUN_005595d0 の列挙条件)。
    pub fn presets_for(&self, race: FormId, is_female: bool) -> Vec<&PresetFace> {
        self.presets
            .iter()
            .filter(|p| p.race == race && p.is_female == is_female)
            .collect()
    }
}

/// プリセット NPC のフラグ (ACBS flags の bit2)。
/// FUN_005595d0 の IsFlag2 ((flags >> 2) & 1) に対応する。
/// 2026-12-18 の ESM 生データ全数センサスで確定: Fallout3.esm
/// の NPC_ 1647 件中、bit2 を持つのは CGPreset{種族}{M/F}{01..10}
/// の 80 件のみ (4 種族 × 2 性別 × 10 件)。
pub const PRESET_FLAG: u32 = 0x04;
