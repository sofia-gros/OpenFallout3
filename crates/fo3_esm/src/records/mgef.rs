//! # MGEF レコード (魔法効果定義)
//!
//! 実データ (全 6 ESM, 202 件) 実測に基づく構造:
//! - DATA は常に 72 バイト。レイアウトは列統計と EDID 相関で確定:
//!   +0 flags (u32), +4 base cost (f32; 全件 0.0), +8 associated item
//!   (FormID; スクリプト効果では SCPT を指す), +12 school (i32; 全件 -1),
//!   +16 resist actor value (i32; -1 = なし), +20 counter effect count
//!   (u16) + 未使用 u16 (GECK の 0xCDCD 混入あり), +24 light (FormID),
//!   +28 projectile speed (f32; 全件 1.0), +32 effect shader (EFSH),
//!   +36 object shader (EFSH), +40 impact data スロット (全件 0),
//!   +44 f32 (全件 0.0), +48 casting sound (SOUN), +52/+56/+60 sound
//!   スロット (全件 0), +64 archetype (i32), +68 actor value (i32)。
//! - archetype: 0 = 値修正 (ChemInc* / AddictRed* / Damage* 等の大半)、
//!   1 = スクリプト (associated item が SCPT)。24 = Paralysis、
//!   31 = CureAddiction、34 = RestoreHealthStimpak の実例で観測される
//!   専用アーキタイプ (名称は実例 EDID からの推定で、数値が正)。
//! - actor value (+68): その効果が作用する AV の定義側インデックス
//!   (例: ChemIncHealth* = 16 (Health)、ChemIncAP* = 12 (ActionPoints)、
//!   RestoreLimbHead = 25)。EFIT 側の actor value が項目側の上書き。
//! - flags の相関: 0x1 Hostile (攻撃効果)、0x4 Detrimental (値修正の
//!   符号を反転させる: ChemInc* = 0x72 に対し AddictRed* = 0x76)。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC, SUB_DATA, SUB_EDID, SUB_FULL, SUB_MODL};
use std::io;

pub const SUB_DESC: FourCC = FourCC(*b"DESC");

/// MGEF flags: 敵対的 (攻撃) 効果
pub const MGEF_FLAG_HOSTILE: u32 = 0x0000_0001;
/// MGEF flags: 回復系プールに作用する (ChemInc* 等が持つ)
pub const MGEF_FLAG_RECOVER: u32 = 0x0000_0002;
/// MGEF flags: 有害 (値修正の符号反転)
pub const MGEF_FLAG_DETRIMENTAL: u32 = 0x0000_0004;

/// archetype: 値修正 (AV への加減算)
pub const ARCHETYPE_VALUE_MODIFIER: i32 = 0;
/// archetype: スクリプト (associated item の SCPT を実行)
pub const ARCHETYPE_SCRIPT: i32 = 1;

/// MGEF DATA (72 バイト) の構造化表現。生バイトも保持する。
#[derive(Clone, Debug, PartialEq)]
pub struct MagicEffectData {
    /// フラグビット列 (+0)
    pub flags: u32,
    /// 基本コスト (+4)。実データでは全件 0.0。
    pub base_cost: f32,
    /// 関連アイテム (+8)。スクリプト効果では SCPT、他では対象 SPEL 等。
    /// 0 = なし。
    pub associated_item: FormId,
    /// 学派 (+12)。実データでは全件 -1 (FO3 では未使用)。
    pub school: i32,
    /// 抵抗に使うアクター値 (+16)。-1 = なし。
    pub resist_actor_value: i32,
    /// カウンター効果数 (+20, u16)
    pub counter_effect_count: u16,
    /// +22 の u16 (未使用。GECK の未初期化値が残るため生保持)
    pub unused_u16: u16,
    /// 光源 (LIGH) 参照 (+24)。0 = なし。
    pub light: FormId,
    /// 投射速度 (+28)。実データでは全件 1.0。
    pub projectile_speed: f32,
    /// エフェクトシェーダ (EFSH) 参照 (+32)。0 = なし。
    pub effect_shader: FormId,
    /// オブジェクトシェーダ (EFSH) 参照 (+36)。0 = なし。
    pub object_shader: FormId,
    /// インパクトデータスロット (+40)。実データでは全件 0。
    pub impact_data: FormId,
    /// +44 の f32 (実データでは全件 0.0; 意味未確定のため位置名で保持)
    pub field_f32_44: f32,
    /// 詠唱/適用サウンド (SOUN) 参照 (+48)。0 = なし。
    pub casting_sound: FormId,
    /// ボルトサウンドスロット (+52)。実データでは全件 0。
    pub bolt_sound: FormId,
    /// ヒットサウンドスロット (+56)。実データでは全件 0。
    pub hit_sound: FormId,
    /// エリアサウンドスロット (+60)。実データでは全件 0。
    pub area_sound: FormId,
    /// アーキタイプ (+64)
    pub archetype: i32,
    /// 作用先アクター値インデックス (+68)。-1 = なし。
    pub actor_value: i32,
    /// DATA の生バイト (72 バイト)
    pub raw: Vec<u8>,
}

