//! B037 下書き: 衝突ディスパッチャの登録・初期化群。
//!
//! 32x32 形状種別テーブルの初期化、継承を展開するエージェント種別登録、
//! ビット集合の再帰マージ、エントリ追加（通常／スポーン）を扱う。

/// ディスパッチャの形状種別テーブル群と作業マップ。
#[derive(Debug, Clone, PartialEq)]
pub struct DispatcherTables {
    /// +0xeb0 の主テーブル。
    pub table_main: [[i8; 32]; 32],
    /// +0x12b0 の副テーブル。
    pub table_alt: [[i8; 32]; 32],
    /// +0x1a0 のスポーン主テーブル。
    pub table_spawn_main: [[i8; 32]; 32],
    /// +0x5a0 のスポーン副テーブル。
    pub table_spawn_alt: [[i8; 32]; 32],
    /// 色バッファ 4 面（存在しない面は None）。
    pub colors: [Option<Vec<u8>>; 4],
    /// 作業マップ A。
    pub map_a: [[u8; 32]; 32],
    /// 作業マップ B。
    pub map_b: [[u8; 32]; 32],
    /// 作業マップ C。
    pub map_c: [[u8; 32]; 32],
    /// 作業マップ D。
    pub map_d: [[u8; 32]; 32],
    /// ダーティフラグ A。
    pub dirty_a: i32,
    /// ダーティフラグ B。
    pub dirty_b: i32,
}

impl Default for DispatcherTables {
    fn default() -> Self {
        Self {
            table_main: [[0; 32]; 32],
            table_alt: [[0; 32]; 32],
            table_spawn_main: [[0; 32]; 32],
            table_spawn_alt: [[0; 32]; 32],
            colors: [None, None, None, None],
            map_a: [[0; 32]; 32],
            map_b: [[0; 32]; 32],
            map_c: [[0; 32]; 32],
            map_d: [[0; 32]; 32],
            dirty_a: 0,
            dirty_b: 0,
        }
    }
}

impl DispatcherTables {
    /// 状態リセット: ダーティを立て、全マップを 0 にし、色バッファの
    /// 各ピクセル第 3 バイトへ 100 を書く（面 2/3 は末尾でもう一度）。
    pub fn reset_state(&mut self) {
        self.dirty_a = 1;
        self.dirty_b = 1;
        for i in 0..32 {
            for j in 0..32 {
                let index = i * 32 + j;
                if self.colors[0].is_some() {
                    for c in 0..4 {
                        if let Some(buf) = &mut self.colors[c] {
                            buf[index * 3 + 2] = 100;
                        }
                    }
                }
                self.map_a[i][j] = 0;
                self.map_b[i][j] = 0;
                self.map_c[i][j] = 0;
                self.map_d[i][j] = 0;
            }
        }
        if self.colors[2].is_some() {
            for i in 0..32 {
                for j in 0..32 {
                    let index = i * 32 + j;
                    if let Some(buf) = &mut self.colors[2] {
                        buf[index * 3 + 2] = 100;
                    }
                    if let Some(buf) = &mut self.colors[3] {
                        buf[index * 3 + 2] = 100;
                    }
                }
            }
        }
    }
}

/// 形状継承ペア（first が second を継承する）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InheritancePair {
    /// 継承元。
    pub first: i32,
    /// 継承先。
    pub second: i32,
}

/// エージェントエントリ（優先度付き）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AgentEntry {
    /// 種別 A。
    pub type_a: i8,
    /// 種別 B。
    pub type_b: i8,
    /// 優先度（登録深さ）。
    pub priority: i8,
}

/// エージェント種別登録の警告（より特化した登録を上書きする場合）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverrideWarning {
    /// 既存エントリの種別 A。
    pub existing_a: i8,
    /// 既存エントリの種別 B。
    pub existing_b: i8,
    /// 新規登録の種別 A。
    pub new_a: i32,
    /// 新規登録の種別 B。
    pub new_b: i32,
}

