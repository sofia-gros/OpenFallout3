//! # 効果リスト (EFID / EFIT / CTDA) の共通構造
//!
//! SPEL / ENCH / ALCH / INGR が共有する効果項目リストの格納形式。
//! 実データ (全 6 ESM) 実測:
//! - 効果項目は EFID (MGEF への FormID 参照, 4 バイト) → EFIT (20 バイト)
//!   → CTDA (28 バイト, 0 件以上) の並びで繰り返される。EFID と EFIT の
//!   件数は全レコードで一致する (SPEL 335 / ENCH 239 / ALCH 231 / INGR 1)。
//! - EFIT レイアウト (実測で確定):
//!   +0 magnitude (i32), +4 area (u32), +8 duration (u32, 秒),
//!   +12 range (u32; 0=Self, 1=Touch, 2=Target), +16 actor value (i32)。
//!   根拠: 期間は @8 に現れる (薬物の 240 秒、中毒タイマーの 108000 秒
//!   = 30 時間)。@4 が非ゼロなのは範囲攻撃 (Glowing One のバースト、
//!   area=30) の 2 件のみ。@12 は 0/1 の二値で、自己適用 (薬物・防具) が
//!   0、命中時適用 (武器付与・クリーチャーの毒) が 1 と完全に対応する。
//! - CTDA は効果項目の適用条件 (例: Stimpak の回復量が Medicine スキルで
//!   切り替わる 2 つの項目)。`TargetCondition` としてパース保持し、
//!   評価は Phase 3 の条件エンジンが適用側で行う (PACK と同じ分担)。

use crate::records::dial::TargetCondition;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC};
use std::io;

pub const SUB_EFID: FourCC = FourCC(*b"EFID");
pub const SUB_EFIT: FourCC = FourCC(*b"EFIT");
pub const SUB_CTDA: FourCC = FourCC(*b"CTDA");

/// EFIT range の意味 (実測: 実データに現れるのは 0 と 1 のみ)。
pub const RANGE_SELF: u32 = 0;
pub const RANGE_TOUCH: u32 = 1;
pub const RANGE_TARGET: u32 = 2;

/// ロード時診断の継ぎ目。原典の効果リストローダはこれらの事象を
/// ログへ報告するが、報告の送り先 (診断シンク) は未確定のため、
/// 構築器は事象を集めて保持し、呼び出し側が取り出せるようにする。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectLoadReport {
    /// EFIT が読めず効果項目を破棄した (原典は項目を削除して報告する)
    EffectItemLoadFailed,
    /// 付ける項目が無いのに CTDA が来た (原典は報告して読み飛ばす)
    ConditionWithoutItem,
}

/// 効果項目 1 件 (EFID + EFIT + 後続 CTDA 群)。
#[derive(Clone, Debug, PartialEq)]
pub struct EffectItem {
    /// 効果定義 (MGEF) への参照 (EFID)
    pub effect_id: FormId,
    /// 効果量 (EFIT +0)
    pub magnitude: i32,
    /// 範囲 (EFIT +4)
    pub area: u32,
    /// 持続時間 (秒; EFIT +8)。0 = 即時。
    pub duration: u32,
    /// 射程区分 (EFIT +12): 0=Self, 1=Touch, 2=Target
    pub range: u32,
    /// 作用先アクター値インデックス (EFIT +16)。
    /// -1 のときは MGEF 側の actor value を使う。
    pub actor_value: i32,
    /// 適用条件 (後続 CTDA 群)
    pub conditions: Vec<TargetCondition>,
}

impl EffectItem {
    /// EFIT バイト列 (20 バイト) から効果量フィールドを読む。
    pub fn parse_efit(effect_id: FormId, data: &[u8]) -> io::Result<Self> {
        if data.len() < 20 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "EFIT too small (need 20 bytes)",
            ));
        }
        let i32_at = |o: usize| i32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        let u32_at = |o: usize| u32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        Ok(EffectItem {
            effect_id,
            magnitude: i32_at(0),
            area: u32_at(4),
            duration: u32_at(8),
            range: u32_at(12),
            actor_value: i32_at(16),
            conditions: Vec::new(),
        })
    }
}

/// 効果リストの逐次構築器。EFID / EFIT / CTDA サブレコードを順に与えると
/// 効果項目列を組み立てる。それ以外のサブレコードは `false` を返す
/// (呼び出し側が処理する)。
#[derive(Default)]
pub struct EffectListBuilder {
    pub items: Vec<EffectItem>,
    /// ロード時に発生した診断事象 (継ぎ目; 送り先は未確定)
    pub reports: Vec<EffectLoadReport>,
    /// EFIT 未着の EFID (実データでは存在しないが、欠落時に項目自体は残す)
    pending: Option<FormId>,
}

