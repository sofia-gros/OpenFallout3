//! # RACE レコード (種族定義)
//!
//! 実データ実測 (30 件) に基づく構造:
//! - DATA (36 バイト): {スキルブースト 7 組 (i8 skillIdx, i8 boost),
//!   u32 flags @14, f32 maleHeight/femaleHeight/maleWeight/femaleWeight @18,
//!   u16 tail @34}。サンプル種族ではブーストは全て (-1, 0)。Child 系種族の
//!   身長/体重欄には GECK の未初期化値 (0xCCCD パターン) が残るため、
//!   格納値のまま保持する。
//! - ONAM = 年長側種族、YNAM = 年少側種族、VTCK = 音声 (男/女 2 FormID)、
//!   DNAM = デフォルト髪型 (男/女)、CNAM = デフォルト髪色 index (2 バイト)、
//!   PNAM/UNAM = f32、ATTR = 2 バイト。
//! - 部位リスト: NAM0..NAM1 間が頭部、NAM1 以降が体部。各区間は長さ 0 の
//!   MNAM (男) / FNAM (女) マーカーで性別リストに分かれ、INDX 始まりの
//!   エントリ {INDX, MODL?, MODT? (24 バイト倍数の生テクスチャデータ),
//!   MODD?, ICON?} が並ぶ。
//! - HNAM = 髪型 FormID 配列、ENAM = 目 FormID 配列。
//! - FaceGen: MNAM/FNAM マーカー配下に {FGGS 200B, FGGA 120B, FGTS 200B,
//!   SNAM 2 バイト生データ} の組 (性別ごと)。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, FourCC, SUB_DATA, SUB_EDID, SUB_ENAM, SUB_FGGA, SUB_FGGS, SUB_FGTS, SUB_FULL,
    SUB_HNAM, SUB_ICON, SUB_INDX, SUB_MODL, SUB_MODT, SUB_NAM0, SUB_SNAM, SUB_VTCK,
};
use std::io;

pub const SUB_DESC: FourCC = FourCC(*b"DESC");
pub const SUB_NAM2: FourCC = FourCC(*b"NAM2");
pub const SUB_ONAM: FourCC = FourCC(*b"ONAM");
pub const SUB_YNAM: FourCC = FourCC(*b"YNAM");
pub const SUB_DNAM: FourCC = FourCC(*b"DNAM");
pub const SUB_CNAM_R: FourCC = FourCC(*b"CNAM");
pub const SUB_PNAM_R: FourCC = FourCC(*b"PNAM");
pub const SUB_UNAM: FourCC = FourCC(*b"UNAM");
pub const SUB_ATTR: FourCC = FourCC(*b"ATTR");
pub const SUB_NAM1: FourCC = FourCC(*b"NAM1");
pub const SUB_MNAM: FourCC = FourCC(*b"MNAM");
pub const SUB_FNAM: FourCC = FourCC(*b"FNAM");
pub const SUB_MODD: FourCC = FourCC(*b"MODD");

fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_list(d: &[u8]) -> Vec<f32> {
    d.chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

/// 種族 DATA (36 バイト) の実測レイアウト。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaceData {
    /// スキルブースト 7 組 (スキル index, ブースト値)。未使用枠は (-1, 0)。
    pub skill_boosts: [(i8, i8); 7],
    /// フラグ (@14)
    pub flags: u32,
    /// 男性の身長倍率
    pub male_height: f32,
    /// 女性の身長倍率
    pub female_height: f32,
    /// 男性の体重倍率
    pub male_weight: f32,
    /// 女性の体重倍率
    pub female_weight: f32,
    /// @34 の u16 (Caucasian で 1、OldAged で 0)
    pub tail: u16,
}

/// 部位エントリ 1 件 (INDX 始まり)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RacePartEntry {
    /// 部位 index (INDX)
    pub index: u32,
    /// モデルパス (MODL)
    pub model: Option<String>,
    /// MODT 生テクスチャデータ列 (24 バイト倍数)
    pub texture_data: Vec<Vec<u8>>,
    /// MODD (実測: 頭 = 2、左手 = 8、右手 = 4)
    pub modd: Option<u8>,
    /// アイコンパス (ICON)
    pub icon: Option<String>,
}

/// 性別ごとの部位リスト。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaceParts {
    pub male: Vec<RacePartEntry>,
    pub female: Vec<RacePartEntry>,
}

/// 性別ごとの FaceGen 係数セット。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaceFaceGen {
    /// FGGS 対称幾何係数 (50 float)
    pub geometry_symmetric: Option<Vec<f32>>,
    /// FGGA 非対称幾何係数 (30 float)
    pub geometry_asymmetric: Option<Vec<f32>>,
    /// FGTS 対称テクスチャ係数 (50 float)
    pub texture_symmetric: Option<Vec<f32>>,
    /// SNAM 生バイト (2 バイト)
    pub snam: Option<Vec<u8>>,
}

