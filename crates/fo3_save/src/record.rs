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

/// 参照 ID 表引きの seam。キーはセーブ格納値 (セーブ名前空間の ID)、
/// 値は実 formID。表の内容はロード済みプラグイン構成から作られる
/// 実行時データなので、表引きそのものはこの seam 越しに差し込む。
/// ヒット時は `Some(実 formID)`、ミス時は `None` を返すこと。
pub type RefIdTable<'a> = dyn Fn(u32) -> Option<u32> + 'a;

/// 格納値 → 実 formID の表引き (原典の表引き関数)。
/// 値が 0xFF000000 以上なら表を引かず値をそのまま返す。
/// それ以外は表を引き、ヒット時は写像値、ミス時は 0 を返す。
pub fn resolve_ref_id(value: u32, table: &RefIdTable<'_>) -> u32 {
    if value >= 0xFF00_0000 {
        return value;
    }
    table(value).unwrap_or(0)
}

/// 24 ビット格納値 → formID (原典の復号関数)。最上位ビットが立っていれば
/// 生成フォームとして 0xFF000000 を復元し、表は引かない。それ以外は
/// [`resolve_ref_id`] で表引きする (この値域では事前検査は常時偽のため
/// 常に表引きになる)。
pub fn decode_ref_id(bytes: [u8; 3], table: &RefIdTable<'_>) -> u32 {
    let v = ((bytes[0] as u32) << 16) | ((bytes[1] as u32) << 8) | bytes[2] as u32;
    if v & 0x0080_0000 != 0 {
        (v & 0x007F_FFFF) | 0xFF00_0000
    } else {
        resolve_ref_id(v, table)
    }
}

/// 実 formID → セーブ名前空間の格納値 (原典の保存側 `FUN_006cdf40`
/// 相当)。原典の保存は、参照するフォームをファイル自身の formID
/// 配列 1 へ登録し、その戻りの下位 24 ビットを格納値として書く
/// (`FUN_006d6d10`、STEP6B-REPORT の確定事項)。復号は
/// [`decode_ref_id`] と配列引きが担う。
/// - 0 は配列の要素 0 (暗黙の 0) に対応するため、格納値も 0 で
///   登録はしない。
/// - 生成フォーム (0xFF......) は配列へ登録せず、格納時の
///   マーカー符号化 (0x800000 ビット) を返す。復号側は表を引かず
///   そのマーカーから復元するため、配列を経由しない。
/// - 登録済みの ID は同じ index を再利用する。
pub fn register_ref_id(array: &mut Vec<u32>, id: u32) -> u32 {
    if id == 0 {
        return 0;
    }
    if id >= 0xFF00_0000 {
        return (id & 0x007F_FFFF) | 0x0080_0000;
    }
    if let Some(index) = array.iter().position(|&v| v == id) {
        return index as u32;
    }
    array.push(id);
    (array.len() - 1) as u32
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

    pub fn read(r: &mut ByteReader, table: &RefIdTable<'_>) -> Result<Self> {
        let raw = r.read_bytes(3)?;
        let ref_id = decode_ref_id([raw[0], raw[1], raw[2]], table);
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
        // 通常フォーム: 格納値は表引きで実 formID へ写る。表の内容は
        // 実行時データなので、ここではテスト用の表を差し込む。
        let table = |v: u32| (v == 0x0002_0304).then_some(0x0102_0304);
        assert_eq!(encode_ref_id(0x0102_0304), [0x02, 0x03, 0x04]);
        assert_eq!(decode_ref_id([0x02, 0x03, 0x04], &table), 0x0102_0304);
        // 生成フォーム: 0xFF...... は 0x800000 マーカー付きで格納され、
        // 復号では表を引かずに復元される。
        assert_eq!(encode_ref_id(0xFF01_2345), [0x81, 0x23, 0x45]);
        assert_eq!(decode_ref_id([0x81, 0x23, 0x45], &table), 0xFF01_2345);
    }

    #[test]
    fn ref_id_decode_table_miss_is_zero() {
        // 表引きミスは 0 を返す (恒等写像ではない)。
        let empty = |_| None;
        assert_eq!(decode_ref_id([0x02, 0x03, 0x04], &empty), 0);
        assert_eq!(decode_ref_id([0x00, 0x00, 0x01], &empty), 0);
        // マーカー値は表引きミスでも影響を受けない。
        assert_eq!(decode_ref_id([0x81, 0x23, 0x45], &empty), 0xFF01_2345);
    }

    #[test]
    fn ref_id_resolve_passthrough_at_or_above_ff() {
        // 0xFF000000 以上は表を引かずそのまま返す。表が呼ばれたら失敗する
        // seam で、事前検査が先に効くことを固定する。
        let forbidden = |_| -> Option<u32> { panic!("table must not be consulted") };
        assert_eq!(resolve_ref_id(0xFF00_0000, &forbidden), 0xFF00_0000);
        assert_eq!(resolve_ref_id(0xFF01_2345, &forbidden), 0xFF01_2345);
        // 境界未満は表引き: ヒットは写像値、ミスは 0。
        let table = |v: u32| (v == 0x0002_0304).then_some(0x0102_0304);
        assert_eq!(resolve_ref_id(0x0002_0304, &table), 0x0102_0304);
        assert_eq!(resolve_ref_id(0x0002_0305, &table), 0);
    }

    #[test]
    fn ref_id_registration() {
        let mut array = vec![0];
        // 0 は暗黙の要素 0 で、登録されず格納値も 0。
        assert_eq!(register_ref_id(&mut array, 0), 0);
        assert_eq!(array, vec![0]);
        // 実 ID は配列へ登録され、格納値はその index。DLC 出自の
        // ID もプラグイン byte ごと配列側に保持される。
        assert_eq!(register_ref_id(&mut array, 0x0500_85FC), 1);
        assert_eq!(register_ref_id(&mut array, 0x0000_003C), 2);
        // 再登録は同じ index を再利用する。
        assert_eq!(register_ref_id(&mut array, 0x0500_85FC), 1);
        assert_eq!(array, vec![0, 0x0500_85FC, 0x0000_003C]);
        // 生成フォームは登録されずマーカー符号化が返る (復号側は
        // 表を引かずに復元する)。
        assert_eq!(register_ref_id(&mut array, 0xFF01_2345), 0x0081_2345);
        assert_eq!(array.len(), 3);
        // 登録した格納値は復号側の規則で元の ID へ戻る。
        let resolve = |stored: u32| -> u32 {
            if stored & 0x0080_0000 != 0 {
                (stored & 0x007F_FFFF) | 0xFF00_0000
            } else {
                array[stored as usize]
            }
        };
        assert_eq!(resolve(1), 0x0500_85FC);
        assert_eq!(resolve(0x0081_2345), 0xFF01_2345);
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
            // このテストのレコードは全てマーカー値 (生成フォーム) で、
            // 復号は表を引かないため空表でよい。
            assert_eq!(ChangeRecord::read(&mut r, &|_| None).unwrap(), rec);
            assert!(r.is_empty());
        }
    }
}
