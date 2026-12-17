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
//! - flags の相関: 0x1 Hostile (攻撃効果)、0x2 Recover (一時修正
//!   チャンネルへ送る: 経路決定はこのビットだけで行う)、0x4
//!   Detrimental (ChemInc* = 0x72 に対し AddictRed* = 0x76 が持つが、
//!   原典の経路決定部では読まれない)。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, FourCC, ObjectBounds, REC_MGEF, SUB_DATA, SUB_EDID, SUB_FULL, SUB_ICON, SUB_MODL,
    SUB_OBND,
};
use std::io;

pub const SUB_DESC: FourCC = FourCC(*b"DESC");
pub const SUB_ESCE: FourCC = FourCC(*b"ESCE");

/// DATA フラグのうち、ロード時に必ず落とされるビット。
/// 原典の MGEF ローダは DATA を読み込んだ直後にこのビットをクリアする。
pub const MGEF_FLAG_LOAD_CLEARED: u32 = 0x0020_0000;

/// アーキタイプごとに「定義側のアクター値を項目側へ上書きするか」。
/// 原典のアーキタイプ表 (全 35 件) の有効ビットを実測したもの。
/// 表の範囲外のアーキタイプは原典では表の外を読む (結果は未定義)
/// ため、ここでは無効として扱う。
const ARCHETYPE_OVERRIDES_ACTOR_VALUE: [bool; 35] = [
    true,  // 0
    false, // 1
    false, // 2
    false, // 3
    true,  // 4
    false, // 5
    true,  // 6
    true,  // 7
    true,  // 8
    false, // 9
    false, // 10
    true,  // 11
    true,  // 12
    false, // 13
    false, // 14
    true,  // 15
    false, // 16
    false, // 17
    false, // 18
    false, // 19
    true,  // 20
    false, // 21
    false, // 22
    false, // 23
    true,  // 24
    false, // 25
    false, // 26
    false, // 27
    false, // 28
    false, // 29
    false, // 30
    false, // 31
    false, // 32
    false, // 33
    true,  // 34
];

/// そのアーキタイプの効果は、ロード時に定義側のアクター値で項目側を
/// 上書きするか (原典のアーキタイプ表の有効ビット)。
pub fn archetype_overrides_actor_value(archetype: i32) -> bool {
    usize::try_from(archetype)
        .ok()
        .and_then(|i| ARCHETYPE_OVERRIDES_ACTOR_VALUE.get(i).copied())
        .unwrap_or(false)
}

/// MGEF flags: 敵対的 (攻撃) 効果
pub const MGEF_FLAG_HOSTILE: u32 = 0x0000_0001;
/// MGEF flags: 回復系プールに作用する (ChemInc* 等が持つ)
pub const MGEF_FLAG_RECOVER: u32 = 0x0000_0002;
/// MGEF flags: 有害 (原典の経路決定部では読まれない)
pub const MGEF_FLAG_DETRIMENTAL: u32 = 0x0000_0004;

/// archetype: 値修正 (AV への加減算)
pub const ARCHETYPE_VALUE_MODIFIER: i32 = 0;
/// archetype: スクリプト (associated item の SCPT を実行)
pub const ARCHETYPE_SCRIPT: i32 = 1;
/// archetype: 体力回復専用 (実測: 全 6 ESM でこのアーキタイプの
/// MGEF は `RestoreHealthStimpak` の 1 件のみ、作用先 AV は
/// Health (16)。EFIT が Medicine 条件で回復量を出し分ける)
pub const ARCHETYPE_RESTORE_HEALTH: i32 = 34;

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
    /// DATA の実効バイト列 (72 バイト)。短い入力はゼロ + 先置き値で
    /// 埋めたロード後の像であり、フラグのロード時クリアは含まない。
    pub raw: Vec<u8>,
}

impl MagicEffectData {
    pub fn parse(data: &[u8]) -> io::Result<Self> {
        // 原典の DATA ロード: 72 バイトの領域をゼロ初期化し、+28 の
        // フィールド (projectile speed) だけ 1.0 を先置きしてから、
        // チャンクのバイト列を上書きコピーする。短い DATA では残りが
        // 初期値のまま残り、長い DATA は 72 バイトで切れる。読み込み
        // 後、フラグの MGEF_FLAG_LOAD_CLEARED ビットは必ず落とされる。
        let mut buf = [0u8; 72];
        buf[28..32].copy_from_slice(&1.0f32.to_le_bytes());
        let copied = data.len().min(buf.len());
        buf[..copied].copy_from_slice(&data[..copied]);
        let u32_at = |o: usize| u32::from_le_bytes(buf[o..o + 4].try_into().unwrap());
        let i32_at = |o: usize| i32::from_le_bytes(buf[o..o + 4].try_into().unwrap());
        let f32_at = |o: usize| f32::from_le_bytes(buf[o..o + 4].try_into().unwrap());
        Ok(MagicEffectData {
            flags: u32_at(0) & !MGEF_FLAG_LOAD_CLEARED,
            base_cost: f32_at(4),
            associated_item: FormId(u32_at(8)),
            school: i32_at(12),
            resist_actor_value: i32_at(16),
            counter_effect_count: u16::from_le_bytes(buf[20..22].try_into().unwrap()),
            unused_u16: u16::from_le_bytes(buf[22..24].try_into().unwrap()),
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
            raw: buf.to_vec(),
        })
    }

