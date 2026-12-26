//! # CREA レコード (クリーチャー定義)
//!
//! 動物・ロボット・モンスター等のクリーチャーのベースアクター定義。
//! 実データ (Fallout3.esm + DLC 5 ESM, 計 906 件) に出現する全 38 種の
//! サブレコードを消費する。レイアウトは実データのサイズ・値分布実測
//! (`~/workspace/openfallout3/p4-lane/p4_dump.json`, `p4_probe3.json`) と
//! TES5Edit `wbDefinitionsFO3` の CREA 定義に基づく。
//!
//! 参照元: `references/openmw/components/esm4/loadcrea.hpp` (TES4 版),
//! Fallout 3 実データ実測 (Phase 4)。

use crate::header::RecordHeader;
use crate::records::destructible::{DestructibleData, SUB_DEST, SUB_DSTD, SUB_DSTF};
use crate::records::npc::InventoryItem;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, ObjectBounds};
use std::io;

pub const SUB_EDID: FourCC = FourCC(*b"EDID");
pub const SUB_OBND: FourCC = FourCC(*b"OBND");
pub const SUB_FULL: FourCC = FourCC(*b"FULL");
pub const SUB_MODL: FourCC = FourCC(*b"MODL");
pub const SUB_EAMT: FourCC = FourCC(*b"EAMT");
pub const SUB_NIFZ: FourCC = FourCC(*b"NIFZ");
pub const SUB_NIFT: FourCC = FourCC(*b"NIFT");
pub const SUB_ACBS: FourCC = FourCC(*b"ACBS");
pub const SUB_SNAM: FourCC = FourCC(*b"SNAM");
pub const SUB_INAM: FourCC = FourCC(*b"INAM");
pub const SUB_VTCK: FourCC = FourCC(*b"VTCK");
pub const SUB_TPLT: FourCC = FourCC(*b"TPLT");
pub const SUB_LNAM: FourCC = FourCC(*b"LNAM");
pub const SUB_SCRI: FourCC = FourCC(*b"SCRI");
pub const SUB_AIDT: FourCC = FourCC(*b"AIDT");
pub const SUB_PKID: FourCC = FourCC(*b"PKID");
pub const SUB_CNTO: FourCC = FourCC(*b"CNTO");
pub const SUB_COED: FourCC = FourCC(*b"COED");
pub const SUB_SPLO: FourCC = FourCC(*b"SPLO");
pub const SUB_CSCR: FourCC = FourCC(*b"CSCR");
pub const SUB_DATA: FourCC = FourCC(*b"DATA");
pub const SUB_RNAM: FourCC = FourCC(*b"RNAM");
pub const SUB_ZNAM: FourCC = FourCC(*b"ZNAM");
pub const SUB_PNAM: FourCC = FourCC(*b"PNAM");
pub const SUB_TNAM: FourCC = FourCC(*b"TNAM");
pub const SUB_BNAM: FourCC = FourCC(*b"BNAM");
pub const SUB_WNAM: FourCC = FourCC(*b"WNAM");
pub const SUB_NAM4: FourCC = FourCC(*b"NAM4");
pub const SUB_NAM5: FourCC = FourCC(*b"NAM5");
pub const SUB_CSDT: FourCC = FourCC(*b"CSDT");
pub const SUB_CSDI: FourCC = FourCC(*b"CSDI");
pub const SUB_CSDC: FourCC = FourCC(*b"CSDC");
pub const SUB_CNAM: FourCC = FourCC(*b"CNAM");
pub const SUB_EITM: FourCC = FourCC(*b"EITM");
pub const SUB_KFFZ: FourCC = FourCC(*b"KFFZ");

