//! # ノートレコード (`NOTE`)
//!
//! Pip-Boy で読めるテキストメモ・ホロテープ・画像ノートの定義。
//!
//! 実データ調査 (Phase 11b、全 6 ESM・1,063 件、`DATA` 値 × サブレコード
//! 相関で確定):
//! - `DATA` = ノート種別 (u8):
//!   - `1` = テキストノート (934 件): `TNAM` が本文テキストそのもの
//!   - `2` = 画像ノート (20 件): `XNAM` が画像テクスチャパス、`TNAM` 無し
//!   - `3` = 音声ノート/ホロテープ (128 件): `SNAM` が話者 NPC (`NPC_`)、
//!     `TNAM` (4 バイト) が台詞トピック (`DIAL`) への FormID 参照
//!   - `0` = 内容ペイロード無し (3 件: `NoteText01/02` テンプレートと
//!     `ProjectPurityHolotape1` — 後者は `ONAM`/`SNAM` のみ持つ)
//! - `ONAM` は関連クエスト (`QUST`、まれに `DIAL`) への FormID 参照 (417 件)
//! - `TNAM` は種別で意味が変わる共用体: テキスト (種別 1) / DIAL 参照 (種別 3)

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, ObjectBounds, REC_NOTE};
use std::io;

/// ノート種別 (`DATA` バイトの実データ分類)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteKind {
    /// `DATA` = 0: 本文ペイロード無し (テンプレート等)
    None,
    /// `DATA` = 1: テキストノート (`TNAM` = 本文)
    Text,
    /// `DATA` = 2: 画像ノート (`XNAM` = 画像パス)
    Image,
    /// `DATA` = 3: 音声ノート (`SNAM` = 話者 NPC, `TNAM` = DIAL 参照)
    Voice,
    /// 未知の種別値 (原文保持)
    Unknown(u8),
}

/// ノートの内容ペイロード (`TNAM` の解釈結果)。
#[derive(Clone, Debug, PartialEq)]
pub enum NoteContent {
    /// テキスト本文 (種別 1)
    Text(String),
    /// 台詞トピック参照 (種別 3)
    Topic(FormId),
}

/// ノートレコード (`NOTE`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NoteRecord {
    /// レコード FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// 表示名 (`FULL`)
    pub full_name: Option<String>,
    /// ワールドオブジェクトのモデル (`MODL`)
    pub model: Option<String>,
    /// モデル境界半径 (`MODB`)
    pub model_radius: Option<f32>,
    /// モデル境界 (`OBND`)
    pub bounds: Option<ObjectBounds>,
    /// アイコン画像パス (`ICON`)
    pub icon: Option<String>,
    /// 種別バイト (`DATA`、原文)
    pub note_type: u8,
    /// 関連クエスト/トピック (`ONAM`)
    pub quest: Option<FormId>,
    /// 話者 NPC (`SNAM`、音声ノート)
    pub speaker: Option<FormId>,
    /// 内容 (`TNAM`: 種別 1 = テキスト、種別 3 = DIAL 参照)
    pub content: Option<NoteContent>,
    /// 画像テクスチャパス (`XNAM`、画像ノート)
    pub image: Option<String>,
    /// 未対応サブレコード (原文保持)
    pub unknown_subrecords: Vec<Subrecord>,
}

