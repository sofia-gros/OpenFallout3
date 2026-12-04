//! # 音響空間レコード (`ASPC`)
//!
//! セルの音響特性 (リバーブ種別と環境音) を定義する。セル側からは
//! `CELL.XCAS` で参照される (実データ: 636 セルが 52 種を参照)。
//!
//! 実データ調査 (Phase 11b、全 6 ESM・73 件):
//! - `ANAM` (u32) は全件出現: リバーブ/環境プリセットのインデックス
//!   (実測値 0x09 / 0x0E / 0x19 など小さな整数)
//! - `SNAM` (55 件) は環境ループ音声 (`SOUN`) への参照
//! - `RDAT` (46 件, 4 バイト) はリージョン音響データへの参照 (原文保持)

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, ObjectBounds, REC_ASPC};
use std::io;

/// 音響空間レコード (`ASPC`)。
#[derive(Clone, Debug, PartialEq)]
pub struct AspcRecord {
    /// レコード FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// 境界 (`OBND`)
    pub bounds: Option<ObjectBounds>,
    /// 環境プリセットインデックス (`ANAM`)
    pub environment_type: u32,
    /// 環境ループ音声 (`SNAM`): `SOUN` への参照
    pub ambient_sound: Option<FormId>,
    /// リージョン音響データ (`RDAT`、原文 u32)
    pub region_sound_data: Option<u32>,
    /// 未対応サブレコード (原文保持)
    pub unknown_subrecords: Vec<Subrecord>,
}

impl AspcRecord {
    /// サブレコード配列から ASPC レコードをパースする。
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        if header.type_id != REC_ASPC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Expected ASPC record, found {:?}", header.type_id),
            ));
        }

        let mut edid = String::new();
        let mut bounds = None;
        let mut environment_type = 0u32;
        let mut ambient_sound = None;
        let mut region_sound_data = None;
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"OBND" => bounds = Some(sub.as_bounds()?),
                b"ANAM" => {
                    if sub.data.len() >= 4 {
                        environment_type = sub.as_u32()?;
                    }
                }
                b"SNAM" => {
                    if sub.data.len() >= 4 {
                        ambient_sound = Some(sub.as_form_id()?);
                    }
                }
                b"RDAT" => {
                    if sub.data.len() >= 4 {
                        region_sound_data = Some(sub.as_u32()?);
                    }
                }
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            bounds,
            environment_type,
            ambient_sound,
            region_sound_data,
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
    fn vault_room() {
        // 実データ: IntVault87Default01 (SNAM + ANAM=0x0E)
        let header = RecordHeader {
            type_id: REC_ASPC,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0007E6E8),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        };
        let subs = [
            sub(b"EDID", b"IntVault87Default01\0"),
            sub(b"SNAM", &0x0007E6E6u32.to_le_bytes()),
            sub(b"ANAM", &0x0Eu32.to_le_bytes()),
        ];
        let rec = AspcRecord::parse(&header, &subs).unwrap();
        assert_eq!(rec.edid, "IntVault87Default01");
        assert_eq!(rec.environment_type, 0x0E);
        assert_eq!(rec.ambient_sound, Some(FormId(0x0007E6E6)));
    }
}