fn u16_at(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
fn i16_at(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// 改行区切り (NUL 終端列) の文字列リスト (NIFZ / KFFZ) を分解する。
fn split_string_list(data: &[u8]) -> Vec<String> {
    data.split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect()
}

/// 所属ファクションとランク (`SNAM`, 8 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureFaction {
    /// ファクション (FACT) の FormID
    pub faction: FormId,
    /// ファクション内ランク
    pub rank: i8,
}

/// アクターベース設定 (`ACBS`, 24 バイト)。NPC_ の ACBS と同一レイアウト。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatureBaseData {
    /// アクターフラグ (0x02: Essential, 0x04: Respawn 等)
    pub flags: u32,
    /// 疲労値
    pub fatigue: u16,
    /// 取引ゴールド (クリーチャーでは通常 0)
    pub barter_gold: u16,
    /// レベル (レベルド個体では倍率の基準)
    pub level: i16,
    /// 自動計算の最小レベル
    pub calc_min_level: u16,
    /// 自動計算の最大レベル
    pub calc_max_level: u16,
    /// 移動速度倍率 (100 = 1.00 倍)
    pub speed_multiplier: u16,
    /// オフセット +16 の f32: カルマ値 (原典 `TESActorBaseData.h:14-26`、
    /// `actor_base_data.rs:268` の `karma` と同一スロット。互換のため
    /// フィールド名を維持し [`Self::karma`] アクセサを提供する — 04節 B-2 是正)
    pub level_offset_f32: f32,
    /// 態度 (Disposition) の基本値
    pub disposition_base: i16,
    /// テンプレート使用フラグ (どの特性を TPLT から継承するか)
    pub template_flags: u16,
}

impl CreatureBaseData {
    /// オフセット +16 のカルマ値 (原典 `TESActorBaseData` 準拠)。
    pub fn karma(&self) -> f32 {
        self.level_offset_f32
    }
}

/// AI データ (`AIDT`, 20 バイト)。実データ実測で全バイトを確定。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureAiData {
    /// 攻撃性 (0: Unaggressive, 1: Aggressive, 2: Very Aggressive, 3: Frenzied)
    pub aggression: u8,
    /// 自信 (0: Cowardly .. 4: Foolhardy)
    pub confidence: u8,
    /// 活力 (Energy Level, 0-100)
    pub energy_level: u8,
    /// 責任感 (0-100)
    pub responsibility: u8,
    /// 気分 (実データでは大半が 0)
    pub mood: u8,
    /// 未使用 3 バイト。実データでは一部レコードに未初期化メモリ由来の
    /// 値が残るため、そのまま保持する。
    pub unused: [u8; 3],
    /// サービス等の AI フラグ
    pub flags: u32,
    /// 訓練スキル (クリーチャーでは 0)
    pub train_skill: u8,
    /// 訓練レベル (クリーチャーでは 0)
    pub train_level: u8,
    /// 援助 (0: 誰も助けない, 1: 味方を助ける, 2: 友と味方を助ける)
    pub assistance: u8,
    /// 警戒半径の振る舞い (0/1)
    pub aggro_radius_behaviour: u8,
    /// 警戒半径 (ワールド単位)
    pub aggro_radius: u32,
}

/// クリーチャー能力値 (`DATA`, 17 バイト)。実データ実測で確定。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureStats {
    /// クリーチャー種別 (0: Animal, 1: Mutated Animal, 2: Mutated Insect,
    /// 3: Abomination, 4: Super Mutant, 5: Feral Ghoul, 6: Robot)
    pub creature_type: u8,
    /// スキル値 3 バイト。[0] は攻撃スキル相当 (実データで 10-100 に分布)。
    /// [1] / [2] は Fallout3.esm の全個体で 50 固定。
    pub skills: [u8; 3],
    /// 体力 (HP)。テンプレート/レベルド個体では 0 のことがある
    pub health: u32,
    /// 攻撃ダメージ
    pub attack_damage: u16,
    /// S.P.E.C.I.A.L. (Strength, Perception, Endurance, Charisma,
    /// Intelligence, Agility, Luck)
    pub special: [u8; 7],
}

/// クリーチャーのサウンド 1 件 (`CSDT` + `CSDI` + `CSDC` の組)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureSound {
    /// サウンド種別 (CSDT)
    pub sound_type: u32,
    /// サウンド (SOUN) の FormID (CSDI)
    pub sound: FormId,
    /// 発生確率 % (CSDC)
    pub chance: u8,
}

