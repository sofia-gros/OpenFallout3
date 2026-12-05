//! # TACT (Talking Activator) レコードモジュール
//!
//! Fallout 3 の「会話するアクティベーター」定義。ラジオ、インターホン、
//! スピーカー付き端末など、アクターではないが音声で話すオブジェクト。
//! Phase 11a で新設 (従来はパーサ自体が存在せず全 85 件が未型付けだった)。
//!
//! 実データ全件調査 (全 6 ESM, 85 件) で確認したサブレコード構成:
//! - `EDID` 全件 / `OBND` 全件 / `MODL` 全件
//! - `FULL` 69 件 / `MODT` 39 件 / `SCRI` 32 件
//! - `VNAM` 59 件: 常に VTYP への FormID (45/46 は VTYP 0x2D/0x2E の小さい
//!   FormID であり、整数フラグではないことを実データで確認済み)
//! - `SNAM` 11 件: ループ音声 (SOUN 参照)
//! - `DEST`/`DSTD`/`DSTF`/`DMDL` 破壊可能ブロック 4 件

use crate::header::RecordHeader;
use crate::records::destructible::DestructibleData;
use crate::subrecord::Subrecord;
use crate::types::{FormId, ObjectBounds, REC_TACT};
use std::io;

/// 会話アクティベーター (`TACT`) レコード。
#[derive(Clone, Debug, PartialEq)]
pub struct TactRecord {
    /// レコード FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// オブジェクト境界ボックス (`OBND`)
    pub bounds: Option<ObjectBounds>,
    /// 表示名 (`FULL`)
    pub full_name: Option<String>,
    /// NIF モデルパス (`MODL`)
    pub model: String,
    /// モデルバウンディング半径 (`MODB`)
    pub model_bound: Option<f32>,
    /// モデルテクスチャデータ (`MODT`, 生バイト保持。他レコード種別と同方式)
    pub model_texture_data: Vec<u8>,
    /// Model texture hashes (`MODT`) - 11b-side name; same content as `model_texture_data`.
    pub texture_hashes: Option<Vec<u8>>,
    /// アタッチされたスクリプト FormID (`SCRI`)
    pub script_id: Option<FormId>,
    /// Script (`SCRI`) - 11b-side name; same content as `script_id`.
    pub script: Option<FormId>,
    /// 音声タイプ (`VNAM`: VTYP 参照)
    pub voice_type: Option<FormId>,
    /// ループ再生サウンド (`SNAM`: SOUN 参照)
    pub loop_sound: Option<FormId>,
    /// Loop sound (`SNAM`) - 11b-side name; same content as `loop_sound`.
    pub sound: Option<FormId>,
    /// 破壊可能データ (`DEST`/`DSTD`/`DSTF`)
    pub destructible: DestructibleData,
    /// 破壊時モデルパス (`DMDL`)
    pub destructible_model: Option<String>,
    /// All destructible-stage model paths (`DMDL`) - 11b-side shape.
    pub dest_models: Vec<String>,
    /// 未知または拡張サブレコード群 (ロスレス保持)
    pub unknown_subrecords: Vec<Subrecord>,
}

impl TactRecord {
    /// サブレコード群から TACT レコードをパースする。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        if header.type_id != REC_TACT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Expected TACT record, found {:?}", header.type_id),
            ));
        }

        let mut edid = String::new();
        let mut bounds = None;
        let mut full_name = None;
        let mut model = String::new();
        let mut model_bound = None;
        let mut model_texture_data = Vec::new();
        let mut texture_hashes = None;
        let mut script_id = None;
        let mut voice_type = None;
        let mut loop_sound = None;
        let mut destructible = DestructibleData::default();
        let mut destructible_model = None;
        let mut dest_models = Vec::new();
        let mut unknown_subrecords = Vec::new();

        let form_id_of = |sub: &Subrecord| -> Option<FormId> {
            if sub.data.len() >= 4 {
                let id = u32::from_le_bytes(sub.data[..4].try_into().unwrap());
                if id != 0 {
                    return Some(FormId(id));
                }
            }
            None
        };

        for sub in subrecords {
            if destructible.absorb(sub.type_id, &sub.data) {
                continue;
            }
            match &sub.type_id.0 {
                b"EDID" => {
                    edid = sub.as_string();
                }
                b"OBND" => {
                    if let Ok(b) = sub.as_bounds() {
                        bounds = Some(b);
                    }
                }
                b"FULL" => {
                    let s = sub.as_string();
                    if !s.is_empty() {
                        full_name = Some(s);
                    }
                }
                b"MODL" => {
                    model = sub.as_string();
                }
                b"MODB" => {
                    if let Ok(b) = sub.as_f32() {
                        model_bound = Some(b);
                    }
                }
                b"MODT" => {
                    model_texture_data = sub.data.clone();
                    texture_hashes = Some(sub.data.clone());
                }
                b"SCRI" => {
                    script_id = form_id_of(sub);
                }
                b"VNAM" => {
                    voice_type = form_id_of(sub);
                }
                b"SNAM" => {
                    loop_sound = form_id_of(sub);
                }
                b"DMDL" => {
                    dest_models.push(sub.as_string());
                    let s = sub.as_string();
                    if !s.is_empty() {
                        destructible_model = Some(s);
                    }
                }
                _ => {
                    unknown_subrecords.push(sub.clone());
                }
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            bounds,
            full_name,
            model,
            model_bound,
            model_texture_data,
            texture_hashes,
            script_id,
            script: script_id,
            voice_type,
            loop_sound,
            sound: loop_sound,
            destructible,
            destructible_model,
            dest_models,
            unknown_subrecords,
        })
    }
}
impl TactRecord {
    /// 11b-side constructor name; identical to `from_record` (Integration R5 union).
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        Self::from_record(header, subrecords)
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
        // Real data: SuperDuperMartTalkActivator (carries SCRI + VNAM). From 11b.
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
        assert_eq!(rec.script_id, Some(FormId(0x0001DC92)));
        assert_eq!(rec.voice_type, Some(FormId(0x00094EEE)));
        assert!(rec.unknown_subrecords.is_empty());
    }
}
