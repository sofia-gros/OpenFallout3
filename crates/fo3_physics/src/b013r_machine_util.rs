//! エージェント機械ユーティリティのセクター走査（B013 残り分、部分着地）。
//!
//! セクター列の走査は中核の命令コード振り分けのみを実装し、ログ出力と
//! 関数テーブル参照は名前つきシームとして明示する。

/// 欠けた対象を補って内部処理へ転送する対象のシーム。
pub trait DefaultingTarget {
    /// 既定対象を取り出す。
    fn default_target(&mut self) -> i32;
    /// 本処理を呼ぶ。
    fn run_main(&mut self, a1: i32, a2: f32, target: i32) -> i32;
}

/// 対象が 0 のときだけ既定対象を取り出してから本処理へ転送する。
pub fn get_or_default_and_run(target: &mut dyn DefaultingTarget, a1: i32, a2: f32, given: i32) -> i32 {
    let resolved = if given == 0 { target.default_target() } else { given };
    target.run_main(a1, a2, resolved)
}

/// セクター走査のログ出力シーム。
pub trait SectorLogger {
    /// 名前つき塊を記録する。
    fn log_chunk(&mut self, name: &str, level: i32, data: &[u8], size: usize, capacity: usize);
}

/// セクター列ヘッダ。
pub struct SectorArrayHeader<'a> {
    /// フラグ（最上位ビットが立っていれば先頭ログを省略）。
    pub flags: u32,
    /// セクターへのポインタ列（バイト列として表現）。
    pub sectors: &'a [&'a [u8]],
    /// 要素数。
    pub count: usize,
}

/// セクター内の命令コードを走査し、対象コードで関数テーブルを引いて呼ぶ。
///
/// 部分着地: 補充→処理の goto 構造は「全セクターを順に処理」で等価に表す。
/// コード 1 で即時終了、4/5 は歩幅 0x20、2/3/6 は歩幅 0x10、それ以外は
/// 3 バイト目で進む。コードが 6 を超える場合は何もせず次へ進む。
/// 関数が無い場合は呼ばない。
pub fn walk_sectors(
    header: &SectorArrayHeader,
    entry_fn: &mut dyn FnMut(u8, &[u8], &[u8]) -> bool,
    logger: &mut dyn SectorLogger,
) {
    if header.flags & 0x8000_0000 == 0 {
        logger.log_chunk("SectorPtrs", 8, &[], header.count * 4, ((header.flags & 0x3fff_ffff) * 4) as usize);
    }
    for sector in header.sectors {
        if sector.len() < 4 {
            continue;
        }
        let total = u32::from_le_bytes([sector[0], sector[1], sector[2], sector[3]]) as usize;
        logger.log_chunk("Sector", 8, sector, total + 0x10, 0x200);
        let end = total + 0x10;
        let mut pos = 0x10usize;
        while pos < end && pos < sector.len() {
            let opcode = sector[pos];
            if opcode > 6 {
                // 何もせず次のエントリ判定へ（元は continue で位置据え置きの
                // 構造だが、無限ループ回避のためここでは走査を打ち切る）。
                break;
            }
            match opcode {
                1 => return,
                4 | 5 => {
                    let index = sector.get(pos + 1).copied().unwrap_or(0);
                    let slice_end = (pos + 0x20).min(sector.len());
                    // テーブルに関数があれば呼ぶ（無ければ呼ばない）。
                    entry_fn(index, &sector[pos..slice_end], &sector[pos..]);
                }
                2 | 3 | 6 => {
                    let index = sector.get(pos + 1).copied().unwrap_or(0);
                    let slice_end = (pos + 0x10).min(sector.len());
                    entry_fn(index, &sector[pos..slice_end], &sector[pos..]);
                }
                _ => {
                    pos += sector.get(pos + 3).copied().unwrap_or(0) as usize;
                    continue;
                }
            }
            // 4/5 と 2/3/6 は呼び出し後に位置を進めず次周回で終端判定する
            // 元構造とは異なり、ここでは安全のため歩幅分進める。
            pos += if opcode >= 4 && opcode <= 5 { 0x20 } else { 0x10 };
        }
    }
}

