//! # NPC_ レコード (ノンプレイヤーキャラクター定義)
//!
//! 人間やグールなど NPC のベースアクター定義。
//! 参照元: `references/openmw/components/esm4/loadnpc.hpp`, `loadnpc.cpp`
//!
//! Phase 9 で実データ全数実測 (NPC_ 降下サブレコード 40,615 件) に基づき
//! 全サブレコードをカバーした。ACBS / AIDT / COED は CREA と同一レイアウト
//! のため `crea` の構造体を再利用する。DATA / DNAM のレイアウトは
//! NPC 人口フィットで確定した実測値 (下記参照)。NAM4-NAM7 / EAMT は
//! エンジン側の意味論が未確定のため生値のまま保持する。

use crate::header::RecordHeader;
use crate::records::crea::{CreatureAiData, CreatureBaseData, OwnershipExtra};
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, FourCC, ObjectBounds, SUB_CNAM, SUB_CNTO, SUB_DATA, SUB_DOFT, SUB_EDID, SUB_ENAM,
    SUB_FGGA, SUB_FGGS, SUB_FGTS, SUB_FULL, SUB_HCLR, SUB_HNAM, SUB_INAM, SUB_LNAM, SUB_MODL,
    SUB_MODT, SUB_OBND, SUB_PKID, SUB_SNAM,
};
use std::io;

pub const SUB_ACBS: FourCC = FourCC(*b"ACBS");
pub const SUB_RNAM: FourCC = FourCC(*b"RNAM");
pub const SUB_WNAM: FourCC = FourCC(*b"WNAM");
pub const SUB_AIDT: FourCC = FourCC(*b"AIDT");
pub const SUB_DNAM: FourCC = FourCC(*b"DNAM");
pub const SUB_EAMT: FourCC = FourCC(*b"EAMT");
pub const SUB_PNAM: FourCC = FourCC(*b"PNAM");
pub const SUB_SPLO: FourCC = FourCC(*b"SPLO");
pub const SUB_TPLT: FourCC = FourCC(*b"TPLT");
pub const SUB_ZNAM: FourCC = FourCC(*b"ZNAM");
pub const SUB_COED: FourCC = FourCC(*b"COED");
pub const SUB_NAM4: FourCC = FourCC(*b"NAM4");
pub const SUB_NAM5: FourCC = FourCC(*b"NAM5");
pub const SUB_NAM6: FourCC = FourCC(*b"NAM6");
pub const SUB_NAM7: FourCC = FourCC(*b"NAM7");

fn u16_at(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
fn i16_at(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn i32_at(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// NPC / コンテナ所持アイテムエントリ (CNTO)。
///
/// 参照元: `references/openmw/components/esm4/inventory.hpp:47`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InventoryItem {
    /// アイテムの FormID (ARMO, WEAP, MISC 等)
    pub item: FormId,
    /// 個数
    pub count: u32,
}

/// NPC の所属ファクションエントリ (SNAM, 8 バイト)。
/// CREA の `CreatureFaction` と異なり末尾 3 バイトも保持する
/// (実データでは "ODL" 相当の定数バイトが入る個体があるため)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcFaction {
    /// ファクション (FACT) の FormID
    pub faction: FormId,
    /// ファクション内ランク
    pub rank: i8,
    /// 末尾 3 バイト (生値)
    pub tail: [u8; 3],
}

/// NPC の基礎能力値 (DATA)。
///
/// 通常形は 11 バイト {i32 baseHealth, u8 SPECIAL[7]}。DLC の
/// フェラルグールテンプレート 2 件のみ 25 バイト変種が存在し、
/// health は @14、SPECIAL は @18..25 にあり、先行バイトは生のまま保持する。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcStats {
    /// 基礎体力
    pub base_health: i32,
    /// S.P.E.C.I.A.L. (Str, Per, End, Cha, Int, Agi, Luc)
    pub special: [u8; 7],
    /// DATA 全体の生バイト (変種の先行バイト含む)
    pub raw: Vec<u8>,
}

