//! 全レコード EDID 走査: プラグイン内の全ベースレコードについて
//! EditorID (EDID) から FormID への索引を構築する。
//!
//! 根拠: 原典 Fallout3.exe は SCTX ソースではなく SCDA バイトコードを
//! 実行し、フォーム引数はコンパイル時に SCRO/SCRV 参照リストへ
//! FormID として焼き込まれる (crates/fo3_script/src/scda.rs 冒頭の
//! コーパス検証済み文法を参照)。コンパイラの名前解決は全レコード種を
//! 対象とするため、本ポートのテキスト経路が実行時に EDID を引く場合も
//! 同じ被覆が必要になる。クエスト (QUST) とパッケージ (PACK) だけを
//! 登録していた旧方式では、ARMO 等を参照する実スクリプト
//! (例: CG02 ステージ 100 の `player.additem vaultsuit101`) が
//! 解決失敗でブロックごと中断した。
//!
//! 走査方式は cell_scan.rs のヘッダー駆動方式と同型: グループは
//! ヘッダー単位で降り、セル子グループ (REFR 等の配置物) は対象外
//! としてサイズで読み飛ばす。LAND / NAVM は EDID を持たず巨大なため
//! 本体を読み飛ばす。それ以外のレコードは本体を読み、最初の EDID
//! サブレコードを索引へ登録する (同一 EDID は後勝ち)。

use std::collections::HashMap;
use std::io::{self, Read, Seek, SeekFrom};

use crate::header::GroupHeader;
use crate::reader::{EsmEntryHeader, EsmReader};
use crate::types::{FormId, REC_LAND, REC_NAVM, SUB_EDID};

impl<R: Read + Seek> EsmReader<R> {
    /// ファイル全体を走査し、EDID を持つ全ベースレコードの
    /// EditorID → FormID 索引を返す。
    pub fn read_all_edid_map(&mut self) -> io::Result<HashMap<String, FormId>> {
        let start_pos = 24 + self.header_record.data_size as u64;
        self.seek(SeekFrom::Start(start_pos))?;
        let file_end = self.seek(SeekFrom::End(0))?;
        self.seek(SeekFrom::Start(start_pos))?;

        let mut map = HashMap::new();
        self.scan_edid_range(file_end, &mut map)?;
        Ok(map)
    }

    /// `end` までの範囲を再帰走査する。セル子グループ
    /// (group_type 6 | 8 | 9 | 10、cell_scan.rs の is_child_group と
    /// 同じ分類) は配置物 (REFR 等) の集まりであり、ベースレコードの
    /// 名前解決対象ではないため読み飛ばす。
    fn scan_edid_range(
        &mut self,
        end: u64,
        map: &mut HashMap<String, FormId>,
    ) -> io::Result<()> {
        while self.stream_position()? < end {
            let Some(header) = self.read_next_entry_header()? else {
                break;
            };
            match header {
                EsmEntryHeader::Group(group) => {
                    let group_end = self.stream_position()?
                        + (group.group_size as u64 - GroupHeader::SIZE as u64);
                    if matches!(group.group_type, 6 | 8 | 9 | 10) {
                        self.seek(SeekFrom::Start(group_end))?;
                    } else {
                        self.scan_edid_range(group_end, map)?;
                    }
                }
                EsmEntryHeader::Record(record) => {
                    if record.type_id == REC_LAND || record.type_id == REC_NAVM {
                        self.skip_record_data(&record)?;
                        continue;
                    }
                    let subrecords = self.read_record_data(&record)?;
                    for sub in &subrecords {
                        if sub.type_id == SUB_EDID {
                            let edid = sub
                                .as_string()
                                .trim_end_matches('\0')
                                .trim()
                                .to_string();
                            if !edid.is_empty() {
                                map.insert(edid, record.form_id);
                            }
                            break;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
