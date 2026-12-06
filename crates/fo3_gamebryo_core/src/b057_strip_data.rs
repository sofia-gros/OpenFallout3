//! ストリップ粒子データまわりの下書き。
//!
//! エントリのオフセット計算、リセット、複製、読込・保存を
//! 台帳トレースの計算順序どおりに実装する。エントリ stride は 32、
//! スロット stride は 0x84。

/// ストリップエントリ。
#[derive(Clone, Debug, PartialEq)]
pub struct StripEntry {
    /// データへのオフセット（ポインタの代用）。
    pub data_offset: usize,
    /// 値 04。
    pub v04: u16,
    /// 値 06。
    pub v06: u16,
    /// 値 08。
    pub v08: u32,
    /// 値 0c。
    pub v0c: u32,
    /// 値 10（容量）。
    pub v10: u32,
    /// 値 14（カーソル、符号付き）。
    pub v14: i32,
    /// 値 18。
    pub v18: u32,
    /// 値 1c。
    pub v1c: f32,
    /// 実データ。
    pub data: Vec<u8>,
}
impl Default for StripEntry {
    fn default() -> Self {
        Self {
            data_offset: 0,
            v04: 0,
            v06: 0,
            v08: 0,
            v0c: 0,
            v10: 0,
            v14: 0,
            v18: 0,
            v1c: 0.0,
            data: Vec::new(),
        }
    }
}

/// ストリップデータ本体。
#[derive(Clone, Debug, Default)]
pub struct StripData {
    /// エントリ列（0x7c 先のテーブルの代用）。
    pub entries: Vec<StripEntry>,
    /// フィルタ値。
    pub filter_value: u32,
    /// 最大点数。
    pub max_point_count: u16,
    /// 開始キャップサイズ。
    pub start_cap_size: f32,
    /// 終了キャップサイズ。
    pub end_cap_size: f32,
    /// Z プリパスフラグ。
    pub do_z_prepass: bool,
    /// エントリ総数（50 番地相当）。
    pub total_entries: u16,
    /// フィールド 80。
    pub f80: u16,
    /// フィールド 84。
    pub f84: u32,
    /// フィールド 88。
    pub f88: u32,
    /// フィールド 8c。
    pub f8c: u8,
}

/// ストリップデータを作る。3 つのポインタ系フィールドと 7a を 0 にする。
pub fn new_strip_data() -> StripData {
    StripData::default()
}

/// 等価判定。基本等価シームと 4 フィールドが全て一致すれば真。
pub fn strip_is_equal(a: &StripData, base_equal: bool, b: &StripData) -> bool {
    base_equal
        && b.max_point_count == a.max_point_count
        && b.start_cap_size == a.start_cap_size
        && b.end_cap_size == a.end_cap_size
        && b.do_z_prepass == a.do_z_prepass
}

/// エントリをリセットする。代入順序はトレースどおり。
pub fn reset_entry(d: &mut StripData, index: usize) {
    let f = d.filter_value;
    let e = &mut d.entries[index];
    e.v04 = 0;
    e.v06 = 0;
    e.v10 = f;
    e.v1c = -f32::MAX;
    e.v14 = -1;
    e.v18 = 0;
    e.v0c = f;
    e.v08 = f;
}

/// バイト列からエントリの u16 を読む。オフセットは 基底 + 4 + index*32。
pub fn entry_u16(bytes: &[u8], index: u16) -> u16 {
    let off = 4 + index as usize * 32;
    u16::from_le_bytes([bytes[off], bytes[off + 1]])
}

/// バイト列からエントリの f32 を読む。オフセットは 基底 + 0x1c + index*32。
pub fn entry_f32(bytes: &[u8], index: u16) -> f32 {
    let off = 0x1c + index as usize * 32;
    f32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

/// スロットデータのオフセット。テーブル[table].data + slot*0x84。
pub fn slot_data_offset(d: &StripData, table_index: u16, slot_index: u16) -> usize {
    d.entries[table_index as usize].data_offset + slot_index as usize * 0x84
}

/// 内側の値を読む。外側エントリのスロット列の値。
pub fn inner_value(slots: &[Vec<f32>], outer: u16, inner: u16) -> f32 {
    slots[outer as usize][inner as usize]
}

/// 要素フィールドのオフセット。外側ポインタ + inner*0x84 + 0xc。
pub fn element_field_offset(outer_offsets: &[usize], outer: u16, inner: u16) -> usize {
    outer_offsets[outer as usize] + inner as usize * 0x84 + 0xc
}

/// 要素フィールドのオフセット（0x48 版）。
pub fn element_field_offset_48(outer_offsets: &[usize], outer: u16, inner: u16) -> usize {
    outer_offsets[outer as usize] + inner as usize * 0x84 + 0x48
}

/// 逆数を計算する。1.0 / ((u16 値) - 1.0)。読み位置は 基底 + (index<<5) + 6。
pub fn reciprocal_from_entry(bytes: &[u8], index: u16) -> f32 {
    let off = (index as usize) << 5;
    let v = u16::from_le_bytes([bytes[off + 6], bytes[off + 7]]);
    1.0 / (v as f32 - 1.0)
}

/// 記録を取り出す結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopOutcome {
    /// リング側で取り出し、カウンタへの参照を返す経路。
    Ring,
    /// 末尾と入れ替える経路。
    Swapped,
    /// 末尾そのものだった経路。
    LastOnly,
}