    /// 敵対的効果か (flags の Hostile ビット)。
    /// 原典でこのビットを読むのは、効果の攻撃者を帰属させる処理と
    /// 効果リストの敵対条件カウンタであり、適用チャンネルの決定には
    /// 使われない (チャンネルは Recover ビットだけで決まる)。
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
    /// 境界ボックス (OBND)
    pub bounds: Option<ObjectBounds>,
    /// アイコンパス (ICON)
    pub icon: Option<String>,
    /// 効果データ (DATA, 72 バイト)
    pub data: Option<MagicEffectData>,
    /// カウンター効果 (ESCE) への参照列。出現順に保持する。
    /// 原典はロード時に実体へ解決し、成功した分だけを数える。本ポート
    /// の解決は文脈構築時に分離されているため、ここでは生の参照を
    /// 保持し、数 (data.counter_effect_count) は DATA と ESCE の出現順
    /// に従うロード時点の数え方で入れる (後から来た方が上書きする)。
    pub counter_effect_ids: Vec<FormId>,
}

impl MagicEffectRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        // 原典の MGEF ローダは、読み込み中のレコード種別が種別表の
        // MGEF でなければ何も読み込まずに失敗する (種別の自己照合)。
        if header.type_id != REC_MGEF {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "record is not MGEF",
            ));
        }
        let mut rec = MagicEffectRecord {
            form_id: header.form_id,
            edid: String::new(),
            full_name: None,
            description: None,
            model: None,
            bounds: None,
            icon: None,
            data: None,
            counter_effect_ids: Vec::new(),
        };
        // カウンター効果数フィールドの現在値。原典では DATA の読み
        // 込み (生の u16) と ESCE の追加 (その時点の件数) が出現順に
        // 上書きし合うため、最後に処理した方で確定する。
        let mut counter_count: u16 = 0;
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_FULL => rec.full_name = Some(sub.as_string()),
                SUB_DESC => rec.description = Some(sub.as_string()),
                SUB_MODL => rec.model = Some(sub.as_string()),
                SUB_ICON => rec.icon = Some(sub.as_string()),
                SUB_OBND => {
                    if let Ok(b) = sub.as_bounds() {
                        rec.bounds = Some(b);
                    }
                }
                SUB_DATA => {
                    let parsed = MagicEffectData::parse(&sub.data)?;
                    counter_count = parsed.counter_effect_count;
                    rec.data = Some(parsed);
                }
                SUB_ESCE => {
                    if let Ok(id) = sub.as_form_id() {
                        rec.counter_effect_ids.push(id);
                        counter_count = rec.counter_effect_ids.len() as u16;
                    }
                }
                _ => {}
            }
        }
        if let Some(data) = &mut rec.data {
            data.counter_effect_count = counter_count;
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

    #[test]
    fn short_data_keeps_load_preset() {
        // 28 バイトで切れた DATA: +28 以降は初期値のまま残り、
        // 先置きされた projectile speed 1.0 が生きる。
        let d = MagicEffectData::parse(&[0u8; 28]).unwrap();
        assert_eq!(d.projectile_speed, 1.0);
        assert_eq!(d.archetype, 0);
        assert_eq!(d.actor_value, 0);
        assert_eq!(d.light, FormId(0));
        // 完全な DATA では先置き値は読み込んだ値で上書きされる。
        let mut full = vec![0u8; 72];
        full[28..32].copy_from_slice(&2.5f32.to_le_bytes());
        let d = MagicEffectData::parse(&full).unwrap();
        assert_eq!(d.projectile_speed, 2.5);
    }

    #[test]
    fn load_clears_the_load_cleared_flag_bit() {
        let mut data = vec![0u8; 72];
        data[0..4].copy_from_slice(&(0x0020_0070u32).to_le_bytes());
        let d = MagicEffectData::parse(&data).unwrap();
        assert_eq!(d.flags, 0x70);
    }

    #[test]
    fn from_record_rejects_non_mgef_header() {
        let mut h = header();
        h.type_id = FourCC(*b"SPEL");
        assert!(MagicEffectRecord::from_record(&h, &[]).is_err());
    }

    #[test]
    fn counter_effect_count_follows_subrecord_order() {
        let mut data = vec![0u8; 72];
        data[20..22].copy_from_slice(&7u16.to_le_bytes());
        let data_sub = Subrecord {
            type_id: SUB_DATA,
            data,
        };
        let esce = |id: u32| Subrecord {
            type_id: SUB_ESCE,
            data: id.to_le_bytes().to_vec(),
        };
        // DATA の後に ESCE が 2 件: 数は ESCE の件数になる。
        let rec = MagicEffectRecord::from_record(
            &header(),
            &[data_sub.clone(), esce(0x111), esce(0x222)],
        )
        .unwrap();
        assert_eq!(rec.counter_effect_ids, vec![FormId(0x111), FormId(0x222)]);
        assert_eq!(rec.data.as_ref().unwrap().counter_effect_count, 2);
        // ESCE の後に DATA: 数は DATA の生値に戻る。
        let rec =
            MagicEffectRecord::from_record(&header(), &[esce(0x111), data_sub]).unwrap();
        assert_eq!(rec.counter_effect_ids, vec![FormId(0x111)]);
        assert_eq!(rec.data.as_ref().unwrap().counter_effect_count, 7);
    }

    #[test]
    fn archetype_override_table_matches_measured_bits() {
        assert!(archetype_overrides_actor_value(0));
        assert!(!archetype_overrides_actor_value(1));
        assert!(archetype_overrides_actor_value(24));
        assert!(archetype_overrides_actor_value(34));
        assert!(!archetype_overrides_actor_value(35));
        assert!(!archetype_overrides_actor_value(-1));
    }
}
