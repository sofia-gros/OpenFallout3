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