impl NoteRecord {
    /// サブレコード配列から NOTE レコードをパースする。
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        if header.type_id != REC_NOTE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Expected NOTE record, found {:?}", header.type_id),
            ));
        }

        let mut edid = String::new();
        let mut full_name = None;
        let mut model = None;
        let mut model_radius = None;
        let mut bounds = None;
        let mut icon = None;
        let mut note_type = 0u8;
        let mut quest = None;
        let mut speaker = None;
        let mut tnam_raw: Option<&Subrecord> = None;
        let mut image = None;
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"FULL" => full_name = Some(sub.as_string()),
                b"MODL" => model = Some(sub.as_string()),
                b"MODB" => {
                    if sub.data.len() >= 4 {
                        model_radius = Some(sub.as_f32()?);
                    }
                }
                b"OBND" => bounds = Some(sub.as_bounds()?),
                b"ICON" => icon = Some(sub.as_string()),
                b"DATA" => {
                    if !sub.data.is_empty() {
                        note_type = sub.data[0];
                    }
                }
                b"ONAM" => {
                    if sub.data.len() >= 4 {
                        quest = Some(sub.as_form_id()?);
                    }
                }
                b"SNAM" => {
                    if sub.data.len() >= 4 {
                        speaker = Some(sub.as_form_id()?);
                    }
                }
                b"TNAM" => tnam_raw = Some(sub),
                b"XNAM" => image = Some(sub.as_string()),
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        // TNAM は種別で解釈が変わる: 4 バイトちょうどなら FormID 参照、
        // それ以外はテキスト本文 (実データ相関で確定)。
        let content = tnam_raw.map(|sub| {
            if sub.data.len() == 4 {
                NoteContent::Topic(sub.as_form_id().unwrap_or(FormId(0)))
            } else {
                NoteContent::Text(sub.as_string())
            }
        });

        Ok(Self {
            form_id: header.form_id,
            edid,
            full_name,
            model,
            model_radius,
            bounds,
            icon,
            note_type,
            quest,
            speaker,
            content,
            image,
            unknown_subrecords,
        })
    }

    /// 種別バイトの分類を返す。
    pub fn kind(&self) -> NoteKind {
        match self.note_type {
            0 => NoteKind::None,
            1 => NoteKind::Text,
            2 => NoteKind::Image,
            3 => NoteKind::Voice,
            other => NoteKind::Unknown(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FourCC;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_NOTE,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00072521),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    fn sub(sig: &[u8; 4], data: &[u8]) -> Subrecord {
        Subrecord {
            type_id: FourCC(*sig),
            data: data.to_vec(),
        }
    }

    #[test]
    fn text_note() {
        // 実データ: FFParadiseFallsProntoNote (DATA=1, TNAM=本文)
        let subs = [
            sub(b"EDID", b"FFParadiseFallsProntoNote\0"),
            sub(b"FULL", b"Note From Pronto\0"),
            sub(b"DATA", &[1]),
            sub(b"TNAM", b"Okay, look. Here's how it is...\0"),
        ];
        let rec = NoteRecord::parse(&header(), &subs).unwrap();
        assert_eq!(rec.kind(), NoteKind::Text);
        assert_eq!(
            rec.content,
            Some(NoteContent::Text("Okay, look. Here's how it is...".into()))
        );
    }

    #[test]
    fn voice_note() {
        // 実データ: SuitHolo (DATA=3, SNAM->NPC_, TNAM->DIAL)
        let subs = [
            sub(b"EDID", b"SuitHolo\0"),
            sub(b"DATA", &[3]),
            sub(b"SNAM", &0x000824ABu32.to_le_bytes()),
            sub(b"TNAM", &0x00052390u32.to_le_bytes()),
        ];
        let rec = NoteRecord::parse(&header(), &subs).unwrap();
        assert_eq!(rec.kind(), NoteKind::Voice);
        assert_eq!(rec.speaker, Some(FormId(0x000824AB)));
        assert_eq!(rec.content, Some(NoteContent::Topic(FormId(0x00052390))));
    }

    #[test]
    fn image_note() {
        let subs = [
            sub(b"EDID", b"TreasureMap\0"),
            sub(b"DATA", &[2]),
            sub(b"XNAM", b"Interface\\Notes\\map.dds\0"),
        ];
        let rec = NoteRecord::parse(&header(), &subs).unwrap();
        assert_eq!(rec.kind(), NoteKind::Image);
        assert_eq!(rec.image.as_deref(), Some("Interface\\Notes\\map.dds"));
        assert_eq!(rec.content, None);
    }
}
