//! 文字列フィールド取得とコピーの下書き群。空文字列センチネルはシーム定数で受ける。

/// 00561500 / 00562c30 / 00565110 共通形: フィールドが null ならセンチネル（空文字列）を返し、
/// 非 null ならその値を返す。フィールドのオフセットは型ごとに異なるが計算は同一。
pub fn field_or_sentinel<'a>(field: Option<&'a str>, sentinel: &'a str) -> &'a str {
    match field {
        Some(s) => s,
        None => sentinel,
    }
}

/// 00562d30: ポインタが非 null ならシーム経由で解放し、その後ポインタと 2 つの u16 を
/// 原典の代入順（ポインタ→unk1E→unk1C）で 0 にする。
pub struct StringHolder2d30 {
    pub ptr: usize,
    pub len16: u16,
    pub cap16: u16,
}
pub fn clear_string_2d30(h: &mut StringHolder2d30, deallocate: &mut dyn FnMut(usize)) {
    if h.ptr != 0 {
        deallocate(h.ptr);
    }
    h.ptr = 0;
    h.cap16 = 0;
    h.len16 = 0;
}

/// 00562ca0: 初期化。文字列をクリア（解放シーム付き）し、3 フィールドを 0 にする。
/// コンストラクタ側の初期値: 第2フィールド=0x32、第6フィールド(バイト)=1、それ以外 0、
/// その後 Init を呼ぶ。ここでは Init 部分を表す。
pub struct Holder2ca0 {
    pub f00: i32,
    pub f04: i32,
    pub f08: i32,
    pub b0c: u8,
    pub f10: i32,
    pub b14: u8,
    pub string_ptr: usize,
    pub f20: i32,
    pub f24: i32,
    pub ptr28: usize,
}
impl Holder2ca0 {
    /// コンストラクタ全体: 初期値代入の後に Init（文字列クリア＋末尾 3 フィールド 0）。
    pub fn new(deallocate: &mut dyn FnMut(usize)) -> Self {
        let mut h = Holder2ca0 {
            f00: 0,
            f04: 0x32,
            f08: 0,
            b0c: 0,
            f10: 0,
            b14: 1,
            string_ptr: 0,
            f20: 0,
            f24: 0,
            ptr28: 0,
        };
        h.init(deallocate);
        h
    }
    pub fn init(&mut self, deallocate: &mut dyn FnMut(usize)) {
        if self.string_ptr != 0 {
            deallocate(self.string_ptr);
        }
        self.string_ptr = 0;
        self.f20 = 0;
        self.f24 = 0;
        self.ptr28 = 0;
    }
}

/// 00562c40: ソースから 6 フィールドをコピーし、文字列フィールド（null ならセンチネル）を
/// シームで自らの文字列へ設定し、最後に 2 フィールドをコピーする。順序は原典どおり。
pub struct Copy62c40 {
    pub f00: i32,
    pub f04: i32,
    pub f08: i32,
    pub f0c: i32,
    pub f10: i32,
    pub f14: i32,
    pub string_field: Option<usize>,
    pub f20: i32,
    pub f24: i32,
}
pub fn copy_from_62c40(
    dst: &mut Copy62c40,
    src: &Copy62c40,
    sentinel: usize,
    set_string: &mut dyn FnMut(usize),
) {
    dst.f00 = src.f00;
    dst.f04 = src.f04;
    dst.f08 = src.f08;
    dst.f0c = src.f0c;
    dst.f10 = src.f10;
    dst.f14 = src.f14;
    let value = src.string_field.unwrap_or(sentinel);
    set_string(value);
    dst.string_field = src.string_field;
    dst.f20 = src.f20;
    dst.f24 = src.f24;
}

/// 00562d60: buffer を空にし、first, 区切り1, second, 区切り1, third, 区切り1, fourth,
/// 区切り2, fifth の順に連結（連結は容量 260 の追記シームでモデル化）し、結果を出力シームへ
/// 渡して true を返す。区切り文字列 2 件は同定不能のためシーム引数。
pub fn join_name_2d60(
    parts: [&str; 5],
    sep1: &str,
    sep2: &str,
    output: &mut dyn FnMut(&str),
) -> bool {
    let mut buffer = String::new();
    buffer.push_str(parts[0]);
    buffer.push_str(sep1);
    buffer.push_str(parts[1]);
    buffer.push_str(sep1);
    buffer.push_str(parts[2]);
    buffer.push_str(sep1);
    buffer.push_str(parts[3]);
    buffer.push_str(sep2);
    buffer.push_str(parts[4]);
    output(&buffer);
    true
}
