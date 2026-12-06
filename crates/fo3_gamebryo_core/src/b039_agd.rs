//! 追加ジオメトリデータ (AGD) の記述子・データブロック・等価比較。
//!
//! データストリーム記述子の型から成分サイズと型名を引き、
//! データブロック同士のバイト比較と全体の等価比較を行う。

/// データストリーム記述子 1 件（28 バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AgdStreamEntry {
    /// 記述子型（0 = 無効、33 = 型の総数）
    pub descriptor_type: u32,
    /// 単位サイズ
    pub unit_size: u32,
    /// 合計サイズ
    pub total_size: u32,
    /// ストライド
    pub stride: u32,
    /// ブロック添字
    pub block_index: u32,
    /// ブロック内オフセット
    pub block_offset: u32,
    /// フラグ（bit0 = 保持、bits1-2 = 整合性）
    pub flags: u32,
}

/// 記述子型から成分サイズを 1 つ書き出す。
///
/// 浮動小数・整数・符号なし整数の型 (1..=12) は 4、
/// 短整数の型 (13..=20) は 2、バイト・ブレンドの型 (21..=32) は 1。
/// それ以外の型では何も書かない。
pub fn get_component_sizes(descriptor_type: u32, out: &mut Vec<u32>) {
    match descriptor_type {
        1..=12 => out.push(4),
        13..=20 => out.push(2),
        21..=32 => out.push(1),
        _ => {}
    }
}

/// 記述子型の名前。
pub fn agd_type_name(descriptor_type: u32) -> &'static str {
    match descriptor_type {
        0 => "AGD_NITYPE_INVALID",
        1 => "AGD_NITYPE_FLOAT1",
        2 => "AGD_NITYPE_FLOAT2",
        3 => "AGD_NITYPE_FLOAT3",
        4 => "AGD_NITYPE_FLOAT4",
        5 => "AGD_NITYPE_LONG1",
        6 => "AGD_NITYPE_LONG2",
        7 => "AGD_NITYPE_LONG3",
        8 => "AGD_NITYPE_LONG4",
        9 => "AGD_NITYPE_ULONG1",
        10 => "AGD_NITYPE_ULONG2",
        11 => "AGD_NITYPE_ULONG3",
        12 => "AGD_NITYPE_ULONG4",
        13 => "AGD_NITYPE_SHORT1",
        14 => "AGD_NITYPE_SHORT2",
        15 => "AGD_NITYPE_SHORT3",
        16 => "AGD_NITYPE_SHORT4",
        17 => "AGD_NITYPE_USHORT1",
        18 => "AGD_NITYPE_USHORT2",
        19 => "AGD_NITYPE_USHORT3",
        20 => "AGD_NITYPE_USHORT4",
        21 => "AGD_NITYPE_BYTE1",
        22 => "AGD_NITYPE_BYTE2",
        23 => "AGD_NITYPE_BYTE3",
        24 => "AGD_NITYPE_BYTE4",
        25 => "AGD_NITYPE_UBYTE1",
        26 => "AGD_NITYPE_UBYTE2",
        27 => "AGD_NITYPE_UBYTE3",
        28 => "AGD_NITYPE_UBYTE4",
        29 => "AGD_NITYPE_BLEND1",
        30 => "AGD_NITYPE_BLEND2",
        31 => "AGD_NITYPE_BLEND3",
        32 => "AGD_NITYPE_BLEND4",
        33 => "AGD_NITYPE_COUNT",
        _ => "UNKNOWN!!!",
    }
}

impl AgdStreamEntry {
    /// 記述子の等価比較。全 7 フィールドが一致すれば真。
    pub fn is_equal(&self, other: &AgdStreamEntry) -> bool {
        self.descriptor_type == other.descriptor_type
            && self.unit_size == other.unit_size
            && self.total_size == other.total_size
            && self.stride == other.stride
            && self.block_index == other.block_index
            && self.block_offset == other.block_offset
            && self.flags == other.flags
    }

    /// 記述子の閲覧用文字列。
    /// 型名、サイズ類、保持フラグ、整合性（2 なら MUTABLE、それ以外は STATIC）。
    pub fn viewer_strings(&self) -> Vec<String> {
        let keep = self.flags & 1 != 0;
        let consistency = if self.flags & 6 == 2 { "MUTABLE" } else { "STATIC" };
        vec![
            format!("        m_uiType = {}", agd_type_name(self.descriptor_type)),
            format!("        m_uiUnitSize = {}", self.unit_size),
            format!("        m_uiTotalSize = {}", self.total_size),
            format!("        m_uiStride = {}", self.stride),
            format!("        m_uiBlockIndex = {}", self.block_index),
            format!("        m_uiBlockOffset = {}", self.block_offset),
            format!("        Keep = {}", keep),
            format!("        Consistency = {}", consistency),
        ]
    }
}

