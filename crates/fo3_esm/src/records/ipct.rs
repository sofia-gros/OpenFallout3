//! # IPCT レコード (インパクト) / IPDS レコード (インパクトデータセット)
//!
//! 実データ: IPCT 110 件 / IPDS 46 件 (Fallout3.esm + DLC 5 ESM)。
//! `IPCT DATA` は 24 バイト固定、`DODT` (デカール) は 36 バイト固定。
//! `IPDS DATA` は材質ごとのインパクトサウンド FormID テーブルで、
//! 36 / 40 / 48 バイト (9 / 10 / 12 エントリ) の 3 形態が実在する。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC};
use std::io;

const SUB_EDID: FourCC = FourCC(*b"EDID");
const SUB_MODL: FourCC = FourCC(*b"MODL");
const SUB_MODT: FourCC = FourCC(*b"MODT");
const SUB_DATA: FourCC = FourCC(*b"DATA");
const SUB_DODT: FourCC = FourCC(*b"DODT");
const SUB_SNAM: FourCC = FourCC(*b"SNAM");
const SUB_DNAM: FourCC = FourCC(*b"DNAM");

fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// IPCT `DATA` (24 バイト固定)。
/// 実データのサンプルは全件ほぼ同一値 (0.25, 2, 15.0, 16.0, 1, 0)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactData {
    /// f32 スロット 0 (実データでは 0.25)
    pub field_f0: f32,
    /// u32 スロット 1 (実データでは 2)
    pub field_u1: u32,
    /// f32 スロット 2 (実データでは 15.0)
    pub field_f2: f32,
    /// f32 スロット 3 (実データでは 16.0)
    pub field_f3: f32,
    /// u32 スロット 4 (実データでは 1)
    pub field_u4: u32,
    /// u32 スロット 5 (実データでは 0)
    pub field_u5: u32,
}

/// デカールデータ (`DODT`, 36 バイト固定)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecalData {
    /// f32 スロット 7 個 (最小/最大幅・高さ、深度、光沢、視差スケール等。
    /// 実データサンプル: 8.0, 17.0, 8.0, 17.0, 8.0, 4.0, 1.0)
    pub floats: [f32; 7],
    /// 視差パス数 (実データでは 4)
    pub parallax_passes: u8,
    /// フラグバイト
    pub flags: u8,
    /// 未使用 u16
    pub unused: u16,
    /// デカール色 (RGBA バイト列の u32)
    pub color: u32,
}

/// IPCT レコード (インパクト定義)。
#[derive(Clone, Debug, PartialEq)]
pub struct ImpactRecord {
    /// このレコードの FormID
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 3D モデルパス (MODL)
    pub model: String,
    /// モデルテクスチャ用バイナリ (MODT)。生バイト列で保持する
    pub model_texture_data: Vec<u8>,
    /// インパクトデータ (DATA)
    pub data: Option<ImpactData>,
    /// デカールデータ (DODT)
    pub decal: Option<DecalData>,
    /// サウンド (SNAM -> SOUN)
    pub sound: Option<FormId>,
    /// デカールテクスチャ (DNAM)
    pub decal_texture: Option<FormId>,
}

impl ImpactRecord {
    /// サブレコード列から ImpactRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = ImpactRecord {
            form_id: header.form_id,
            edid: String::new(),
            model: String::new(),
            model_texture_data: Vec::new(),
            data: None,
            decal: None,
            sound: None,
            decal_texture: None,
        };
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_MODL => rec.model = sub.as_string(),
                SUB_MODT => rec.model_texture_data = d.clone(),
                SUB_DATA => {
                    if d.len() >= 24 {
                        rec.data = Some(ImpactData {
                            field_f0: f32_at(d, 0),
                            field_u1: u32_at(d, 4),
                            field_f2: f32_at(d, 8),
                            field_f3: f32_at(d, 12),
                            field_u4: u32_at(d, 16),
                            field_u5: u32_at(d, 20),
                        });
                    }
                }
                SUB_DODT => {
                    if d.len() >= 36 {
                        rec.decal = Some(DecalData {
                            floats: [
                                f32_at(d, 0),
                                f32_at(d, 4),
                                f32_at(d, 8),
                                f32_at(d, 12),
                                f32_at(d, 16),
                                f32_at(d, 20),
                                f32_at(d, 24),
                            ],
                            parallax_passes: d[28],
                            flags: d[29],
                            unused: u16::from_le_bytes([d[30], d[31]]),
                            color: u32_at(d, 32),
                        });
                    }
                }
                SUB_SNAM => rec.sound = sub.as_form_id().ok(),
                SUB_DNAM => rec.decal_texture = sub.as_form_id().ok(),
                _ => {}
            }
        }
        Ok(rec)
    }
}

