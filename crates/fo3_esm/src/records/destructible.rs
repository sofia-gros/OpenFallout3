//! # 破壊可能オブジェクトの破壊段階データ (`DEST` / `DSTD` / `DSTF`)
//!
//! CREA / PROJ など複数のレコード種別が共有する破壊段階サブレコード群のモデル。
//! 実データ (Fallout3.esm 他 5 ESM) のサイズ実測に基づく:
//! - `DEST` は常に 8 バイト
//! - `DSTD` は常に 20 バイト
//! - `DSTF` は常に 0 バイト (段階リストの終端マーカー)
//!
//! 参照元: TES5Edit `wbDefinitionsFO3` の DEST/DSTD/DSTF 定義および実データ実測
//! (`~/workspace/openfallout3/p4-lane/p4_dump.json`)。

use crate::types::{FormId, FourCC};

pub const SUB_DEST: FourCC = FourCC(*b"DEST");
pub const SUB_DSTD: FourCC = FourCC(*b"DSTD");
pub const SUB_DSTF: FourCC = FourCC(*b"DSTF");

/// 破壊段階ヘッダ (`DEST`, 8 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DestData {
    /// 破壊に必要な累積ダメージ (耐久値)
    pub health: u32,
    /// 破壊段階数 (実データでは 1)
    pub stage_count: u8,
    /// フラグバイト (実データでは 0)
    pub flags: u8,
    /// 末尾 2 バイト。実データでは未初期化メモリ由来とみられる値
    /// (0xCCCC / 0x5444 等) が入ることがあるため、そのまま保持する。
    pub raw_tail: [u8; 2],
}

/// 破壊段階 1 件分 (`DSTD`, 20 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DestructibleStage {
    /// 先頭 u16 (実データでは 0)
    pub field_a: u16,
    /// 段階番号候補 u16 (実データでは 2 / 6 等)
    pub field_b: u16,
    /// u32 スロット (実データでは 0)
    pub field_c: u32,
    /// 爆発 (EXPL) 等への FormID (実データで FormID 形状の値を確認)
    pub explosion: FormId,
    /// u32 スロット (実データでは 0)
    pub field_d: u32,
    /// u32 スロット (実データでは 0)
    pub field_e: u32,
}

/// `DEST` + `DSTD` 列 + `DSTF` をまとめた破壊可能データ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DestructibleData {
    /// `DEST` ヘッダ (出現した場合)
    pub header: Option<DestData>,
    /// `DSTD` 段階リスト
    pub stages: Vec<DestructibleStage>,
    /// `DSTF` 終端マーカーが出現したか
    pub has_end_marker: bool,
}

impl DestructibleData {
    /// DEST / DSTD / DSTF のいずれかのサブレコードを取り込む。
    /// 該当しない FourCC の場合は `false` を返す。
    pub fn absorb(&mut self, type_id: FourCC, data: &[u8]) -> bool {
        if type_id == SUB_DEST {
            if data.len() >= 8 {
                self.header = Some(DestData {
                    health: u32::from_le_bytes([data[0], data[1], data[2], data[3]]),
                    stage_count: data[4],
                    flags: data[5],
                    raw_tail: [data[6], data[7]],
                });
            }
            true
        } else if type_id == SUB_DSTD {
            if data.len() >= 20 {
                let u16_at = |o: usize| u16::from_le_bytes([data[o], data[o + 1]]);
                let u32_at = |o: usize| u32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]);
                self.stages.push(DestructibleStage {
                    field_a: u16_at(0),
                    field_b: u16_at(2),
                    field_c: u32_at(4),
                    explosion: FormId(u32_at(8)),
                    field_d: u32_at(12),
                    field_e: u32_at(16),
                });
            }
            true
        } else if type_id == SUB_DSTF {
            self.has_end_marker = true;
            true
        } else {
            false
        }
    }

    /// DEST 系サブレコードが 1 件でも出現したか。
    pub fn is_empty(&self) -> bool {
        self.header.is_none() && self.stages.is_empty() && !self.has_end_marker
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absorb_dest_dstd_dstf() {
        let mut d = DestructibleData::default();
        // 実データサンプル: DEST health=7, count=1
        assert!(d.absorb(SUB_DEST, &[7, 0, 0, 0, 1, 0, 0xCC, 0xCC]));
        let mut dstd = [0u8; 20];
        dstd[2] = 2;
        dstd[8..12].copy_from_slice(&0x0001FA76u32.to_le_bytes());
        assert!(d.absorb(SUB_DSTD, &dstd));
        assert!(d.absorb(SUB_DSTF, &[]));
        assert!(!d.absorb(FourCC(*b"EDID"), b"x\0"));
        let h = d.header.unwrap();
        assert_eq!(h.health, 7);
        assert_eq!(h.stage_count, 1);
        assert_eq!(d.stages.len(), 1);
        assert_eq!(d.stages[0].explosion, FormId(0x0001FA76));
        assert!(d.has_end_marker);
    }
}
