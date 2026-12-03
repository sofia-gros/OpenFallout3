//! # BPTD レコード (体部位データ)
//!
//! 実データ: 46 件・延べ 285 部位 (Fallout3.esm + DLC 5 ESM)。
//! 部位ごとに `BPTN` (部位名) を先頭とするサブレコード群が繰り返される。
//! `BPND` は 84 バイト固定。`NAM5` は 36 バイト周期の繰り返しパターンを持つ
//! バイナリ (0 / 72 / 144 バイト) で、構造未確定のため生バイト列で保持する。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC};
use std::io;

pub const SUB_EDID: FourCC = FourCC(*b"EDID");
pub const SUB_MODL: FourCC = FourCC(*b"MODL");
pub const SUB_BPTN: FourCC = FourCC(*b"BPTN");
pub const SUB_BPNN: FourCC = FourCC(*b"BPNN");
pub const SUB_BPNT: FourCC = FourCC(*b"BPNT");
pub const SUB_BPNI: FourCC = FourCC(*b"BPNI");
pub const SUB_BPND: FourCC = FourCC(*b"BPND");
pub const SUB_NAM1: FourCC = FourCC(*b"NAM1");
pub const SUB_NAM4: FourCC = FourCC(*b"NAM4");
pub const SUB_NAM5: FourCC = FourCC(*b"NAM5");
pub const SUB_RAGA: FourCC = FourCC(*b"RAGA");

fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// 部位データ本体 (`BPND`, 84 バイト固定)。
/// 先頭は実データで検証済み: ダメージ倍率 1.0, フラグ 8, 部位種別 10,
/// 体力割合 50, アクターバリュー 30, 被弾率 75, 爆発率 30, 破片数 2。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyPartNodeData {
    /// ダメージ倍率
    pub damage_multiplier: f32,
    /// フラグ
    pub flags: u8,
    /// 部位種別
    pub part_type: u8,
    /// 体力割合 (%)
    pub health_percent: u8,
    /// 対応アクターバリュー
    pub actor_value: i8,
    /// 被弾率 (%)
    pub to_hit_chance: u8,
    /// 爆発率 (%)
    pub explodable_chance: u8,
    /// 破片数
    pub debris_count: u16,
    /// 破片 (MISC 等) の FormID
    pub debris: FormId,
    /// 爆発 (EXPL) の FormID
    pub explosion: FormId,
    /// 残り 16 スロット (追跡角度や角度制限等の領域)。
    /// f32 値と FormID が混在するためビット列のまま保持する。
    pub tail_slots: [u32; 16],
}

/// 体部位 1 件分。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BodyPart {
    /// 部位名 (BPTN)
    pub name: String,
    /// ノード名 (BPNN)
    pub node_name: String,
    /// ターゲット名 (BPNT)
    pub target_name: String,
    /// IK 関連バイナリ (BPNI)。生バイト列で保持する
    pub ik_data: Vec<u8>,
    /// 部位データ (BPND)
    pub data: Option<BodyPartNodeData>,
    /// NAM1 (テキスト。空文字列のことが多い)
    pub nam1: String,
    /// NAM4 (テキスト)
    pub nam4: String,
    /// NAM5 バイナリ (36 バイト周期の繰り返し)
    pub nam5: Vec<u8>,
}

/// BPTD レコード (体部位データ定義)。
#[derive(Clone, Debug, PartialEq)]
pub struct BodyPartDataRecord {
    /// このレコードの FormID
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 3D モデルパス (MODL)
    pub model: String,
    /// 部位リスト
    pub parts: Vec<BodyPart>,
    /// ラグドール (RAGA -> RGDL)
    pub ragdoll: Option<FormId>,
}

impl BodyPartDataRecord {
    /// サブレコード列から BodyPartDataRecord を生成する。
    /// `BPTN` の出現ごとに新しい部位を開始する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = BodyPartDataRecord {
            form_id: header.form_id,
            edid: String::new(),
            model: String::new(),
            parts: Vec::new(),
            ragdoll: None,
        };
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_MODL => rec.model = sub.as_string(),
                SUB_BPTN => {
                    let mut part = BodyPart::default();
                    part.name = sub.as_string();
                    rec.parts.push(part);
                }
                SUB_RAGA => rec.ragdoll = sub.as_form_id().ok(),
                _ => {
                    let Some(part) = rec.parts.last_mut() else {
                        continue;
                    };
                    match sub.type_id {
                        SUB_BPNN => part.node_name = sub.as_string(),
                        SUB_BPNT => part.target_name = sub.as_string(),
                        SUB_BPNI => part.ik_data = d.clone(),
                        SUB_BPND => {
                            if d.len() >= 84 {
                                let mut tail = [0u32; 16];
                                for (i, slot) in tail.iter_mut().enumerate() {
                                    *slot = u32_at(d, 20 + i * 4);
                                }
                                part.data = Some(BodyPartNodeData {
                                    damage_multiplier: f32_at(d, 0),
                                    flags: d[4],
                                    part_type: d[5],
                                    health_percent: d[6],
                                    actor_value: d[7] as i8,
                                    to_hit_chance: d[8],
                                    explodable_chance: d[9],
                                    debris_count: u16::from_le_bytes([d[10], d[11]]),
                                    debris: FormId(u32_at(d, 12)),
                                    explosion: FormId(u32_at(d, 16)),
                                    tail_slots: tail,
                                });
                            }
                        }
                        SUB_NAM1 => part.nam1 = sub.as_string(),
                        SUB_NAM4 => part.nam4 = sub.as_string(),
                        SUB_NAM5 => part.nam5 = d.clone(),
                        _ => {}
                    }
                }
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

    #[test]
    fn parse_bptd_two_parts() {
        let mut bpnd = vec![0u8; 84];
        bpnd[0..4].copy_from_slice(&1.0f32.to_le_bytes());
        bpnd[4] = 8;
        bpnd[5] = 10;
        bpnd[6] = 50;
        bpnd[7] = 30;
        bpnd[8] = 75;
        bpnd[9] = 30;
        bpnd[10..12].copy_from_slice(&2u16.to_le_bytes());
        bpnd[12..16].copy_from_slice(&0x000B8FF4u32.to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"TestBodyParts\0".to_vec()),
            sub(b"BPTN", b"Head\0".to_vec()),
            sub(b"BPNN", b"HeadNode\0".to_vec()),
            sub(b"BPND", bpnd.clone()),
            sub(b"BPTN", b"Torso\0".to_vec()),
            sub(b"BPNN", b"TorsoNode\0".to_vec()),
            sub(b"BPND", bpnd),
            sub(b"RAGA", 0x00002A2Au32.to_le_bytes().to_vec()),
        ];
        let header = RecordHeader {
            type_id: FourCC(*b"BPTD"),
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0000B970),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        };
        let rec = BodyPartDataRecord::from_record(&header, &subs).unwrap();
        assert_eq!(rec.parts.len(), 2);
        assert_eq!(rec.parts[0].name, "Head");
        assert_eq!(rec.parts[1].name, "Torso");
        let d = rec.parts[0].data.unwrap();
        assert_eq!(d.damage_multiplier, 1.0);
        assert_eq!(d.part_type, 10);
        assert_eq!(d.health_percent, 50);
        assert_eq!(d.to_hit_chance, 75);
        assert_eq!(d.debris_count, 2);
        assert_eq!(d.debris, FormId(0xB8FF4));
        assert_eq!(rec.ragdoll, Some(FormId(0x2A2A)));
    }
}
