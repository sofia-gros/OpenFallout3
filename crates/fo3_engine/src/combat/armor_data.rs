//! # ARMO の DATA / DNAM 展開 (防具の数値データ)
//!
//! [`ArmorRecord`] のパーサはモデルとスロットフラグ (BMDT/BODT)
//! までで、数値データは `unknown_subrecords` にロスレス保持された
//! まま未展開だった。本モジュールが実測済みレイアウトで展開する
//! (Pip-Boy の重量/価格表示が ARMO だけ 0 だった残件と、装備時の
//! ダメージ抵抗 (DR) の供給元)。
//!
//! 実測レイアウト (Fallout3.esm、全 237 件の ARMO で確認):
//! - `DATA` (12 バイト): +0 価値 (i32)、+4 耐久 (i32)、
//!   +8 重量 (f32)。実例: ArmorCombat = 390 / 400 / 25.0、
//!   ArmorPower = 740 / 1000 / 45.0。
//! - `DNAM` (4 バイト): +0 防具レーティング ×100 (i32)。
//!   DR はこの値を 100 で割った百分率ポイントになる。
//!   実例: ArmorCombat = 3200 → 32、ArmorPower = 4000 → 40、
//!   ArmorVault101Security = 1200 → 12、衣服 = 200 → 2、
//!   眼鏡 = 100 → 1 (いずれも原典の公称 DR と一致)。
//! - エンチャント参照は `EITM` (無ければ `ENAM`) の FormID
//!   (BOOK のロードボディが両タグを同じスロットで扱うのと同じ規則)。

use fo3_esm::records::ArmorRecord;
use fo3_esm::FormId;

/// ARMO DATA の展開結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmorData {
    /// 価値 (キャップ)
    pub value: i32,
    /// 耐久 (アイテムコンディションの最大値)
    pub health: i32,
    /// 重量
    pub weight: f32,
}

/// サブレコード列から指定タグのデータを引く。
fn find_subrecord<'a>(rec: &'a ArmorRecord, tag: &[u8; 4]) -> Option<&'a [u8]> {
    rec.unknown_subrecords
        .iter()
        .find(|s| &s.type_id.0 == tag)
        .map(|s| s.data.as_slice())
}

/// ARMO の DATA (価値・耐久・重量) を展開する。DATA が無い、
/// または 12 バイト未満なら None。
pub fn armor_data(rec: &ArmorRecord) -> Option<ArmorData> {
    let d = find_subrecord(rec, b"DATA")?;
    if d.len() < 12 {
        return None;
    }
    Some(ArmorData {
        value: i32::from_le_bytes(d[0..4].try_into().unwrap()),
        health: i32::from_le_bytes(d[4..8].try_into().unwrap()),
        weight: f32::from_le_bytes(d[8..12].try_into().unwrap()),
    })
}

/// ARMO の防具レーティング (DR の百分率ポイント) を返す。
/// DNAM が無い防具は 0。
pub fn armor_rating(rec: &ArmorRecord) -> f32 {
    let Some(d) = find_subrecord(rec, b"DNAM") else {
        return 0.0;
    };
    if d.len() < 4 {
        return 0.0;
    }
    i32::from_le_bytes(d[0..4].try_into().unwrap()) as f32 / 100.0
}

/// ARMO のエンチャント (ENCH) 参照。EITM を優先し、無ければ
/// ENAM を見る。どちらも無ければ None。
pub fn armor_enchant_id(rec: &ArmorRecord) -> Option<FormId> {
    for tag in [b"EITM", b"ENAM"] {
        if let Some(d) = find_subrecord(rec, tag) {
            if d.len() >= 4 {
                let id = u32::from_le_bytes(d[0..4].try_into().unwrap());
                if id != 0 {
                    return Some(FormId(id));
                }
            }
        }
    }
    None
}

/// 耐久度割合 (`0.0..=1.0`) に応じた実効ダメージ抵抗 (DR) を算出する。
/// 参照: `OpenFallout3-source/src/f3staging/f3blk_00580000_o2.cpp:4768` (`FUN_00582720`)。
/// `base_dr * (fArmorRatingBase + (fArmorRatingMax - fArmorRatingBase) * condition)`
pub fn armor_rating_at_condition(
    rec: &ArmorRecord,
    condition: f32,
    settings: &fo3_combat::CombatSettings,
) -> f32 {
    let base_dr = armor_rating(rec);
    let lo = settings.get("fArmorRatingBase");
    let hi = settings.get("fArmorRatingMax");
    base_dr * (lo + (hi - lo) * condition.clamp(0.0, 1.0))
}

/// ARMO の修理対象アイテムリスト (`REPL`, `FLST`) の FormID を返す。
pub fn armor_repair_list(rec: &ArmorRecord) -> Option<FormId> {
    let d = find_subrecord(rec, b"REPL")?;
    if d.len() < 4 {
        return None;
    }
    let id = u32::from_le_bytes(d[0..4].try_into().unwrap());
    (id != 0).then_some(FormId(id))
}

/// ARMO のドロップ効果音 (`ZNAM`, `SOUN`) の FormID を返す。
pub fn armor_drop_sound(rec: &ArmorRecord) -> Option<FormId> {
    let d = find_subrecord(rec, b"ZNAM")?;
    if d.len() < 4 {
        return None;
    }
    let id = u32::from_le_bytes(d[0..4].try_into().unwrap());
    (id != 0).then_some(FormId(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::header::RecordHeader;
    use fo3_esm::subrecord::Subrecord;
    use fo3_esm::types::FourCC;

    fn sub(tag: &[u8; 4], data: &[u8]) -> Subrecord {
        Subrecord {
            type_id: FourCC(*tag),
            data: data.to_vec(),
        }
    }

    fn armor_with(subs: Vec<Subrecord>) -> ArmorRecord {
        let header = RecordHeader {
            type_id: FourCC(*b"ARMO"),
            data_size: 0,
            flags: 0,
            form_id: FormId(0x10),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        };
        ArmorRecord::from_record(&header, &subs).unwrap()
    }

    #[test]
    fn data_and_dnam_decode_measured_layout() {
        // ArmorCombat の実測バイト列。
        let mut data = Vec::new();
        data.extend_from_slice(&390i32.to_le_bytes());
        data.extend_from_slice(&400i32.to_le_bytes());
        data.extend_from_slice(&25.0f32.to_le_bytes());
        let rec = armor_with(vec![
            sub(b"DATA", &data),
            sub(b"DNAM", &3200i32.to_le_bytes()),
        ]);
        let d = armor_data(&rec).expect("DATA decodes");
        assert_eq!(d.value, 390);
        assert_eq!(d.health, 400);
        assert_eq!(d.weight, 25.0);
        assert_eq!(armor_rating(&rec), 32.0);
    }

    #[test]
    fn missing_subrecords_are_zero_and_none() {
        let rec = armor_with(vec![]);
        assert!(armor_data(&rec).is_none());
        assert_eq!(armor_rating(&rec), 0.0);
        assert_eq!(armor_enchant_id(&rec), None);
    }

    #[test]
    fn enchant_prefers_eitm_over_enam() {
        let rec = armor_with(vec![
            sub(b"ENAM", &0x111u32.to_le_bytes()),
            sub(b"EITM", &0x222u32.to_le_bytes()),
        ]);
        assert_eq!(armor_enchant_id(&rec), Some(FormId(0x222)));
    }
}
