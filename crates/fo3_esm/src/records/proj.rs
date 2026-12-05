//! # PROJ レコード (飛翔体) / EXPL レコード (爆発)
//!
//! 実データ: PROJ 97 件 / EXPL 182 件 (Fallout3.esm + DLC 5 ESM)。
//! `PROJ DATA` は 68 バイト固定、`EXPL DATA` は 52 バイト固定であることを
//! 実測で確認した。参照先シグネチャも実測で確定している
//! (EXPL MNAM -> IMAD, EXPL INAM -> ACTI, PROJ DATA 内の爆発/サウンド FormID)。

use crate::header::RecordHeader;
use crate::records::destructible::{DestructibleData, SUB_DEST, SUB_DSTD, SUB_DSTF};
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, ObjectBounds};
use std::io;

pub const SUB_EDID: FourCC = FourCC(*b"EDID");
pub const SUB_OBND: FourCC = FourCC(*b"OBND");
pub const SUB_FULL: FourCC = FourCC(*b"FULL");
pub const SUB_MODL: FourCC = FourCC(*b"MODL");
pub const SUB_MODT: FourCC = FourCC(*b"MODT");
pub const SUB_DATA: FourCC = FourCC(*b"DATA");
pub const SUB_NAM1: FourCC = FourCC(*b"NAM1");
pub const SUB_NAM2: FourCC = FourCC(*b"NAM2");
pub const SUB_VNAM: FourCC = FourCC(*b"VNAM");
pub const SUB_MNAM: FourCC = FourCC(*b"MNAM");
pub const SUB_INAM: FourCC = FourCC(*b"INAM");
pub const SUB_EITM: FourCC = FourCC(*b"EITM");

fn u16_at(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// PROJ `DATA` (68 バイト固定)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectileData {
    /// フラグ
    pub flags: u16,
    /// 飛翔体種別 (1: Missile, 2: Lobber, 3: Beam, 4: Flame, 5: Cone,
    /// 6: Barrier, 7: Continious Beam)
    pub projectile_type: u16,
    /// 重力 (units/s^2 相当)
    pub gravity: f32,
    /// 初速
    pub speed: f32,
    /// 射程
    pub range: f32,
    /// 光源 (LIGH)
    pub light: FormId,
    /// マズルフラッシュ光源 (LIGH)
    pub muzzle_flash_light: FormId,
    /// トレーサー発生確率
    pub tracer_chance: f32,
    /// 爆発近接距離
    pub explosion_proximity: f32,
    /// 爆発タイマー
    pub explosion_timer: f32,
    /// 爆発 (EXPL)
    pub explosion: FormId,
    /// サウンド (SOUN)
    pub sound: FormId,
    /// 末尾 6 スロット (マズルフラッシュ持続/フェード持続/衝撃力/
    /// サウンド関連/回転速度の領域)。実データでは小さな整数値と
    /// f32 値が混在するため、ビット列のまま保持する。
    pub tail_slots: [u32; 6],
}

/// PROJ レコード (飛翔体定義)。
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectileRecord {
    /// このレコードの FormID
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub name: String,
    /// バウンディングボックス (OBND)
    pub bounds: ObjectBounds,
    /// 3D モデルパス (MODL)
    pub model: String,
    /// マズルフラッシュのモデルパス (NAM1)
    pub muzzle_flash_model: String,
    /// テクスチャデータ (NAM2)。バイナリのため生バイト列で保持する
    pub texture_data: Vec<u8>,
    /// モデルテクスチャ用バイナリ (MODT)。生バイト列で保持する
    pub model_texture_data: Vec<u8>,
    /// 飛翔体データ (DATA)
    pub data: Option<ProjectileData>,
    /// サウンドレベル (VNAM)
    pub sound_level: u32,
    /// 破壊段階データ (DEST/DSTD/DSTF)
    pub destructible: Option<DestructibleData>,
}

impl ProjectileRecord {
    /// サブレコード列から ProjectileRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = ProjectileRecord {
            form_id: header.form_id,
            edid: String::new(),
            name: String::new(),
            bounds: ObjectBounds::default(),
            model: String::new(),
            muzzle_flash_model: String::new(),
            texture_data: Vec::new(),
            model_texture_data: Vec::new(),
            data: None,
            sound_level: 0,
            destructible: None,
        };
        let mut dest = DestructibleData::default();
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.name = sub.as_string(),
                SUB_OBND => rec.bounds = sub.as_bounds().unwrap_or_default(),
                SUB_MODL => rec.model = sub.as_string(),
                SUB_MODT => rec.model_texture_data = d.clone(),
                SUB_NAM1 => rec.muzzle_flash_model = sub.as_string(),
                SUB_NAM2 => rec.texture_data = d.clone(),
                SUB_VNAM => rec.sound_level = sub.as_u32().unwrap_or(0),
                SUB_DATA => {
                    if d.len() >= 68 {
                        rec.data = Some(ProjectileData {
                            flags: u16_at(d, 0),
                            projectile_type: u16_at(d, 2),
                            gravity: f32_at(d, 4),
                            speed: f32_at(d, 8),
                            range: f32_at(d, 12),
                            light: FormId(u32_at(d, 16)),
                            muzzle_flash_light: FormId(u32_at(d, 20)),
                            tracer_chance: f32_at(d, 24),
                            explosion_proximity: f32_at(d, 28),
                            explosion_timer: f32_at(d, 32),
                            explosion: FormId(u32_at(d, 36)),
                            sound: FormId(u32_at(d, 40)),
                            tail_slots: [
                                u32_at(d, 44),
                                u32_at(d, 48),
                                u32_at(d, 52),
                                u32_at(d, 56),
                                u32_at(d, 60),
                                u32_at(d, 64),
                            ],
                        });
                    }
                }
                SUB_DEST | SUB_DSTD | SUB_DSTF => {
                    dest.absorb(sub.type_id, d);
                }
                _ => {}
            }
        }
        if !dest.is_empty() {
            rec.destructible = Some(dest);
        }
        Ok(rec)
    }
}

