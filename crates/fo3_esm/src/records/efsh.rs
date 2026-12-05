//! # EFSH レコード (エフェクトシェーダ)
//!
//! 実データ (全 6 ESM, 68 件) 実測:
//! - DATA は可変長 (224..308 バイト)。308 バイト形が正規形 (56 件) で、
//!   短い形は同一レイアウトの末尾が切り取られたもの (全ての形で先頭の
//!   定数列が一致する)。描画への適用は Phase 10c の担当で、ここでは
//!   データとパラメータをモデル化する。
//! - レイアウト: +0 flags (u8) + 3 バイト未使用 (生保持)、
//!   Membrane ブロック @4..92: +4 source blend (u32; 全件 5),
//!   +8 dest blend (u32; 全件 1), +12 op (u32; 全件 3),
//!   +16 edge color (RGBA 4 バイト), +20..92 パラメータ f32 × 18。
//!   Particle ブロック @92..: 先頭 5 dword ({2|6}, 5, 1, 4, {2|6} の
//!   実測) + 後続パラメータ列 (f32 として保持)。
//! - ICON は粒子テクスチャ、ICO2 は第 2 テクスチャ、NAM7 はアドオン
//!   テクスチャのパス (実測: いずれも .dds パス文字列)。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_DATA, SUB_EDID, SUB_ICON};
use std::io;

pub const SUB_ICO2: FourCC = FourCC(*b"ICO2");
pub const SUB_NAM7: FourCC = FourCC(*b"NAM7");

/// Membrane シェーダブロック (@4..92, 88 バイト)。
#[derive(Clone, Debug, PartialEq)]
pub struct EfshMembraneBlock {
    /// ソースブレンド (+4)。実データでは全件 5。
    pub source_blend: u32,
    /// デストブレンド (+8)。実データでは全件 1。
    pub dest_blend: u32,
    /// ブレンド op (+12)。実データでは全件 3。
    pub blend_op: u32,
    /// エッジ色 (+16, RGBA)
    pub edge_color: [u8; 4],
    /// 後続パラメータ (+20..92, f32 × 18: 色・フェード係数群)
    pub params: [f32; 18],
}

/// Particle シェーダブロック (@92..)。
#[derive(Clone, Debug, PartialEq)]
pub struct EfshParticleBlock {
    /// 先頭 5 dword (実測: {2|6}, 5, 1, 4, {2|6})
    pub header: [u32; 5],
    /// 後続パラメータ列 (f32; 切り取り形では短くなる)
    pub params: Vec<f32>,
}

/// エフェクトシェーダデータ (DATA, 可変長)。生バイトも保持する。
#[derive(Clone, Debug, PartialEq)]
pub struct EfshData {
    /// フラグバイト (+0)
    pub flags: u8,
    /// +1..4 の未使用領域 (未初期化値が残るため生保持)
    pub tail3: [u8; 3],
    /// Membrane ブロック (92 バイト以上ある場合)
    pub membrane: Option<EfshMembraneBlock>,
    /// Particle ブロック (112 バイト以上ある場合)
    pub particle: Option<EfshParticleBlock>,
    /// DATA の生バイト全体
    pub raw: Vec<u8>,
}

impl EfshData {
    pub fn parse(data: &[u8]) -> io::Result<Self> {
        if data.len() < 4 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "EFSH DATA too small (need at least 4 bytes)",
            ));
        }
        let u32_at = |o: usize| u32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        let f32_at = |o: usize| f32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        let membrane = if data.len() >= 92 {
            let mut params = [0f32; 18];
            for (i, p) in params.iter_mut().enumerate() {
                *p = f32_at(20 + i * 4);
            }
            Some(EfshMembraneBlock {
                source_blend: u32_at(4),
                dest_blend: u32_at(8),
                blend_op: u32_at(12),
                edge_color: [data[16], data[17], data[18], data[19]],
                params,
            })
        } else {
            None
        };
        let particle = if data.len() >= 112 {
            let header = [
                u32_at(92),
                u32_at(96),
                u32_at(100),
                u32_at(104),
                u32_at(108),
            ];
            let mut params = Vec::new();
            let mut off = 112;
            while off + 4 <= data.len() {
                params.push(f32_at(off));
                off += 4;
            }
            Some(EfshParticleBlock { header, params })
        } else {
            None
        };
        Ok(EfshData {
            flags: data[0],
            tail3: [data[1], data[2], data[3]],
            membrane,
            particle,
            raw: data.to_vec(),
        })
    }
}

/// エフェクトシェーダレコード (EFSH)。
#[derive(Clone, Debug, PartialEq)]
pub struct EffectShaderRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 粒子テクスチャ (ICON)
    pub icon: Option<String>,
    /// 第 2 テクスチャ (ICO2)
    pub icon2: Option<String>,
    /// アドオンテクスチャ (NAM7)
    pub addon_texture: Option<String>,
    /// シェーダデータ (DATA)
    pub data: Option<EfshData>,
}

impl EffectShaderRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = EffectShaderRecord {
            form_id: header.form_id,
            edid: String::new(),
            icon: None,
            icon2: None,
            addon_texture: None,
            data: None,
        };
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_ICON => rec.icon = Some(sub.as_string()),
                SUB_ICO2 => rec.icon2 = Some(sub.as_string()),
                SUB_NAM7 => rec.addon_texture = Some(sub.as_string()),
                SUB_DATA => rec.data = Some(EfshData::parse(&sub.data)?),
                _ => {}
            }
        }
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::REC_EFSH;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_EFSH,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0005_5B50),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parses_canonical_308_form() {
        let mut data = vec![0u8; 308];
        data[0] = 0x08;
        data[4..8].copy_from_slice(&5u32.to_le_bytes());
        data[8..12].copy_from_slice(&1u32.to_le_bytes());
        data[12..16].copy_from_slice(&3u32.to_le_bytes());
        data[16..20].copy_from_slice(&[0x9F, 0xBF, 0x9F, 0x00]);
        data[92..96].copy_from_slice(&6u32.to_le_bytes());
        let subs = vec![
            Subrecord {
                type_id: SUB_EDID,
                data: b"HaroldLiniment\0".to_vec(),
            },
            Subrecord {
                type_id: SUB_DATA,
                data,
            },
        ];
        let rec = EffectShaderRecord::from_record(&header(), &subs).unwrap();
        let d = rec.data.unwrap();
        assert_eq!(d.flags, 0x08);
        let m = d.membrane.unwrap();
        assert_eq!(m.source_blend, 5);
        assert_eq!(m.edge_color, [0x9F, 0xBF, 0x9F, 0x00]);
        let p = d.particle.unwrap();
        assert_eq!(p.header[0], 6);
        assert_eq!(p.params.len(), 49);
    }

    #[test]
    fn parses_truncated_form() {
        let mut data = vec![0u8; 224];
        data[4..8].copy_from_slice(&5u32.to_le_bytes());
        let d = EfshData::parse(&data).unwrap();
        assert!(d.membrane.is_some());
        assert!(d.particle.is_some());
        assert_eq!(d.raw.len(), 224);
    }
}
