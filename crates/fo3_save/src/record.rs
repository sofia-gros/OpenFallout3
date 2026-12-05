//! 変更レコード (change record) とフォームタイプ表。
//!
//! レコード形式 (書き込み FUN_006e13b0/FUN_006e1360、読み取り FUN_006e04c0):
//! ```text
//! u8[3] refID (ビッグエンディアン 24 ビット)
//! u32   changeFlags
//! u8    packed = (sizeClass << 6) | formTypeIndex
//! u8    version (= 21)
//! 可変長 length (sizeClass 0 → u8, 1 → u16, 2 → u32)
//! u8[length] data (フォームバッファ payload)
//! ```

use crate::buffer::ByteReader;
use crate::error::{Result, SaveError};

/// フォームタイプ index → TESForm タイプ ID の表 (原典 DAT_00f6d1d0)。
/// 前方表 DAT_01079bd0 は起動時に FUN_006d6d50 がこの表から構築し、
/// ここに無いタイプは 0xFF (= セーブ不可) になる。42 エントリ。
pub const FORM_TYPE_BY_INDEX: [u8; 42] = [
    58, 59, 60, 61, 62, 63, 64, 57, 70, 71, 42, 43, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 34, 39, 40, 41, 46, 47, 48, 49, 97, 7, 8, 73, 67, 85, 44, 45, 52, 78,
];

/// TESQuest のフォームタイプ ID。コンストラクタ FUN_0055e240 が
/// `*(form + 4) = 0x47` と書くことから確定。
pub const FORM_TYPE_QUEST: u8 = 71;
/// QUST 変更レコードのフォームタイプ index (= 9)。
pub const QUEST_TYPE_INDEX: u8 = 9;

/// フォームタイプ ID → セーブ用 index。表に無いタイプは `None`。
pub fn form_type_index_for(form_type: u8) -> Option<u8> {
    FORM_TYPE_BY_INDEX
        .iter()
        .position(|&t| t == form_type)
        .map(|i| i as u8)
}

/// セーブ用 index → フォームタイプ ID。
pub fn form_type_for_index(index: u8) -> Option<u8> {
    FORM_TYPE_BY_INDEX.get(index as usize).copied()
}

/// セーブ名前空間 formID → 24 ビット格納値 (FUN_006d6d10)。
/// 生成フォーム (上位バイト 0xFF) は 0x800000 ビットを立てて格納される。
pub fn encode_ref_id(id: u32) -> [u8; 3] {
    let stored = if id & 0xFF00_0000 == 0xFF00_0000 {
        (id & 0x00FF_FFFF) | 0x0080_0000
    } else {
        id & 0x00FF_FFFF
    };
    [
        (stored >> 16) as u8,
        (stored >> 8) as u8,
        stored as u8,
    ]
}

/// 24 ビット格納値 → formID (FUN_006d6cd0)。最上位ビットが立っていれば
/// 生成フォームとして 0xFF000000 を復元する。それ以外の ID はセーブ側
/// プラグイン index のままで、実 formID への再マップは呼び出し側の責務。
pub fn decode_ref_id(bytes: [u8; 3]) -> u32 {
    let v = ((bytes[0] as u32) << 16) | ((bytes[1] as u32) << 8) | bytes[2] as u32;
    if v & 0x0080_0000 != 0 {
        (v & 0x007F_FFFF) | 0xFF00_0000
    } else {
        v
    }
}

/// パック済みバイトの生成: 既存バイトの下位 6 ビット
/// (フォームタイプ index) を保持したまま、上位 2 ビットへ
/// サイズクラスを差し込む。既存の下位ビットを作り直さない。
pub fn pack_size_class(existing: u8, size_class: u8) -> u8 {
    (existing & 0x3F) | (size_class << 6)
}

/// データ長 → サイズクラス (FUN_006cd5d0)。
pub fn size_class(len: usize) -> u8 {
    if len < 0x100 {
        0
    } else if len <= 0xFFFF {
        1
    } else {
        2
    }
}