/// EXPL `DATA` (52 バイト固定 = 13 スロット)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExplosionData {
    /// 爆発力
    pub force: f32,
    /// ダメージ
    pub damage: f32,
    /// 半径
    pub radius: f32,
    /// 光源 (LIGH)
    pub light: FormId,
    /// サウンド 1 (SOUN)
    pub sound1: FormId,
    /// フラグ (実データでは 11 / 81 等)
    pub flags: u32,
    /// イメージスペース半径 (実データでは 8552.0 が支配的)
    pub image_space_radius: f32,
    /// インパクトデータセット (IPDS)
    pub impact_dataset: FormId,
    /// サウンド 2 (SOUN)
    pub sound2: FormId,
    /// u32 スロット (実データでは 10 / 0)
    pub field_36: u32,
    /// f32 スロット (実データでは 100.0)
    pub field_40: f32,
    /// f32 スロット (実データでは 24.0。放射線量候補)
    pub field_44: f32,
    /// u32 スロット (実データでは 1)
    pub field_48: u32,
}

/// EXPL レコード (爆発定義)。
#[derive(Clone, Debug, PartialEq)]
pub struct ExplosionRecord {
    /// このレコードの FormID
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub name: String,
    /// バウンディングボックス (OBND)
    pub bounds: ObjectBounds,
    /// 3D モデルパス (MODL)
    pub model: String,
    /// モデルテクスチャ用バイナリ (MODT)。生バイト列で保持する
    pub model_texture_data: Vec<u8>,
    /// イメージスペースモディファイア (MNAM -> IMAD)
    pub image_space_modifier: Option<FormId>,
    /// 配置オブジェクト (INAM -> ACTI)
    pub placed_object: Option<FormId>,
    /// 付随エンチャント (EITM -> ENCH)
    pub enchantment: Option<FormId>,
    /// 爆発データ (DATA)
    pub data: Option<ExplosionData>,
}

impl ExplosionRecord {
    /// サブレコード列から ExplosionRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = ExplosionRecord {
            form_id: header.form_id,
            edid: String::new(),
            name: String::new(),
            bounds: ObjectBounds::default(),
            model: String::new(),
            model_texture_data: Vec::new(),
            image_space_modifier: None,
            placed_object: None,
            enchantment: None,
            data: None,
        };
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.name = sub.as_string(),
                SUB_OBND => rec.bounds = sub.as_bounds().unwrap_or_default(),
                SUB_MODL => rec.model = sub.as_string(),
                SUB_MODT => rec.model_texture_data = d.clone(),
                SUB_MNAM => rec.image_space_modifier = sub.as_form_id().ok(),
                SUB_INAM => rec.placed_object = sub.as_form_id().ok(),
                SUB_EITM => rec.enchantment = sub.as_form_id().ok(),
                SUB_DATA => {
                    if d.len() >= 52 {
                        rec.data = Some(ExplosionData {
                            force: f32_at(d, 0),
                            damage: f32_at(d, 4),
                            radius: f32_at(d, 8),
                            light: FormId(u32_at(d, 12)),
                            sound1: FormId(u32_at(d, 16)),
                            flags: u32_at(d, 20),
                            image_space_radius: f32_at(d, 24),
                            impact_dataset: FormId(u32_at(d, 28)),
                            sound2: FormId(u32_at(d, 32)),
                            field_36: u32_at(d, 36),
                            field_40: f32_at(d, 40),
                            field_44: f32_at(d, 44),
                            field_48: u32_at(d, 48),
                        });
                    }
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
            form_id: FormId(0x00007777),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parse_proj() {
        let mut data = vec![0u8; 68];
        data[0..2].copy_from_slice(&1u16.to_le_bytes());
        data[2..4].copy_from_slice(&1u16.to_le_bytes());
        data[4..8].copy_from_slice(&0.5f32.to_le_bytes());
        data[8..12].copy_from_slice(&768.0f32.to_le_bytes());
        data[12..16].copy_from_slice(&1250.0f32.to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"TestProj\0".to_vec()),
            sub(b"DATA", data),
            sub(b"VNAM", 2u32.to_le_bytes().to_vec()),
        ];
        let rec = ProjectileRecord::from_record(&header(b"PROJ"), &subs).unwrap();
        let d = rec.data.unwrap();
        assert_eq!(d.projectile_type, 1);
        assert_eq!(d.gravity, 0.5);
        assert_eq!(d.speed, 768.0);
        assert_eq!(d.range, 1250.0);
        assert_eq!(rec.sound_level, 2);
    }

    #[test]
    fn parse_expl() {
        let mut data = vec![0u8; 52];
        data[0..4].copy_from_slice(&1100.0f32.to_le_bytes());
        data[4..8].copy_from_slice(&2000.0f32.to_le_bytes());
        data[8..12].copy_from_slice(&1600.0f32.to_le_bytes());
        data[28..32].copy_from_slice(&0x0001377Bu32.to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"TestExpl\0".to_vec()),
            sub(b"DATA", data),
            sub(b"MNAM", 0x0001512Du32.to_le_bytes().to_vec()),
        ];
        let rec = ExplosionRecord::from_record(&header(b"EXPL"), &subs).unwrap();
        let d = rec.data.unwrap();
        assert_eq!(d.force, 1100.0);
        assert_eq!(d.damage, 2000.0);
        assert_eq!(d.impact_dataset, FormId(0x1377B));
        assert_eq!(rec.image_space_modifier, Some(FormId(0x1512D)));
    }
}
