//! # セル／ワールドスペース階層のヘッダー走査 (Step 19 第 1 スライス)
//!
//! [`EsmReader::scan_cell_index`] の実装。CELL / WRLD トップグループの
//! 階層だけを辿り、セルとワールドスペースの最小情報を出現順に集める。
//! 索引型の定義と全体空間へのマージは [`crate::cell_index`] が担う。
//!
//! 参照元: `knowledge/worldspace_cells.md` (グループ階層仕様)、
//! `references/openmw/components/esm4/loadcell.hpp` / `loadwrld.hpp`

use std::io::{self, Read, Seek, SeekFrom};

use crate::cell_index::{RawCellScan, ScannedCell, ScannedWorld};
use crate::header::GroupHeader;
use crate::reader::{EsmEntryHeader, EsmReader};
use crate::types::{FormId, REC_CELL, REC_WRLD, SUB_DATA, SUB_EDID, SUB_XCLC};

/// 子グループ (セル子要素 / ワールド常駐子要素) の種別。
/// この内側に CELL / WRLD レコードは現れないため走査では読み飛ばす。
fn is_child_group(group_type: i32) -> bool {
    matches!(group_type, 6 | 8 | 9 | 10)
}

impl<R: Read + Seek> EsmReader<R> {
    /// CELL / WRLD 階層だけを走査し、セルとワールドスペースの
    /// 最小情報 (FormID / EDID / 室内フラグ / グリッド / 所属
    /// ワールドスペース) を出現順に収集する。
    ///
    /// 他のトップグループはヘッダー単位で読み飛ばし、CELL / WRLD の
    /// 子グループ (REFR / LAND 等) もサイズで読み飛ばすため、
    /// 全レコード展開より桁違いに軽い (Step 15 の NAVM 走査と同方式)。
    pub fn scan_cell_index(&mut self) -> io::Result<RawCellScan> {
        let start_pos = 24 + self.header_record.data_size as u64;
        self.seek(SeekFrom::Start(start_pos))?;
        let file_end = self.seek(SeekFrom::End(0))?;
        self.seek(SeekFrom::Start(start_pos))?;

        let mut scan = RawCellScan::default();
        while self.stream_position()? < file_end {
            let Some(header) = self.read_next_entry_header()? else {
                break;
            };
            match header {
                EsmEntryHeader::Group(group) => {
                    let end = self.stream_position()?
                        + (group.group_size as u64 - GroupHeader::SIZE as u64);
                    let rtype = group.target_record_type();
                    if rtype == Some(REC_CELL) || rtype == Some(REC_WRLD) {
                        self.scan_cell_range(end, None, &mut scan)?;
                    } else {
                        self.seek(SeekFrom::Start(end))?;
                    }
                }
                EsmEntryHeader::Record(record) => {
                    self.skip_record_data(&record)?;
                }
            }
        }
        Ok(scan)
    }

    /// CELL / WRLD グループ内の範囲を再帰走査する。
    /// `world` は現在開いているワールドスペース (WRLD レコードを
    /// 読むたびに更新され、後続の子グループへ継承される)。
    fn scan_cell_range(
        &mut self,
        end: u64,
        mut world: Option<FormId>,
        scan: &mut RawCellScan,
    ) -> io::Result<()> {
        while self.stream_position()? < end {
            let Some(header) = self.read_next_entry_header()? else {
                break;
            };
            match header {
                EsmEntryHeader::Group(group) => {
                    let inner_end = self.stream_position()?
                        + (group.group_size as u64 - GroupHeader::SIZE as u64);
                    if is_child_group(group.group_type) {
                        self.seek(SeekFrom::Start(inner_end))?;
                    } else {
                        self.scan_cell_range(inner_end, world, scan)?;
                    }
                }
                EsmEntryHeader::Record(record) => {
                    if record.type_id == REC_CELL {
                        let subrecords = self.read_record_data(&record)?;
                        let mut edid = String::new();
                        let mut flags: u16 = 0;
                        let mut grid = None;
                        for sub in &subrecords {
                            match sub.type_id {
                                SUB_EDID => edid = sub.as_string(),
                                SUB_DATA => {
                                    if sub.data.len() >= 2 {
                                        flags =
                                            u16::from_le_bytes([sub.data[0], sub.data[1]]);
                                    } else if sub.data.len() == 1 {
                                        flags = sub.data[0] as u16;
                                    }
                                }
                                SUB_XCLC => {
                                    if sub.data.len() >= 8 {
                                        let x = i32::from_le_bytes(
                                            sub.data[0..4].try_into().unwrap(),
                                        );
                                        let y = i32::from_le_bytes(
                                            sub.data[4..8].try_into().unwrap(),
                                        );
                                        grid = Some((x, y));
                                    }
                                }
                                _ => {}
                            }
                        }
                        let interior = flags & 0x0001 != 0;
                        scan.cells.push(ScannedCell {
                            form_id: record.form_id,
                            edid,
                            interior,
                            worldspace: if interior { None } else { world },
                            grid: if interior { None } else { grid },
                        });
                    } else if record.type_id == REC_WRLD {
                        let subrecords = self.read_record_data(&record)?;
                        let mut edid = String::new();
                        for sub in &subrecords {
                            if sub.type_id == SUB_EDID {
                                edid = sub.as_string();
                            }
                        }
                        scan.worldspaces.push(ScannedWorld {
                            form_id: record.form_id,
                            edid,
                        });
                        world = Some(record.form_id);
                    } else {
                        self.skip_record_data(&record)?;
                    }
                }
            }
        }
        Ok(())
    }
}
