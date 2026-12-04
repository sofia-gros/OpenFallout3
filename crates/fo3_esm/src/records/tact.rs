//! # トーキングアクティベーター (`TACT`)
//!
//! 拡声器・インターホン・PA スピーカーなど、「アクティベートすると
//! 音声タイプ (`VNAM`) を使って台詞トピックを発話する」配置物。
//! エンクレイヴのプロパガンダ拡声器、GNR 拡声器、Liberty Prime の
//! 音声エミッタなどがこれにあたる (実データ 85 件、全件 `MODL` 保持)。
//!
//! 実データ調査 (Phase 11b): `VNAM` (音声タイプ) 59 件、`SCRI`
//! (スクリプト) 32 件、`SNAM` (ループ音声 SOUN) 11 件、破壊段階
//! (`DEST`/`DSTD`/`DSTF`/`DMDL`) は 17 件が保持する。

use crate::header::RecordHeader;
use crate::records::destructible::DestructibleData;
use crate::subrecord::Subrecord;
use crate::types::{FormId, ObjectBounds, REC_TACT};
use std::io;

/// トーキングアクティベーター (`TACT`)。
#[derive(Clone, Debug, PartialEq)]
pub struct TactRecord {
    /// レコード FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// 表示名 (`FULL`)
    pub full_name: Option<String>,
    /// モデルパス (`MODL`)
    pub model: String,
    /// モデル境界 (`OBND`)
    pub bounds: Option<ObjectBounds>,
    /// モデルテクスチャハッシュ列 (`MODT`、原文保持)
    pub texture_hashes: Option<Vec<u8>>,
    /// スクリプト (`SCRI`)
    pub script: Option<FormId>,
    /// 音声タイプ (`VNAM`): 発話に使う `VTYP` への参照
    pub voice_type: Option<FormId>,
    /// ループ音声 (`SNAM`): `SOUN` への参照
    pub sound: Option<FormId>,
    /// 破壊段階データ (`DEST`/`DSTD`/`DSTF`)
    pub destructible: DestructibleData,
    /// 破壊段階モデル (`DMDL`) のパス列
    pub dest_models: Vec<String>,
    /// 未対応サブレコード (原文保持)
    pub unknown_subrecords: Vec<Subrecord>,
}

impl TactRecord {
    /// サブレコード配列から TACT レコードをパースする。
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        if header.type_id != REC_TACT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Expected TACT record, found {:?}", header.type_id),
            ));
        }

        let mut edid = String::new();
        let mut full_name = None;
        let mut model = String::new();
        let mut bounds = None;
        let mut texture_hashes = None;
        let mut script = None;
        let mut voice_type = None;
        let mut sound = None;
        let mut destructible = DestructibleData::default();
        let mut dest_models = Vec::new();
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            if destructible.absorb(sub.type_id, &sub.data) {
                continue;
            }
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"FULL" => full_name = Some(sub.as_string()),
                b"MODL" => model = sub.as_string(),
                b"OBND" => bounds = Some(sub.as_bounds()?),
                b"MODT" => texture_hashes = Some(sub.data.clone()),
                b"SCRI" => {
                    if sub.data.len() >= 4 {
                        script = Some(sub.as_form_id()?);
                    }
                }
                b"VNAM" => {
                    if sub.data.len() >= 4 {
                        voice_type = Some(sub.as_form_id()?);
                    }
                }
                b"SNAM" => {
                    if sub.data.len() >= 4 {
                        sound = Some(sub.as_form_id()?);
                    }
                }
                b"DMDL" => dest_models.push(sub.as_string()),
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            full_name,
            model,
            bounds,
            texture_hashes,
            script,
            voice_type,
            sound,
            destructible,
            dest_models,
            unknown_subrecords,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FourCC;

    fn sub(sig: &[u8; 4], data: &[u8]) -> Subrecord {
        Subrecord {
            type_id: FourCC(*sig),
            data: data.to_vec(),
        }
    }

    #[test]
    fn loudspeaker() {
        // 実データ: SuperDuperMartTalkActivator (SCRI + VNAM 保持)
        let header = RecordHeader {
            type_id: REC_TACT,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0007E1DF),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        };
        let subs = [
            sub(b"EDID", b"SuperDuperMartTalkActivator\0"),
            sub(b"FULL", b"Loudspeaker\0"),
            sub(b"MODL", b"Clutter\\QuestItems\\MS17LoudSpeakers01.NIF\0"),
            sub(b"SCRI", &0x0001DC92u32.to_le_bytes()),
            sub(b"VNAM", &0x00094EEEu32.to_le_bytes()),
        ];
        let rec = TactRecord::parse(&header, &subs).unwrap();
        assert_eq!(rec.edid, "SuperDuperMartTalkActivator");
        assert_eq!(rec.script, Some(FormId(0x0001DC92)));
        assert_eq!(rec.voice_type, Some(FormId(0x00094EEE)));
        assert!(rec.unknown_subrecords.is_empty());
    }
}