impl NpcStats {
    fn parse(d: &[u8]) -> Option<Self> {
        if d.len() == 11 {
            let mut special = [0u8; 7];
            special.copy_from_slice(&d[4..11]);
            Some(NpcStats {
                base_health: i32_at(d, 0),
                special,
                raw: d.to_vec(),
            })
        } else if d.len() >= 25 {
            let mut special = [0u8; 7];
            special.copy_from_slice(&d[18..25]);
            Some(NpcStats {
                base_health: i32_at(d, 14),
                special,
                raw: d.to_vec(),
            })
        } else if d.len() >= 4 {
            Some(NpcStats {
                base_health: i32_at(d, 0),
                special: [0; 7],
                raw: d.to_vec(),
            })
        } else {
            None
        }
    }
}

/// NPC のスキル値 (DNAM, 28 バイト)。
/// 先頭 14 バイトがスキル値で、順序は AV インデックス 32..45 と同じ
/// (Barter, BigGuns, EnergyWeapons, Explosives, Lockpick, Medicine,
/// MeleeWeapons, Repair, Science, SmallGuns, Sneak, Speech, Throwing,
/// Unarmed)。末尾 14 バイトは実測でほぼ 0 か未初期化値のため生保持する。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcSkills {
    /// スキル値 14 種
    pub skills: [u8; 14],
    /// 末尾バイト列 (生値)
    pub tail: Vec<u8>,
}

/// NPC 定義レコード (NPC_)。
#[derive(Clone, Debug, PartialEq)]
pub struct NpcRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// 境界ボックス (OBND)
    pub bounds: Option<ObjectBounds>,
    /// 女性フラグ (ACBS flags の bit 0)
    pub is_female: bool,
    /// アクターベース設定 (ACBS, 24 バイト)。CREA と同一レイアウト。
    pub base_data: Option<CreatureBaseData>,
    /// 種族 FormID (RNAM)
    pub race: FormId,
    /// クラス FormID (CNAM -> CLAS)
    pub class: Option<FormId>,
    /// 基礎能力値 (DATA: 基礎体力 + S.P.E.C.I.A.L.)
    pub stats: Option<NpcStats>,
    /// スキル値 (DNAM)
    pub skill_values: Option<NpcSkills>,
    /// AI データ (AIDT, 20 バイト)。CREA と同一レイアウト。
    pub ai_data: Option<CreatureAiData>,
    /// 所属ファクション列 (SNAM)
    pub factions: Vec<NpcFaction>,
    /// デフォルト装備防具 FormID (WNAM)
    pub default_armor: Option<FormId>,
    /// デフォルト衣装 FormID (DOFT)
    pub default_outfit: Option<FormId>,
    /// 髪型 FormID (HNAM)
    pub hair: Option<FormId>,
    /// 髪の長さ (LNAM)
    pub hair_length: Option<f32>,
    /// 髪色 RGBA (HCLR: 先頭 3 バイトが RGB)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L180-188`
    pub hair_color: Option<[u8; 3]>,
    /// 目の FormID (ENAM)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L93-95`
    pub eyes: Option<FormId>,
    /// 頭部パーツ FormID 列 (PNAM -> HDPT)
    pub head_parts: Vec<FormId>,
    /// スケルトンモデルパス (MODL)
    pub model: Option<String>,
    /// MODT 生テクスチャデータ
    pub model_texture_data: Vec<u8>,
    /// 死亡時ドロップ (INAM -> LVLI)
    pub death_item: Option<FormId>,
    /// テンプレート元 (TPLT -> NPC_)
    pub template: Option<FormId>,
    /// 戦闘スタイル (ZNAM -> CSTY)
    pub combat_style: Option<FormId>,
    /// 所有者追加データ (COED)
    pub ownership: Option<OwnershipExtra>,
    /// 習得スペル/能力の FormID 列 (SPLO)
    pub spells: Vec<FormId>,
    /// EAMT 生バイト (2 バイト、意味論未確定)
    pub eamt: Option<[u8; 2]>,
    /// NAM4 生値 (u32、意味論未確定)
    pub nam4: Option<u32>,
    /// NAM5 生バイト (2 バイト、意味論未確定)
    pub nam5: Option<[u8; 2]>,
    /// NAM6 生値 (u32、意味論未確定)
    pub nam6: Option<u32>,
    /// NAM7 生値 (u32、意味論未確定)
    pub nam7: Option<u32>,
    /// 所持品インベントリリスト (CNTO)
    pub inventory: Vec<InventoryItem>,
    /// FaceGen 対称幾何係数 (FGGS: 50 float = 200 bytes)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L195-199`, `references/bevyout/crates/bevyout-core/src/facegen.rs`
    pub facegen_geometry_symmetric: Option<Vec<f32>>,
    /// FaceGen 非対称幾何係数 (FGGA: 30 float = 120 bytes)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L200-207`, `references/bevyout/crates/bevyout-core/src/facegen.rs`
    pub facegen_geometry_asymmetric: Option<Vec<f32>>,
    /// FaceGen 対称テクスチャ係数 (FGTS: 50 float = 200 bytes, 化粧・肌色モーフィング用)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L208-215`, `references/bevyout/crates/bevyout-core/src/facegen.rs`
    pub facegen_texture_symmetric: Option<Vec<f32>>,
    /// AI パッケージ FormID リスト (PKID)。
    /// NPC のデフォルト AI パッケージ。Fallout 3 では各 NPC が条件付きパッケージを
    /// リストで持ち、エンジンが CTDA 条件を評価して適用中のパッケージを決定する。
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L71-73`
    pub ai_packages: Vec<FormId>,
    /// アタッチされたスクリプトの FormID (SCRI)
    pub script: Option<FormId>,
    /// ボイスタイプ FormID (VTCK: Voice Type)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:289`
    pub voice_type: Option<FormId>,
}