/// 所有者追加データ (`COED`, 12 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnershipExtra {
    /// 所有者 (NPC_ / FACT) の FormID
    pub owner: FormId,
    /// グローバル変数 (GLOB) の FormID、またはファクションランク
    pub global_or_rank: u32,
    /// アイテム状態値 (0.0-1.0 相当の生ビット)
    pub condition_bits: u32,
}

/// CREA レコード (クリーチャー定義)。
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureRecord {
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
    /// 追加モデルファイル名リスト (NIFZ)
    pub extra_models: Vec<String>,
    /// モデルテクスチャ用バイナリ (NIFT)。テクスチャハッシュ列とみられ、
    /// 構造は未確定のため生バイト列として保持する。
    pub model_texture_data: Vec<u8>,
    /// EAMT (2 バイト)。実データでは 255 が大半 (93/94 の個体も少数)。
    /// 意味は未確定のため生値として保持する。
    pub eamt: u16,
    /// アクターベース設定 (ACBS)
    pub base_data: Option<CreatureBaseData>,
    /// 所属ファクション列 (SNAM)
    pub factions: Vec<CreatureFaction>,
    /// 死亡時ドロップのレベルドリスト (INAM -> LVLI)
    pub death_item: Option<FormId>,
    /// 音声種別 (VTCK -> VTYP)
    pub voice_type: Option<FormId>,
    /// テンプレート元 (TPLT -> CREA / LVLC)
    pub template: Option<FormId>,
    /// レベルドファクションリスト (LNAM -> FLST)
    pub leveled_faction_list: Option<FormId>,
    /// アタッチされたスクリプト (SCRI -> SCPT)
    pub script: Option<FormId>,
    /// AI データ (AIDT)
    pub ai_data: Option<CreatureAiData>,
    /// AI パッケージ列 (PKID -> PACK)
    pub packages: Vec<FormId>,
    /// 所持アイテム列 (CNTO)
    pub items: Vec<InventoryItem>,
    /// 所有者追加データ (COED)
    pub ownership: Option<OwnershipExtra>,
    /// 習得スペル/能力列 (SPLO -> SPEL)
    pub spells: Vec<FormId>,
    /// サウンド継承元 (CSCR -> CREA)
    pub sound_inherit_from: Option<FormId>,
    /// サウンド列 (CSDT/CSDI/CSDC)
    pub sounds: Vec<CreatureSound>,
    /// 能力値 (DATA)
    pub stats: Option<CreatureStats>,
    /// RNAM (1 バイト)。実データでは 32 / 96 に集中するが意味は未確定。
    pub rnam: Option<u8>,
    /// 戦闘スタイル (ZNAM -> CSTY)
    pub combat_style: Option<FormId>,
    /// インパクトデータセット (CNAM -> IPDS)
    pub impact_dataset: Option<FormId>,
    /// 体部位データ (PNAM -> BPTD)
    pub body_part_data: Option<FormId>,
    /// 回転速度 (TNAM)
    pub turning_speed: f32,
    /// 基本スケール (BNAM, 省略時は 1.0)
    pub base_scale: f32,
    /// 足音の重さ (WNAM)
    pub foot_weight: f32,
    /// 材質種別 (NAM4)。0: Stone, 1: Dirt, 2: Grass, 3: Glass, 4: Metal,
    /// 5: Wood, 6: Organic, 7: Cloth, 8: Water, 9: Hollow Metal,
    /// 10: Organic Bug, 11: Organic Glow
    pub material_type: u32,
    /// NAM5 (4 バイト)。実データでは 1 / 2 のみ。意味は未確定。
    pub nam5: u32,
    /// アニメーションファイル名リスト (KFFZ)
    pub animation_files: Vec<String>,
    /// 付随エンチャント (EITM -> ENCH)
    pub enchantment: Option<FormId>,
    /// 破壊段階データ (DEST/DSTD/DSTF)
    pub destructible: Option<DestructibleData>,
}