/// エージェント種別を登録する。
/// 継承ペアを再帰展開した後、対象範囲（-1 は 1..32 全域、優先度 +1）
/// のテーブルへ書き込む。エントリがある場合は優先度比較で警告を集める。
#[allow(clippy::too_many_arguments)]
pub fn register_agent_type(
    table: &mut [[i8; 32]; 32],
    agent_type: i8,
    type_a: i32,
    type_b: i32,
    orig_a: i8,
    orig_b: i8,
    entries: Option<&mut [[AgentEntry; 32]; 32]>,
    depth: i32,
    inheritance: &[InheritancePair],
    debug_warnings: bool,
    warnings: &mut Vec<OverrideWarning>,
) {
    let mut entries = entries;
    for pair in inheritance {
        if pair.second == type_a {
            register_agent_type(
                table, agent_type, pair.first, type_b, orig_a, orig_b,
                entries.as_deref_mut(), depth + 1, inheritance, debug_warnings, warnings,
            );
        }
        if pair.second == type_b {
            register_agent_type(
                table, agent_type, type_a, pair.first, orig_a, orig_b,
                entries.as_deref_mut(), depth + 1, inheritance, debug_warnings, warnings,
            );
        }
    }
    let (mut begin_a, mut end_a) = (type_a, type_a + 1);
    let (mut begin_b, mut end_b) = (type_b, type_b + 1);
    let mut priority = depth;
    if type_a == -1 {
        begin_a = 1;
        end_a = 32;
        priority += 1;
    }
    if type_b == -1 {
        begin_b = 1;
        end_b = 32;
        priority += 1;
    }
    for a in begin_a..end_a {
        for b in begin_b..end_b {
            table[a as usize][b as usize] = agent_type;
            if let Some(e) = &mut entries {
                let entry = &mut e[a as usize][b as usize];
                if debug_warnings && priority > entry.priority as i32 {
                    warnings.push(OverrideWarning {
                        existing_a: entry.type_a,
                        existing_b: entry.type_b,
                        new_a: type_a,
                        new_b: type_b,
                    });
                }
                entry.type_a = orig_a;
                entry.priority = priority as i8;
                entry.type_b = orig_b;
            }
        }
    }
}

/// ビット集合の再帰マージ: dst へ src のビットを OR し、
/// dst を指す継承エントリすべてへ再帰する（深さは引数で増えるが未使用）。
pub fn merge_bits_recursive(
    bits: &mut [u32],
    entries: &[(u32, u32)],
    dst: u32,
    src: u32,
    depth: i32,
) {
    bits[dst as usize] |= bits[src as usize];
    for &(entry_src, entry_dst) in entries {
        if entry_dst == dst {
            merge_bits_recursive(bits, entries, entry_src, entry_dst, depth + 1);
        }
    }
}

/// 品質情報の初期化シーム（ディスパッチャ初期化の委譲先）。
pub trait QualityInfoSeam {
    /// 品質情報を初期化する。
    fn init_quality_info(&mut self, src: &[u8]);
}

/// 登録レコード（20 バイト相当の 5 ワード + フラグバイト）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpawnRecord {
    /// ワード 0。
    pub word0: i32,
    /// ワード 1。
    pub word1: i32,
    /// ワード 2。
    pub word2: i32,
    /// ワード 3。
    pub word3: i32,
    /// ワード 4。
    pub word4: i32,
    /// +0x11 のフラグバイト（副テーブル登録の有無）。
    pub flag_11: u8,
    /// +0x30 のフラグ（エントリ追加時の副登録）。
    pub flag_30: bool,
    /// +0x31 のフラグ（非対称エントリ追加の有無）。
    pub flag_31: bool,
    /// +0x32 のフラグ（末尾エントリ再利用）。
    pub flag_32: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_state_colors_and_maps() {
        let mut t = DispatcherTables {
            colors: [Some(vec![0u8; 32 * 32 * 3]), None, Some(vec![0u8; 32 * 32 * 3]), None],
            map_a: [[9; 32]; 32],
            ..Default::default()
        };
        t.reset_state();
        assert_eq!(t.dirty_a, 1);
        assert_eq!(t.map_a[3][4], 0);
        assert_eq!(t.colors[0].as_ref().unwrap()[(1 * 32 + 2) * 3 + 2], 100);
        assert_eq!(t.colors[2].as_ref().unwrap()[2], 100);
    }

    #[test]
    fn register_wildcard_range() {
        let mut table = [[0i8; 32]; 32];
        let mut warnings = vec![];
        register_agent_type(&mut table, 5, -1, 3, 1, 2, None, 0, &[], false, &mut warnings);
        assert_eq!(table[1][3], 5);
        assert_eq!(table[31][3], 5);
        assert_eq!(table[0][3], 0);
    }

    #[test]
    fn register_inheritance_expands() {
        let mut table = [[0i8; 32]; 32];
        let mut warnings = vec![];
        let inh = [InheritancePair { first: 7, second: 3 }];
        register_agent_type(&mut table, 2, 3, 4, 0, 0, None, 0, &inh, false, &mut warnings);
        assert_eq!(table[3][4], 2);
        assert_eq!(table[7][4], 2);
    }

    #[test]
    fn merge_bits_chain() {
        let mut bits = vec![0b001u32, 0b010, 0b100];
        merge_bits_recursive(&mut bits, &[(0, 1), (1, 2)], 2, 1, 0);
        // dst2 |= bits1 (010) -> 110; entry (1,2): dst1 |= bits2(110) -> 110;
        // entry (0,1): dst0 |= bits1(110) -> 111
        assert_eq!(bits, vec![0b111, 0b110, 0b110]);
    }
}
