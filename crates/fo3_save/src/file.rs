//! .fos ファイル全体の読み書き。
//!
//! レイアウト (書き込み FUN_006ce8a0 / 読み取り FUN_006d08a0):
//! ```text
//! [ヘッダブロック]
//! u8 ボディバージョン (= 21)
//! [プラグインリスト: セクションブロック]
//! [ディレクトリ: 110 バイト raw]
//! [グローバルデータ表 1: エントリ列]
//! [変更レコード列]
//! [グローバルデータ (タイプ 1000): エントリ列]
//! [formID 配列 1]
//! [formID 配列 2]
//! [末尾文字列表: セクションブロック]
//! ```
//! ディレクトリ (110 バイト) の u32 フィールド:
//! +0x00 formID 配列セクションの開始オフセット、+0x04 配列直後、
//! +0x08 表 1 開始、+0x0C 表 1 直後、+0x10 変更レコード直後、
//! +0x14 表 1 件数、+0x18 タイプ 1000 件数、+0x1C 変更レコード件数。
//! 残り 78 バイトはこのビルドではゼロ (そのまま保持する)。

use crate::buffer::{ByteReader, SaveBuffer};
use crate::error::{Result, SaveError};
use crate::header::{SaveHeader, BODY_VERSION};
use crate::record::ChangeRecord;

/// グローバルデータ 1 エントリ。`data` は所有サブシステムの
/// セクション・バッファ内容 (spacer フレーミング済み) をそのまま保持する。
/// ペイロードの意味解釈は所有サブシステム側の後続フェーズの仕事。
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalDataEntry {
    pub type_id: u32,
    pub data: Vec<u8>,
}

impl GlobalDataEntry {
    fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.type_id.to_le_bytes());
        out.extend_from_slice(&(self.data.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.data);
    }

    fn read(r: &mut ByteReader) -> Result<Self> {
        let type_id = r.read_u32()?;
        let data = r.read_section_raw()?.to_vec();
        Ok(Self { type_id, data })
    }
}

/// ディレクトリの予約領域 (+0x20..+0x6E)。
pub const DIRECTORY_SIZE: usize = 110;
const DIRECTORY_RESERVED: usize = DIRECTORY_SIZE - 32;

#[derive(Debug, Clone, PartialEq)]
pub struct SaveFile {
    pub header: SaveHeader,
    /// ボディバージョン (このビルドでは 21)。
    pub body_version: u8,
    /// ロードオーダーのプラグイン名列。
    pub plugins: Vec<String>,
    /// ディレクトリ予約領域 (原則ゼロ、読み取り時はそのまま保持)。
    pub directory_reserved: [u8; DIRECTORY_RESERVED],
    /// グローバルデータ表 1 (原典ではタイプ 0..=11)。
    pub global_data: Vec<GlobalDataEntry>,
    pub change_records: Vec<ChangeRecord>,
    /// グローバルデータ (タイプ 1000) 表。
    pub global_data_1000: Vec<GlobalDataEntry>,
    /// formID 配列 1。要素 0 は暗黙の 0 で、ファイルには要素 1 以降と
    /// 「要素数 - 1」だけが書かれる。
    pub form_id_array_1: Vec<u32>,
    /// formID 配列 2 (同形式)。
    pub form_id_array_2: Vec<u32>,
    /// 末尾文字列表 (意味は未解明、そのまま保持)。
    pub string_table: Vec<Vec<u8>>,
}

impl Default for SaveFile {
    fn default() -> Self {
        Self {
            header: SaveHeader::default(),
            body_version: BODY_VERSION,
            plugins: Vec::new(),
            directory_reserved: [0; DIRECTORY_RESERVED],
            global_data: Vec::new(),
            change_records: Vec::new(),
            global_data_1000: Vec::new(),
            form_id_array_1: vec![0],
            form_id_array_2: vec![0],
            string_table: Vec::new(),
        }
    }
}

fn write_form_id_array(array: &[u32], out: &mut Vec<u8>) {
    // 要素 0 は暗黙 (常に 0)。空配列は [0] として扱う。
    let entries: &[u32] = if array.len() > 1 { &array[1..] } else { &[] };
    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for id in entries {
        out.extend_from_slice(&id.to_le_bytes());
    }
}

fn read_form_id_array(r: &mut ByteReader) -> Result<Vec<u32>> {
    let count = r.read_u32()? as usize;
    let mut array = Vec::with_capacity(count + 1);
    array.push(0);
    for _ in 0..count {
        array.push(r.read_u32()?);
    }
    Ok(array)
}