/// IPDS レコード (インパクトデータセット)。
/// `DATA` は材質種別ごとのインパクトサウンド (SOUN) FormID テーブル。
/// 材質の並びは CREA `NAM4` と同じ材質列挙 (Stone, Dirt, Grass, Glass,
/// Metal, Wood, Organic, Cloth, Water, Hollow Metal, Organic Bug,
/// Organic Glow) に対応する。
#[derive(Clone, Debug, PartialEq)]
pub struct ImpactDatasetRecord {
    /// このレコードの FormID
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 材質ごとのインパクトサウンド FormID 列 (DATA を 4 バイトずつ解釈)
    pub impact_sounds: Vec<FormId>,
}

impl ImpactDatasetRecord {
    /// サブレコード列から ImpactDatasetRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = ImpactDatasetRecord {
            form_id: header.form_id,
            edid: String::new(),
            impact_sounds: Vec::new(),
        };
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_DATA => {
                    rec.impact_sounds = sub
                        .data
                        .chunks_exact(4)
                        .map(|c| FormId(u32::from_le_bytes([c[0], c[1], c[2], c[3]])))
                        .collect();
                }
                _ => {}
            }
        }
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sub(sig: &[u8; 4], data: Vec<u8>) -> Subrecord {
        Subrecord {
            type_id: FourCC(*sig),
            data,
        }
    }

    fn header(sig: &[u8; 4]) -> RecordHeader {
        RecordHeader {
            type_id: FourCC(*sig),
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00005555),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parse_ipct() {
        let mut data = vec![0u8; 24];
        data[0..4].copy_from_slice(&0.25f32.to_le_bytes());
        data[4..8].copy_from_slice(&2u32.to_le_bytes());
        data[8..12].copy_from_slice(&15.0f32.to_le_bytes());
        let mut dodt = vec![0u8; 36];
        dodt[0..4].copy_from_slice(&8.0f32.to_le_bytes());
        dodt[28] = 4;
        let subs = vec![
            sub(b"EDID", b"TestImpact\0".to_vec()),
            sub(b"DATA", data),
            sub(b"DODT", dodt),
            sub(b"SNAM", 0x00006001u32.to_le_bytes().to_vec()),
        ];
        let rec = ImpactRecord::from_record(&header(b"IPCT"), &subs).unwrap();
        let d = rec.data.unwrap();
        assert_eq!(d.field_f0, 0.25);
        assert_eq!(d.field_u1, 2);
        assert_eq!(rec.decal.unwrap().parallax_passes, 4);
        assert_eq!(rec.sound, Some(FormId(0x6001)));
    }

    #[test]
    fn parse_ipds() {
        let mut data = vec![0u8; 48];
        data[24..28].copy_from_slice(&0x0007E683u32.to_le_bytes());
        data[28..32].copy_from_slice(&0x0007E683u32.to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"ClawDataSet\0".to_vec()),
            sub(b"DATA", data),
        ];
        let rec = ImpactDatasetRecord::from_record(&header(b"IPDS"), &subs).unwrap();
        assert_eq!(rec.impact_sounds.len(), 12);
        assert_eq!(rec.impact_sounds[6], FormId(0x7E683));
    }
}