/// AGD データブロック。
#[derive(Clone, Debug, PartialEq)]
pub struct AgdDataBlock {
    /// 圧縮データ本体
    pub compressed_data: Vec<u8>,
    /// データのバイト数
    pub size: u32,
    /// 論理サイズ
    pub logical_size: u32,
    /// 配列長
    pub array_length: i32,
    /// フラグ
    pub flag: bool,
    /// 閲覧用ラベル（データポインタの文字列表現）
    pub block_label: String,
}

impl Default for AgdDataBlock {
    fn default() -> Self {
        Self::create_object()
    }
}

impl AgdDataBlock {
    /// 生成ファクトリ。空データ（共有の空番兵相当）、各サイズ 0、フラグ偽。
    pub fn create_object() -> Self {
        Self {
            compressed_data: Vec::new(),
            size: 0,
            logical_size: 0,
            array_length: 0,
            flag: false,
            block_label: "NULL".to_string(),
        }
    }

    /// データブロックの等価比較。サイズが違えば偽、
    /// そうでなければバイト列の比較結果が 0 （一致）なら真。
    pub fn is_equal_to(&self, other: &AgdDataBlock) -> bool {
        if self.size != other.size {
            return false;
        }
        self.compressed_data == other.compressed_data
    }

    /// データブロックの閲覧用文字列（サイズとポインタ表現の 2 項目）。
    pub fn viewer_strings(&self) -> Vec<String> {
        vec![
            format!("        m_uiDataBlockSize = {}", self.size),
            format!("        m_pucDataBlock = {}", self.block_label),
        ]
    }
}

/// データストリーム記述子の配列。要素は 28 バイト固定。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgdEntryArray {
    /// 記述子の並び
    pub entries: Vec<AgdStreamEntry>,
}

impl AgdEntryArray {
    /// 配列の再構築。新しい件数で作り直し、旧要素を先頭から複写して
    /// 旧配列を手放す。件数は新しい件数になる。
    pub fn resize(&mut self, new_count: usize) {
        let old = std::mem::take(&mut self.entries);
        let mut new_entries = vec![AgdStreamEntry::default(); new_count];
        let copy_count = old.len().min(new_count);
        new_entries[..copy_count].copy_from_slice(&old[..copy_count]);
        self.entries = new_entries;
    }
}

/// 追加ジオメトリデータ全体。
#[derive(Clone, Debug, PartialEq)]
pub struct AdditionalGeometryData {
    /// 頂点数
    pub vertex_count: u16,
    /// データストリーム数
    pub data_stream_count: u32,
    /// データストリーム記述子の配列
    pub entries: Vec<AgdStreamEntry>,
    /// データブロックの配列（なし = 空スロット）
    pub blocks: Vec<Option<AgdDataBlock>>,
}

impl Default for AdditionalGeometryData {
    fn default() -> Self {
        Self::new()
    }
}

impl AdditionalGeometryData {
    /// コンストラクタ。全フィールド 0、配列は空。
    pub fn new() -> Self {
        Self {
            vertex_count: 0,
            data_stream_count: 0,
            entries: Vec::new(),
            blocks: Vec::new(),
        }
    }

    /// 等価比較。基底の同一性シーム (`base_same`) が偽なら即座に偽。
    /// 頂点数とストリーム数を比べ、各記述子を順に比べ、
    /// 最後にブロック対を比べる（片方だけ空なら偽）。
    pub fn is_equal_to(&self, other: &AdditionalGeometryData, base_same: bool) -> bool {
        if !base_same {
            return false;
        }
        if self.vertex_count != other.vertex_count
            || self.data_stream_count != other.data_stream_count
        {
            return false;
        }
        for ui in 0..self.data_stream_count as usize {
            if !self.entries[ui].is_equal(&other.entries[ui]) {
                return false;
            }
        }
        let size = self.blocks.len();
        for ui in 0..size {
            let block = &self.blocks[ui];
            let other_block = &other.blocks[ui];
            match (block, other_block) {
                (None, Some(_)) => return false,
                (Some(_), None) => return false,
                (Some(b), Some(ob)) => {
                    if !b.is_equal_to(ob) {
                        return false;
                    }
                }
                (None, None) => {}
            }
        }
        true
    }

