//! # 常駐配置 (Persistent Reference) の走査
//!
//! レコードヘッダーフラグ 0x400 (Persistent) を持つ REFR / ACHR /
//! ACRE は、原典ではセルロード状態に依らず常時メモリへ常駐し、
//! スクリプトから他セル越しに有効状態を参照できる。実例:
//! Fallout3.esm の RadioEnclaveREF (REFR 0x0002248E、Persistent +
//! Initially Disabled) は、DLC 開始クエスト群のクエストスクリプトが
//! `GetDisabled` でその有効状態を見て「プレイヤーが Vault 101 を
//! 出た」ことを判定する (各 DLC クエストスクリプトのコメント
//! "if Enclave Radio ref has been enabled, it means the player is
//! out of the vault" が典拠)。有効化は CG04 (Vault 脱出クエスト) の
//! `CG04sunBlindSCRIPT` (SCPT 0x0002147D) が行う。
//!
//! 本走査はファイル全体のエントリヘッダーを辿り、常駐配置だけ
//! 本体を読み取って [`RefrRecord`] として返す。対象外レコードは
//! [`EsmReader::skip_record_data`] で読み飛ばすため軽い
//! (Step 15 の NAVM 走査、Step 19 の `scan_cell_index` と同方式)。

use std::io::{self, Read, Seek, SeekFrom};

use crate::reader::{EsmEntryHeader, EsmReader};
use crate::records::RefrRecord;
use crate::types::{REC_ACRE, REC_ACHR, REC_REFR};

/// レコードヘッダーフラグ: 常駐配置 (Persistent)。
/// 参照元: `references/openmw/components/esm4/loadrefr.hpp`
/// (レコードフラグ定義)。
pub const FLAG_PERSISTENT: u32 = 0x400;

impl<R: Read + Seek> EsmReader<R> {
    /// ファイル内の常駐配置 (REFR / ACHR / ACRE でヘッダーフラグ
    /// 0x400 を持つもの) を出現順に収集する。
    ///
    /// 返るレコードはこのファイルのローカル空間 FormID のまま
    /// であり、全体空間への変換は
    /// [`crate::master::EsmMasterContext`] のマージが担う
    /// (セル索引 `scan_cell_index` と同じ分担)。
    pub fn scan_persistent_refrs(&mut self) -> io::Result<Vec<RefrRecord>> {
        let start_pos = 24 + self.header_record.data_size as u64;
        self.seek(SeekFrom::Start(start_pos))?;
        let file_end = self.seek(SeekFrom::End(0))?;
        self.seek(SeekFrom::Start(start_pos))?;

        let mut out = Vec::new();
        while self.stream_position()? < file_end {
            let Some(header) = self.read_next_entry_header()? else {
                break;
            };
            match header {
                // グループヘッダーの次には内容が続くため、平坦な
                // ヘッダー走査で全レコードへ到達できる。
                EsmEntryHeader::Group(_) => {}
                EsmEntryHeader::Record(record) => {
                    let is_placement = record.type_id == REC_REFR
                        || record.type_id == REC_ACHR
                        || record.type_id == REC_ACRE;
                    if is_placement && record.flags & FLAG_PERSISTENT != 0 {
                        let subrecords = self.read_record_data(&record)?;
                        out.push(RefrRecord::from_record(&record, &subrecords)?);
                    } else {
                        self.skip_record_data(&record)?;
                    }
                }
            }
        }
        Ok(out)
    }
}