impl MagicEffectData {
    pub fn parse(data: &[u8]) -> io::Result<Self> {
        if data.len() < 72 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "MGEF DATA too small (need 72 bytes)",
            ));
        }
        let u32_at = |o: usize| u32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        let i32_at = |o: usize| i32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        let f32_at = |o: usize| f32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        Ok(MagicEffectData {
            flags: u32_at(0),
            base_cost: f32_at(4),
            associated_item: FormId(u32_at(8)),
            school: i32_at(12),
            resist_actor_value: i32_at(16),
            counter_effect_count: u16::from_le_bytes(data[20..22].try_into().unwrap()),
            unused_u16: u16::from_le_bytes(data[22..24].try_into().unwrap()),
            light: FormId(u32_at(24)),
            projectile_speed: f32_at(28),
            effect_shader: FormId(u32_at(32)),
            object_shader: FormId(u32_at(36)),
            impact_data: FormId(u32_at(40)),
            field_f32_44: f32_at(44),
            casting_sound: FormId(u32_at(48)),
            bolt_sound: FormId(u32_at(52)),
            hit_sound: FormId(u32_at(56)),
            area_sound: FormId(u32_at(60)),
            archetype: i32_at(64),
            actor_value: i32_at(68),
            raw: data.to_vec(),
        })
    }

    /// 敵対的効果か (flags の Hostile ビット)
    pub fn is_hostile(&self) -> bool {
        self.flags & MGEF_FLAG_HOSTILE != 0
    }

    /// 有害効果か (flags の Detrimental ビット)
    pub fn is_detrimental(&self) -> bool {
        self.flags & MGEF_FLAG_DETRIMENTAL != 0
    }
}

/// 魔法効果定義レコード (MGEF)。
#[derive(Clone, Debug, PartialEq)]
pub struct MagicEffectRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)。効果の同一性はこの名前が担う。
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// 説明文 (DESC)
    pub description: Option<String>,
    /// モデル (MODL; 実データでは 2 件のみ)
    pub model: Option<String>,
    /// 効果データ (DATA, 72 バイト)
    pub data: Option<MagicEffectData>,
}

impl MagicEffectRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = MagicEffectRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            description: None,
            model: None,
            data: None,
        };
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_DESC => rec.description = Some(sub.as_string()),
                SUB_MODL => rec.model = Some(sub.as_string()),
                SUB_DATA => rec.data = Some(MagicEffectData::parse(&sub.data)?),
                _ => {}
            }
        }
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::REC_MGEF;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_MGEF,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0000_014E),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    #[test]
    fn parses_restore_health_layout() {
        // RestoreHealth 実測: flags 0x70, cost 0, assoc 0, school -1,
        // resist -1, counter 0 + 0xCDCD, speed 1.0, archetype 0, av 16
        let mut data = vec![0u8; 72];
        data[0..4].copy_from_slice(&0x70u32.to_le_bytes());
        data[12..16].copy_from_slice(&(-1i32).to_le_bytes());
        data[16..20].copy_from_slice(&(-1i32).to_le_bytes());
        data[22..24].copy_from_slice(&0xCDCDu16.to_le_bytes());
        data[28..32].copy_from_slice(&1.0f32.to_le_bytes());
        data[68..72].copy_from_slice(&16i32.to_le_bytes());
        let subs = vec![
            Subrecord {
                type_id: SUB_EDID,
                data: b"RestoreHealth\0".to_vec(),
            },
            Subrecord {
                type_id: SUB_DATA,
                data,
            },
        ];
        let rec = MagicEffectRecord::from_record(&header(), &subs).unwrap();
        let d = rec.data.unwrap();
        assert_eq!(d.flags, 0x70);
        assert!(!d.is_hostile());
        assert!(!d.is_detrimental());
        assert_eq!(d.archetype, ARCHETYPE_VALUE_MODIFIER);
        assert_eq!(d.actor_value, 16);
        assert_eq!(d.unused_u16, 0xCDCD);
    }
}