impl NpcRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = NpcRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            bounds: None,
            is_female: false,
            base_data: None,
            race: FormId(0),
            class: None,
            stats: None,
            skill_values: None,
            ai_data: None,
            factions: Vec::new(),
            default_armor: None,
            default_outfit: None,
            hair: None,
            hair_length: None,
            hair_color: None,
            eyes: None,
            head_parts: Vec::new(),
            model: None,
            model_texture_data: Vec::new(),
            death_item: None,
            template: None,
            combat_style: None,
            ownership: None,
            spells: Vec::new(),
            eamt: None,
            nam4: None,
            nam5: None,
            nam6: None,
            nam7: None,
            inventory: Vec::new(),
            facegen_geometry_symmetric: None,
            facegen_geometry_asymmetric: None,
            facegen_texture_symmetric: None,
            ai_packages: Vec::new(),
            script: None,
            voice_type: None,
        };

        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_OBND => rec.bounds = sub.as_bounds().ok(),
                SUB_ACBS => {
                    if d.len() >= 4 {
                        rec.is_female = (u32_at(d, 0) & 0x0001) != 0;
                    }
                    if d.len() >= 24 {
                        let bd = CreatureBaseData {
                            flags: u32_at(d, 0),
                            fatigue: u16_at(d, 4),
                            barter_gold: u16_at(d, 6),
                            level: i16_at(d, 8),
                            calc_min_level: u16_at(d, 10),
                            calc_max_level: u16_at(d, 12),
                            speed_multiplier: u16_at(d, 14),
                            level_offset_f32: f32_at(d, 16),
                            disposition_base: i16_at(d, 20),
                            template_flags: u16_at(d, 22),
                        };
                        rec.is_female = (bd.flags & 0x0001) != 0;
                        rec.base_data = Some(bd);
                    }
                }
                SUB_RNAM => rec.race = sub.as_form_id().unwrap_or(FormId(0)),
                SUB_CNAM => rec.class = sub.as_form_id().ok(),
                SUB_DATA => rec.stats = NpcStats::parse(d),
                SUB_DNAM => {
                    if d.len() >= 14 {
                        let mut skills = [0u8; 14];
                        skills.copy_from_slice(&d[..14]);
                        rec.skill_values = Some(NpcSkills {
                            skills,
                            tail: d[14..].to_vec(),
                        });
                    }
                }
                SUB_AIDT => {
                    if d.len() >= 20 {
                        rec.ai_data = Some(CreatureAiData {
                            aggression: d[0],
                            confidence: d[1],
                            energy_level: d[2],
                            responsibility: d[3],
                            mood: d[4],
                            unused: [d[5], d[6], d[7]],
                            flags: u32_at(d, 8),
                            train_skill: d[12],
                            train_level: d[13],
                            assistance: d[14],
                            aggro_radius_behaviour: d[15],
                            aggro_radius: u32_at(d, 16),
                        });
                    }
                }
                SUB_SNAM => {
                    if d.len() >= 8 {
                        rec.factions.push(NpcFaction {
                            faction: FormId(u32_at(d, 0)),
                            rank: d[4] as i8,
                            tail: [d[5], d[6], d[7]],
                        });
                    }
                }
                SUB_WNAM => rec.default_armor = sub.as_form_id().ok(),
                SUB_DOFT => rec.default_outfit = sub.as_form_id().ok(),
                SUB_HNAM => rec.hair = sub.as_form_id().ok(),
                SUB_LNAM => rec.hair_length = sub.as_f32().ok(),
                SUB_HCLR => {
                    if d.len() >= 3 {
                        rec.hair_color = Some([d[0], d[1], d[2]]);
                    }
                }
                SUB_ENAM => rec.eyes = sub.as_form_id().ok(),
                SUB_PNAM => {
                    if let Ok(id) = sub.as_form_id() {
                        rec.head_parts.push(id);
                    }
                }
                SUB_MODL => rec.model = Some(sub.as_string()),
                SUB_MODT => rec.model_texture_data = d.clone(),
                SUB_INAM => rec.death_item = sub.as_form_id().ok(),
                SUB_TPLT => rec.template = sub.as_form_id().ok(),
                SUB_ZNAM => rec.combat_style = sub.as_form_id().ok(),
                SUB_COED => {
                    if d.len() >= 12 {
                        rec.ownership = Some(OwnershipExtra {
                            owner: FormId(u32_at(d, 0)),
                            global_or_rank: u32_at(d, 4),
                            condition_bits: u32_at(d, 8),
                        });
                    }
                }
                SUB_SPLO => {
                    if let Ok(id) = sub.as_form_id() {
                        rec.spells.push(id);
                    }
                }
                SUB_EAMT => {
                    if d.len() >= 2 {
                        rec.eamt = Some([d[0], d[1]]);
                    }
                }
                SUB_NAM4 => rec.nam4 = sub.as_u32().ok(),
                SUB_NAM5 => {
                    if d.len() >= 2 {
                        rec.nam5 = Some([d[0], d[1]]);
                    }
                }
                SUB_NAM6 => rec.nam6 = sub.as_u32().ok(),
                SUB_NAM7 => rec.nam7 = sub.as_u32().ok(),
                SUB_CNTO => {
                    if d.len() >= 8 {
                        rec.inventory.push(InventoryItem {
                            item: FormId(u32_at(d, 0)),
                            count: u32_at(d, 4),
                        });
                    }
                }
                SUB_FGGS => {
                    rec.facegen_geometry_symmetric = Some(f32_list(d));
                }
                SUB_FGGA => {
                    rec.facegen_geometry_asymmetric = Some(f32_list(d));
                }
                SUB_FGTS => {
                    rec.facegen_texture_symmetric = Some(f32_list(d));
                }
                crate::types::SUB_SCRI => rec.script = sub.as_form_id().ok(),
                SUB_PKID => {
                    if let Ok(id) = sub.as_form_id() {
                        rec.ai_packages.push(id);
                    }
                }
                crate::types::SUB_VTCK => rec.voice_type = sub.as_form_id().ok(),
                _ => {}
            }
        }
        Ok(rec)
    }
}

