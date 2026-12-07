//! # LGTM (ライティングテンプレート) レコードパーサー (Phase 10b)
//!
//! 実データ全数ダンプ (6 ESM, LGTM 24 件) で `DATA` は全件 40 バイト、
//! CELL の `XCLL` と同一レイアウトであることを確認した
//! (ambient / directional / fog の RGBA + fog near/far + 指向性光回転
//! XY/Z + directional fade + fog clip distance + fog power)。
//! そのため値は既存の [`CellLighting`] をそのまま再利用する。
//! テンプレートの適用 (LNAM 継承マスクによる合成) は
//! `CellRecord::effective_lighting` を参照。

use crate::header::RecordHeader;
use crate::records::cell::CellLighting;
use crate::subrecord::Subrecord;
use crate::types::{FormId, SUB_DATA, SUB_EDID};
use std::io::{self, Cursor};

/// ライティングテンプレート レコード (`LGTM`)。
#[derive(Clone, Debug, PartialEq)]
pub struct LgtmRecord {
    /// 一意の FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// 照明パラメータ (`DATA`、XCLL と同一レイアウト)
    pub lighting: CellLighting,
}

impl LgtmRecord {
    /// サブレコード列から LgtmRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut lighting = None;
        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_DATA => {
                    if sub.data.len() < 40 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "LGTM DATA too small",
                        ));
                    }
                    let mut cursor = Cursor::new(&sub.data);
                    lighting = Some(CellLighting::read(&mut cursor)?);
                }
                _ => {}
            }
        }
        let lighting = lighting.ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "LGTM record without DATA")
        })?;
        Ok(Self {
            form_id: header.form_id,
            edid,
            lighting,
        })
    }
}

// ---------- 正典ロードボディ (LGTM) ----------

use crate::records::load_body::{tag, LoadFile};

/// ライティングテンプレートのロードボディが書き込む先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LgtmLoadState {
    /// エディタ ID (EDID)
    pub edid: String,
    /// DATA ブロック (0x2c バイト読み)
    pub data_block: Vec<u8>,
    /// ロード後のエンディアン変換が行われたか
    pub data_swapped: bool,
}

impl LgtmLoadState {
    /// 正典ロードボディ: 型チェック (0x65) → 共通ロード →
    /// チャンクループ → 変換要否があればデータ変換。
    /// フラグ設定呼出は正典ボディに存在しない。
    pub fn load_body(&mut self, file: &mut LoadFile) -> bool {
        if file.check_form_type() != 0x65 {
            return false;
        }
        file.common_load();
        loop {
            let chunk = file.next_chunk();
            if chunk == 0 {
                break;
            }
            match chunk {
                c if c == tag(b"EDID") => {
                    let text = file.read_text(0x200);
                    file.call("set_editor_id");
                    self.edid = text;
                }
                c if c == tag(b"OBND") => file.call("bounds"),
                c if c == tag(b"DATA") => {
                    self.data_block = file.read_block(0x2c);
                }
                _ => {}
            }
            if !file.advance() {
                break;
            }
        }
        if file.endian {
            file.call("data_swap");
            self.data_swapped = true;
        }
        true
    }
}

#[cfg(test)]
mod load_body_tests {
    use super::*;

    #[test]
    fn lgtm_load_body_trace() {
        let mut st = LgtmLoadState::default();
        let mut f = LoadFile::new(0x64, vec![tag(b"DATA")]);
        assert!(!st.load_body(&mut f));
        let mut st = LgtmLoadState::default();
        let mut f = LoadFile::new(0x65, vec![tag(b"DATA"), 0]);
        f.endian = true;
        assert!(st.load_body(&mut f));
        assert_eq!(st.data_block.len(), 0x2c);
        assert!(st.data_swapped);
        assert_eq!(f.log[..2], ["type_check", "common_load"]);
        assert!(!f.log.iter().any(|e| e.starts_with("set_load_flag")));
    }
}