/// 種族定義レコード (RACE)。
#[derive(Clone, Debug, PartialEq)]
pub struct RaceRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// 説明文 (DESC)。実データでは全件空文字列。
    pub description: Option<String>,
    /// NAM2 マーカー (長さ 0) が存在したか
    pub has_nam2: bool,
    /// 種族データ (DATA)
    pub data: Option<RaceData>,
    /// 年長側種族 (ONAM)
    pub older_race: Option<FormId>,
    /// 年少側種族 (YNAM)
    pub younger_race: Option<FormId>,
    /// 音声タイプ (VTCK: [男, 女])
    pub voice_types: Option<[FormId; 2]>,
    /// デフォルト髪型 (DNAM: [男, 女])
    pub default_hair: Option<[FormId; 2]>,
    /// デフォルト髪色 index (CNAM: [男, 女])
    pub default_hair_color: Option<[u8; 2]>,
    /// PNAM (実測 5.0)
    pub pnam: Option<f32>,
    /// UNAM (実測 3.0)
    pub unam: Option<f32>,
    /// ATTR (2 バイト、実測 (5, 5) が典型)
    pub attr: Option<[u8; 2]>,
    /// 頭部部位 (NAM0..NAM1)
    pub head_parts: RaceParts,
    /// 体部部位 (NAM1 以降)
    pub body_parts: RaceParts,
    /// 使用可能な髪型 (HNAM 配列)
    pub hairs: Vec<FormId>,
    /// 使用可能な目 (ENAM 配列)
    pub eyes: Vec<FormId>,
    /// 男性 FaceGen
    pub facegen_male: RaceFaceGen,
    /// 女性 FaceGen
    pub facegen_female: RaceFaceGen,
}

#[derive(Clone, Copy, PartialEq)]
enum Section {
    None,
    Head,
    Body,
}

#[derive(Clone, Copy, PartialEq)]
enum Gender {
    Male,
    Female,
}