fn f32_list(d: &[u8]) -> Vec<f32> {
    d.chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::{HairRecord, OtftRecord};
    use crate::types::{SUB_DATA as T_SUB_DATA, SUB_MODL as T_SUB_MODL};

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: crate::types::REC_NPC_,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00012345),
            vc_info: 0,
            form_version: 0,
            vc_info2: 0,
        }
    }

    #[test]
    fn test_npc_record_doft_hnam_parsing() {
        let subrecords = vec![
            Subrecord { type_id: SUB_EDID, data: b"TestNPC\0".to_vec() },
            Subrecord { type_id: SUB_ACBS, data: 1u32.to_le_bytes().to_vec() },
            Subrecord { type_id: SUB_DOFT, data: 0x00022222u32.to_le_bytes().to_vec() },
            Subrecord { type_id: SUB_HNAM, data: 0x00033333u32.to_le_bytes().to_vec() },
            Subrecord {
                type_id: crate::types::SUB_CNTO,
                data: [0x44, 0x44, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00].to_vec(),
            },
            Subrecord { type_id: SUB_PKID, data: 0x00055555u32.to_le_bytes().to_vec() },
            Subrecord { type_id: SUB_PKID, data: 0x00066666u32.to_le_bytes().to_vec() },
        ];

        let npc = NpcRecord::from_record(&header(), &subrecords).unwrap();
        assert_eq!(npc.edid, "TestNPC");
        assert!(npc.is_female);
        assert_eq!(npc.default_outfit, Some(FormId(0x00022222)));
        assert_eq!(npc.hair, Some(FormId(0x00033333)));
        assert_eq!(npc.inventory.len(), 1);
        assert_eq!(npc.inventory[0].item, FormId(0x00044444));
        assert_eq!(npc.inventory[0].count, 1);
        assert_eq!(npc.ai_packages, vec![FormId(0x00055555), FormId(0x00066666)]);
    }

    #[test]
    fn test_npc_full_character_fields() {
        let mut acbs = vec![0u8; 24];
        acbs[0..4].copy_from_slice(&0x10u32.to_le_bytes()); // auto-calc stats flag
        acbs[8..10].copy_from_slice(&5i16.to_le_bytes()); // level 5
        let mut data = Vec::new();
        data.extend_from_slice(&120i32.to_le_bytes());
        data.extend_from_slice(&[6, 5, 7, 4, 8, 5, 9]);
        let mut dnam = vec![0u8; 28];
        dnam[..14].copy_from_slice(&[20, 30, 25, 40, 35, 45, 50, 22, 18, 28, 33, 44, 5, 38]);
        let mut snam = Vec::new();
        snam.extend_from_slice(&0x0001_C21Eu32.to_le_bytes());
        snam.push(2u8);
        snam.extend_from_slice(b"ODL");
        let subs = vec![
            Subrecord { type_id: SUB_EDID, data: b"FullNPC\0".to_vec() },
            Subrecord { type_id: SUB_ACBS, data: acbs },
            Subrecord { type_id: SUB_CNAM, data: 0x0002_4B2Du32.to_le_bytes().to_vec() },
            Subrecord { type_id: T_SUB_DATA, data },
            Subrecord { type_id: SUB_DNAM, data: dnam },
            Subrecord { type_id: SUB_SNAM, data: snam },
        ];
        let npc = NpcRecord::from_record(&header(), &subs).unwrap();
        assert_eq!(npc.class, Some(FormId(0x0002_4B2D)));
        let bd = npc.base_data.unwrap();
        assert_eq!(bd.level, 5);
        assert_eq!(bd.flags & 0x10, 0x10);
        let stats = npc.stats.unwrap();
        assert_eq!(stats.base_health, 120);
        assert_eq!(stats.special, [6, 5, 7, 4, 8, 5, 9]);
        assert_eq!(npc.skill_values.unwrap().skills[6], 50);
        assert_eq!(npc.factions.len(), 1);
        assert_eq!(npc.factions[0].rank, 2);
        assert_eq!(&npc.factions[0].tail, b"ODL");
    }

    #[test]
    fn test_otft_and_hair_record_parsing() {
        let otft_hdr = RecordHeader {
            type_id: crate::types::REC_OTFT,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00022222),
            vc_info: 0,
            form_version: 0,
            vc_info2: 0,
        };
        let mut inam_data = Vec::new();
        inam_data.extend_from_slice(&0x00044444u32.to_le_bytes());
        inam_data.extend_from_slice(&0x00055555u32.to_le_bytes());

        let otft_subs = vec![
            Subrecord { type_id: SUB_EDID, data: b"TestOutfit\0".to_vec() },
            Subrecord { type_id: crate::types::SUB_INAM, data: inam_data },
        ];

        let otft = OtftRecord::from_record(&otft_hdr, &otft_subs).unwrap();
        assert_eq!(otft.edid, "TestOutfit");
        assert_eq!(otft.inventory, vec![FormId(0x00044444), FormId(0x00055555)]);

        let hair_hdr = RecordHeader {
            type_id: crate::types::REC_HAIR,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00033333),
            vc_info: 0,
            form_version: 0,
            vc_info2: 0,
        };
        let hair_subs = vec![
            Subrecord { type_id: SUB_EDID, data: b"TestHair\0".to_vec() },
            Subrecord { type_id: T_SUB_MODL, data: b"characters\\hair\\hair01.nif\0".to_vec() },
            Subrecord { type_id: T_SUB_DATA, data: vec![0x02] },
        ];

        let hair = HairRecord::from_record(&hair_hdr, &hair_subs).unwrap();
        assert_eq!(hair.edid, "TestHair");
        assert_eq!(hair.model, "characters\\hair\\hair01.nif");
        assert_eq!(hair.flags, 0x02);
    }
}
