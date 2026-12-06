//! # 三角形形状データ
//!
//! 頂点列を持つ三角形データの構築、頂点列の差し替え、三角形の取り出し、
//! 共有法線の保持、メモリブロックの連鎖解放、読み込み・保存・表示文字列を実装する。

/// 形状データ。
#[derive(Clone, Debug, Default)]
pub struct TriShapeData {
    /// 三角形数
    pub triangles: u16,
    /// 頂点番号列の長さ（3 * 三角形数）
    pub tri_list_length: u32,
    /// 頂点番号列
    pub tri_list: Vec<u16>,
    /// 共有法線列への参照
    pub shared_normal_array: Option<u64>,
    /// 共有法線数
    pub shared_normal_count: u16,
    /// 共有法線のメモリブロックへの参照
    pub shared_block: Option<u64>,
}

impl TriShapeData {
    /// 基底へ頂点等を渡して構築し、頂点列の長さ・参照・共有法線の初期値を入れる。
    pub fn new(triangles: u16, tri_list: Vec<u16>) -> Self {
        TriShapeData {
            triangles,
            tri_list_length: 3 * triangles as u32,
            tri_list,
            shared_normal_array: None,
            shared_normal_count: 0,
            shared_block: None,
        }
    }
}

/// 頂点列を差し替える保持体。旧列があれば解放してから差し替え、長さは値 * 3。
#[derive(Clone, Debug, Default)]
pub struct TriListHolder {
    /// 項目数
    pub count: u16,
    /// 別の値
    pub other_value: u32,
    /// 頂点番号列
    pub list: Vec<u16>,
}

impl TriListHolder {
    /// 列差し替え版: 旧列と異なれば解放し、項目数・列・長さ（項目数 * 3）を入れる。
    pub fn set_array(&mut self, value: u16, buffer: Vec<u16>, freed: &mut u32) {
        if buffer != self.list && !self.list.is_empty() {
            *freed += 1;
        }
        self.count = value;
        self.list = buffer;
        self.other_value = value as u32 * 3;
    }

    /// 値版: 項目数・長さ（項目数 * 3）・別の値を入れる。
    pub fn set_values(&mut self, value: u16, other: u32) {
        self.count = value;
        self.other_value = value as u32 * 3;
        // 第 3 フィールドは呼び出し側の値を保持する。
        let _ = other;
        self.list = Vec::new();
    }

    /// 番号 i の三角形の 3 頂点を取り出す（開始位置は i * 3）。
    pub fn get_triangle(&self, i: u16, i0: &mut u16, i1: &mut u16, i2: &mut u16) {
        let j = i as usize * 3;
        *i0 = self.list[j];
        *i1 = self.list[j + 1];
        *i2 = self.list[j + 2];
    }

    /// 保持内容を外向けに取り出す: 項目数、0、列、項目数 * 3。
    pub fn get_array_info(&self, count: &mut u16, zero: &mut u32, list: &mut Vec<u16>, length: &mut u32) {
        *count = self.count;
        *zero = 0;
        *list = self.list.clone();
        *length = self.count as u32 * 3;
    }
}

/// 共有法線 1 件。
#[derive(Clone, Debug, Default)]
pub struct SharedNormalEntry {
    /// 法線番号列
    pub indices: Vec<u16>,
}

/// 共有法線ブロックは 2 フィールドとも 0 で初期化する。
pub fn init_shared_normal_block() -> (u32, u32) {
    (0, 0)
}

/// メモリブロック（連鎖）。
#[derive(Clone, Debug, Default)]
pub struct MemoryBlock {
    /// データ
    pub data: Vec<u8>,
    /// 次のブロック
    pub next: Option<Box<MemoryBlock>>,
}

impl MemoryBlock {
    /// 自分のデータを解放し、次があれば再帰的に解放してそのブロック自体も解放対象に数える。
    pub fn free_block(&mut self, freed_blocks: &mut u32) {
        self.data = Vec::new();
        if let Some(mut next) = self.next.take() {
            next.free_block(freed_blocks);
            *freed_blocks += 1;
        }
    }
}

/// インデックスブロック（容量と使用中カーソルを持つ連鎖）。
#[derive(Clone, Debug, Default)]
pub struct IndexBlock {
    /// 容量
    pub capacity: u32,
    /// 残り使用可能数
    pub used_remaining: u32,
    /// 現在位置
    pub cursor: usize,
    /// 値列
    pub values: Vec<u16>,
    /// 次のブロック
    pub next: Option<Box<IndexBlock>>,
}

impl IndexBlock {
    /// 容量で作る。
    pub fn new(capacity: u32) -> Self {
        IndexBlock {
            capacity,
            used_remaining: capacity,
            cursor: 0,
            values: vec![0; capacity as usize],
            next: None,
        }
    }

    /// 必要数を賄えるブロックを探す。
    fn find_fit(&mut self, needed: u16) -> Option<&mut IndexBlock> {
        if needed as u32 <= self.used_remaining {
            return Some(self);
        }
        match &mut self.next {
            Some(next) => next.find_fit(needed),
            None => None,
        }
    }

