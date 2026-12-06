//! # 三角形ストリップデータ
//!
//! ストリップ列と長さ列の保持、三角形の取り出し、等価判定、容量計算、
//! 共有データの差し替え、読み込み・保存・表示文字列を実装する。

/// 三角形ストリップデータ。
#[derive(Clone, Debug, Default)]
pub struct TriStripsData {
    /// 基底の 8 引数分の値
    pub base_values: [i32; 8],
    /// ストリップ数
    pub strips: u16,
    /// 各ストリップの長さ列
    pub strip_lengths: Vec<u16>,
    /// ストリップの頂点番号列
    pub strip_lists: Vec<u16>,
    /// 三角形数
    pub triangles: u16,
}

impl TriStripsData {
    /// 基底値を初期化し、ストリップ数・長さ列・頂点列を保持して作る。
    pub fn new(
        base_values: [i32; 8],
        strip_count: u16,
        lengths: Vec<u16>,
        lists: Vec<u16>,
    ) -> Self {
        TriStripsData {
            base_values,
            strips: strip_count,
            strip_lengths: lengths,
            strip_lists: lists,
            triangles: 0,
        }
    }

    /// 既定初期化: ストリップ数を 0、長さ列と頂点列への参照を空にする。
    pub fn init_defaults(&mut self) {
        self.strips = 0;
        self.strip_lengths = Vec::new();
        self.strip_lists = Vec::new();
    }

    /// 番号 i の三角形の 3 頂点を取り出す。
    /// ストリップを跨ぐたびに残り三角形数を差し引き、偶奇で最初の 2 頂点の順序を入れ替える。
    pub fn get_triangle(&self, mut i: u16, i0: &mut u16, i1: &mut u16, i2: &mut u16) {
        let mut strip_lists = &self.strip_lists[..];
        let mut strip = 0usize;
        let mut tris = self.strip_lengths[strip] - 2;
        while i >= tris {
            i -= tris;
            strip_lists = &strip_lists[self.strip_lengths[strip] as usize..];
            strip += 1;
            tris = self.strip_lengths[strip] - 2;
        }
        if i & 1 != 0 {
            *i0 = strip_lists[(i + 1) as usize];
            *i1 = strip_lists[i as usize];
        } else {
            *i0 = strip_lists[i as usize];
            *i1 = strip_lists[(i + 1) as usize];
        }
        *i2 = strip_lists[(i + 2) as usize];
    }

    /// 等価判定: 三角形数が一致し、ストリップ数・各長さ・全頂点列が一致すれば真。
    pub fn strips_equal(&self, other: &TriStripsData, base_triangles_match: bool) -> bool {
        if !base_triangles_match {
            return false;
        }
        if self.strips != other.strips {
            return false;
        }
        for i in 0..self.strips as usize {
            if self.strip_lengths[i] != other.strip_lengths[i] {
                return false;
            }
        }
        let total = self.triangles as usize + 2 * self.strips as usize;
        for i in 0..total {
            if self.strip_lists[i] != other.strip_lists[i] {
                return false;
            }
        }
        true
    }

    /// 容量計算: (頂点列の長さ + ストリップ数) * 2 + 基底分。
    pub fn strips_data_size(&self, base_size: u32) -> u32 {
        let list_len = self.triangles as u32 + self.strips as u32 * 2;
        let size = (list_len + self.strips as u32) * 2;
        size + base_size
    }

    /// 頂点列の総数（三角形数 + 2 * ストリップ数）。
    pub fn strip_index_count(&self) -> u32 {
        self.triangles as u32 + 2 * self.strips as u32
    }
}

/// 共有データを伴うストリップ保持。
#[derive(Clone, Debug, Default)]
pub struct SharedStripsData {
    /// 項目数
    pub item_count: u16,
    /// 長さ列データ
    pub data1: Vec<u16>,
    /// 頂点列データ
    pub data2: Vec<u16>,
    /// 三角形総数
    pub total: u32,
    /// 共有データがあるかどうか
    pub has_shared: bool,
    /// 共有データの参照数
    pub shared_ref_count: i32,
}

