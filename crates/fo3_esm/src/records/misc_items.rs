use std::io;

use crate::header::RecordHeader;
use crate::records::effect_list::{EffectItem, EffectListBuilder};
use crate::subrecord::Subrecord;
use crate::types::{FormId, ObjectBounds};

/// 薬品・回復アイテム (Alchemy / Ingestible) レコード。
///
/// FO3 実データ (83 件) 実測 (Phase 10a で効果リストまで完全モデル化):
/// - DATA = weight (f32) のみ。
/// - ENIT は 20 バイト: +0 value (i32), +4 flags (u8; 実測 1 = 中毒性
///   ケミカル, 3 = 食料, 5 = 非中毒性の薬品) + 未使用 3 バイト (生保持),
///   +8 addiction spell (FormID; SPEL type 10 を指す), +12 addiction
///   chance (f32; 実測 0 / 0.05 / 0.1 / 0.2), +16 consume sound (SOUN)。
/// - 効果リストは effect_list の共通形式 (EFID/EFIT/CTDA)。
///   旧 `alch_flags` (u32) は +4..8 の未初期化混じり領域をそのまま
///   読んでいた誤りのため廃止し、上記の正しいフィールドに置換した。
#[derive(Clone, Debug, Default)]
pub struct AlchRecord {
    pub form_id: FormId,
    pub flags: u32,
    pub editor_id: Option<String>,
    pub full_name: Option<String>,
    pub model: Option<String>,
    pub icon: Option<String>,
    pub mini_icon: Option<String>,
    pub script_id: Option<FormId>,
    pub pickup_sound: Option<FormId>,
    pub drop_sound: Option<FormId>,
    pub weight: f32,
    pub value: i32,
    /// ENIT +4 のフラグバイト
    pub ingestible_flags: u8,
    /// ENIT +5..8 の未使用領域 (未初期化値が残るため生保持)
    pub enit_tail: [u8; 3],
    /// 中毒スペル (ENIT +8; SPEL)。中毒性が無いアイテムでは None。
    pub addiction_spel: Option<FormId>,
    /// 中毒確率 (ENIT +12, f32)。使用ごとにこの確率で中毒が付く。
    pub addiction_chance: f32,
    /// 摂取サウンド (ENIT +16; SOUN)
    pub consume_sound: Option<FormId>,
    /// 境界ボックス (OBND)
    pub bounds: Option<ObjectBounds>,
    /// 装備タイプ (ETYP; 実測サンプル: 10 = ケミカル, 11 = 回復薬, 12 = 食料)
    pub equip_type: Option<i32>,
    /// モデルテクスチャ (MODT) の生バイト
    pub model_textures: Option<Vec<u8>>,
    /// 効果リスト (EFID/EFIT/CTDA)
    pub effects: Vec<EffectItem>,
    /// 全サブレコードをロスレス保持
    pub unknown_subrecords: Vec<Subrecord>,
}

impl AlchRecord {
    /// レコードヘッダーとサブレコード列から AlchRecord をパースする。
    /// 参照元: `references/openmw/components/esm4/loadalch.cpp`
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = AlchRecord {
            form_id: header.form_id,
            flags: header.flags,
            unknown_subrecords: subrecords.to_vec(),
            ..Default::default()
        };
        let mut builder = EffectListBuilder::new();

