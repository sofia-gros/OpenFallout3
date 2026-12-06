//! 接触エントリのトラック走査。セクタ列を順に辿り、各エントリを
//! 処理して、空でない結果だけを接触処理へ渡す。
//!
//! 部分着地: 走査ループ本体（セクタ境界の決め方、エントリ前進量、
//! メモリ不足時の早期終了、末尾のモニタ記録）は中核として実装し、
//! エントリ処理・接触処理そのものは名前つきシームとして残す。

/// 接触エントリ。衝突体ペアと、バイト単位の前進量を持つ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContactEntry {
    /// 衝突体 A の番号。
    pub collidable_a: usize,
    /// 衝突体 B の番号。
    pub collidable_b: usize,
    /// 次エントリまでの前進バイト数。
    pub element_count_bytes: usize,
}

/// トラックの 1 セクタ。エントリ列のバイト表現と、その終端位置。
#[derive(Clone, Debug)]
pub struct TrackSector {
    /// セクタ内エントリ列（先頭からのバイトオフセットで辿る）。
    pub entries: Vec<(usize, ContactEntry)>,
    /// ストリーム終端として使うバイト位置（最終セクタ以外）。
    pub stream_end_bytes: usize,
}

/// メモリ残量ゲートの状態。不足が立つと状態 1 へ遷移する。
#[derive(Clone, Copy, Debug, Default)]
pub struct MemoryGate {
    /// メモリ状態（1 = 不足で打ち切り）。
    pub state: i32,
}

/// モニタ記録先。容量内でのみ末尾へ 8 バイト単位で書き込む。
#[derive(Clone, Debug, Default)]
pub struct MonitorStream {
    /// 現在の書き込み位置。
    pub end: usize,
    /// 書き込み上限。
    pub limit: usize,
    /// 書き込まれた (タグ, 値) の列。
    pub writes: Vec<(u64, f32)>,
}

/// トラック全体を走査する。
///
/// 手順: セクタごとに、最終セクタなら使用済みバイト数、そうでなければ
/// ストリーム終端までを範囲とし、エントリを前進量ずつ辿る。各エントリで
/// 結果をリセットしてからエントリ処理（シーム）を呼び、メモリ不足なら
/// 状態を 1 にして即座に全体を終了する。結果が空でなければ接触処理
/// （シーム）を呼ぶ。全セクタ終了後、モニタに容量があれば
/// スキップ件数を浮動小数で記録する。
#[allow(clippy::too_many_arguments)]
pub fn process_track(
    sectors: &[TrackSector],
    bytes_used_in_last_sector: usize,
    gate: &mut MemoryGate,
    monitor: &mut MonitorStream,
    monitor_tag: u64,
    mut process_entry: impl FnMut(&ContactEntry, &mut i32) -> bool,
    mut process_contact: impl FnMut(usize, usize),
    mut memory_available: impl FnMut() -> bool,
) {
    let mut skipped: i32 = 0;
    let sector_count = sectors.len();
    let mut index = 0usize;
    while index < sector_count {
        let sector = &sectors[index];
        index += 1;
        let end_bytes = if index == sector_count {
            bytes_used_in_last_sector
        } else {
            sector.stream_end_bytes
        };
        let mut cursor = 0usize;
        while cursor < end_bytes {
            let Some(&(_, entry)) = sector.entries.iter().find(|&&(off, _)| off == cursor) else {
                break;
            };
            cursor += entry.element_count_bytes;
            let non_empty = process_entry(&entry, &mut skipped);
            if !memory_available() {
                gate.state = 1;
            }
            if gate.state == 1 {
                return;
            }
            if non_empty {
                process_contact(entry.collidable_a, entry.collidable_b);
            }
        }
    }
    if monitor.end < monitor.limit {
        monitor.writes.push((monitor_tag, skipped as f32));
        monitor.end += 8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sector(entries: Vec<(usize, ContactEntry)>, end: usize) -> TrackSector {
        TrackSector {
            entries,
            stream_end_bytes: end,
        }
    }

    #[test]
    fn walks_entries_and_reports_non_empty_contacts() {
        let e = |a, b, step| ContactEntry {
            collidable_a: a,
            collidable_b: b,
            element_count_bytes: step,
        };
        let sectors = vec![
            sector(vec![(0, e(1, 2, 8)), (8, e(3, 4, 8))], 16),
            sector(vec![(0, e(5, 6, 8))], 0),
        ];
        let mut gate = MemoryGate::default();
        let mut monitor = MonitorStream {
            end: 0,
            limit: 8,
            writes: Vec::new(),
        };
        let mut contacts = Vec::new();
        process_track(
            &sectors,
            8,
            &mut gate,
            &mut monitor,
            0xAA,
            |entry, skipped| {
                if entry.collidable_a == 3 {
                    *skipped += 1;
                    false
                } else {
                    true
                }
            },
            |a, b| contacts.push((a, b)),
            || true,
        );
        assert_eq!(contacts, vec![(1, 2), (5, 6)]);
        assert_eq!(monitor.writes, vec![(0xAA, 1.0)]);
        assert_eq!(monitor.end, 8);
    }

    #[test]
    fn memory_gate_state_one_aborts_before_monitor_write() {
        let e = ContactEntry {
            collidable_a: 1,
            collidable_b: 2,
            element_count_bytes: 8,
        };
        let sectors = vec![sector(vec![(0, e)], 8)];
        let mut gate = MemoryGate::default();
        let mut monitor = MonitorStream::default();
        let mut called = false;
        process_track(
            &sectors,
            8,
            &mut gate,
            &mut monitor,
            0,
            |_, _| true,
            |_, _| called = true,
            || false,
        );
        assert_eq!(gate.state, 1);
        assert!(!called);
        assert!(monitor.writes.is_empty());
    }
}