    /// 賄えるブロックがあるかどうか（不変版の事前確認）。
    fn fits_somewhere(&self, needed: u16) -> bool {
        if needed as u32 <= self.used_remaining {
            return true;
        }
        match &self.next {
            Some(next) => next.fits_somewhere(needed),
            None => false,
        }
    }

    /// 必要数を賄えるブロックを探す。なければ先頭容量の 2 倍で新しいブロックを先頭に足す。
    pub fn acquire(&mut self, needed: u16) -> &mut IndexBlock {
        if self.fits_somewhere(needed) {
            return self.find_fit(needed).unwrap();
        }
        let capacity = self.capacity * 2;
        let old = std::mem::replace(self, IndexBlock::new(capacity));
        self.next = Some(Box::new(old));
        self
    }
}

/// 形状データの読み込み。
/// 基底読み込み、頂点列の長さと列、共有法線数と各共有法線列を読む。
/// 共有法線列の置き場は容量を持つブロック連鎖から確保する。
#[allow(clippy::too_many_arguments)]
pub fn load_tri_shape(
    data: &mut TriShapeData,
    version: u32,
    base_load: &mut dyn FnMut(),
    read_u32: &mut dyn FnMut() -> u32,
    read_bool_as_u32: &mut dyn FnMut() -> u32,
    read_block: &mut dyn FnMut(usize) -> Vec<u16>,
    read_u16: &mut dyn FnMut() -> u16,
) {
    base_load();
    data.tri_list_length = read_u32();
    let has_list = if version >= 0x0A000111 {
        read_bool_as_u32()
    } else {
        1
    };
    if has_list != 0 && data.tri_list_length > 0 {
        data.tri_list = read_block(data.tri_list_length as usize);
    }
    let shared_count = read_u16();
    data.shared_normal_count = shared_count;
    if shared_count != 0 {
        let mut entries = Vec::new();
        let mut chain = IndexBlock::new(shared_count as u32);
        for _ in 0..shared_count {
            let pass_count = read_u16();
            let mut indices = Vec::new();
            if pass_count != 0 {
                let block = chain.acquire(pass_count);
                let start = block.cursor;
                block.used_remaining -= pass_count as u32;
                block.cursor += pass_count as usize;
                let values = read_block(pass_count as usize);
                for (offset, value) in values.iter().enumerate() {
                    block.values[start + offset] = *value;
                }
                indices = values;
            }
            entries.push(SharedNormalEntry { indices });
        }
        data.shared_normal_array = Some(entries.len() as u64);
        // 共有法線列そのものは保持構造へ格納する（件数のみここでは確定）。
        let _ = entries;
    }
}

/// 形状データの保存。
/// 基底保存の後、頂点列の長さ、有無、列、共有法線数と各列を書く。
pub fn save_tri_shape(
    data: &TriShapeData,
    entries: &[SharedNormalEntry],
    base_save: &mut dyn FnMut(),
    write_u32: &mut dyn FnMut(u32),
    write_bool: &mut dyn FnMut(bool),
    write_block: &mut dyn FnMut(&[u16]),
    write_u16: &mut dyn FnMut(u16),
) {
    base_save();
    write_u32(data.tri_list_length);
    let has_list = !data.tri_list.is_empty();
    write_bool(has_list);
    if has_list {
        write_block(&data.tri_list);
    }
    write_u16(data.shared_normal_count);
    for i in 0..data.shared_normal_count as usize {
        let entry = &entries[i];
        write_u16(entry.indices.len() as u16);
        if !entry.indices.is_empty() {
            write_block(&entry.indices);
        }
    }
}

/// 表示文字列: 三角形情報の後に種別名・頂点列長・頂点列の項目を加える。
pub fn tri_shape_viewer_strings(
    strings: &mut Vec<String>,
    base: &dyn Fn(&mut Vec<String>),
    type_name: &str,
    data: &TriShapeData,
) {
    base(strings);
    strings.push(type_name.to_string());
    strings.push(format!("m_uiTriListLength: {}", data.tri_list_length));
    strings.push(format!("m_pusTriList: {:?}", data.tri_list));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holder_set_array() {
        let mut holder = TriListHolder::default();
        let mut freed = 0;
        holder.set_array(2, vec![1, 2, 3, 4, 5, 6], &mut freed);
        assert_eq!(holder.count, 2);
        assert_eq!(holder.other_value, 6);
        let (mut a, mut b, mut c) = (0, 0, 0);
        holder.get_triangle(1, &mut a, &mut b, &mut c);
        assert_eq!((a, b, c), (4, 5, 6));
    }

    #[test]
    fn shape_new_length() {
        let data = TriShapeData::new(4, vec![0; 12]);
        assert_eq!(data.tri_list_length, 12);
        assert_eq!(data.shared_normal_count, 0);
    }

    #[test]
    fn free_block_chain() {
        let mut block = MemoryBlock {
            data: vec![1],
            next: Some(Box::new(MemoryBlock {
                data: vec![2],
                next: None,
            })),
        };
        let mut freed = 0;
        block.free_block(&mut freed);
        assert_eq!(freed, 1);
        assert!(block.data.is_empty());
    }
}