impl SaveFile {
    /// ファイル全体をバイト列へ書き出す。ディレクトリは内容から再計算する。
    pub fn write(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.header.write(&mut out);
        out.push(self.body_version);

        // プラグインリスト (セクションブロック)
        let mut plugins = SaveBuffer::new();
        plugins.write_u8(self.plugins.len() as u8);
        for name in &self.plugins {
            plugins.write_string(name.as_bytes());
        }
        plugins.flush_into(&mut out);

        // ディレクトリ (後でパッチする)
        let directory_pos = out.len();
        out.resize(out.len() + DIRECTORY_SIZE, 0);

        let table1_start = out.len();
        for entry in &self.global_data {
            entry.write(&mut out);
        }
        let table1_end = out.len();

        for record in &self.change_records {
            record.write(&mut out);
        }
        let records_end = out.len();

        for entry in &self.global_data_1000 {
            entry.write(&mut out);
        }

        let arrays_start = out.len();
        write_form_id_array(&self.form_id_array_1, &mut out);
        write_form_id_array(&self.form_id_array_2, &mut out);
        let arrays_end = out.len();

        // 末尾文字列表 (セクションブロック)
        let mut table = SaveBuffer::new();
        table.write_u32(self.string_table.len() as u32);
        for value in &self.string_table {
            table.write_string(value);
        }
        table.flush_into(&mut out);

        // ディレクトリをパッチ
        let fields: [u32; 8] = [
            arrays_start as u32,
            arrays_end as u32,
            table1_start as u32,
            table1_end as u32,
            records_end as u32,
            self.global_data.len() as u32,
            self.global_data_1000.len() as u32,
            self.change_records.len() as u32,
        ];
        for (i, value) in fields.iter().enumerate() {
            let at = directory_pos + i * 4;
            out[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        out[directory_pos + 32..directory_pos + DIRECTORY_SIZE]
            .copy_from_slice(&self.directory_reserved);
        out
    }

    /// ファイル全体を読む。ディレクトリのオフセット・件数と実測を照合し、
    /// 末尾の余りも許さない (全バイトがモデル化される)。
    /// 変更レコードの参照 ID は `table` で表引きして復号する (表の内容は
    /// ロード済みプラグイン構成から作られる実行時データ)。
    pub fn read(data: &[u8], table: &crate::record::RefIdTable<'_>) -> Result<Self> {
        let mut r = ByteReader::new(data);
        let header = SaveHeader::read(&mut r)?;
        let body_version = r.read_u8()?;

        // プラグインリスト
        let mut section = r.read_section()?;
        let plugin_count = section.read_u8()? as usize;
        let mut plugins = Vec::with_capacity(plugin_count);
        for _ in 0..plugin_count {
            let raw = section.read_string()?;
            plugins.push(String::from_utf8_lossy(&raw).into_owned());
        }
        section.finish()?;

        // ディレクトリ
        let raw_dir = r.read_bytes(DIRECTORY_SIZE)?;
        let field = |i: usize| -> u32 {
            u32::from_le_bytes([
                raw_dir[i * 4],
                raw_dir[i * 4 + 1],
                raw_dir[i * 4 + 2],
                raw_dir[i * 4 + 3],
            ])
        };
        let (arrays_start, arrays_end) = (field(0), field(1));
        let (table1_start, table1_end) = (field(2), field(3));
        let records_end = field(4);
        let (count1, count1000, record_count) = (field(5), field(6), field(7));
        let mut directory_reserved = [0u8; DIRECTORY_RESERVED];
        directory_reserved.copy_from_slice(&raw_dir[32..DIRECTORY_SIZE]);

        let check = |name: &'static str, stored: u32, computed: usize| -> Result<()> {
            if stored as usize != computed {
                return Err(SaveError::DirectoryMismatch {
                    field: name,
                    stored,
                    computed: computed as u32,
                });
            }
            Ok(())
        };

        check("table1_start", table1_start, r.pos())?;
        let mut global_data = Vec::with_capacity(count1 as usize);
        for _ in 0..count1 {
            global_data.push(GlobalDataEntry::read(&mut r)?);
        }
        check("table1_end", table1_end, r.pos())?;

        let mut change_records = Vec::with_capacity(record_count as usize);
        for _ in 0..record_count {
            change_records.push(ChangeRecord::read(&mut r, table)?);
        }
        check("records_end", records_end, r.pos())?;

        let mut global_data_1000 = Vec::with_capacity(count1000 as usize);
        for _ in 0..count1000 {
            global_data_1000.push(GlobalDataEntry::read(&mut r)?);
        }

        check("arrays_start", arrays_start, r.pos())?;
        let form_id_array_1 = read_form_id_array(&mut r)?;
        let form_id_array_2 = read_form_id_array(&mut r)?;
        check("arrays_end", arrays_end, r.pos())?;

        // 末尾文字列表
        let mut section = r.read_section()?;
        let string_count = section.read_u32()? as usize;
        let mut string_table = Vec::with_capacity(string_count);
        for _ in 0..string_count {
            string_table.push(section.read_string()?);
        }
        section.finish()?;

        if !r.is_empty() {
            return Err(SaveError::TrailingBytes(r.remaining()));
        }

        Ok(Self {
            header,
            body_version,
            plugins,
            directory_reserved,
            global_data,
            change_records,
            global_data_1000,
            form_id_array_1,
            form_id_array_2,
            string_table,
        })
    }
}