/// 記録を取り出す。件数が 1 より多ければカーソルを進めて件数と
/// カウンタを減らす。そうでなければ末尾を詰める処理（シーム）後に
/// 必要なら末尾エントリと入れ替える。
pub fn pop_record(d: &mut StripData, index: u32, remove_seam_calls: &mut usize) -> PopOutcome {
    let idx = index as u16 as usize;
    if d.entries[idx].v04 > 1 {
        let modulus = d.entries[idx].v10 as i32;
        let mut r = (d.entries[idx].v14 + 1) % modulus;
        if r < 0 {
            r += modulus;
        }
        d.entries[idx].v14 = r;
        d.entries[idx].v04 -= 1;
        d.entries[idx].v0c = d.entries[idx].v0c.wrapping_sub(1);
        return PopOutcome::Ring;
    }
    let last = (d.total_entries - 1) as usize;
    *remove_seam_calls += 1;
    if idx != last {
        d.entries.swap(idx, last);
        return PopOutcome::Swapped;
    }
    PopOutcome::LastOnly
}

/// ストリップを複製する。基本複製のあと 4 フィールドを写し、
/// エントリ列を確保して各エントリのフィールドとデータを写す。
/// データ確保量は v10*0x84、コピー量は v04*0x84。
pub fn clone_strip(src: &StripData, dest: &mut StripData) {
    dest.f80 = src.f80;
    dest.f84 = src.f84;
    dest.f88 = src.f88;
    dest.f8c = src.f8c;
    let n = src.max_point_count as usize;
    // 注: トレースでは件数はフィールド 08（ここでは総数として total_entries ではなく
    // 元の件数フィールド）を使う。ここでは entries の先頭 n 件を対象にする。
    let _ = n;
    let count = src.entries.len();
    let mut items = Vec::with_capacity(count);
    for e in &src.entries {
        let mut it = StripEntry::default();
        it.v1c = e.v1c;
        it.v04 = e.v04;
        it.v06 = e.v06;
        it.v0c = e.v0c;
        it.v08 = e.v08;
        it.v10 = e.v10;
        it.v14 = e.v14;
        it.v18 = e.v18;
        let alloc = e.v10 as usize * 0x84;
        let copy_len = (e.v04 as usize * 0x84).min(e.data.len());
        let mut data = vec![0u8; alloc];
        data[..copy_len].copy_from_slice(&e.data[..copy_len]);
        it.data = data;
        items.push(it);
    }
    dest.entries = items;
}

/// 新しいストリップを作って複製する。
pub fn make_clone_strip(src: &StripData) -> StripData {
    let mut d = StripData::default();
    clone_strip(src, &mut d);
    d
}

/// ストリップを読み込む。4 フィールドを読んでから件数分のエントリを
/// 初期値で作る。各エントリのデータ確保量は f80*0x84。
pub fn load_strip(bytes: &[u8], entry_count: u16) -> StripData {
    let mut d = StripData::default();
    d.f80 = u16::from_le_bytes([bytes[0], bytes[1]]);
    d.f84 = u32::from_le_bytes(bytes[2..6].try_into().unwrap());
    d.f88 = u32::from_le_bytes(bytes[6..10].try_into().unwrap());
    d.f8c = bytes[10];
    let mut entries = Vec::new();
    for _ in 0..entry_count {
        let mut e = StripEntry::default();
        e.data = vec![0u8; d.f80 as usize * 0x84];
        e.v04 = 0;
        e.v06 = 0;
        e.v10 = d.f80 as u32;
        e.v1c = f32::NEG_INFINITY;
        e.v14 = -1;
        e.v18 = 0;
        e.v0c = d.f80 as u32;
        e.v08 = d.f80 as u32;
        entries.push(e);
    }
    d.entries = entries;
    d
}

/// ストリップを保存する。書いたバイト数を累計しながら 4 フィールドを書く。
pub fn save_strip(d: &StripData) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut written = 0usize;
    out.extend_from_slice(&d.f80.to_le_bytes());
    written += 2;
    out.extend_from_slice(&d.f84.to_le_bytes());
    written += 4;
    out.extend_from_slice(&d.f88.to_le_bytes());
    written += 4;
    out.push(d.f8c);
    written += 1;
    (out, written)
}

/// 表示用文字列列を作る。基本列シームのあと型名と 4 フィールドを追加する。
pub fn append_strip_strings(d: &StripData, rtti_name: &str) -> Vec<String> {
    vec![
        rtti_name.to_string(),
        format!("m80 = {}", d.f80),
        format!("m84 = {}", d.f84),
        format!("m88 = {}", d.f88),
        format!("m8c = {}", d.f8c),
    ]
}

/// 型情報への参照を返す（大域オブジェクトの代用として静的文字列を返す）。
pub fn strip_rtti_name() -> &'static str {
    "BSStripPSysData"
}