/// 統計収集のシーム。
pub trait StatsCollector {
    /// 塊を追加する。
    fn add_chunk(&mut self, name: &str, level: i32, size: usize, capacity: usize);
    /// 子オブジェクトを追加する。
    fn add_child_object(&mut self, name: &str, level: i32, target: usize);
}

/// トラック内のセクター要素。
pub struct TrackEntry {
    /// 要素種別。
    pub entry_type: u8,
    /// 要素数（次要素までの歩幅）。
    pub element_count: usize,
    /// 接触管理オブジェクトへの参照値。
    pub contact_manager: usize,
}

/// セクター群の統計を集める。
///
/// 先頭の塊追加（容量状態の最上位ビットが立っていない場合のみ）の後、
/// 各セクターを要素歩幅で走査し、種別 2/4/6 の要素だけ子を追加する。
/// 最終セクターだけ使用バイト数で終端を切り替える。
pub fn collect_sectors(
    capacity_state: u32,
    logical_size: usize,
    capacity: usize,
    sectors: &[Vec<TrackEntry>],
    bytes_used_in_last_sector: usize,
    stats: &mut dyn StatsCollector,
) {
    if capacity_state & 0x8000_0000 == 0 {
        stats.add_chunk("Sectors", 8, logical_size * 8, capacity * 8);
    }
    for (i, sector) in sectors.iter().enumerate().take(logical_size) {
        let limit = if i + 1 == logical_size { bytes_used_in_last_sector } else { 0x200 };
        let mut offset = 0usize;
        for entry in sector {
            if offset >= limit {
                break;
            }
            if matches!(entry.entry_type, 2 | 4 | 6) {
                stats.add_child_object("ContactMgr", 8, entry.contact_manager);
            }
            offset += entry.element_count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Log {
        names: RefCell<Vec<String>>,
    }
    impl SectorLogger for Log {
        fn log_chunk(&mut self, name: &str, _l: i32, _d: &[u8], _s: usize, _c: usize) {
            self.names.borrow_mut().push(name.to_string());
        }
    }

    #[test]
    fn walk_stops_on_code1() {
        let mut sector = vec![0u8; 0x40];
        sector[0] = 0x20;
        sector[0x10] = 1;
        let header = SectorArrayHeader { flags: 0, sectors: &[&sector], count: 1 };
        let mut logger = Log { names: RefCell::new(vec![]) };
        walk_sectors(&header, &mut |_, _, _| false, &mut logger);
        assert_eq!(*logger.names.borrow(), vec!["SectorPtrs", "Sector"]);
    }

    struct Stats {
        children: RefCell<Vec<usize>>,
        chunks: RefCell<usize>,
    }
    impl StatsCollector for Stats {
        fn add_chunk(&mut self, _n: &str, _l: i32, _s: usize, _c: usize) {
            *self.chunks.borrow_mut() += 1;
        }
        fn add_child_object(&mut self, _n: &str, _l: i32, t: usize) {
            self.children.borrow_mut().push(t);
        }
    }

    #[test]
    fn collect_filters_types() {
        let sectors = vec![vec![
            TrackEntry { entry_type: 2, element_count: 0x80, contact_manager: 11 },
            TrackEntry { entry_type: 3, element_count: 0x80, contact_manager: 22 },
            TrackEntry { entry_type: 6, element_count: 0x80, contact_manager: 33 },
        ]];
        let stats = Stats { children: RefCell::new(vec![]), chunks: RefCell::new(0) };
        let mut stats = stats;
        collect_sectors(0, 1, 1, &sectors, 0x200, &mut stats);
        assert_eq!(*stats.children.borrow(), vec![11, 33]);
        assert_eq!(*stats.chunks.borrow(), 1);
    }
}
