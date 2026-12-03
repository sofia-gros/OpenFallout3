//! # マージ済みレコード索引 (ロードオーダー全体の最終レコードグラフ)
//!
//! ロードオーダー上の全プラグインをヘッダーだけの軽量走査で読み、
//! 全体空間 FormID ごとに「最終的に勝つレコード」がどのプラグインの
//! どのシグネチャかを確定させる。後から読み込まれたファイルの
//! レコードが先行ファイルの同 FormID を上書きする (override) という
//! 本体の意味論そのものであり、削除フラグ (flags bit5) を持つ
//! レコードは「削除済み」として勝者になることも記録する。
//!
//! 検証 (V1) の土台: 全 932,174 レコードがこの索引に到達可能で
//! あること、上書き件数が実データと一致することを数える。
//!
//! 参照元: 本体バイナリのプラグイン読み込み挙動 (Ghidra project
//! `fallout3`)、xEdit の conflict / override 表示との相互確認。

use std::collections::HashMap;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use crate::header::RecordHeader;
use crate::load_order::LoadOrder;
use crate::reader::EsmReader;
use crate::types::{FormId, FourCC};

/// レコード削除フラグ (RecordHeader.flags bit5)。
const FLAG_DELETED: u32 = 0x0000_0020;

/// 全体空間 FormID に対する勝者レコードの所在。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WinningRecord {
    /// ロードオーダー上のプラグイン位置。
    pub plugin: usize,
    /// レコードシグネチャ。
    pub signature: FourCC,
    /// 削除フラグ付きで勝ったか (本体では未配置として扱われる)。
    pub deleted: bool,
}

/// ロードオーダー全体をマージしたレコード索引。
#[derive(Clone, Debug, Default)]
pub struct MergedRecordIndex {
    /// 全体空間 FormID → 勝者。
    pub records: HashMap<FormId, WinningRecord>,
    /// 走査したレコード総数 (TES4 ヘッダーを除く延べ件数)。
    pub total_records: usize,
    /// 既存キーを後続プラグインが置き換えた回数。
    pub override_count: usize,
    /// プラグインごとのレコード件数 (TES4 を除く)。
    pub per_plugin_records: Vec<usize>,
}

impl MergedRecordIndex {
    /// ロードオーダーに並んだ全プラグインを走査して索引を構築する。
    pub fn build(order: &LoadOrder) -> io::Result<Self> {
        let mut index = Self {
            per_plugin_records: vec![0; order.len()],
            ..Default::default()
        };
        for (plugin_idx, plugin) in order.plugins().iter().enumerate() {
            let count = index.walk_plugin(order, plugin_idx, &plugin.path)?;
            index.per_plugin_records[plugin_idx] = count;
        }
        Ok(index)
    }

    /// 全体空間 FormID の勝者を引く。
    pub fn get(&self, id: FormId) -> Option<&WinningRecord> {
        self.records.get(&id)
    }

    /// 上書き解決後の相異なるレコード数。
    pub fn unique_records(&self) -> usize {
        self.records.len()
    }

    /// 1 プラグインをヘッダーのみで走査し、索引へ取り込む。
    ///
    /// グループはバイト列上の入れ物として扱い (中身へ線形に進む)、
    /// レコードはヘッダーを読んで本体をスキップする。圧縮レコードも
    /// `data_size` がディスク上のサイズであるため一様にスキップできる。
    fn walk_plugin(
        &mut self,
        order: &LoadOrder,
        plugin_idx: usize,
        path: &Path,
    ) -> io::Result<usize> {
        let mut esm = EsmReader::open(path)?;
        let start = 24 + esm.header_record.data_size as u64;
        esm.seek(SeekFrom::Start(start))?;

        let inner = &mut esm.reader;
        let mut count = 0usize;
        loop {
            let mut sig = [0u8; 4];
            match inner.read_exact(&mut sig) {
                Ok(()) => {}
                Err(ref e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(e),
            }
            if sig == *b"GRUP" {
                // グループヘッダーの残り 20 バイトを読み飛ばし、中身へ進む。
                inner.seek(SeekFrom::Current(20))?;
                continue;
            }
            // レコードヘッダー先頭に戻して 24 バイト全体を読む。
            inner.seek(SeekFrom::Current(-4))?;
            let header = RecordHeader::read(inner)?;
            let data_size = header.data_size as u64;
            inner.seek(SeekFrom::Current(data_size as i64))?;

            if header.type_id.as_str() == "TES4" {
                continue;
            }
            count += 1;
            self.total_records += 1;
            let global = match order.globalize(plugin_idx, header.form_id) {
                Some(g) => g,
                None => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!(
                            "プラグイン {} のレコード {} が範囲外のモジュールインデックスを持ちます",
                            plugin_idx, header.form_id
                        ),
                    ));
                }
            };
            let winner = WinningRecord {
                plugin: plugin_idx,
                signature: header.type_id,
                deleted: header.flags & FLAG_DELETED != 0,
            };
            if self.records.insert(global, winner).is_some() {
                self.override_count += 1;
            }
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::load_order::PluginInfo;
    use std::path::PathBuf;

