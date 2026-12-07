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
    /// 値 70（コンストラクタで 0 初期化）。
    pub v70: u32,
    /// 値 74（コンストラクタで 0 初期化）。
    pub v74: u32,
    /// 値 78（コンストラクタで 0 初期化）。
    pub v78: u16,
    /// 値 7a（コンストラクタ本体で 0 代入）。
    pub v7a: u16,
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

/// ストリップデータを作る。値 70・74・78 を初期化子で 0 にし、
/// 本体で 7a を 0 にする（トレースどおりの代入先）。
pub fn new_strip_data() -> StripData {
    let mut d = StripData::default();
    d.v70 = 0;
    d.v74 = 0;
    d.v78 = 0;
    d.v7a = 0;
    d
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
/// 埋め値は +0x80 の u16（読込で f80 に入る値そのもの）から読む。
pub fn reset_entry(d: &mut StripData, index: usize) {
    let f = d.f80 as u32;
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

/// 内側の値を読む。外側エントリのデータ列から、スロット inner の
/// +0x7c にある f32 を読む（スロット stride は 0x84）。
pub fn inner_value(entry_data: &[u8], inner: u16) -> f32 {
    let off = inner as usize * 0x84 + 0x7c;
    f32::from_le_bytes(entry_data[off..off + 4].try_into().unwrap())
}

/// 内側の値を読む（末尾版）。外側エントリのデータ列から、スロット
/// inner の +0x80 にある f32 を読む（スロット stride は 0x84）。
pub fn inner_value_tail(entry_data: &[u8], inner: u16) -> f32 {
    let off = inner as usize * 0x84 + 0x80;
    f32::from_le_bytes(entry_data[off..off + 4].try_into().unwrap())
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

/// ストリップを複製する。まず基本複製（シーム）を呼び、そのあと
/// 4 フィールドを写し、エントリ列を確保して各エントリのフィールドと
/// データを写す。データ確保量は v10*0x84、コピー量は v04*0x84。
/// 件数は基本部の +0x08 件数フィールド由来で、移植側では entries の
/// 長さがその表現になる。
pub fn clone_strip(src: &StripData, dest: &mut StripData, base_copy_calls: &mut usize) {
    *base_copy_calls += 1;
    dest.f80 = src.f80;
    dest.f84 = src.f84;
    dest.f88 = src.f88;
    dest.f8c = src.f8c;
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
    let mut seam = 0usize;
    clone_strip(src, &mut d, &mut seam);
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

/// ストリップを保存する。まず基本保存（シーム）を呼び、そのあと
/// 書いたバイト数を累計しながら 4 フィールドを書く（2・4・4・1 バイト）。
pub fn save_strip(d: &StripData, base_save_calls: &mut usize) -> (Vec<u8>, usize) {
    *base_save_calls += 1;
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

/// 表示用文字列列を作る。まず基本列（シームで渡される基本クラスの
/// 文字列列）を入れ、そのあと型名ヘッダと 4 フィールドを追加する。
/// 各要素は整形ヘルパーがラベル文字列を受けて作る形で、書式は
/// ヘルパー側の定数どおり: ヘッダは「--- 名前 ---」、+0x80 の u16 は
/// 「ラベル = 値」、+0x84・+0x88 の浮動小数は C の %g 書式
/// （保存形はビット列の u32 なので読み戻してから整形する）、
/// +0x8c のバイトは 0 かどうかで true / false の文字列になる。
pub fn append_strip_strings(d: &StripData, base_strings: &[String], rtti_name: &str) -> Vec<String> {
    let mut out = base_strings.to_vec();
    out.push(format!("--- {} ---", rtti_name));
    out.push(format!("usMaxPointCount = {}", d.f80));
    out.push(format!("fStartCapSize = {}", format_viewer_float_g(f32::from_bits(d.f84))));
    out.push(format!("fEndCapSize = {}", format_viewer_float_g(f32::from_bits(d.f88))));
    out.push(format!("bDoZPrePass = {}", if d.f8c != 0 { "true" } else { "false" }));
    out
}

/// 浮動小数点数を C の %g 書式（有効数字 6 桁、末尾ゼロ除去、
/// 指数は符号付き 3 桁最小）へ変換する。
fn format_viewer_float_g(value: f32) -> String {
    let value = value as f64;
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0".to_string()
        } else {
            "0".to_string()
        };
    }
    if !value.is_finite() {
        return format!("{}", value);
    }
    let scientific = format!("{:.5e}", value);
    let (mantissa_text, exponent_text) = scientific
        .split_once('e')
        .expect("scientific notation contains exponent");
    let exponent: i32 = exponent_text.parse().expect("exponent is numeric");
    if (-4..6).contains(&exponent) {
        let decimals = (5 - exponent) as usize;
        let fixed = format!("{:.*}", decimals, value);
        trim_format_trailing_zeros(fixed)
    } else {
        let mantissa = trim_format_trailing_zeros(mantissa_text.to_string());
        let sign = if exponent < 0 { "-" } else { "+" };
        format!("{}e{}{:03}", mantissa, sign, exponent.abs())
    }
}

/// 固定小数文字列の末尾ゼロと小数点を除去する。
fn trim_format_trailing_zeros(text: String) -> String {
    if text.contains('.') {
        let trimmed = text.trim_end_matches('0').trim_end_matches('.');
        trimmed.to_string()
    } else {
        text
    }
}

/// 型情報オブジェクトへの参照を返す（静的 RTTI オブジェクトそのもの）。
pub fn strip_rtti() -> &'static crate::rtti_objects::RttiObject {
    &crate::rtti_objects::BS_STRIP_P_SYS_DATA_RTTI
}