impl RaceRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = RaceRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            description: None,
            has_nam2: false,
            data: None,
            older_race: None,
            younger_race: None,
            voice_types: None,
            default_hair: None,
            default_hair_color: None,
            pnam: None,
            unam: None,
            attr: None,
            head_parts: RaceParts::default(),
            body_parts: RaceParts::default(),
            hairs: Vec::new(),
            eyes: Vec::new(),
            facegen_male: RaceFaceGen::default(),
            facegen_female: RaceFaceGen::default(),
        };
        let mut section = Section::None;
        let mut gender = Gender::Male;
        let mut pending: Option<RacePartEntry> = None;

        // 部位エントリの確定: 現在の区間・性別リストへ追加する。
        macro_rules! flush {
            () => {
                if let Some(entry) = pending.take() {
                    let target = match (section, gender) {
                        (Section::Head, Gender::Male) => Some(&mut rec.head_parts.male),
                        (Section::Head, Gender::Female) => Some(&mut rec.head_parts.female),
                        (Section::Body, Gender::Male) => Some(&mut rec.body_parts.male),
                        (Section::Body, Gender::Female) => Some(&mut rec.body_parts.female),
                        (Section::None, _) => None,
                    };
                    if let Some(list) = target {
                        list.push(entry);
                    }
                }
            };
        }

        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_DESC => rec.description = Some(sub.as_string()),
                SUB_NAM2 => rec.has_nam2 = true,
                SUB_DATA => {
                    if d.len() >= 36 {
                        let mut boosts = [(0i8, 0i8); 7];
                        for (i, b) in boosts.iter_mut().enumerate() {
                            *b = (d[i * 2] as i8, d[i * 2 + 1] as i8);
                        }
                        rec.data = Some(RaceData {
                            skill_boosts: boosts,
                            flags: u32_at(d, 14),
                            male_height: f32_at(d, 18),
                            female_height: f32_at(d, 22),
                            male_weight: f32_at(d, 26),
                            female_weight: f32_at(d, 30),
                            tail: u16::from_le_bytes([d[34], d[35]]),
                        });
                    }
                }
                SUB_ONAM => rec.older_race = sub.as_form_id().ok(),
                SUB_YNAM => rec.younger_race = sub.as_form_id().ok(),
                SUB_VTCK => {
                    if d.len() >= 8 {
                        rec.voice_types = Some([FormId(u32_at(d, 0)), FormId(u32_at(d, 4))]);
                    }
                }
                SUB_DNAM => {
                    if d.len() >= 8 {
                        rec.default_hair = Some([FormId(u32_at(d, 0)), FormId(u32_at(d, 4))]);
                    }
                }
                SUB_CNAM_R => {
                    if d.len() >= 2 {
                        rec.default_hair_color = Some([d[0], d[1]]);
                    }
                }
                SUB_PNAM_R => rec.pnam = sub.as_f32().ok(),
                SUB_UNAM => rec.unam = sub.as_f32().ok(),
                SUB_ATTR => {
                    if d.len() >= 2 {
                        rec.attr = Some([d[0], d[1]]);
                    }
                }
                SUB_NAM0 => {
                    flush!();
                    section = Section::Head;
                    gender = Gender::Male;
                }
                SUB_NAM1 => {
                    flush!();
                    section = Section::Body;
                    gender = Gender::Male;
                }
                SUB_MNAM => {
                    flush!();
                    gender = Gender::Male;
                }
                SUB_FNAM => {
                    flush!();
                    gender = Gender::Female;
                }
                SUB_INDX => {
                    flush!();
                    if d.len() >= 4 {
                        pending = Some(RacePartEntry {
                            index: u32_at(d, 0),
                            ..Default::default()
                        });
                    }
                }
                SUB_MODL => {
                    if let Some(e) = pending.as_mut() {
                        e.model = Some(sub.as_string());
                    }
                }
                SUB_MODT => {
                    if let Some(e) = pending.as_mut() {
                        e.texture_data.push(d.clone());
                    }
                }
                SUB_MODD => {
                    if let Some(e) = pending.as_mut() {
                        if !d.is_empty() {
                            e.modd = Some(d[0]);
                        }
                    }
                }
                SUB_ICON => {
                    if let Some(e) = pending.as_mut() {
                        e.icon = Some(sub.as_string());
                    }
                }
                SUB_HNAM => {
                    for chunk in d.chunks_exact(4) {
                        rec.hairs.push(FormId(u32::from_le_bytes([
                            chunk[0], chunk[1], chunk[2], chunk[3],
                        ])));
                    }
                }
                SUB_ENAM => {
                    for chunk in d.chunks_exact(4) {
                        rec.eyes.push(FormId(u32::from_le_bytes([
                            chunk[0], chunk[1], chunk[2], chunk[3],
                        ])));
                    }
                }
                SUB_FGGS => {
                    let fg = if gender == Gender::Male {
                        &mut rec.facegen_male
                    } else {
                        &mut rec.facegen_female
                    };
                    fg.geometry_symmetric = Some(f32_list(d));
                }
                SUB_FGGA => {
                    let fg = if gender == Gender::Male {
                        &mut rec.facegen_male
                    } else {
                        &mut rec.facegen_female
                    };
                    fg.geometry_asymmetric = Some(f32_list(d));
                }
                SUB_FGTS => {
                    let fg = if gender == Gender::Male {
                        &mut rec.facegen_male
                    } else {
                        &mut rec.facegen_female
                    };
                    fg.texture_symmetric = Some(f32_list(d));
                }
                SUB_SNAM => {
                    // RACE 文脈の SNAM は FaceGen 付随の 2 バイト生データ。
                    let fg = if gender == Gender::Male {
                        &mut rec.facegen_male
                    } else {
                        &mut rec.facegen_female
                    };
                    fg.snam = Some(d.clone());
                }
                _ => {}
            }
        }
        flush!();
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::REC_RACE;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_RACE,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0000_0019),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parses_caucasian_like_race() {
        let mut data = vec![0u8; 36];
        for i in 0..7 {
            data[i * 2] = (-1i8) as u8;
        }
        data[18..22].copy_from_slice(&1.0f32.to_le_bytes());
        data[22..26].copy_from_slice(&1.0f32.to_le_bytes());
        data[26..30].copy_from_slice(&1.0f32.to_le_bytes());
        data[30..34].copy_from_slice(&1.0f32.to_le_bytes());
        data[34..36].copy_from_slice(&1u16.to_le_bytes());
        let mut vtck = Vec::new();
        vtck.extend_from_slice(&0x2Du32.to_le_bytes());
        vtck.extend_from_slice(&0x2Eu32.to_le_bytes());
        let subs = vec![
            Subrecord { type_id: SUB_EDID, data: b"Caucasian\0".to_vec() },
            Subrecord { type_id: SUB_DATA, data },
            Subrecord { type_id: SUB_ONAM, data: 0x42C3u32.to_le_bytes().to_vec() },
            Subrecord { type_id: SUB_YNAM, data: 0x42C2u32.to_le_bytes().to_vec() },
            Subrecord { type_id: SUB_VTCK, data: vtck },
            Subrecord { type_id: SUB_NAM0, data: vec![] },
            Subrecord { type_id: SUB_MNAM, data: vec![] },
            Subrecord { type_id: SUB_INDX, data: 0u32.to_le_bytes().to_vec() },
            Subrecord { type_id: SUB_MODL, data: b"head.nif\0".to_vec() },
            Subrecord { type_id: SUB_NAM1, data: vec![] },
        ];
        let rec = RaceRecord::from_record(&header(), &subs).unwrap();
        let d = rec.data.unwrap();
        assert_eq!(d.skill_boosts[0], (-1, 0));
        assert_eq!(d.male_height, 1.0);
        assert_eq!(d.tail, 1);
        assert_eq!(rec.older_race, Some(FormId(0x42C3)));
        assert_eq!(rec.voice_types, Some([FormId(0x2D), FormId(0x2E)]));
        assert_eq!(rec.head_parts.male.len(), 1);
        assert_eq!(rec.head_parts.male[0].model.as_deref(), Some("head.nif"));
    }
}