        for sub in subrecords {
            if builder.push(sub) {
                continue;
            }
            match &sub.type_id.0 {
                b"EDID" => {
                    rec.editor_id = Some(sub.as_string());
                }
                b"FULL" => {
                    rec.full_name = Some(sub.as_string());
                }
                b"MODL" => {
                    rec.model = Some(sub.as_string());
                }
                b"ICON" => {
                    rec.icon = Some(sub.as_string());
                }
                b"MICO" => {
                    rec.mini_icon = Some(sub.as_string());
                }
                b"SCRI" => {
                    if sub.data.len() >= 4 {
                        let id = u32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                        rec.script_id = Some(FormId(id));
                    }
                }
                b"DATA" => {
                    if sub.data.len() >= 4 {
                        rec.weight = f32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                    }
                }
                b"ENIT" => {
                    // FO3 実測 20 バイト形 (上記構造コメント参照)
                    let d = &sub.data;
                    if d.len() >= 4 {
                        rec.value = i32::from_le_bytes(d[0..4].try_into().unwrap());
                    }
                    if d.len() >= 8 {
                        rec.ingestible_flags = d[4];
                        rec.enit_tail = [d[5], d[6], d[7]];
                    }
                    if d.len() >= 12 {
                        let id = u32::from_le_bytes(d[8..12].try_into().unwrap());
                        rec.addiction_spel = if id != 0 { Some(FormId(id)) } else { None };
                    }
                    if d.len() >= 16 {
                        rec.addiction_chance =
                            f32::from_le_bytes(d[12..16].try_into().unwrap());
                    }
                    if d.len() >= 20 {
                        let id = u32::from_le_bytes(d[16..20].try_into().unwrap());
                        rec.consume_sound = if id != 0 { Some(FormId(id)) } else { None };
                    }
                }
                b"OBND" => {
                    rec.bounds = sub.as_bounds().ok();
                }
                b"ETYP" => {
                    if sub.data.len() >= 4 {
                        rec.equip_type =
                            Some(i32::from_le_bytes(sub.data[0..4].try_into().unwrap()));
                    }
                }
                b"MODT" => {
                    rec.model_textures = Some(sub.data.clone());
                }
                b"YNAM" => {
                    if sub.data.len() >= 4 {
                        let id = u32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                        rec.pickup_sound = Some(FormId(id));
                    }
                }
                b"ZNAM" => {
                    if sub.data.len() >= 4 {
                        let id = u32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                        rec.drop_sound = Some(FormId(id));
                    }
                }
                _ => {}
            }
        }
        rec.effects = builder.finish();

        Ok(rec)
    }
}

#[cfg(test)]
mod alch_tests {
    use super::*;

    fn sub(tag: &[u8; 4], data: &[u8]) -> Subrecord {
        Subrecord {
            type_id: crate::types::FourCC(*tag),
            data: data.to_vec(),
        }
    }

    #[test]
    fn alch_enit_and_effect_list() {
        let header = RecordHeader {
            type_id: crate::types::FourCC(*b"ALCH"),
            data_size: 0,
            flags: 0,
            form_id: FormId(0x42),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        };
        let mut enit = Vec::new();
        enit.extend_from_slice(&125i32.to_le_bytes()); // value
        enit.push(1); // flags: addictive chem
        enit.extend_from_slice(&[0xCD, 0xCD, 0xCD]);
        enit.extend_from_slice(&0x6698Cu32.to_le_bytes()); // addiction SPEL
        enit.extend_from_slice(&0.1f32.to_le_bytes()); // chance
        enit.extend_from_slice(&0x2D48Du32.to_le_bytes()); // consume sound
        let mut efit = Vec::new();
        efit.extend_from_slice(&30i32.to_le_bytes()); // magnitude
        efit.extend_from_slice(&0u32.to_le_bytes()); // area
        efit.extend_from_slice(&240u32.to_le_bytes()); // duration
        efit.extend_from_slice(&0u32.to_le_bytes()); // range = Self
        efit.extend_from_slice(&12i32.to_le_bytes()); // AV = ActionPoints
        let subs = vec![
            sub(b"EDID", b"Jet\0"),
            sub(b"ENIT", &enit),
            sub(b"EFID", &0x103u32.to_le_bytes()),
            sub(b"EFIT", &efit),
        ];
        let rec = AlchRecord::parse(&header, &subs).unwrap();
        assert_eq!(rec.value, 125);
        assert_eq!(rec.ingestible_flags, 1);
        assert_eq!(rec.addiction_spel, Some(FormId(0x6698C)));
        assert_eq!(rec.addiction_chance, 0.1);
        assert_eq!(rec.consume_sound, Some(FormId(0x2D48D)));
        assert_eq!(rec.effects.len(), 1);
        assert_eq!(rec.effects[0].magnitude, 30);
        assert_eq!(rec.effects[0].duration, 240);
        assert_eq!(rec.effects[0].actor_value, 12);
    }
}