impl EffectListBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// サブレコードを 1 件取り込む。効果リスト系 (EFID/EFIT/CTDA) なら true。
    pub fn push(&mut self, sub: &Subrecord) -> bool {
        match sub.type_id {
            SUB_EFID => {
                self.flush_pending();
                if let Ok(id) = sub.as_form_id() {
                    self.pending = Some(id);
                }
                true
            }
            SUB_EFIT => {
                if let Some(id) = self.pending.take() {
                    match EffectItem::parse_efit(id, &sub.data) {
                        Ok(item) => self.items.push(item),
                        // 原典は EFIT を読めなかった項目を破棄し、
                        // その旨を報告する。
                        Err(_) => self.reports.push(EffectLoadReport::EffectItemLoadFailed),
                    }
                }
                true
            }
            SUB_CTDA => {
                if self.items.is_empty() {
                    // 原典は付ける項目が無い CTDA を報告して読み飛ばす。
                    self.reports.push(EffectLoadReport::ConditionWithoutItem);
                } else if let Some(cond) = TargetCondition::parse(&sub.data) {
                    if let Some(item) = self.items.last_mut() {
                        item.conditions.push(cond);
                    }
                }
                true
            }
            _ => false,
        }
    }

    fn flush_pending(&mut self) {
        if let Some(id) = self.pending.take() {
            // EFIT を欠く EFID: 効果量ゼロの項目として保持する (無言で落とさない)
            self.items.push(EffectItem {
                effect_id: id,
                magnitude: 0,
                area: 0,
                duration: 0,
                range: 0,
                actor_value: -1,
                conditions: Vec::new(),
            });
        }
    }

    pub fn finish(mut self) -> Vec<EffectItem> {
        self.flush_pending();
        self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sub(sig: FourCC, data: Vec<u8>) -> Subrecord {
        Subrecord {
            type_id: sig,
            data,
        }
    }

    fn efit(mag: i32, area: u32, dur: u32, range: u32, av: i32) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&mag.to_le_bytes());
        v.extend_from_slice(&area.to_le_bytes());
        v.extend_from_slice(&dur.to_le_bytes());
        v.extend_from_slice(&range.to_le_bytes());
        v.extend_from_slice(&av.to_le_bytes());
        v
    }

    #[test]
    fn builds_items_in_order() {
        let mut b = EffectListBuilder::new();
        assert!(b.push(&sub(SUB_EFID, 0x14Eu32.to_le_bytes().to_vec())));
        assert!(b.push(&sub(SUB_EFIT, efit(30, 0, 0, 0, 16))));
        assert!(b.push(&sub(SUB_EFID, 0x14Fu32.to_le_bytes().to_vec())));
        assert!(b.push(&sub(SUB_EFIT, efit(30, 0, 108000, 0, -1))));
        let items = b.finish();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].magnitude, 30);
        assert_eq!(items[0].actor_value, 16);
        assert_eq!(items[1].duration, 108000);
        assert_eq!(items[1].actor_value, -1);
    }

    #[test]
    fn keeps_efid_without_efit() {
        let mut b = EffectListBuilder::new();
        assert!(b.push(&sub(SUB_EFID, 0x999u32.to_le_bytes().to_vec())));
        let items = b.finish();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].effect_id, FormId(0x999));
    }

    #[test]
    fn reports_failed_efit_and_orphan_condition() {
        let mut b = EffectListBuilder::new();
        // 項目が無い CTDA は報告される
        assert!(b.push(&sub(SUB_CTDA, vec![0u8; 28])));
        assert_eq!(b.reports, vec![EffectLoadReport::ConditionWithoutItem]);
        // 短すぎる EFIT は項目を残さず報告される
        assert!(b.push(&sub(SUB_EFID, 0x14Eu32.to_le_bytes().to_vec())));
        assert!(b.push(&sub(SUB_EFIT, vec![0u8; 8])));
        assert_eq!(
            b.reports,
            vec![
                EffectLoadReport::ConditionWithoutItem,
                EffectLoadReport::EffectItemLoadFailed
            ]
        );
        assert!(b.finish().is_empty());
    }

    #[test]
    fn ignores_other_subrecords() {
        let mut b = EffectListBuilder::new();
        assert!(!b.push(&sub(FourCC(*b"EDID"), b"X\0".to_vec())));
        assert!(b.finish().is_empty());
    }
}
