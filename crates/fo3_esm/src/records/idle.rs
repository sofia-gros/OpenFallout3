//! IDLE (Idle Animation) レコードのデータ構造およびパース。
//!
//! PACK (AI Package) の `IDLA` が参照するアニメーションレコード。
//! `MODL` に KF アニメーションファイルのパスが格納される。
//!
//! 参照元: `references/bevyout/src/vsa/openmw_esm4/idle.rs:L5-22, L120-193`
//!         `knowledge/phase11_ai_package_and_quest_progression.md` (セクション 4.3)

use crate::subrecord::Subrecord;
use crate::types::{FormId, SUB_ANAM, SUB_CNAM, SUB_DATA, SUB_EDID, SUB_MODL};
use byteorder::{ByteOrder, LittleEndian};
use std::io;

/// IDLE (Idle Animation) レコード。
/// アニメーション群 (立っている・座る・歩き回る等) のうち 1 個のアニメーション定義。
///
/// 参照元: `references/bevyout/src/vsa/openmw_esm4/idle.rs:L5-22`
#[derive(Debug, Clone, Default)]
pub struct IdleRecord {
    pub form_id: FormId,
    pub record_flags: u32,
    /// エディタ識別名 (EDID)
    pub editor_id: Option<String>,
    /// アニメーション KF ファイルパス (MODL, C-String)
    /// 例: `Characters\_Male\IdleAnims\Swatting.KF`
    pub model_path: Option<String>,
    /// 親となるアニメーション FormID (ANAM offset 0)
    pub parent_form_id: Option<FormId>,
    /// 直前の兄弟アニメーション FormID (ANAM offset 4)
    pub previous_sibling_form_id: Option<FormId>,
    /// グリップセクション (DATA 先頭バイト、0x47/0x87/0x54 等)
    pub group_section_raw: u8,
    /// ループ最小回数
    pub loop_min: u8,
    /// ループ最大回数
    pub loop_max: u8,
    /// 再生間隔ディレイ秒数 (i16)
    pub replay_delay_seconds: i16,
    /// フラグ (DATA 末尾バイト)
    pub flags: u8,
    /// 適用条件 (CTDA)。PACK / DIAL と同一の CTDA 形式であり、
    /// `TargetCondition::parse` で構造化して保持する (Step 14 で
    /// パッケージ Idle 選択時の条件評価へ接続)。
    pub conditions: Vec<crate::records::TargetCondition>,
}

impl IdleRecord {
    /// サブレコード群から IDLE レコードを解析・構築する。
    /// 参照元: `references/bevyout/src/vsa/openmw_esm4/idle.rs:parse_idle`
    pub fn parse(form_id: FormId, record_flags: u32, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut editor_id = None;
        let mut model_path = None;
        let mut parent_form_id = None;
        let mut previous_sibling_form_id = None;
        let mut group_section_raw = 0u8;
        let mut loop_min = 0u8;
        let mut loop_max = 0u8;
        let mut replay_delay_seconds = 0i16;
        let mut flags = 0u8;
        let mut conditions = Vec::new();

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => {
                    editor_id = Some(sub.as_string());
                }
                SUB_MODL => {
                    model_path = Some(sub.as_string());
                }
                SUB_ANAM => {
                    // 8 バイト: [parent_form_id u32, previous_sibling_form_id u32]
                    if sub.data.len() >= 4 {
                        let raw_parent = LittleEndian::read_u32(&sub.data[0..4]);
                        if raw_parent != 0 {
                            parent_form_id = Some(FormId(raw_parent));
                        }
                    }
                    if sub.data.len() >= 8 {
                        let raw_sibling = LittleEndian::read_u32(&sub.data[4..8]);
                        if raw_sibling != 0 {
                            previous_sibling_form_id = Some(FormId(raw_sibling));
                        }
                    }
                }
                SUB_DATA => {
                    // 6 または 8 バイト: [group, loop_min, loop_max, replay(i16), flags]
                    // FO3 は 8 バイトレイアウトがドキュメント上だが、6 バイト (パディング省略) も許容する
                    let data = &sub.data;
                    if data.len() >= 3 {
                        group_section_raw = data[0];
                        loop_min = data[1];
                        loop_max = data[2];
                    }
                    if data.len() >= 5 {
                        replay_delay_seconds = LittleEndian::read_i16(&data[3..5]);
                    }
                    if data.len() >= 6 {
                        flags = data[5];
                    }
                }
                SUB_CNAM => {
                    // 戦闘スタイル等の参照 (IDLE では未使用のことが多い)
                }
                _ => {
                    // CTDA (適用条件) は PACK / DIAL と同じパーサで構造化する
                    if sub.type_id.0 == *b"CTDA" {
                        if let Some(cond) = crate::records::TargetCondition::parse(&sub.data) {
                            conditions.push(cond);
                        }
                    }
                }
            }
        }

        Ok(Self {
            form_id,
            record_flags,
            editor_id,
            model_path,
            parent_form_id,
            previous_sibling_form_id,
            group_section_raw,
            loop_min,
            loop_max,
            replay_delay_seconds,
            flags,
            conditions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FourCC;

    fn sub(sig: &[u8; 4], data: Vec<u8>) -> Subrecord {
        Subrecord { type_id: FourCC(*sig), data }
    }

    #[test]
    fn ctda_conditions_parse_into_target_conditions() {
        // CTDA: operator 3 = AND + >=, 比較値 10.0, 関数 58 = GetStage,
        // param1 = クエスト FormID (PACK / DIAL と同一レイアウト)
        let mut ctda = vec![0u8; 28];
        ctda[0] = 3;
        ctda[4..8].copy_from_slice(&10.0f32.to_le_bytes());
        ctda[8..10].copy_from_slice(&58u16.to_le_bytes());
        ctda[12..16].copy_from_slice(&0x3000u32.to_le_bytes());
        let rec = IdleRecord::parse(
            FormId(0x2001),
            0,
            &[
                sub(b"EDID", b"CondIdle\0".to_vec()),
                sub(b"MODL", b"Characters\\_Male\\IdleAnims\\Cond.kf\0".to_vec()),
                sub(b"CTDA", ctda),
            ],
        )
        .unwrap();
        assert_eq!(rec.conditions.len(), 1);
        let c = &rec.conditions[0];
        assert_eq!(c.operator, 3);
        assert_eq!(c.comparison_value, 10.0);
        assert_eq!(c.function_index, 58);
        assert_eq!(c.param1, 0x3000);
    }
}