    /// 閲覧用文字列。基底項目は呼び出し側シームで先に追加される。
    /// 記述子とブロックを添字付きで列挙し、空ブロックは
    /// サイズ 0 と NULL の 2 項目で表す。
    pub fn viewer_strings(&self) -> Vec<String> {
        let mut out = Vec::new();
        out.push("NiAdditionalGeometryData".to_string());
        out.push(format!("m_usVertexCount = {}", self.vertex_count));
        out.push(format!("m_uiDataStreamCount = {}", self.data_stream_count));
        for ui in 0..self.data_stream_count as usize {
            out.push(format!("    DataStream Index = {}", ui));
            out.extend(self.entries[ui].viewer_strings());
        }
        out.push(format!("m_aDataBlocks.GetSize() = {}", self.blocks.len()));
        for ui in 0..self.blocks.len() {
            out.push(format!("    DataBlock Index = {}", ui));
            match &self.blocks[ui] {
                Some(block) => out.extend(block.viewer_strings()),
                None => {
                    out.push("        m_uiDataBlockSize = 0".to_string());
                    out.push("        m_pucDataBlock = NULL".to_string());
                }
            }
        }
        out
    }
}

/// 7 引数の内部実装オブジェクトを保持する外殻（pimpl 構築）。
pub struct AgdPimplObject {
    /// 内部実装（7 つの引数を保持）
    pub inner: Box<AgdPimplInner>,
}

/// pimpl の内部実装。
pub struct AgdPimplInner {
    /// 構築引数 7 つ
    pub args: [i32; 7],
}

impl AgdPimplObject {
    /// 7 引数で内部実装を構築して保持する。
    pub fn new(a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32) -> Self {
        Self {
            inner: Box::new(AgdPimplInner {
                args: [a1, a2, a3, a4, a5, a6, a7],
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_sizes_by_family() {
        let mut out = Vec::new();
        get_component_sizes(4, &mut out);
        get_component_sizes(17, &mut out);
        get_component_sizes(29, &mut out);
        get_component_sizes(0, &mut out);
        get_component_sizes(33, &mut out);
        assert_eq!(out, vec![4, 2, 1]);
    }

    #[test]
    fn block_equality_uses_size_then_bytes() {
        let mut a = AgdDataBlock::create_object();
        a.compressed_data = vec![1, 2, 3];
        a.size = 3;
        let mut b = a.clone();
        assert!(a.is_equal_to(&b));
        b.compressed_data[1] = 9;
        assert!(!a.is_equal_to(&b));
        b.size = 4;
        assert!(!a.is_equal_to(&b));
    }

    #[test]
    fn object_equality_checks_blocks_presence() {
        let mut a = AdditionalGeometryData::new();
        a.vertex_count = 3;
        a.blocks = vec![None];
        let b = a.clone();
        assert!(a.is_equal_to(&b, true));
        let mut c = a.clone();
        c.blocks = vec![Some(AgdDataBlock::create_object())];
        assert!(!a.is_equal_to(&c, true));
        assert!(!a.is_equal_to(&b, false));
    }

    #[test]
    fn entry_array_resize_preserves_prefix() {
        let mut array = AgdEntryArray::default();
        array.entries = vec![
            AgdStreamEntry { descriptor_type: 1, ..Default::default() },
            AgdStreamEntry { descriptor_type: 2, ..Default::default() },
        ];
        array.resize(3);
        assert_eq!(array.entries.len(), 3);
        assert_eq!(array.entries[0].descriptor_type, 1);
        assert_eq!(array.entries[2].descriptor_type, 0);
    }

    #[test]
    fn descriptor_viewer_names() {
        let mut e = AgdStreamEntry::default();
        e.descriptor_type = 30;
        e.flags = 1 | 2;
        let lines = e.viewer_strings();
        assert_eq!(lines[0], "        m_uiType = AGD_NITYPE_BLEND2");
        assert!(lines.iter().any(|l| l.contains("MUTABLE")));
        assert!(lines.iter().any(|l| l.contains("Keep = true")));
    }

    #[test]
    fn pimpl_stores_seven_args() {
        let obj = AgdPimplObject::new(1, 2, 3, 4, 5, 6, 7);
        assert_eq!(obj.inner.args, [1, 2, 3, 4, 5, 6, 7]);
    }
}