/// 書籍 (Book) レコード。
/// 参照元: `references/openmw/components/esm4/loadbook.hpp` (ESM4::Book)
#[derive(Clone, Debug, Default)]
pub struct BookRecord {
    pub form_id: FormId,
    pub flags: u32,
    pub editor_id: Option<String>,
    pub full_name: Option<String>,
    pub model: Option<String>,
    pub icon: Option<String>,
    pub script_id: Option<FormId>,
    pub text: Option<String>,
    pub book_flags: u8,
    pub book_skill: i8,
    pub value: u32,
    pub weight: f32,
    /// 全サブレコードをロスレス保持
    pub unknown_subrecords: Vec<Subrecord>,
}

impl BookRecord {
    /// レコードヘッダーとサブレコード列から BookRecord をパースする。
    /// 参照元: `references/openmw/components/esm4/loadbook.cpp`
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = BookRecord {
            form_id: header.form_id,
            flags: header.flags,
            unknown_subrecords: subrecords.to_vec(),
            ..Default::default()
        };

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => {
                    rec.editor_id = Some(sub.as_string());
                }
                b"FULL" => {
                    rec.full_name = Some(sub.as_string());
                }
                b"MODL" => {
                    rec.model = Some(sub.as_string());
                }
                b"ICON" => {
                    rec.icon = Some(sub.as_string());
                }
                b"DESC" => {
                    rec.text = Some(sub.as_string());
                }
                b"SCRI" => {
                    if sub.data.len() >= 4 {
                        let id = u32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                        rec.script_id = Some(FormId(id));
                    }
                }
                b"DATA" => {
                    // Fallout 3: flags(1), bookSkill(1), value(4), weight(4) = 10 bytes
                    if sub.data.len() >= 10 {
                        rec.book_flags = sub.data[0];
                        rec.book_skill = sub.data[1] as i8;
                        rec.value = u32::from_le_bytes(sub.data[2..6].try_into().unwrap());
                        rec.weight = f32::from_le_bytes(sub.data[6..10].try_into().unwrap());
                    } else if sub.data.len() >= 8 {
                        rec.value = u32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                        rec.weight = f32::from_le_bytes(sub.data[4..8].try_into().unwrap());
                    }
                }
                _ => {}
            }
        }

        Ok(rec)
    }
}

/// 鍵 (Key) レコード。
/// 参照元: `references/openmw/components/esm4/loadkeym.hpp` (ESM4::Key)
#[derive(Clone, Debug, Default)]
pub struct KeymRecord {
    pub form_id: FormId,
    pub flags: u32,
    pub editor_id: Option<String>,
    pub full_name: Option<String>,
    pub model: Option<String>,
    pub icon: Option<String>,
    pub script_id: Option<FormId>,
    pub value: u32,
    pub weight: f32,
    /// 全サブレコードをロスレス保持
    pub unknown_subrecords: Vec<Subrecord>,
}

impl KeymRecord {
    /// レコードヘッダーとサブレコード列から KeymRecord をパースする。
    /// 参照元: `references/openmw/components/esm4/loadkeym.cpp`
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = KeymRecord {
            form_id: header.form_id,
            flags: header.flags,
            unknown_subrecords: subrecords.to_vec(),
            ..Default::default()
        };

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => {
                    rec.editor_id = Some(sub.as_string());
                }
                b"FULL" => {
                    rec.full_name = Some(sub.as_string());
                }
                b"MODL" => {
                    rec.model = Some(sub.as_string());
                }
                b"ICON" => {
                    rec.icon = Some(sub.as_string());
                }
                b"SCRI" => {
                    if sub.data.len() >= 4 {
                        let id = u32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                        rec.script_id = Some(FormId(id));
                    }
                }
                b"DATA" => {
                    if sub.data.len() >= 8 {
                        rec.value = u32::from_le_bytes(sub.data[0..4].try_into().unwrap());
                        rec.weight = f32::from_le_bytes(sub.data[4..8].try_into().unwrap());
                    }
                }
                _ => {}
            }
        }

        Ok(rec)
    }
}