/// 1 件の変更レコード。`data` はフォームバッファ payload (BLOK ブロック列)
/// をそのまま保持する。
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeRecord {
    /// デコード済み formID (プラグイン再マップ前)。
    pub ref_id: u32,
    pub change_flags: u32,
    /// 格納値のフォームタイプ index (0..=41)。
    pub form_type_index: u8,
    /// レコードバージョン (このビルドでは 21)。
    pub version: u8,
    pub data: Vec<u8>,
}

impl ChangeRecord {
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&encode_ref_id(self.ref_id));
        out.extend_from_slice(&self.change_flags.to_le_bytes());
        let class = size_class(self.data.len());
        out.push(pack_size_class(self.form_type_index, class));
        out.push(self.version);
        match class {
            0 => out.push(self.data.len() as u8),
            1 => out.extend_from_slice(&(self.data.len() as u16).to_le_bytes()),
            _ => out.extend_from_slice(&(self.data.len() as u32).to_le_bytes()),
        }
        out.extend_from_slice(&self.data);
    }

    pub fn read(r: &mut ByteReader) -> Result<Self> {
        let raw = r.read_bytes(3)?;
        let ref_id = decode_ref_id([raw[0], raw[1], raw[2]]);
        let change_flags = r.read_u32()?;
        let packed = r.read_u8()?;
        let version = r.read_u8()?;
        let class = packed >> 6;
        let form_type_index = packed & 0x3F;
        let len = match class {
            0 => r.read_u8()? as usize,
            1 => r.read_u16()? as usize,
            2 => r.read_u32()? as usize,
            _ => {
                return Err(SaveError::InvalidRecord(format!(
                    "size class 3 is invalid (record for form {ref_id:08X})"
                )))
            }
        };
        let data = r.read_bytes(len)?.to_vec();
        Ok(Self {
            ref_id,
            change_flags,
            form_type_index,
            version,
            data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ref_id_coding() {
        // 通常フォーム: 上位バイトはプラグイン index。
        assert_eq!(encode_ref_id(0x0102_0304), [0x02, 0x03, 0x04]);
        assert_eq!(decode_ref_id([0x02, 0x03, 0x04]), 0x0002_0304);
        // 生成フォーム: 0xFF...... は 0x800000 マーカー付きで格納される。
        assert_eq!(encode_ref_id(0xFF01_2345), [0x81, 0x23, 0x45]);
        assert_eq!(decode_ref_id([0x81, 0x23, 0x45]), 0xFF01_2345);
    }

    #[test]
    fn pack_preserves_low_bits() {
        // 下位 6 ビットは既存値を保持し、上位 2 ビットだけが差し替わる。
        assert_eq!(pack_size_class(0xFF, 0), 0x3F);
        assert_eq!(pack_size_class(0xFF, 1), 0x7F);
        assert_eq!(pack_size_class(0xC9, 2), 0x89);
        assert_eq!(pack_size_class(0x00, 2), 0x80);
    }

    #[test]
    fn size_classes() {
        assert_eq!(size_class(0), 0);
        assert_eq!(size_class(0xFF), 0);
        assert_eq!(size_class(0x100), 1);
        assert_eq!(size_class(0xFFFF), 1);
        assert_eq!(size_class(0x1_0000), 2);
    }

    #[test]
    fn quest_type_index_matches_table() {
        assert_eq!(form_type_for_index(QUEST_TYPE_INDEX), Some(FORM_TYPE_QUEST));
        assert_eq!(form_type_index_for(FORM_TYPE_QUEST), Some(QUEST_TYPE_INDEX));
        // GLOB (タイプ 4) は表に無く、変更レコードにはならない。
        assert_eq!(form_type_index_for(4), None);
    }

    #[test]
    fn record_roundtrip_all_classes() {
        for len in [0usize, 3, 0x100, 0x1234, 0x1_0001] {
            let rec = ChangeRecord {
                ref_id: 0xFF00_00AA,
                change_flags: 0x8000_0002,
                form_type_index: QUEST_TYPE_INDEX,
                version: 21,
                data: vec![0xAB; len],
            };
            let mut bytes = Vec::new();
            rec.write(&mut bytes);
            let mut r = ByteReader::new(&bytes);
            assert_eq!(ChangeRecord::read(&mut r).unwrap(), rec);
            assert!(r.is_empty());
        }
    }
}
