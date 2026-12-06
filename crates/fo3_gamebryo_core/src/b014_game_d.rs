//! B014 下書き: レコード書き出しの COM ラッパ（2 形式）。
//!
//! 初期化→生成→書き出し→解放→終了の順序を写す。

use crate::b014_game_b::{write_record_set, RecordSet, RecordWriter, FILE_NOT_FOUND_CODE};

/// レコード書き出しラッパの COM 接続シーム。
pub trait ComSeam<W: RecordWriter> {
    /// 初期化。
    fn initialize(&mut self);
    /// インスタンス生成（成功ならライタを得る）。戻り値は結果コード。
    fn create_instance(&mut self) -> (i32, Option<W>);
    /// 解放。
    fn release(&mut self, writer: W);
    /// 未使用ライブラリの解放。
    fn free_unused_libraries(&mut self);
    /// 終了処理。
    fn uninitialize(&mut self);
}

/// ラッパその 1: 対象が無ければ 1 を返す。生成できれば
/// レコードを全件含めて書き出し、常に 0 を返す。
pub fn com_write_records_full<W: RecordWriter>(
    seam: &mut dyn ComSeam<W>,
    source: Option<&RecordSet>,
) -> i32 {
    if source.is_none() {
        return 1;
    }
    seam.initialize();
    let (_hr, writer) = seam.create_instance();
    if let Some(mut writer) = writer {
        write_record_set(source, &mut writer, true);
        seam.release(writer);
    }
    seam.free_unused_libraries();
    seam.uninitialize();
    0
}

/// ラッパその 2: 対象が無ければ 1 を返す。生成できれば
/// ヘッダのみ書き出し、結果コードの FILE_NOT_FOUND は 0 へ変換する。
pub fn com_write_records_header_only<W: RecordWriter>(
    seam: &mut dyn ComSeam<W>,
    source: Option<&RecordSet>,
) -> i32 {
    if source.is_none() {
        return 1;
    }
    seam.initialize();
    let (mut hr, writer) = seam.create_instance();
    if hr >= 0 {
        if let Some(mut writer) = writer {
            hr = write_record_set(source, &mut writer, false);
            seam.release(writer);
        }
    }
    seam.free_unused_libraries();
    seam.uninitialize();
    if hr == FILE_NOT_FOUND_CODE {
        0
    } else {
        hr
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b014_game_b::RecordEntry;

    #[test]
    fn com_wrapper_header_only() {
        struct Writer;
        impl RecordWriter for Writer {
            fn write_header(&mut self, _r: usize) -> i32 { FILE_NOT_FOUND_CODE }
            fn begin_set(&mut self, _r: usize, _c: i32, _v: i32) -> i32 { 0 }
            fn write_record(&mut self, _r: usize, _rec: &RecordEntry) -> i32 { 0 }
            fn write_link(&mut self, _r: usize, _k: i32, _f: usize, _s: usize) -> i32 { 0 }
        }
        struct Seam;
        impl ComSeam<Writer> for Seam {
            fn initialize(&mut self) {}
            fn create_instance(&mut self) -> (i32, Option<Writer>) { (0, Some(Writer)) }
            fn release(&mut self, _w: Writer) {}
            fn free_unused_libraries(&mut self) {}
            fn uninitialize(&mut self) {}
        }
        let set = RecordSet { root: 1, category: 0, version: 0, records: vec![] };
        assert_eq!(com_write_records_header_only(&mut Seam, Some(&set)), 0);
        assert_eq!(com_write_records_header_only(&mut Seam, None), 1);
        assert_eq!(com_write_records_full(&mut Seam, Some(&set)), 0);
    }
}