    /// サブレコード 1 個分 (sig + u16 size + data) を組み立てる。
    fn subrecord(sig: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(sig);
        v.extend_from_slice(&(data.len() as u16).to_le_bytes());
        v.extend_from_slice(data);
        v
    }

    /// TES4 ヘッダーだけを持つ最小プラグインのバイト列を組み立てる。
    fn tes4(masters: &[&str], is_esm: bool) -> Vec<u8> {
        let mut body = Vec::new();
        let mut hedr = Vec::new();
        hedr.extend_from_slice(&0.94f32.to_le_bytes());
        hedr.extend_from_slice(&0i32.to_le_bytes());
        hedr.extend_from_slice(&0x800u32.to_le_bytes());
        body.extend_from_slice(&subrecord(b"HEDR", &hedr));
        for m in masters {
            let mut name = m.as_bytes().to_vec();
            name.push(0);
            body.extend_from_slice(&subrecord(b"MAST", &name));
        }
        let mut v = Vec::new();
        v.extend_from_slice(b"TES4");
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend_from_slice(&(if is_esm { 1u32 } else { 0u32 }).to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&15u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&body);
        v
    }

    /// レコード 1 件分 (24 バイトヘッダー + EDID のみ) を組み立てる。
    fn record(sig: &[u8; 4], form_id: u32, flags: u32, edid: &str) -> Vec<u8> {
        let mut name = edid.as_bytes().to_vec();
        name.push(0);
        let body = subrecord(b"EDID", &name);
        let mut v = Vec::new();
        v.extend_from_slice(sig);
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend_from_slice(&flags.to_le_bytes());
        v.extend_from_slice(&form_id.to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes());
        v.extend_from_slice(&15u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&body);
        v
    }

    /// トップグループ 1 個分でレコード列を包む。
    fn top_group(sig: &[u8; 4], records: &[Vec<u8>]) -> Vec<u8> {
        let body: usize = records.iter().map(|r| r.len()).sum();
        let mut v = Vec::new();
        v.extend_from_slice(b"GRUP");
        v.extend_from_slice(&((24 + body) as u32).to_le_bytes());
        v.extend_from_slice(sig);
        v.extend_from_slice(&0i32.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        for r in records {
            v.extend_from_slice(r);
        }
        v
    }

    fn write_temp(name: &str, bytes: &[u8]) -> PathBuf {
        let dir = std::env::temp_dir().join("fo3_merged_index_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn info(name: &str, path: &Path, masters: &[&str]) -> PluginInfo {
        PluginInfo {
            file_name: name.to_string(),
            path: path.to_path_buf(),
            masters: masters.iter().map(|s| s.to_string()).collect(),
            is_master: true,
        }
    }

    #[test]
    fn test_override_winner_and_counts() {
        // ベース: GMST 0x123 と 0x456。DLC: 自分の 0x01000001 と
        // ベース 0x123 の上書き (削除フラグ付き)。
        let mut base = tes4(&[], true);
        base.extend_from_slice(&top_group(
            b"GMST",
            &[
                record(b"GMST", 0x0000_0123, 0, "BaseA"),
                record(b"GMST", 0x0000_0456, 0, "BaseB"),
            ],
        ));
        let base_path = write_temp("Base.esm", &base);

        let mut dlc = tes4(&["Base.esm"], true);
        dlc.extend_from_slice(&top_group(
            b"GMST",
            &[
                record(b"GMST", 0x0100_0001, 0, "DlcOwn"),
                record(b"GMST", 0x0000_0123, FLAG_DELETED, "BaseA"),
            ],
        ));
        let dlc_path = write_temp("Dlc.esm", &dlc);

        let order = LoadOrder::new(vec![
            info("Base.esm", &base_path, &[]),
            info("Dlc.esm", &dlc_path, &["Base.esm"]),
        ])
        .unwrap();
        let index = MergedRecordIndex::build(&order).unwrap();

        assert_eq!(index.total_records, 4);
        assert_eq!(index.per_plugin_records, vec![2, 2]);
        assert_eq!(index.unique_records(), 3);
        assert_eq!(index.override_count, 1);

        // 上書きされた 0x123 は DLC 側が勝ち、削除済みとして記録される。
        let winner = index.get(FormId(0x0000_0123)).unwrap();
        assert_eq!(winner.plugin, 1);
        assert!(winner.deleted);
        // DLC 自身のレコードは全体空間でも 0x01000001。
        let own = index.get(FormId(0x0100_0001)).unwrap();
        assert_eq!(own.plugin, 1);
        assert!(!own.deleted);
        // 触られていないベースレコードはベースが勝者。
        assert_eq!(index.get(FormId(0x0000_0456)).unwrap().plugin, 0);
    }
}