impl CreatureRecord {
    /// サブレコード列から CreatureRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = CreatureRecord {
            form_id: header.form_id,
            edid: String::new(),
            name: String::new(),
            bounds: ObjectBounds::default(),
            model: String::new(),
            extra_models: Vec::new(),
            model_texture_data: Vec::new(),
            eamt: 0,
            base_data: None,
            factions: Vec::new(),
            death_item: None,
            voice_type: None,
            template: None,
            leveled_faction_list: None,
            script: None,
            ai_data: None,
            packages: Vec::new(),
            items: Vec::new(),
            ownership: None,
            spells: Vec::new(),
            sound_inherit_from: None,
            sounds: Vec::new(),
            stats: None,
            rnam: None,
            combat_style: None,
            impact_dataset: None,
            body_part_data: None,
            turning_speed: 0.0,
            base_scale: 1.0,
            foot_weight: 0.0,
            material_type: 0,
            nam5: 0,
            animation_files: Vec::new(),
            enchantment: None,
            destructible: None,
        };
        let mut sound_types: Vec<u32> = Vec::new();
        let mut sound_ids: Vec<FormId> = Vec::new();
        let mut sound_chances: Vec<u8> = Vec::new();
        let mut dest = DestructibleData::default();

        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.name = sub.as_string(),
                SUB_OBND => rec.bounds = sub.as_bounds().unwrap_or_default(),
                SUB_MODL => rec.model = sub.as_string(),
                SUB_EAMT => {
                    if d.len() >= 2 {
                        rec.eamt = u16_at(d, 0);
                    }
                }
                SUB_NIFZ => rec.extra_models = split_string_list(d),
                SUB_NIFT => rec.model_texture_data = d.clone(),
                SUB_ACBS => {
                    if d.len() >= 24 {
                        rec.base_data = Some(CreatureBaseData {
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
                        });
                    }
                }
                SUB_SNAM => {
                    if d.len() >= 8 {
                        rec.factions.push(CreatureFaction {
                            faction: FormId(u32_at(d, 0)),
                            rank: d[4] as i8,
                        });
                    }
                }
                SUB_INAM => rec.death_item = sub.as_form_id().ok(),
                SUB_VTCK => rec.voice_type = sub.as_form_id().ok(),
                SUB_TPLT => rec.template = sub.as_form_id().ok(),
                SUB_LNAM => rec.leveled_faction_list = sub.as_form_id().ok(),
                SUB_SCRI => rec.script = sub.as_form_id().ok(),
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
                SUB_PKID => {
                    if let Ok(id) = sub.as_form_id() {
                        rec.packages.push(id);
                    }
                }
                SUB_CNTO => {
                    if d.len() >= 8 {
                        rec.items.push(InventoryItem {
                            item: FormId(u32_at(d, 0)),
                            count: u32_at(d, 4),
                        });
                    }
                }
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
                SUB_CSCR => rec.sound_inherit_from = sub.as_form_id().ok(),
                SUB_DATA => {
                    if d.len() >= 17 {
                        rec.stats = Some(CreatureStats {
                            creature_type: d[0],
                            skills: [d[1], d[2], d[3]],
                            health: u32_at(d, 4),
                            attack_damage: u16_at(d, 8),
                            special: [d[10], d[11], d[12], d[13], d[14], d[15], d[16]],
                        });
                    }
                }
                SUB_RNAM => {
                    if !d.is_empty() {
                        rec.rnam = Some(d[0]);
                    }
                }
                SUB_ZNAM => rec.combat_style = sub.as_form_id().ok(),
                SUB_CNAM => rec.impact_dataset = sub.as_form_id().ok(),
                SUB_PNAM => rec.body_part_data = sub.as_form_id().ok(),
                SUB_TNAM => rec.turning_speed = sub.as_f32().unwrap_or(0.0),
                SUB_BNAM => rec.base_scale = sub.as_f32().unwrap_or(1.0),
                SUB_WNAM => rec.foot_weight = sub.as_f32().unwrap_or(0.0),
                SUB_NAM4 => rec.material_type = sub.as_u32().unwrap_or(0),
                SUB_NAM5 => rec.nam5 = sub.as_u32().unwrap_or(0),
                SUB_CSDT => sound_types.push(sub.as_u32().unwrap_or(0)),
                SUB_CSDI => {
                    if let Ok(id) = sub.as_form_id() {
                        sound_ids.push(id);
                    }
                }
                SUB_CSDC => {
                    if !d.is_empty() {
                        sound_chances.push(d[0]);
                    }
                }
                SUB_EITM => rec.enchantment = sub.as_form_id().ok(),
                SUB_KFFZ => rec.animation_files = split_string_list(d),
                SUB_DEST | SUB_DSTD | SUB_DSTF => {
                    dest.absorb(sub.type_id, d);
                }
                _ => {}
            }
        }

        for (i, &sound_type) in sound_types.iter().enumerate() {
            if let (Some(&sound), Some(&chance)) =
                (sound_ids.get(i), sound_chances.get(i))
            {
                rec.sounds.push(CreatureSound {
                    sound_type,
                    sound,
                    chance,
                });
            }
        }
        if !dest.is_empty() {
            rec.destructible = Some(dest);
        }
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FourCC;

    fn sub(sig: &[u8; 4], data: Vec<u8>) -> Subrecord {
        Subrecord {
            type_id: FourCC(*sig),
            data,
        }
    }

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: FourCC(*b"CREA"),
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00012345),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parse_full_creature() {
        let mut acbs = vec![0u8; 24];
        acbs[0..4].copy_from_slice(&0x260u32.to_le_bytes());
        acbs[8..10].copy_from_slice(&7i16.to_le_bytes());
        let mut aidt = vec![0u8; 20];
        aidt[0] = 2;
        aidt[1] = 4;
        aidt[2] = 50;
        aidt[3] = 50;
        aidt[14] = 1;
        aidt[16..20].copy_from_slice(&768u32.to_le_bytes());
        let mut data = vec![0u8; 17];
        data[0] = 6;
        data[1] = 70;
        data[2] = 50;
        data[3] = 50;
        data[4..8].copy_from_slice(&350u32.to_le_bytes());
        data[8..10].copy_from_slice(&23u16.to_le_bytes());
        data[10..17].copy_from_slice(&[5, 6, 5, 5, 5, 5, 5]);
        let mut snam = vec![0u8; 8];
        snam[0..4].copy_from_slice(&0x0000ABCDu32.to_le_bytes());
        snam[4] = 2;
        let subs = vec![
            sub(b"EDID", b"TestBot\0".to_vec()),
            sub(b"FULL", b"Test Bot\0".to_vec()),
            sub(b"MODL", b"meshes\\test.nif\0".to_vec()),
            sub(b"ACBS", acbs),
            sub(b"AIDT", aidt),
            sub(b"DATA", data),
            sub(b"SNAM", snam),
            sub(b"ZNAM", 0x0000C57Au32.to_le_bytes().to_vec()),
            sub(b"PNAM", 0x0000B9Du32.to_le_bytes().to_vec()),
            sub(b"CSDT", 1u32.to_le_bytes().to_vec()),
            sub(b"CSDI", 0x00005001u32.to_le_bytes().to_vec()),
            sub(b"CSDC", vec![75]),
            sub(b"KFFZ", b"attack.kf\0idle.kf\0".to_vec()),
        ];
        let rec = CreatureRecord::from_record(&header(), &subs).unwrap();
        assert_eq!(rec.edid, "TestBot");
        assert_eq!(rec.name, "Test Bot");
        let base = rec.base_data.unwrap();
        assert_eq!(base.flags, 0x260);
        assert_eq!(base.level, 7);
        let ai = rec.ai_data.unwrap();
        assert_eq!(ai.aggression, 2);
        assert_eq!(ai.assistance, 1);
        assert_eq!(ai.aggro_radius, 768);
        let stats = rec.stats.unwrap();
        assert_eq!(stats.creature_type, 6);
        assert_eq!(stats.health, 350);
        assert_eq!(stats.attack_damage, 23);
        assert_eq!(stats.special, [5, 6, 5, 5, 5, 5, 5]);
        assert_eq!(rec.factions.len(), 1);
        assert_eq!(rec.factions[0].rank, 2);
        assert_eq!(rec.combat_style, Some(FormId(0xC57A)));
        assert_eq!(rec.sounds.len(), 1);
        assert_eq!(rec.sounds[0].chance, 75);
        assert_eq!(rec.animation_files.len(), 2);
    }
}
