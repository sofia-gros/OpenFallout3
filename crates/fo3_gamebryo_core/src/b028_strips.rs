//! B028 ドラフト: 三角形ストリップの動的データ (原典トレース準拠の下書き)。
//! 検証は後段フェーズで行う。本モジュールは合格を主張しない。

use crate::b028_collision::StringArray;

/// 三角形ストリップ動的データのモデル。
#[derive(Clone, Debug, Default)]
pub struct TriStripsDynamicData {
    /// 基底へ渡した 11 引数。
    pub base_args: [u32; 11],
    /// 有効頂点数。
    pub active_vertices: u16,
    /// 有効三角形数。
    pub active_triangles: u16,
    /// ストリップ長配列 (+0x48)。
    pub strip_lengths: Vec<u16>,
    /// 三角形リスト (+0x4c)。
    pub tri_list: Vec<u16>,
    /// フィールド +0x44 (先頭書換えの条件)。
    pub field_44: u16,
    /// フィールド +0x52 (ストリップ長合計の元)。
    pub field_52: u16,
}

impl TriStripsDynamicData {
    /// コンストラクタ: 11 引数を基底へ渡し、有効頂点数、有効三角形数の順に保持する。
    pub fn new(base_args: [u32; 11], active_vertices: u16, active_triangles: u16) -> Self {
        Self { base_args, active_vertices, active_triangles, ..Default::default() }
    }

    /// ストリップ取得: ストリップ数は常に 1、長さ配列と三角形リストへの
    /// 参照を返し、長さ合計は +0x52 の値 + 2。
    pub fn get_strips(&self) -> (u16, &[u16], &[u16], u32) {
        (1, &self.strip_lengths, &self.tri_list, self.field_52 as u32 + 2)
    }

    /// 動的等価: 基底等価かつ有効頂点数と有効三角形数が一致すれば true。
    pub fn is_equal_dynamic(&self, base_equal: bool, other: &TriStripsDynamicData) -> bool {
        if base_equal
            && self.active_vertices == other.active_vertices
            && self.active_triangles == other.active_triangles
        {
            return true;
        }
        false
    }

    /// 短値設定: +0x52 へ書き、+0x44 が非 0 なら長さ配列の先頭へも書く。
    pub fn set_short_value(&mut self, value: u16) {
        self.field_52 = value;
        if self.field_44 != 0 {
            if let Some(first) = self.strip_lengths.first_mut() {
                *first = value;
            }
        }
    }

    /// 読み込み: 基底読み込みの後、有効頂点数、有効三角形数の順に読む。
    pub fn load_binary(&mut self, read_vertices: u16, read_triangles: u16, events: &mut Vec<String>) {
        events.push("base_load_binary".to_string());
        self.active_vertices = read_vertices;
        self.active_triangles = read_triangles;
    }

    /// 保存: 基底保存シームの後、有効頂点数 (2 バイト)、有効三角形数
    /// (2 バイト) の順に書き、書き込み量を累積する。
    pub fn save_binary(&self, bytes_written: &mut u32, events: &mut Vec<String>) {
        events.push("base_save_binary".to_string());
        *bytes_written += 2;
        events.push(format!("write_u16:{}", self.active_vertices));
        *bytes_written += 2;
        events.push(format!("write_u16:{}", self.active_triangles));
    }

    /// 表示文字列: 基底の後、型名、m_usActiveVertices、m_usActiveTriangles を追加する。
    pub fn add_viewer_strings(&self, type_name: &str, strings: &mut StringArray, events: &mut Vec<String>) {
        events.push("base_viewer_strings".to_string());
        strings.add(type_name.to_string());
        strings.add(format!("m_usActiveVertices = {}", self.active_vertices));
        strings.add(format!("m_usActiveTriangles = {}", self.active_triangles));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_strips_sum_plus_two() {
        let mut d = TriStripsDynamicData::new([1; 11], 10, 20);
        d.field_52 = 30;
        let (n, _, _, sum) = d.get_strips();
        assert_eq!((n, sum), (1, 32));
    }

    #[test]
    fn set_short_value_conditional_first() {
        let mut d = TriStripsDynamicData::default();
        d.strip_lengths = vec![1, 2];
        d.set_short_value(9);
        assert_eq!(d.strip_lengths[0], 1);
        d.field_44 = 1;
        d.set_short_value(7);
        assert_eq!(d.strip_lengths[0], 7);
        assert_eq!(d.field_52, 7);
    }

    #[test]
    fn equal_dynamic_requires_both() {
        let a = TriStripsDynamicData::new([0; 11], 3, 4);
        let b = TriStripsDynamicData::new([0; 11], 3, 5);
        assert!(!a.is_equal_dynamic(true, &b));
        assert!(a.is_equal_dynamic(true, &a.clone()));
    }

    #[test]
    fn save_binary_accumulates_four() {
        let d = TriStripsDynamicData::new([0; 11], 3, 4);
        let mut written = 0u32;
        let mut ev = vec![];
        d.save_binary(&mut written, &mut ev);
        assert_eq!(written, 4);
    }
}