impl SharedStripsData {
    /// データ列を差し替える。
    /// 共有がある場合は差し替えのたびに共有参照を減らし（0 で解放対象）、
    /// ない場合は古い列を解放する。最後に総三角形数を数え直す。
    pub fn set_strips(&mut self, count: u16, data1: Vec<u16>, data2: Vec<u16>, released: &mut u32) {
        if self.has_shared {
            if data1 != self.data1 {
                self.shared_ref_count -= 1;
                if self.shared_ref_count == 0 {
                    *released += 1;
                }
            }
            if data2 != self.data2 {
                self.shared_ref_count -= 1;
                if self.shared_ref_count == 0 {
                    *released += 1;
                }
            }
        }
        self.item_count = count;
        self.data1 = data1;
        self.data2 = data2;
        let mut total = 0u32;
        let mut i = 0usize;
        self.total = total;
        while i < count as usize {
            total += (self.data1[i] - 2) as u32;
            i += 1;
        }
        self.total = total;
    }

    /// 読み込み: 基底読み込みの後、項目数を読み、共有か通常確保かで長さ列を読み、
    /// 版が新しければ有無フラグを読み、有れば頂点列を読む。
    #[allow(clippy::too_many_arguments)]
    pub fn load_strips(
        &mut self,
        base_load: &mut dyn FnMut(),
        read_u16: &mut dyn FnMut() -> u16,
        read_block: &mut dyn FnMut(usize) -> Vec<u16>,
        read_flag: &mut dyn FnMut() -> bool,
        version: u32,
    ) {
        base_load();
        self.item_count = read_u16();
        if self.item_count > 0 {
            self.data1 = read_block(self.item_count as usize);
            let present = if version >= 0x0A000111 {
                read_flag()
            } else {
                true
            };
            if present {
                let count = (self.total + 2 * self.item_count as u32) as usize;
                self.data2 = read_block(count);
            }
        }
    }

    /// 保存: 基底保存の後、ストリップ数、長さ列、有無フラグと頂点列を書く。
    pub fn save_strips(
        &self,
        base_save: &mut dyn FnMut(),
        write_u16: &mut dyn FnMut(u16),
        write_block: &mut dyn FnMut(&[u16]),
        write_bool: &mut dyn FnMut(bool),
    ) {
        base_save();
        write_u16(self.item_count);
        if self.item_count > 0 {
            write_block(&self.data1);
            let has_points = !self.data2.is_empty();
            write_bool(has_points);
            if has_points {
                let count = (self.total + 2 * self.item_count as u32) as usize;
                write_block(&self.data2[..count.min(self.data2.len())]);
            }
        }
    }
}

/// 表示文字列: 三角形情報の後に種別名・ストリップ数・長さ列・頂点列の項目を加える。
pub fn strips_viewer_strings(
    strings: &mut Vec<String>,
    base: &dyn Fn(&mut Vec<String>),
    type_name: &str,
    strips: u16,
    lengths: &[u16],
    lists: &[u16],
) {
    base(strings);
    strings.push(type_name.to_string());
    strings.push(format!("m_usStrips: {}", strips));
    strings.push(format!("m_pusStripLengths: {:?}", lengths));
    strings.push(format!("m_pusStripLists: {:?}", lists));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_from_strip() {
        let data = TriStripsData {
            strips: 1,
            strip_lengths: vec![5],
            strip_lists: vec![10, 11, 12, 13, 14],
            triangles: 3,
            ..Default::default()
        };
        let (mut a, mut b, mut c) = (0, 0, 0);
        data.get_triangle(0, &mut a, &mut b, &mut c);
        assert_eq!((a, b, c), (10, 11, 12));
        data.get_triangle(1, &mut a, &mut b, &mut c);
        assert_eq!((a, b, c), (12, 11, 13));
    }

    #[test]
    fn size_formula() {
        let data = TriStripsData {
            strips: 2,
            triangles: 6,
            ..Default::default()
        };
        // (6 + 4 + 2) * 2 + 100 = 124
        assert_eq!(data.strips_data_size(100), 124);
    }

    #[test]
    fn set_strips_total() {
        let mut data = SharedStripsData::default();
        let mut released = 0;
        data.set_strips(2, vec![5, 4], vec![], &mut released);
        assert_eq!(data.total, 5);
    }
}
