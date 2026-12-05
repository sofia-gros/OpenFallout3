//! 小さなフラグ述語・符号判定・連鎖フラグ参照のモデル。
//!
//! 本モジュールは、追加データリストとは無関係な素の所有者構造体に
//! 属する、数命令だけの小さなメソッド群を集めたものである。群ごとに
//! 所有者も読み取るフィールドも異なるため、所有者ごとに小さな構造体
//! としてモデル化する。各メソッドの計算要素は実バイナリで確認した
//! ものだけであり、群の形を兄弟行から推測してはいない。
//!
//! DWORD フラグ群: 所有者の +0x8 にある DWORD の指定ビットを
//! 0 か 1 で返す。存在フラグによる門やリスト走査は無く、
//! その DWORD を読むだけである。
//!
//! 反転バイトフラグ群: 所有者の指定バイトオフセットにあるバイトの
//! ビット 0 を反転して返す (格納ビットが 0 なら 1、1 なら 0)。
//! バイトの他のビットは結果に影響しない。対になる設定群は引数と
//! 格納ビットが反転の関係にある: 引数が真なら格納ビット 0 を落とし、
//! 引数が偽なら格納ビット 0 を立てる。したがって設定後に読み取ると
//! 引数そのものが返る。設定はビット 0 だけに触れ、同じバイトの
//! 残りのビットは保存される。
//!
//! バイトビット群: 指定バイトの指定ビットを 0 か 1 で返す。
//! 反転はしない。
//!
//! 符号判定群: 指定 DWORD を符号付きとして 0 と比べ、
//! 正なら 1、負なら 1、それ以外 (0 を含む) は 0 を返す。
//! ちょうど 0 の場合は正・負どちらの判定も 0 である。
//!
//! カウンタ歩進群: 符号判定群と同じ所有者のカウンタ DWORD を
//! 1 歩だけ動かす。0 から遠ざかる歩進は、負なら -1、正と 0 なら
//! +1 する (0 は +1 側に倒れる)。0 へ近づく歩進は、負なら +1、
//! 正なら -1、0 ならそのままである。加減は 32 ビットの
//! 符号付き加算そのもので、端点では回り込む。
//!
//! カウンタ減衰群: カウンタが正なら警告呼び出しだけを行って
//! 値は格納せずそのまま返し、0 以下なら -1 して格納し新しい
//! 値を返す。警告の呼び出し先は実バイナリでは何もしない
//! スタブ (xor eax,eax; ret) であり、観測できる効果は無い。
//!
//! 浮動小数経由の絶対値群: カウンタを単精度浮動小数に変換し
//! (この変換で 2^24 以上の値は最も近い浮動小数へ丸められる)、
//! 絶対値を取ってから整数へ戻して格納する。整数への変換は
//! 値が整数であるため正確だが、2147483648.0 以上では
//! 変換ヘルパーの不定値 0x80000000 になる。
//!
//! ノード連鎖述語群: ノード連鎖を先頭から走査し、指定の種別を
//! 持ち、かつ保持者フラグのビット 22 が落ちているアイテムが
//! あれば真を返す。先頭ノードが空 (アイテムも後続も無い) なら
//! 走査せず偽を返す。アイテムの保持者は種別が一致した場合に
//! 無条件に参照される (保持者が不在の場合は原典でも成立しない
//! ため、モデルでは保持者のフラグ DWORD そのものを保持する)。
//!
//! 連鎖フラグ参照群: 所有者の +0x14 が指す保持者の +0x58 にある
//! DWORD の指定ビットを調べ、ビットが立っていれば 0 を返し、
//! 落ちていれば所有者自身の指定 DWORD を返す。保持者は無条件に
//! 参照される (保持者が不在の場合は原典でも成立しないため、
//! モデルでは保持者のフラグ DWORD そのものを保持する)。

/// 格納バイトのビット 0 を反転して返す (反転バイトフラグ群の読み取り要素)。
fn inverted_bit_0(byte: u8) -> u32 {
    (!byte & 1) as u32
}

/// 反転バイトフラグ群の設定要素: 引数が真ならビット 0 を落とし、
/// 引数が偽ならビット 0 を立てる。他のビットは保存される。
fn apply_inverted_bit_0(byte: &mut u8, enabled: bool) {
    if enabled {
        *byte &= 0xFE;
    } else {
        *byte |= 1;
    }
}

/// +0x8 にフラグ DWORD を持つ所有者 (DWORD フラグ群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DwordFlagSet {
    /// +0x8 の DWORD そのもの。
    flags: u32,
}

impl DwordFlagSet {
    /// フラグ DWORD をそのまま格納して構築する。
    pub fn new(flags: u32) -> Self {
        Self { flags }
    }

    /// 格納されているフラグ DWORD を返す。
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// フラグ DWORD のビット 6 を 0 か 1 で返す。
    pub fn flag_bit_6(&self) -> u8 {
        ((self.flags >> 6) & 1) as u8
    }

    /// フラグ DWORD のビット 9 を 0 か 1 で返す
    /// (手書き残余群・第 3 弾)。
    pub fn flag_bit_9(&self) -> u8 {
        ((self.flags >> 9) & 1) as u8
    }

    /// フラグ DWORD のビット 17 を 0 か 1 で返す。
    pub fn flag_bit_17(&self) -> u8 {
        ((self.flags >> 17) & 1) as u8
    }

    /// フラグ DWORD のビット 25 を 0 か 1 で返す。
    pub fn flag_bit_25(&self) -> u8 {
        ((self.flags >> 25) & 1) as u8
    }

    /// フラグ DWORD のビット 30 を 0 か 1 で返す。
    pub fn flag_bit_30(&self) -> u8 {
        ((self.flags >> 30) & 1) as u8
    }
}

/// +0xBC に反転フラグバイトを持つ所有者 (反転バイトフラグ群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InvertedFlagByteBc {
    /// +0xBC のバイトそのもの。
    byte: u8,
}

impl InvertedFlagByteBc {
    /// フラグバイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// 格納されているフラグバイトを返す。
    pub fn byte(&self) -> u8 {
        self.byte
    }

    /// 格納ビット 0 を反転して返す (格納 0 なら 1、格納 1 なら 0)。
    pub fn inverted_bit_0(&self) -> u32 {
        inverted_bit_0(self.byte)
    }

    /// 引数が真なら格納ビット 0 を落とし、偽なら立てる (反転の設定)。
    pub fn set_inverted_bit_0(&mut self, enabled: bool) {
        apply_inverted_bit_0(&mut self.byte, enabled);
    }
}

/// +0xA0 に反転フラグバイトを持つ所有者 (反転バイトフラグ群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InvertedFlagByteA0 {
    /// +0xA0 のバイトそのもの。
    byte: u8,
}

impl InvertedFlagByteA0 {
    /// フラグバイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// 格納されているフラグバイトを返す。
    pub fn byte(&self) -> u8 {
        self.byte
    }

    /// 格納ビット 0 を反転して返す (格納 0 なら 1、格納 1 なら 0)。
    pub fn inverted_bit_0(&self) -> u32 {
        inverted_bit_0(self.byte)
    }

    /// 引数が真なら格納ビット 0 を落とし、偽なら立てる (反転の設定)。
    pub fn set_inverted_bit_0(&mut self, enabled: bool) {
        apply_inverted_bit_0(&mut self.byte, enabled);
    }
}

/// +0x80 にフラグバイトを持つ所有者 (バイトビット群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteFlagAt80 {
    /// +0x80 のバイトそのもの。
    byte: u8,
}

impl ByteFlagAt80 {
    /// フラグバイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// フラグバイトのビット 2 を 0 か 1 で返す。
    pub fn bit_2(&self) -> u32 {
        ((self.byte >> 2) & 1) as u32
    }
}

/// +0x28 にフラグバイトを持つ所有者 (バイトビット群と反転読み取り)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteFlagsAt28 {
    /// +0x28 のバイトそのもの。
    byte: u8,
}

impl ByteFlagsAt28 {
    /// フラグバイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// フラグバイトのビット 5 を 0 か 1 で返す。
    pub fn bit_5(&self) -> i32 {
        ((self.byte >> 5) & 1) as i32
    }

    /// フラグバイトのビット 6 を 0 か 1 で返す。
    pub fn bit_6(&self) -> i32 {
        ((self.byte >> 6) & 1) as i32
    }

    /// 格納ビット 0 を反転して返す (格納 0 なら 1、格納 1 なら 0)。
    pub fn inverted_bit_0(&self) -> i32 {
        inverted_bit_0(self.byte) as i32
    }
}

/// DWORD 列のインデックス 3 (+0xC) が正かどうかを 0 か 1 で返す
/// (符号判定群の自由関数形)。
pub fn dword_index_3_is_positive(values: &[i32]) -> i32 {
    (values[3] > 0) as i32
}

/// 0 から遠ざかる歩進の要素: 負なら -1、正と 0 なら +1 し、
/// 新しい値を返す。加減は回り込みありの 32 ビット加算である。
fn step_counter_away_from_zero(value: &mut i32) -> i32 {
    if *value < 0 {
        *value = value.wrapping_sub(1);
    } else {
        *value = value.wrapping_add(1);
    }
    *value
}

/// 0 へ近づく歩進の要素: 負なら +1、正なら -1、0 なら何もしない。
fn step_counter_toward_zero(value: &mut i32) {
    if *value < 0 {
        *value = value.wrapping_add(1);
    } else if *value > 0 {
        *value = value.wrapping_sub(1);
    }
}

/// 減衰の要素: 正なら格納せず現在の値をそのまま返し (原典では
/// 警告呼び出しが行われるが、呼び出し先は無動作のスタブである)、
/// 0 以下なら -1 して格納し新しい値を返す。
fn decay_counter(value: &mut i32) -> i32 {
    if *value > 0 {
        *value
    } else {
        *value = value.wrapping_sub(1);
        *value
    }
}

/// 浮動小数経由の絶対値の要素: 単精度への変換 (最も近い値へ
/// 丸める) → 絶対値 → 整数への変換。2147483648.0 以上では
/// 変換ヘルパーの不定値である最小値になる。
fn absolute_value_via_float(value: i32) -> i32 {
    let magnitude = (value as f32).abs();
    if magnitude >= 2_147_483_648.0 {
        i32::MIN
    } else {
        magnitude as i32
    }
}

/// +0xAC にカウンタ DWORD を持つ所有者 (符号判定群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CounterAtAc {
    /// +0xAC の DWORD (符号付きとして読む)。
    value: i32,
}

impl CounterAtAc {
    /// カウンタ値をそのまま格納して構築する。
    pub fn new(value: i32) -> Self {
        Self { value }
    }

    /// 格納されているカウンタ値を返す。
    pub fn value(&self) -> i32 {
        self.value
    }

    /// カウンタが正なら 1、そうでなければ 0 を返す。
    pub fn is_positive(&self) -> i32 {
        (self.value > 0) as i32
    }

    /// カウンタが負なら 1、そうでなければ 0 を返す。
    pub fn is_negative(&self) -> i32 {
        (self.value < 0) as i32
    }

    /// 0 から遠ざかる方向へ 1 歩進め、新しい値を返す。
    pub fn step_away_from_zero(&mut self) -> i32 {
        step_counter_away_from_zero(&mut self.value)
    }

    /// 0 へ近づく方向へ 1 歩進める (0 ならそのまま)。
    pub fn step_toward_zero(&mut self) {
        step_counter_toward_zero(&mut self.value);
    }

    /// 正なら値を変えずにそのまま返し、0 以下なら -1 して
    /// 新しい値を返す (減衰群)。
    pub fn decay(&mut self) -> i32 {
        decay_counter(&mut self.value)
    }

    /// 浮動小数を経由した絶対値を格納する。
    pub fn store_absolute_value_via_float(&mut self) {
        self.value = absolute_value_via_float(self.value);
    }
}

/// +0xA8 にカウンタ DWORD を持つ所有者 (符号判定群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CounterAtA8 {
    /// +0xA8 の DWORD (符号付きとして読む)。
    value: i32,
}

impl CounterAtA8 {
    /// カウンタ値をそのまま格納して構築する。
    pub fn new(value: i32) -> Self {
        Self { value }
    }

    /// 格納されているカウンタ値を返す。
    pub fn value(&self) -> i32 {
        self.value
    }

    /// カウンタが正かどうかを返す。
    pub fn is_positive(&self) -> bool {
        self.value > 0
    }

    /// カウンタが負なら 1、そうでなければ 0 を返す。
    pub fn is_negative(&self) -> i32 {
        (self.value < 0) as i32
    }

    /// 0 から遠ざかる方向へ 1 歩進める。
    pub fn step_away_from_zero(&mut self) {
        step_counter_away_from_zero(&mut self.value);
    }

    /// 0 へ近づく方向へ 1 歩進める (0 ならそのまま)。
    pub fn step_toward_zero(&mut self) {
        step_counter_toward_zero(&mut self.value);
    }

    /// 正なら値を変えずにそのまま返し、0 以下なら -1 して
    /// 新しい値を返す (減衰群)。
    pub fn decay(&mut self) -> i32 {
        decay_counter(&mut self.value)
    }

    /// 浮動小数を経由した絶対値を格納する。
    pub fn store_absolute_value_via_float(&mut self) {
        self.value = absolute_value_via_float(self.value);
    }
}

/// ノード連鎖の 1 ノードが持つアイテム (ノード連鎖述語群)。
///
/// アイテムの +0x14 が指す保持者が持つ +0x58 のフラグ DWORD は、
/// 保持者そのものが本モジュールの担当範囲外であるため、
/// その DWORD の値として保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChainItem {
    /// アイテムの +0xC の DWORD (種別、符号付きとして比べる)。
    kind: i32,
    /// 保持者の +0x58 のフラグ DWORD。
    holder_flags: u32,
}

impl ChainItem {
    /// 種別と保持者フラグ DWORD をそのまま格納して構築する。
    pub fn new(kind: i32, holder_flags: u32) -> Self {
        Self {
            kind,
            holder_flags,
        }
    }
}

/// ノード連鎖 (ノード連鎖述語群)。
///
/// 各ノードは +0x4 にアイテム (不在の場合もある) を持ち、
/// +0x8 のリンクで次のノードへつながる。モデルではノードの
/// 並びそのものを保持し、並びの続きがリンクの有無に対応する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeChain {
    /// 先頭から順に並んだ各ノードのアイテム。
    nodes: Vec<Option<ChainItem>>,
}

impl NodeChain {
    /// ノードの並びをそのまま格納して構築する。
    pub fn new(nodes: Vec<Option<ChainItem>>) -> Self {
        Self { nodes }
    }

    /// 種別 2 のアイテムで保持者ビット 22 が落ちているものが
    /// 連鎖内にあれば真を返す。
    pub fn has_kind_2_with_holder_bit_22_clear(&self) -> bool {
        self.scan_for_kind(2)
    }

    /// 種別 1 のアイテムで保持者ビット 22 が落ちているものが
    /// 連鎖内にあれば真を返す。
    pub fn has_kind_1_with_holder_bit_22_clear(&self) -> bool {
        self.scan_for_kind(1)
    }

    /// 種別 0 のアイテムで保持者ビット 22 が落ちているものが
    /// 連鎖内にあれば真を返す。
    pub fn has_kind_0_with_holder_bit_22_clear(&self) -> bool {
        self.scan_for_kind(0)
    }

    /// 走査の要素: 先頭ノードが空 (アイテムも後続も無い) なら
    /// 偽。そうでなければ先頭から順に調べ、種別が一致し保持者
    /// ビット 22 が落ちているアイテムで止まる。
    fn scan_for_kind(&self, kind: i32) -> bool {
        let Some((head, rest)) = self.nodes.split_first() else {
            return false;
        };
        if head.is_none() && rest.is_empty() {
            return false;
        }
        self.nodes.iter().any(|node| match node {
            Some(item) => {
                item.kind == kind && ((item.holder_flags >> 22) & 1) == 0
            }
            None => false,
        })
    }
}

/// 保持者への参照を持つ所有者 (連鎖フラグ参照群)。
///
/// +0x14 の保持者が持つ +0x58 のフラグ DWORD は、保持者そのものが
/// 本モジュールの担当範囲外であるため、その DWORD の値として保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChainedFlagRef {
    /// 所有者の +0x0 の DWORD。
    first_dword: u32,
    /// 所有者の +0x8 の DWORD。
    third_dword: u32,
    /// 保持者の +0x58 のフラグ DWORD。
    holder_flags: u32,
}

impl ChainedFlagRef {
    /// 3 つの DWORD をそのまま格納して構築する。
    pub fn new(first_dword: u32, third_dword: u32, holder_flags: u32) -> Self {
        Self {
            first_dword,
            third_dword,
            holder_flags,
        }
    }

    /// 保持者フラグのビット 8 が立っていれば 0 を返し、
    /// 落ちていれば所有者の +0x0 の DWORD を符号付きで返す。
    pub fn dword_at_0_gated_by_holder_bit_8(&self) -> i32 {
        if (self.holder_flags >> 8) & 1 == 1 {
            0
        } else {
            self.first_dword as i32
        }
    }

    /// 保持者フラグのビット 7 が立っていれば 0 を返し、
    /// 落ちていれば所有者の +0x8 の DWORD を返す。
    pub fn dword_at_8_gated_by_holder_bit_7(&self) -> u32 {
        if (self.holder_flags >> 7) & 1 == 1 {
            0
        } else {
            self.third_dword
        }
    }
}

/// +0xA にフラグバイトを持つ所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagByteAtA {
    /// +0xA のバイトそのもの。
    byte: u8,
}

impl FlagByteAtA {
    /// フラグバイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// バイトのビット 0 を 0 か 1 で返す。他のビットは影響しない。
    pub fn bit_0(&self) -> u8 {
        self.byte & 1
    }
}

/// +0xD にフラグバイトを持つ所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagByteAtD {
    /// +0xD のバイトそのもの。
    byte: u8,
}

impl FlagByteAtD {
    /// フラグバイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// バイトのビット 7 を 0 か 1 で返す。
    pub fn bit_7(&self) -> u8 {
        self.byte >> 7
    }

    /// バイトのビット 6 を 0 か 1 で返す。
    pub fn bit_6(&self) -> u8 {
        (self.byte >> 6) & 1
    }
}

/// +0xB にフラグバイトを持つ所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagByteAtB {
    /// +0xB のバイトそのもの。
    byte: u8,
}

impl FlagByteAtB {
    /// フラグバイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// バイトのビット 7 を 0 か 1 で返す。
    pub fn bit_7(&self) -> u8 {
        self.byte >> 7
    }
}

/// +0xF にフラグバイトを持つ所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagByteAtF {
    /// +0xF のバイトそのもの。
    byte: u8,
}

impl FlagByteAtF {
    /// フラグバイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// バイトのビット 6 を 0 か 1 で返す。
    pub fn bit_6(&self) -> u8 {
        (self.byte >> 6) & 1
    }
}

/// +0x108 にポインタ相当の DWORD を持つ所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FarFieldPresence {
    /// +0x108 の DWORD そのもの。
    field: u32,
}

impl FarFieldPresence {
    /// DWORD をそのまま格納して構築する。
    pub fn new(field: u32) -> Self {
        Self { field }
    }

    /// DWORD が 0 でなければ真を返す。
    pub fn is_present(&self) -> bool {
        self.field != 0
    }
}

/// +0xC に DWORD を持つ所有者の同士比較 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DwordAtC {
    /// +0xC の DWORD そのもの。
    dword: u32,
}

impl DwordAtC {
    /// DWORD をそのまま格納して構築する。
    pub fn new(dword: u32) -> Self {
        Self { dword }
    }

    /// 相手の +0xC の DWORD と異なれば真を返す。
    pub fn differs_from(&self, other: &DwordAtC) -> bool {
        self.dword != other.dword
    }
}

/// +0x9C にバイト順変換対象の DWORD を持つ所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteSwappedDwordAt9C {
    /// +0x9C の DWORD そのもの。
    dword: u32,
}

impl ByteSwappedDwordAt9C {
    /// DWORD をそのまま格納して構築する。
    pub fn new(dword: u32) -> Self {
        Self { dword }
    }

    /// 格納されている DWORD を返す。
    pub fn dword(&self) -> u32 {
        self.dword
    }

    /// DWORD のバイト順を反転して格納し直す。
    pub fn swap_bytes(&mut self) {
        self.dword = self.dword.swap_bytes();
    }
}

/// 先頭から 4 つの DWORD が並ぶダイジェスト所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FourWordDigest {
    /// +0x0 から並ぶ 4 つの DWORD。
    words: [u32; 4],
}

impl FourWordDigest {
    /// 4 つの DWORD をそのまま格納して構築する。
    pub fn new(words: [u32; 4]) -> Self {
        Self { words }
    }

    /// 格納されている 4 つの DWORD を返す。
    pub fn words(&self) -> [u32; 4] {
        self.words
    }

    /// 4 つの DWORD すべてのバイト順を反転して格納し直す。
    pub fn swap_all_bytes(&mut self) {
        for word in &mut self.words {
            *word = word.swap_bytes();
        }
    }
}

/// +0x58 にフラグ DWORD を持つ所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagDwordAt58 {
    /// +0x58 の DWORD そのもの。
    dword: u32,
}

impl FlagDwordAt58 {
    /// DWORD をそのまま格納して構築する。
    pub fn new(dword: u32) -> Self {
        Self { dword }
    }

    /// ビット 26 を下位、ビット 25 をその次の桁として
    /// 組み合わせた 0 から 3 の値を返す。
    pub fn bits_25_and_26(&self) -> u32 {
        ((self.dword >> 26) & 1) + ((self.dword >> 25) & 1) * 2
    }
}

/// +0xC に WORD フラグを持つ所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WordFlagsAtC {
    /// +0xC の WORD そのもの。
    word: u16,
}

impl WordFlagsAtC {
    /// WORD をそのまま格納して構築する。
    pub fn new(word: u16) -> Self {
        Self { word }
    }

    /// 指定ビットが立っていれば真を返す。ビット番号は
    /// 32 で割った余りで解釈される (シフト量の解釈そのまま)。
    /// WORD より上のビットは常に落ちている。
    pub fn bit(&self, index: u32) -> bool {
        (self.word as u32) & (1u32 << (index & 31)) != 0
    }
}

/// +0x34 から 3 つの DWORD と 1 バイトが並ぶ記録 (手書き残余群)。
/// 2 つの初期化行が同じ配置を共有し、格納値だけが異なる。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimedRecordFields {
    /// +0x34 の DWORD。
    first: i32,
    /// +0x38 の DWORD。
    second: i32,
    /// +0x3C の DWORD。
    third: i32,
    /// +0x40 のバイト。
    flag: u8,
}

impl TimedRecordFields {
    /// 4 つの要素をそのまま格納して構築する。
    pub fn new(first: i32, second: i32, third: i32, flag: u8) -> Self {
        Self {
            first,
            second,
            third,
            flag,
        }
    }

    /// 格納されている 4 つの要素を返す。
    pub fn fields(&self) -> (i32, i32, i32, u8) {
        (self.first, self.second, self.third, self.flag)
    }

    /// 第 1 の初期化: (2, -1, -1, 0) を格納する。
    pub fn reset_with_leading_two(&mut self) {
        self.first = 2;
        self.second = -1;
        self.third = -1;
        self.flag = 0;
    }

    /// 第 2 の初期化: (0, -1, 0, 0) を格納する。
    pub fn reset_with_single_pending(&mut self) {
        self.first = 0;
        self.second = -1;
        self.third = 0;
        self.flag = 0;
    }
}

/// 2 つの DWORD と単精度浮動小数点が並ぶ所有者 (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UnitScaleTriple {
    /// +0x0 の DWORD。
    first: u32,
    /// +0x4 の DWORD。
    second: u32,
    /// +0x8 の単精度浮動小数点。
    third: f32,
}

impl UnitScaleTriple {
    /// (0, 0, 1.0) で構築する。
    pub fn new_unit_scale() -> Self {
        Self {
            first: 0,
            second: 0,
            third: 1.0,
        }
    }

    /// 格納されている 3 つの要素を返す。
    pub fn fields(&self) -> (u32, u32, f32) {
        (self.first, self.second, self.third)
    }
}

/// +0x4 に文字列への参照を持つ所有者 (手書き残余群)。
/// 原典では文字列が無ければ共有の空文字列が返る。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextHolder {
    /// +0x4 の文字列。無ければ空。
    text: Option<String>,
}

impl TextHolder {
    /// 文字列をそのまま格納して構築する。
    pub fn new(text: Option<String>) -> Self {
        Self { text }
    }

    /// 格納された文字列を返す。無ければ空文字列を返す。
    pub fn text_or_empty(&self) -> &str {
        self.text.as_deref().unwrap_or("")
    }
}

/// +0x8 にフラグバイト、+0xC に保留 DWORD を持つ所有者
/// (手書き残余群)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PendingFlag {
    /// +0x8 のフラグバイト。
    flags: u8,
    /// +0xC の DWORD。
    pending: u32,
}

impl PendingFlag {
    /// 2 つの要素をそのまま格納して構築する。
    pub fn new(flags: u8, pending: u32) -> Self {
        Self { flags, pending }
    }

    /// 格納されている 2 つの要素を返す。
    pub fn fields(&self) -> (u8, u32) {
        (self.flags, self.pending)
    }

    /// 有効ならフラグバイトのビット 0 を立てる。
    /// 無効ならビット 0 を落とし、保留 DWORD も 0 にする。
    /// フラグバイトの他のビットは保存される。
    pub fn set_enabled(&mut self, enabled: bool) {
        if enabled {
            self.flags |= 1;
        } else {
            self.flags &= 0xFE;
            self.pending = 0;
        }
    }
}

/// +0x14 が指す相手の +0x64 に DWORD を持つ所有者
/// (手書き残余群・第 2 弾)。相手は無条件に参照される
/// (相手が不在の場合は原典でも成立しないため、モデルでは
/// 相手の DWORD そのものを保持する)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkedRecordDword {
    /// 相手の +0x64 の DWORD そのもの。
    linked_dword: i32,
}

impl LinkedRecordDword {
    /// DWORD をそのまま格納して構築する。
    pub fn new(linked_dword: i32) -> Self {
        Self { linked_dword }
    }

    /// 相手の +0x64 の DWORD をそのまま返す。
    pub fn read_linked_dword(&self) -> i32 {
        self.linked_dword
    }
}

/// 16 バイト間隔で並ぶレコード種別表 (手書き残余群・第 2 弾)。
/// 各エントリは 4 つの DWORD からなる。原典は添字を無検査で
/// 使う (範囲外は原典でも結果が定義されないため、モデルでは
/// 保持するベクタをそのまま添字で引く)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordTypeTable {
    /// エントリ列。各エントリは 4 つの DWORD。
    entries: Vec<[u32; 4]>,
}

impl RecordTypeTable {
    /// エントリ列をそのまま格納して構築する。
    pub fn new(entries: Vec<[u32; 4]>) -> Self {
        Self { entries }
    }

    /// 指定エントリの 4 つの DWORD を返す。
    pub fn entry(&self, index: usize) -> [u32; 4] {
        self.entries[index]
    }

    /// 指定エントリの DWORD 1 が 0 なら引数の値を書き込んで
    /// 真を返し、0 でなければ何も書かず偽を返す。
    pub fn claim_entry_second_dword(&mut self, index: usize, value: u32) -> bool {
        if self.entries[index][1] != 0 {
            return false;
        }
        self.entries[index][1] = value;
        true
    }
}

/// +0x98 に種別表への添字を持つ所有者 (手書き残余群・第 2 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TableIndexedRecord {
    /// +0x98 の添字 DWORD。
    table_index: u32,
}

impl TableIndexedRecord {
    /// 添字をそのまま格納して構築する。
    pub fn new(table_index: u32) -> Self {
        Self { table_index }
    }

    /// 種別表の、自分の添字が指すエントリの DWORD 0 を返す。
    pub fn table_first_dword(&self, table: &RecordTypeTable) -> u32 {
        table.entry(self.table_index as usize)[0]
    }
}

/// +0x14 が指す相手の +0x98 に種別表への添字を持ち、自身の
/// +0x10 に値を保持する所有者 (手書き残余群・第 2 弾)。
/// 相手は無条件に参照されるため、モデルでは相手の添字
/// そのものを保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkedTypeValue {
    /// 相手の +0x98 の添字 DWORD。
    linked_table_index: u32,
    /// 自身の +0x10 の符号付き DWORD。
    value: i32,
}

impl LinkedTypeValue {
    /// 2 つの要素をそのまま格納して構築する。
    pub fn new(linked_table_index: u32, value: i32) -> Self {
        Self {
            linked_table_index,
            value,
        }
    }

    /// 種別表の、相手の添字が指すエントリの DWORD 2 の
    /// ビット 1 が立っていれば自分の値を返し、
    /// 落ちていれば -1 を返す。
    pub fn value_if_type_enabled(&self, table: &RecordTypeTable) -> i32 {
        let entry = table.entry(self.linked_table_index as usize);
        if (entry[2] >> 1) & 1 == 1 {
            self.value
        } else {
            -1
        }
    }
}

/// +0xB8 から初期化対象の要素が並ぶ記録 (手書き残余群・第 2 弾)。
/// +0xBC はバイト単位でしか書かれないため、そのバイトだけを
/// 独立に保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InitialRecordFields {
    /// +0xB8 の符号付き DWORD。
    dword_at_b8: i32,
    /// +0xBC のバイト。
    byte_at_bc: u8,
    /// +0xC0 の DWORD。
    dword_at_c0: u32,
    /// +0xC4 の単精度浮動小数点。
    float_at_c4: f32,
    /// +0xC8 の DWORD。
    dword_at_c8: u32,
}

impl InitialRecordFields {
    /// 5 つの要素をそのまま格納して構築する。
    pub fn new(dword_at_b8: i32, byte_at_bc: u8, dword_at_c0: u32, float_at_c4: f32, dword_at_c8: u32) -> Self {
        Self {
            dword_at_b8,
            byte_at_bc,
            dword_at_c0,
            float_at_c4,
            dword_at_c8,
        }
    }

    /// 格納されている 5 つの要素を返す。
    pub fn fields(&self) -> (i32, u8, u32, f32, u32) {
        (
            self.dword_at_b8,
            self.byte_at_bc,
            self.dword_at_c0,
            self.float_at_c4,
            self.dword_at_c8,
        )
    }

    /// 初期値の組 (-1, 0, 0, 0.0, 0) を格納する。
    /// 原典の末尾の呼び出しは実バイナリでは何もしない
    /// スタブ (ret のみ) であり、観測できる効果は無い。
    pub fn reset_to_initial(&mut self) {
        self.float_at_c4 = 0.0;
        self.dword_at_b8 = -1;
        self.byte_at_bc = 0;
        self.dword_at_c0 = 0;
        self.dword_at_c8 = 0;
    }
}

/// +0x9C に状態 DWORD、+0xA0 に有効バイトを持つ所有者
/// (手書き残余群・第 2 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResettableState {
    /// +0x9C の符号付き状態 DWORD。
    state: i32,
    /// +0xA0 のバイト。
    active: u8,
}

impl ResettableState {
    /// 2 つの要素をそのまま格納して構築する。
    pub fn new(state: i32, active: u8) -> Self {
        Self { state, active }
    }

    /// 格納されている 2 つの要素を返す。
    pub fn fields(&self) -> (i32, u8) {
        (self.state, self.active)
    }

    /// 状態を -1 に、有効バイトを 0 にする。
    /// 原典の末尾の呼び出しは実バイナリでは何もしない
    /// スタブ (ret のみ) であり、観測できる効果は無い。
    pub fn reset_state(&mut self) {
        self.state = -1;
        self.active = 0;
    }
}

/// +0x4 に単精度浮動小数点を持つ所有者と、所有者が不在の
/// ときに使われる共有の予備浮動小数点 (手書き残余群・第 2 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatValueHolder {
    /// +0x4 の単精度浮動小数点。
    value: f32,
}

impl FloatValueHolder {
    /// 値をそのまま格納して構築する。
    pub fn new(value: f32) -> Self {
        Self { value }
    }
}

/// 共有の予備浮動小数点 (手書き残余群・第 2 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SharedFloatFallback {
    /// 共有浮動小数点そのもの。
    value: f32,
}

impl SharedFloatFallback {
    /// 値をそのまま格納して構築する。
    pub fn new(value: f32) -> Self {
        Self { value }
    }

    /// 格納されている値を返す。
    pub fn value(&self) -> f32 {
        self.value
    }
}

/// 所有者がいればその浮動小数点フィールドへの可変参照を
/// 返し、いなければ共有の予備へ 0.0 を書き込んでから
/// そちらへの可変参照を返す。予備への書き込みは呼び出し
/// のたびに行われる。
pub fn value_or_shared_fallback<'a>(
    owner: Option<&'a mut FloatValueHolder>,
    shared: &'a mut SharedFloatFallback,
) -> &'a mut f32 {
    match owner {
        Some(holder) => &mut holder.value,
        None => {
            shared.value = 0.0;
            &mut shared.value
        }
    }
}

/// 大域フラグワードそのもの (手書き残余群・第 2 弾)。
/// 原典はスレッド局所領域経由でこのワードへ届くが、それは
/// アドレス指定であって計算ではないため、モデルでは
/// ワードそのものを保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlobalFlagWord {
    /// フラグワードそのもの。
    word: u32,
}

impl GlobalFlagWord {
    /// ワードをそのまま格納して構築する。
    pub fn new(word: u32) -> Self {
        Self { word }
    }

    /// ワードのビット 2 を 0 か 1 で返す。
    pub fn bit_2(&self) -> u8 {
        ((self.word >> 2) & 1) as u8
    }
}

/// +0x0 が指す対ノードの値と後続を持つ所有者
/// (手書き残余群・第 2 弾)。ノードは無条件に参照される
/// (ノードが不在の場合は原典でも成立しないため、モデルでは
/// ノードの 2 つの DWORD そのものを保持する)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairListHead {
    /// ノードの +0x0 の値 DWORD。
    node_value: u32,
    /// ノードの +0x4 の後続 DWORD。
    node_next: u32,
}

impl PairListHead {
    /// 2 つの要素をそのまま格納して構築する。
    pub fn new(node_value: u32, node_next: u32) -> Self {
        Self {
            node_value,
            node_next,
        }
    }

    /// ノードの後続と値がどちらも 0 なら 1 を返し、
    /// そうでなければ 0 を返す。判定は後続、値の順に行う。
    pub fn pair_is_empty(&self) -> u32 {
        if self.node_next == 0 && self.node_value == 0 {
            1
        } else {
            0
        }
    }
}

/// +0x14/+0x18 に DWORD 対、+0xE4/+0xE5 にフラグバイトを
/// 持つ所有者 (手書き残余群・第 2 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairFieldTarget {
    /// +0x14 の DWORD。
    first: u32,
    /// +0x18 の DWORD。
    second: u32,
    /// +0xE4 のフラグバイト。
    flag_at_e4: u8,
    /// +0xE5 のフラグバイト。
    flag_at_e5: u8,
}

impl PairFieldTarget {
    /// 4 つの要素をそのまま格納して構築する。
    pub fn new(first: u32, second: u32, flag_at_e4: u8, flag_at_e5: u8) -> Self {
        Self {
            first,
            second,
            flag_at_e4,
            flag_at_e5,
        }
    }

    /// 格納されている 4 つの要素を返す。
    pub fn fields(&self) -> (u32, u32, u8, u8) {
        (self.first, self.second, self.flag_at_e4, self.flag_at_e5)
    }

    /// 供給された DWORD 対を +0x14/+0x18 へ写し、
    /// 両フラグバイトを 1 にする。
    pub fn copy_pair_and_set_flags(&mut self, source: [u32; 2]) {
        self.first = source[0];
        self.second = source[1];
        self.flag_at_e4 = 1;
        self.flag_at_e5 = 1;
    }
}

/// +0xC に状態 DWORD を持つ所有者 (手書き残余群・第 2 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateCode {
    /// +0xC の符号付き状態 DWORD。
    state: i32,
}

impl StateCode {
    /// 状態をそのまま格納して構築する。
    pub fn new(state: i32) -> Self {
        Self { state }
    }

    /// 状態が 0 なら 1、4 なら 0、それ以外なら -1 を返す。
    pub fn code(&self) -> i32 {
        if self.state == 0 {
            1
        } else if self.state == 4 {
            0
        } else {
            -1
        }
    }
}

/// +0x14 が指す保持者の +0x58 にフラグ DWORD を持ち、
/// 自身の +0xC に有無 DWORD、+0x4 にペイロード DWORD を
/// 持つ所有者 (手書き残余群・第 2 弾)。保持者は無条件に
/// 参照されるため、モデルでは保持者のフラグ DWORD
/// そのものを保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PayloadReference {
    /// 保持者の +0x58 のフラグ DWORD。
    linked_flags: u32,
    /// 自身の +0xC の有無 DWORD。
    present: u32,
    /// 自身の +0x4 のペイロード DWORD。
    payload: u32,
}

impl PayloadReference {
    /// 3 つの要素をそのまま格納して構築する。
    pub fn new(linked_flags: u32, present: u32, payload: u32) -> Self {
        Self {
            linked_flags,
            present,
            payload,
        }
    }

    /// 保持者フラグのビット 9 が立っている、または有無
    /// DWORD が 0 なら 0 を返し、そうでなければ
    /// ペイロード DWORD を返す。判定はビット、有無の順。
    pub fn payload_or_zero(&self) -> u32 {
        if (self.linked_flags >> 9) & 1 == 1 {
            return 0;
        }
        if self.present == 0 {
            return 0;
        }
        self.payload
    }
}

/// +0x34 から 3 つの DWORD が並ぶバイト順変換対象の記録
/// (手書き残余群・第 2 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwappableTriple {
    /// +0x34/+0x38/+0x3C の 3 つの DWORD。
    words: [u32; 3],
}

impl SwappableTriple {
    /// 3 つの DWORD をそのまま格納して構築する。
    pub fn new(words: [u32; 3]) -> Self {
        Self { words }
    }

    /// 格納されている 3 つの DWORD を返す。
    pub fn words(&self) -> [u32; 3] {
        self.words
    }

    /// 3 つの DWORD すべてのバイト順を反転して格納し直す。
    pub fn swap_all_bytes(&mut self) {
        for word in &mut self.words {
            *word = word.swap_bytes();
        }
    }
}

/// +0xB8/+0xC0/+0xC4/+0xC8 に DWORD を持つバイト順変換対象
/// の記録 (手書き残余群・第 2 弾)。+0xBC の DWORD は
/// 変換対象に含まれないため保持しない。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwappableHeaderWords {
    /// +0xB8/+0xC0/+0xC4/+0xC8 の 4 つの DWORD。
    words: [u32; 4],
}

impl SwappableHeaderWords {
    /// 4 つの DWORD をそのまま格納して構築する。
    pub fn new(words: [u32; 4]) -> Self {
        Self { words }
    }

    /// 格納されている 4 つの DWORD を返す。
    pub fn words(&self) -> [u32; 4] {
        self.words
    }

    /// 4 つの DWORD すべてのバイト順を反転して格納し直す。
    pub fn swap_all_bytes(&mut self) {
        for word in &mut self.words {
            *word = word.swap_bytes();
        }
    }
}

/// DWORD、DWORD、単精度浮動小数点が並ぶ 3 要素の組
/// (手書き残余群・第 2 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TripleFieldSet {
    /// +0x0 の DWORD。
    first: u32,
    /// +0x4 の DWORD。
    second: u32,
    /// +0x8 の単精度浮動小数点。
    third: f32,
}

impl TripleFieldSet {
    /// 3 つの要素をそのまま格納して構築する。
    pub fn new(first: u32, second: u32, third: f32) -> Self {
        Self {
            first,
            second,
            third,
        }
    }

    /// 格納されている 3 つの要素を返す。
    pub fn fields(&self) -> (u32, u32, f32) {
        (self.first, self.second, self.third)
    }

    /// 供給元があれば、その 3 要素を順に写す。
    /// 供給元が無ければ何もしない。
    pub fn copy_from(&mut self, source: Option<&TripleFieldSet>) {
        if let Some(source) = source {
            self.first = source.first;
            self.second = source.second;
            self.third = source.third;
        }
    }
}

/// 項目 DWORD と後続リンクが交互に並ぶ単方向リスト
/// (手書き残余群・第 2 弾)。モデルでは項目値だけを
/// 走査順に保持する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexedItemList {
    /// 走査順の項目値列。
    items: Vec<u32>,
}

impl IndexedItemList {
    /// 項目値列をそのまま格納して構築する。
    pub fn new(items: Vec<u32>) -> Self {
        Self { items }
    }
}

/// リストがあれば先頭から数えて指定番号の項目を返し、
/// リストが無い、または番号が末尾を越えれば 0 を返す。
/// 番号との比較は歩進より前に行われる。
pub fn item_at_index(list: Option<&IndexedItemList>, index: u8) -> u32 {
    let list = match list {
        Some(list) => list,
        None => return 0,
    };
    let mut current: u8 = 0;
    for &item in &list.items {
        if current == index {
            return item;
        }
        current = current.wrapping_add(1);
    }
    0
}

/// +0x4C から WORD 列が並ぶ所有者 (手書き残余群・第 2 弾)。
/// 原典は添字を無検査で使う (範囲外は原典でも結果が
/// 定義されないため、モデルでは保持するベクタを
/// そのまま添字で引く)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WordArrayAt4C {
    /// +0x4C から並ぶ WORD 列。
    words: Vec<u16>,
}

impl WordArrayAt4C {
    /// WORD 列をそのまま格納して構築する。
    pub fn new(words: Vec<u16>) -> Self {
        Self { words }
    }

    /// 引数を添字として WORD を返す。ただし引数が
    /// 20 なら添字 1、21 なら添字 4 に読み替える。
    pub fn word_for_param(&self, param: i32) -> u16 {
        let index = match param {
            20 => 1,
            21 => 4,
            other => other,
        };
        self.words[index as usize]
    }
}

/// +0x0 にカウンタ DWORD、+0x8 に単精度浮動小数点を
/// 持つ所有者 (手書き残余群・第 2 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IdleCheckFields {
    /// +0x0 のカウンタ DWORD。
    counter: u32,
    /// +0x8 の単精度浮動小数点。
    scale: f32,
}

impl IdleCheckFields {
    /// 2 つの要素をそのまま格納して構築する。
    pub fn new(counter: u32, scale: f32) -> Self {
        Self { counter, scale }
    }

    /// カウンタが 0 で、かつ浮動小数点がちょうど 1.0 と
    /// 等しければ真を返す。非数は 1.0 と等しくない。
    pub fn is_idle(&self) -> bool {
        if self.counter != 0 {
            return false;
        }
        self.scale == 1.0
    }
}

/// 切り捨て変換ヘルパーの結果: 単精度浮動小数点を符号付き
/// 32 ビット整数へ切り捨て変換する。非数、および変換結果が
/// 範囲に収まらない入力では不定値 -2147483648 になる
/// (Rust の `as` 変換は飽和するため、ここで明示する)。
fn truncating_float_to_int(value: f32) -> i32 {
    if value.is_nan() || value >= 2147483648.0 || value < -2147483648.0 {
        i32::MIN
    } else {
        value as i32
    }
}

/// 単精度浮動小数点の床を単精度浮動小数点で返す
/// (手書き残余群・第 2 弾)。まず切り捨て変換で整数化し、
/// 浮動小数点へ戻した値と元の値との差が 0 以上でなければ
/// そこから 1 を引く。
pub fn floor_to_float(value: f32) -> f32 {
    let rounded = truncating_float_to_int(value) as f32;
    if !(value - rounded >= 0.0) {
        rounded - 1.0
    } else {
        rounded
    }
}

// ---- ここから手書き残余群・第 3 弾 ----

/// 9 つの DWORD の回転値と 2 つの汚染バイトを持つ所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RotationFieldSet {
    /// +0x1C から並ぶ 9 つの DWORD。
    values: [u32; 9],
    /// +0xE4 のバイト。
    dirty_at_e4: u8,
    /// +0xE5 のバイト。
    dirty_at_e5: u8,
}

impl RotationFieldSet {
    /// 要素をそのまま格納して構築する。
    pub fn new(values: [u32; 9], dirty_at_e4: u8, dirty_at_e5: u8) -> Self {
        Self { values, dirty_at_e4, dirty_at_e5 }
    }

    /// 格納されている要素を返す。
    pub fn fields(&self) -> ([u32; 9], u8, u8) {
        (self.values, self.dirty_at_e4, self.dirty_at_e5)
    }

    /// 供給元の 9 つの DWORD を順に写し、2 つの汚染
    /// バイトを両方とも 1 にする。
    pub fn copy_rotation_and_mark_dirty(&mut self, source: [u32; 9]) {
        self.values = source;
        self.dirty_at_e4 = 1;
        self.dirty_at_e5 = 1;
    }
}

/// 浮動小数点 2 つと DWORD 2 つからなる時限値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimedValueFields {
    /// +0x0 の単精度浮動小数点。
    value: f32,
    /// +0x4 の DWORD。
    dword_at_4: u32,
    /// +0x8 の単精度浮動小数点。
    time: f32,
    /// +0xC の DWORD。
    dword_at_c: u32,
}

impl TimedValueFields {
    /// 要素をそのまま格納して構築する。
    pub fn new(value: f32, dword_at_4: u32, time: f32, dword_at_c: u32) -> Self {
        Self { value, dword_at_4, time, dword_at_c }
    }

    /// 格納されている要素を返す。
    pub fn fields(&self) -> (f32, u32, f32, u32) {
        (self.value, self.dword_at_4, self.time, self.dword_at_c)
    }

    /// 供給元があれば、その 4 要素を順に写す。
    /// 供給元が無ければ何もしない。
    pub fn copy_from_if_present(&mut self, source: Option<&TimedValueFields>) {
        if let Some(source) = source {
            self.value = source.value;
            self.dword_at_4 = source.dword_at_4;
            self.time = source.time;
            self.dword_at_c = source.dword_at_c;
        }
    }
}

/// 項目 DWORD と後続リンクが交互に並ぶ単方向リストの
/// 検索 (手書き残余群・第 3 弾)。モデルでは項目値だけを
/// 走査順に保持する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchNodeChain {
    /// 走査順の項目値列。
    values: Vec<u32>,
}

impl SearchNodeChain {
    /// 項目値列をそのまま格納して構築する。
    pub fn new(values: Vec<u32>) -> Self {
        Self { values }
    }
}

/// リストを先頭から辿り、値が最初に現れる位置 (バイト
/// カウンタ) を返す。リスト自体が無い、鎖が空、または
/// 値が無ければ 0 を返す。位置 0 の一致も 0 を返す
/// (その曖昧さは原典のものである)。カウンタは 1 バイト
/// で回り込む。
pub fn index_of_value_in_chain(chain: Option<&SearchNodeChain>, value: u32) -> u8 {
    let chain = match chain {
        Some(chain) => chain,
        None => return 0,
    };
    let mut counter: u8 = 0;
    for &stored in &chain.values {
        if stored == value {
            return counter;
        }
        counter = counter.wrapping_add(1);
    }
    0
}

/// 先頭ノードが所有者自身に埋め込まれた単方向リスト
/// (手書き残余群・第 3 弾)。モデルではノード値だけを
/// 走査順に保持する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmbeddedNodeChain {
    /// 走査順のノード値列。
    values: Vec<u32>,
}

impl EmbeddedNodeChain {
    /// ノード値列をそのまま格納して構築する。
    pub fn new(values: Vec<u32>) -> Self {
        Self { values }
    }

    /// ノード値を先頭から数え、0 でない値が 1 つも
    /// 無ければ真を返す。
    pub fn has_no_nonzero_values(&self) -> bool {
        self.values.iter().filter(|&&stored| stored != 0).count() == 0
    }
}

/// 構築時に全フィールドが 0 になるレコード
/// (手書き残余群・第 3 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZeroedRecordFields {
    /// +0x0 の DWORD。
    dword_at_0: u32,
    /// +0x4 の WORD。
    word_at_4: u16,
    /// +0x6 の WORD。
    word_at_6: u16,
}

impl ZeroedRecordFields {
    /// 全フィールドを 0 にして構築する。対象レコード
    /// 自身を返す。
    pub fn new_zeroed() -> Self {
        Self { dword_at_0: 0, word_at_4: 0, word_at_6: 0 }
    }

    /// 格納されている要素を返す。
    pub fn fields(&self) -> (u32, u16, u16) {
        (self.dword_at_0, self.word_at_4, self.word_at_6)
    }
}

/// +0x3C にテキストを持つ所有者 (手書き残余群・第 3 弾)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextRecordAt3C {
    /// +0x3C のテキストそのもの。
    text: String,
}

impl TextRecordAt3C {
    /// テキストをそのまま格納して構築する。
    pub fn new(text: String) -> Self {
        Self { text }
    }

    /// テキストの複製を返す。原典はテキストから新しい
    /// 文字列対象を構築して返す。
    pub fn text_copy(&self) -> String {
        self.text.clone()
    }

    /// 新しいテキストと異なれば差し替える
    /// (手書き残余群・第 5 弾)。原典はまず自分のテキストの
    /// 複製を作り、それと新しいテキストを比べる: 新しい
    /// テキストが不在なら、複製が空でない場合にだけ異なる
    /// とみなして自分のテキストを空にする。新しいテキスト
    /// があれば、バイト列が一致しない場合にだけ異なる
    /// とみなして差し替える。
    pub fn replace_text_if_different(&mut self, new_text: Option<&str>) {
        let differs = match new_text {
            None => !self.text.is_empty(),
            Some(text) => self.text.as_str() != text,
        };
        if differs {
            self.text = new_text.unwrap_or("").to_string();
        }
    }
}

/// 角度の正弦と余弦を返す (手書き残余群・第 3 弾)。
/// 原典は拡張精度で計算し、格納時に単精度へ丸める。
/// モデルでは入力の正確な値を倍精度で計算し、各結果を
/// 単精度へ丸める。戻り値は (正弦, 余弦) の順である。
pub fn sine_and_cosine(angle: f32) -> (f32, f32) {
    let exact = angle as f64;
    (exact.sin() as f32, exact.cos() as f32)
}

/// +0x8 にクランプ結果を格納する所有者
/// (手書き残余群・第 3 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClampedValueAt8 {
    /// +0x8 の単精度浮動小数点。
    value: f32,
}

impl ClampedValueAt8 {
    /// 値をそのまま格納して構築する。
    pub fn new(value: f32) -> Self {
        Self { value }
    }

    /// 格納されている値を返す。
    pub fn value(&self) -> f32 {
        self.value
    }

    /// 引数を調べ、1.0 より大きければ 1.0 に、0.0 より
    /// 小さければ 0.0 に置き換えてから +0x8 へ格納する。
    /// 非数はどちらの比較でも置き換わらずそのまま格納
    /// される。
    pub fn store_clamped(&mut self, value: f32) {
        let mut stored = value;
        if stored > 1.0 {
            stored = 1.0;
        }
        if stored < 0.0 {
            stored = 0.0;
        }
        self.value = stored;
    }
}

/// +0xC が指す先の先頭 DWORD を保持する所有者
/// (手書き残余群・第 3 弾)。モデルでは指す先の有無と
/// その先頭 DWORD を保持する。原典は指す先を無条件に
/// 参照する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkedDwordHolder {
    /// 指す先の先頭 DWORD。指す先が無ければ不在。
    linked_first_dword: Option<u32>,
}

impl LinkedDwordHolder {
    /// 指す先の有無と先頭 DWORD をそのまま格納して
    /// 構築する。
    pub fn new(linked_first_dword: Option<u32>) -> Self {
        Self { linked_first_dword }
    }

    /// 相手と異なるかどうかを返す。両方とも指す先が
    /// 無ければ偽。一方だけ無ければ真。両方あれば
    /// 先頭 DWORD の不一致を返す。
    pub fn differs_from(&self, other: &LinkedDwordHolder) -> bool {
        match (self.linked_first_dword, other.linked_first_dword) {
            (None, None) => false,
            (Some(_), None) | (None, Some(_)) => true,
            (Some(mine), Some(theirs)) => mine != theirs,
        }
    }
}

/// 値を閾値の桶へ振り分ける (手書き残余群・第 3 弾)。
/// 閾値は実バイナリのデータから読み取った 0、25、50、
/// 75、100 であり、戻り値は 0 から 5 の桶番号である:
/// 0 以下は 0、25 以下は 1、50 以下は 2、75 以下は 3、
/// 100 以下は 4、それより大きければ 5。
pub fn threshold_bucket(value: i32) -> i32 {
    if value <= 0 {
        return 0;
    }
    if value <= 25 {
        return 1;
    }
    if value <= 50 {
        return 2;
    }
    if value <= 75 {
        return 3;
    }
    if value > 100 {
        return 5;
    }
    4
}

impl TripleFieldSet {
    /// 相手と異なるかどうかを返す (手書き残余群・
    /// 第 3 弾)。相手が無ければ真。DWORD 2 つが両方
    /// 一致し、浮動小数点が等しければ偽、それ以外は
    /// 真。浮動小数点の比較では、どちらかが非数なら
    /// 異なり、正の 0 と負の 0 は等しい。
    pub fn differs_from(&self, other: Option<&TripleFieldSet>) -> bool {
        let other = match other {
            Some(other) => other,
            None => return true,
        };
        if self.first != other.first {
            return true;
        }
        if self.second != other.second {
            return true;
        }
        !(self.third == other.third)
    }
}

/// +0x4 にバイトを持つ所有者 (手書き残余群・第 3 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteHolderAt4 {
    /// +0x4 のバイトそのもの。
    byte: u8,
}

impl ByteHolderAt4 {
    /// バイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }
}

/// 共有の予備バイト (手書き残余群・第 3 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedByteFallback {
    /// 共有バイトそのもの。
    byte: u8,
}

impl SharedByteFallback {
    /// バイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// 格納されているバイトを返す。
    pub fn byte(&self) -> u8 {
        self.byte
    }
}

/// 所有者がいればそのバイトへの可変参照を返し、
/// いなければ共有の予備へ 0 を書き込んでからそちらへの
/// 可変参照を返す。予備への書き込みは呼び出しのたびに
/// 行われる。
pub fn byte_or_shared_fallback<'a>(
    owner: Option<&'a mut ByteHolderAt4>,
    shared: &'a mut SharedByteFallback,
) -> &'a mut u8 {
    match owner {
        Some(holder) => &mut holder.byte,
        None => {
            shared.byte = 0;
            &mut shared.byte
        }
    }
}

/// キーと符号付きフラグバイトの組が並ぶ単方向リスト
/// (手書き残余群・第 3 弾)。モデルでは組だけを走査順に
/// 保持する。原典は各ノードの項目を無条件に参照し、
/// 項目が無いノードで走査が止まる点は、組が尽きること
/// と等しい。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyedEntryChain {
    /// 走査順の (キー, フラグバイト) の組列。
    entries: Vec<(u32, i8)>,
}

impl KeyedEntryChain {
    /// 組列をそのまま格納して構築する。
    pub fn new(entries: Vec<(u32, i8)>) -> Self {
        Self { entries }
    }

    /// キーが一致し、かつフラグバイトが -1 より大きい
    /// (符号付き比較) 組があるかどうかを返す。キーだけ
    /// 一致する組は走査を止めない。
    pub fn has_key_with_flag_above_minus_one(&self, key: u32) -> bool {
        for &(stored_key, flag) in &self.entries {
            if stored_key == key && flag > -1 {
                return true;
            }
        }
        false
    }

    /// キーが一致し、かつフラグバイトが -1 と等しい組が
    /// あるかどうかを返す。キーだけ一致する組は走査を
    /// 止めない。
    pub fn has_key_with_flag_minus_one(&self, key: u32) -> bool {
        for &(stored_key, flag) in &self.entries {
            if stored_key == key && flag == -1 {
                return true;
            }
        }
        false
    }
}

/// 型変換先の供給元フィールド群 A (手書き残余群・
/// 第 3 弾): +0x34、+0x38、+0x3C の DWORD と +0x40 の
/// バイト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastSourceFieldsA {
    /// +0x34 の DWORD。
    dword_at_34: u32,
    /// +0x38 の DWORD。
    dword_at_38: u32,
    /// +0x3C の DWORD。
    dword_at_3c: u32,
    /// +0x40 のバイト。
    byte_at_40: u8,
}

impl CastSourceFieldsA {
    /// 要素をそのまま格納して構築する。
    pub fn new(dword_at_34: u32, dword_at_38: u32, dword_at_3c: u32, byte_at_40: u8) -> Self {
        Self { dword_at_34, dword_at_38, dword_at_3c, byte_at_40 }
    }
}

/// 供給元フィールド群 A の受け手 (手書き残余群・
/// 第 3 弾): +0x1C、+0x20、+0x24 の DWORD と +0x28 の
/// バイト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastTargetFieldsA {
    /// +0x1C の DWORD。
    dword_at_1c: u32,
    /// +0x20 の DWORD。
    dword_at_20: u32,
    /// +0x24 の DWORD。
    dword_at_24: u32,
    /// +0x28 のバイト。
    byte_at_28: u8,
}

impl CastTargetFieldsA {
    /// 要素をそのまま格納して構築する。
    pub fn new(dword_at_1c: u32, dword_at_20: u32, dword_at_24: u32, byte_at_28: u8) -> Self {
        Self { dword_at_1c, dword_at_20, dword_at_24, byte_at_28 }
    }

    /// 格納されている要素を返す。
    pub fn fields(&self) -> (u32, u32, u32, u8) {
        (self.dword_at_1c, self.dword_at_20, self.dword_at_24, self.byte_at_28)
    }

    /// 型変換済みの供給元があれば、その要素を写す:
    /// +0x38 を +0x20 へ、+0x3C を +0x24 へ、+0x34 を
    /// +0x1C へ、+0x40 のバイトを +0x28 へ、この順で
    /// ある。供給元が無ければ (変換失敗) 何もしない。
    pub fn copy_from_cast_source(&mut self, source: Option<&CastSourceFieldsA>) {
        if let Some(source) = source {
            self.dword_at_20 = source.dword_at_38;
            self.dword_at_24 = source.dword_at_3c;
            self.dword_at_1c = source.dword_at_34;
            self.byte_at_28 = source.byte_at_40;
        }
    }

    /// 型変換済みの供給元と異なるかどうかを返す。
    /// 供給元が無ければ (変換失敗) 真。各要素を
    /// +0x38 対 +0x20、+0x3C 対 +0x24、+0x34 対 +0x1C、
    /// バイト +0x40 対 +0x28 の順に比べ、1 つでも
    /// 異なれば真、全て一致すれば偽。
    pub fn differs_from_cast_source(&self, source: Option<&CastSourceFieldsA>) -> bool {
        let source = match source {
            Some(source) => source,
            None => return true,
        };
        if source.dword_at_38 != self.dword_at_20 {
            return true;
        }
        if source.dword_at_3c != self.dword_at_24 {
            return true;
        }
        if source.dword_at_34 != self.dword_at_1c {
            return true;
        }
        source.byte_at_40 != self.byte_at_28
    }
}

/// 型変換先の供給元フィールド群 B (手書き残余群・
/// 第 3 弾): +0x9C の DWORD と +0xA0 のバイト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastSourceFieldsB {
    /// +0x9C の DWORD。
    dword_at_9c: u32,
    /// +0xA0 のバイト。
    byte_at_a0: u8,
}

impl CastSourceFieldsB {
    /// 要素をそのまま格納して構築する。
    pub fn new(dword_at_9c: u32, byte_at_a0: u8) -> Self {
        Self { dword_at_9c, byte_at_a0 }
    }
}

/// 供給元フィールド群 B の受け手 (手書き残余群・
/// 第 3 弾): +0x6C の DWORD と +0x70 のバイト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastTargetFieldsB {
    /// +0x6C の DWORD。
    dword_at_6c: u32,
    /// +0x70 のバイト。
    byte_at_70: u8,
}

impl CastTargetFieldsB {
    /// 要素をそのまま格納して構築する。
    pub fn new(dword_at_6c: u32, byte_at_70: u8) -> Self {
        Self { dword_at_6c, byte_at_70 }
    }

    /// 格納されている要素を返す。
    pub fn fields(&self) -> (u32, u8) {
        (self.dword_at_6c, self.byte_at_70)
    }

    /// 型変換済みの供給元があれば、その +0x9C の DWORD
    /// を +0x6C へ、+0xA0 のバイトを +0x70 へ写す。
    /// 供給元が無ければ (変換失敗) 何もしない。
    pub fn copy_from_cast_source(&mut self, source: Option<&CastSourceFieldsB>) {
        if let Some(source) = source {
            self.dword_at_6c = source.dword_at_9c;
            self.byte_at_70 = source.byte_at_a0;
        }
    }

    /// 型変換済みの供給元と異なるかどうかを返す。
    /// 供給元が無ければ (変換失敗) 真。DWORD、バイトの
    /// 順に比べ、どちらかが異なれば真、両方一致すれば偽。
    pub fn differs_from_cast_source(&self, source: Option<&CastSourceFieldsB>) -> bool {
        let source = match source {
            Some(source) => source,
            None => return true,
        };
        if source.dword_at_9c != self.dword_at_6c {
            return true;
        }
        source.byte_at_a0 != self.byte_at_70
    }
}


// ---- ここから手書き残余群・第 4 弾 ----

/// +0xC にビットワードを持つ所有者 (手書き残余群・第 4 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitWordAtC {
    /// +0xC の DWORD そのもの。
    word: u32,
}

impl BitWordAtC {
    /// DWORD をそのまま格納して構築する。
    pub fn new(word: u32) -> Self {
        Self { word }
    }

    /// 格納されている DWORD を返す。
    pub fn word(&self) -> u32 {
        self.word
    }

    /// 添字が 30 未満で、そのビットが立っていれば真を
    /// 返す。添字 30 以上は常に偽である。シフト量は
    /// 添字そのものである (30 未満では回り込みは起きない)。
    pub fn bit(&self, index: u32) -> bool {
        if index >= 30 {
            return false;
        }
        self.word & (1u32 << index) != 0
    }

    /// 添字が 30 未満なら、そのビットだけを立て / 落とす。
    /// 添字 30 以上では何もしない。他のビットは保存される。
    pub fn set_bit(&mut self, index: u32, set: bool) {
        if index >= 30 {
            return;
        }
        let mask = 1u32 << index;
        if set {
            self.word |= mask;
        } else {
            self.word &= !mask;
        }
    }
}

/// +0xC に状態 DWORD を持つ所有者 (手書き残余群・第 4 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateValueAtC {
    /// +0xC の状態 DWORD。
    state: u32,
}

impl StateValueAtC {
    /// 状態をそのまま格納して構築する。
    pub fn new(state: u32) -> Self {
        Self { state }
    }

    /// 状態に対応する単精度値を返す。状態 0 は 0.25、
    /// 1 は 0.5、2 は 0.75、3 は 1.0 であり、状態 4 は
    /// 表を引かずに 1.0 を返す。値はいずれも実バイナリの
    /// データ領域にある設定値表から読み取ったものである。
    /// 状態 5 以上は原典では表の外のポインタを読むため
    /// 定義された結果を持たず、モデルでは状態 4 と同じ
    /// 既定値 1.0 に倒す (対象外として記録済み)。
    pub fn value(&self) -> f32 {
        match self.state {
            0 => 0.25,
            1 => 0.5,
            2 => 0.75,
            _ => 1.0,
        }
    }
}

/// キー付きスロット連鎖の 1 ノード (手書き残余群・第 4 弾)。
/// ノードは +0x0 にキー DWORD、+0x4 にフラグバイトを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyedSlotNode {
    /// +0x0 のキー DWORD。
    key: u32,
    /// +0x4 のフラグバイト。
    flag: u8,
}

impl KeyedSlotNode {
    /// キーとフラグバイトをそのまま格納して構築する。
    pub fn new(key: u32, flag: u8) -> Self {
        Self { key, flag }
    }

    /// 格納されているキーとフラグバイトを返す。
    pub fn fields(&self) -> (u32, u8) {
        (self.key, self.flag)
    }
}

/// キー付きスロット連鎖 (手書き残余群・第 4 弾)。
///
/// 所有者の +0xC からスロット列が始まる。各スロットは
/// ノード (不在の場合もある) と後続スロットへのリンクを
/// 持つ。モデルではスロット列そのものを保持し、並びの
/// 続きがリンクの有無に対応する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyedSlotChain {
    /// 走査順のスロット列 (ノード不在のスロットを含む)。
    slots: Vec<Option<KeyedSlotNode>>,
}

impl KeyedSlotChain {
    /// スロット列をそのまま格納して構築する。
    pub fn new(slots: Vec<Option<KeyedSlotNode>>) -> Self {
        Self { slots }
    }

    /// スロット列を先頭から辿り、キーが一致する最初の
    /// ノードの位置 (0 始まり) を返す。一致が無ければ
    /// 不在を返す。末尾スロットが空の場合はそこで走査が
    /// 終わる (結果は不在である)。
    pub fn find_keyed_node(&self, key: u32) -> Option<usize> {
        self.walk_for_key(key)
    }

    /// `find_keyed_node` と同じ走査だが、こちらは各
    /// スロットで後続リンクを先に読み取ってからキーを
    /// 比べる原典の形に対応する。観測できる結果は
    /// 同一である。
    pub fn find_keyed_node_scanned(&self, key: u32) -> Option<usize> {
        self.walk_for_key(key)
    }

    /// 走査の要素: スロットを順に調べ、空スロットは
    /// 一致しないものとして読み飛ばす。原典では連鎖の
    /// 途中にある空スロットのノードを無条件に参照する
    /// ため定義された結果を持たず (対象外として記録
    /// 済み)、モデルでは読み飛ばしとして扱う。
    fn walk_for_key(&self, key: u32) -> Option<usize> {
        for (index, slot) in self.slots.iter().enumerate() {
            if let Some(node) = slot {
                if node.key == key {
                    return Some(index);
                }
            }
        }
        None
    }

    /// キーが一致する最初のノードのフラグバイトへ値を
    /// 書き込む。一致するノードが無ければ何もしない。
    /// 空スロットに行き当たった場合はそこで終わる
    /// (原典は空スロットのノード参照で止まる)。
    pub fn set_flag_for_key(&mut self, key: u32, value: u8) {
        for slot in &mut self.slots {
            let node = match slot {
                Some(node) => node,
                None => return,
            };
            if node.key == key {
                node.flag = value;
                return;
            }
        }
    }
}

/// 種別バイトで印バイトを書き分ける項目列
/// (手書き残余群・第 4 弾)。所有者は +0x24 に項目配列、
/// +0x28 にその個数を持つ。モデルでは項目列そのものを
/// 保持し、列の長さが個数に対応する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypedItemArray {
    /// 走査順の項目列 (不在の項目を含む)。
    items: Vec<Option<TypedItem>>,
}

impl TypedItemArray {
    /// 項目列をそのまま格納して構築する。
    pub fn new(items: Vec<Option<TypedItem>>) -> Self {
        Self { items }
    }

    /// 項目列を先頭から順に調べ、存在し、種別バイトを
    /// 0 拡張した値が引数と等しい項目すべての印バイトへ
    /// 値を書き込む。不在の項目は読み飛ばす。
    pub fn set_marker_for_type(&mut self, item_type: u32, value: u8) {
        for item in &mut self.items {
            if let Some(item) = item {
                if item.type_byte as u32 == item_type {
                    item.marker_byte = value;
                }
            }
        }
    }
}

/// 種別バイトと印バイトを持つ項目 (手書き残余群・第 4 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypedItem {
    /// +0x0 の種別バイト。
    type_byte: u8,
    /// +0x3 の印バイト。
    marker_byte: u8,
}

impl TypedItem {
    /// 種別バイトと印バイトをそのまま格納して構築する。
    pub fn new(type_byte: u8, marker_byte: u8) -> Self {
        Self {
            type_byte,
            marker_byte,
        }
    }

    /// 格納されている種別バイトと印バイトを返す。
    pub fn fields(&self) -> (u8, u8) {
        (self.type_byte, self.marker_byte)
    }
}

/// フォーム種別表 (手書き残余群・第 4 弾)。
///
/// 実バイナリのグローバル表は 16 バイト間隔のエントリ列
/// であり、対象の計算が読むのは各エントリの先頭 DWORD
/// だけである。モデルでは先頭 DWORD の列として保持する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormTypeTable {
    /// エントリ順の先頭 DWORD 列。
    entries: Vec<u32>,
}

impl FormTypeTable {
    /// 先頭 DWORD 列をそのまま格納して構築する。
    pub fn new(entries: Vec<u32>) -> Self {
        Self { entries }
    }
}

/// 候補フォーム (手書き残余群・第 4 弾)。+0x4 に
/// 種別バイトを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CandidateForm {
    /// +0x4 の種別バイト。
    type_byte: u8,
}

impl CandidateForm {
    /// 種別バイトをそのまま格納して構築する。
    pub fn new(type_byte: u8) -> Self {
        Self { type_byte }
    }
}

/// アイテムの保持者 (手書き残余群・第 4 弾)。
///
/// アイテムの +0x14 が指す対象であり、+0x58 にフラグ
/// DWORD、+0x98 に種別表への添字、+0x60 に候補への
/// リンクを持つ。モデルでは対象そのものを値として
/// 保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormHolder {
    /// +0x58 のフラグ DWORD。
    flags: u32,
    /// +0x98 の種別添字。
    type_index: u32,
    /// +0x60 の候補 (不在の場合もある)。
    candidate: Option<CandidateForm>,
}

impl FormHolder {
    /// 要素をそのまま格納して構築する。
    pub fn new(flags: u32, type_index: u32, candidate: Option<CandidateForm>) -> Self {
        Self {
            flags,
            type_index,
            candidate,
        }
    }
}

/// 保持者への参照を持つアイテム (手書き残余群・第 4 弾)。
/// 保持者はアイテムの +0x14 にあり、無条件に参照される
/// ため値として保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkedFormItem {
    /// +0x14 の保持者。
    holder: FormHolder,
}

impl LinkedFormItem {
    /// 保持者をそのまま格納して構築する。
    pub fn new(holder: FormHolder) -> Self {
        Self { holder }
    }

    /// 保持者のフラグ DWORD を返す。
    pub fn holder_flags(&self) -> u32 {
        self.holder.flags
    }

    /// 種別表で保持者の種別添字を引き、先頭 DWORD の
    /// ビット 6 が立っていて、候補が存在し、その種別
    /// バイトが 0x11 なら候補への参照を返す。どれか
    /// 1 つでも欠ければ不在を返す。判定は表、候補の
    /// 有無、種別バイトの順である。原典は表を添字の
    /// 範囲検査なしに引くため、範囲外の添字は定義された
    /// 結果を持たない (対象外として記録済み)。
    pub fn candidate_if_type_flag_set<'a>(
        &'a self,
        table: &'a FormTypeTable,
    ) -> Option<&'a CandidateForm> {
        let entry = table.entries[self.holder.type_index as usize];
        if (entry >> 6) & 1 == 0 {
            return None;
        }
        let candidate = self.holder.candidate.as_ref()?;
        if candidate.type_byte != 0x11 {
            return None;
        }
        Some(candidate)
    }
}

/// アイテムを持つノードの連鎖 (手書き残余群・第 4 弾)。
///
/// 各ノードは +0x4 にアイテム (不在の場合もある) を
/// 持ち、+0x8 のリンクで次のノードへつながる。モデル
/// ではノードの並びそのものを保持する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedFormChain {
    /// 先頭から順に並んだ各ノードのアイテム。
    nodes: Vec<Option<LinkedFormItem>>,
}

impl LinkedFormChain {
    /// ノードの並びをそのまま格納して構築する。
    pub fn new(nodes: Vec<Option<LinkedFormItem>>) -> Self {
        Self { nodes }
    }

    /// 保持者フラグのビット 22 が立っているアイテムが
    /// 連鎖内にあれば真を返す。アイテムの無いノードは
    /// 読み飛ばす。
    pub fn any_holder_bit_22_set(&self) -> bool {
        self.nodes.iter().any(|node| match node {
            Some(item) => (item.holder_flags() >> 22) & 1 == 1,
            None => false,
        })
    }

    /// 保持者フラグと引数マスクの AND が 0 でなく、かつ
    /// ビット 22 が落ちているアイテムが連鎖内にあれば
    /// 真を返す。判定はアイテムごとに AND、ビットの順
    /// である。
    pub fn any_holder_flags_match_mask_with_bit_22_clear(&self, mask: u32) -> bool {
        self.nodes.iter().any(|node| match node {
            Some(item) => {
                let flags = item.holder_flags();
                mask & flags != 0 && (flags >> 22) & 1 == 0
            }
            None => false,
        })
    }

    /// 種別表で候補が得られ、その候補が引数と同一で、
    /// かつ保持者フラグのビット 22 が落ちているアイテム
    /// が連鎖内にあれば真を返す。同一性はポインタの
    /// 一致であり、値の一致ではない。
    pub fn any_item_matching_candidate(
        &self,
        candidate: &CandidateForm,
        table: &FormTypeTable,
    ) -> bool {
        self.nodes.iter().any(|node| match node {
            Some(item) => match item.candidate_if_type_flag_set(table) {
                Some(found) => {
                    std::ptr::eq(found, candidate)
                        && (item.holder_flags() >> 22) & 1 == 0
                }
                None => false,
            },
            None => false,
        })
    }
}

/// +0x0 から 4 つの DWORD が並ぶバイト順変換対象の記録
/// (手書き残余群・第 4 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwappableQuad {
    /// +0x0/+0x4/+0x8/+0xC の 4 つの DWORD。
    words: [u32; 4],
}

impl SwappableQuad {
    /// 4 つの DWORD をそのまま格納して構築する。
    pub fn new(words: [u32; 4]) -> Self {
        Self { words }
    }

    /// 格納されている 4 つの DWORD を返す。
    pub fn words(&self) -> [u32; 4] {
        self.words
    }

    /// 4 つの DWORD すべてのバイト順を反転して格納し直す。
    pub fn swap_all_bytes(&mut self) {
        for word in &mut self.words {
            *word = word.swap_bytes();
        }
    }
}

/// +0x0 から 8 つの DWORD が並ぶバイト順変換対象の記録
/// (手書き残余群・第 4 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwappableEightWords {
    /// +0x0 から +0x1C までの 8 つの DWORD。
    words: [u32; 8],
}

impl SwappableEightWords {
    /// 8 つの DWORD をそのまま格納して構築する。
    pub fn new(words: [u32; 8]) -> Self {
        Self { words }
    }

    /// 格納されている 8 つの DWORD を返す。
    pub fn words(&self) -> [u32; 8] {
        self.words
    }

    /// 8 つの DWORD すべてのバイト順を反転して格納し直す。
    pub fn swap_all_bytes(&mut self) {
        for word in &mut self.words {
            *word = word.swap_bytes();
        }
    }
}

/// +0x0 から 9 つの DWORD が並ぶバイト順変換対象の記録
/// (手書き残余群・第 4 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwappableNineWords {
    /// +0x0 から +0x20 までの 9 つの DWORD。
    words: [u32; 9],
}

impl SwappableNineWords {
    /// 9 つの DWORD をそのまま格納して構築する。
    pub fn new(words: [u32; 9]) -> Self {
        Self { words }
    }

    /// 格納されている 9 つの DWORD を返す。
    pub fn words(&self) -> [u32; 9] {
        self.words
    }

    /// 9 つの DWORD すべてのバイト順を反転して格納し直す。
    pub fn swap_all_bytes(&mut self) {
        for word in &mut self.words {
            *word = word.swap_bytes();
        }
    }
}

/// +0xC に 4 DWORD ブロックへのリンクを持つ所有者
/// (手書き残余群・第 4 弾)。ブロックはリンク先の
/// +0x0 から並ぶ。モデルではブロックそのものを
/// 値として保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuadDwordLink {
    /// リンク先の 4 つの DWORD (リンクが無ければ不在)。
    linked: Option<[u32; 4]>,
}

impl QuadDwordLink {
    /// リンク先ブロックをそのまま格納して構築する。
    pub fn new(linked: Option<[u32; 4]>) -> Self {
        Self { linked }
    }

    /// 相手と異なるかどうかを返す。両方ともリンクが
    /// 無ければ偽、片方だけ無ければ真、両方あれば
    /// 4 つの DWORD を順に比べ 1 つでも異なれば真。
    pub fn differs_from(&self, other: &QuadDwordLink) -> bool {
        match (self.linked, other.linked) {
            (None, None) => false,
            (Some(mine), Some(theirs)) => mine != theirs,
            _ => true,
        }
    }
}

/// +0xC に 2 DWORD ブロックへのリンクを持つ所有者
/// (手書き残余群・第 4 弾)。ブロックはリンク先の
/// +0x0 から並ぶ。モデルではブロックそのものを
/// 値として保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairDwordLink {
    /// リンク先の 2 つの DWORD (リンクが無ければ不在)。
    linked: Option<[u32; 2]>,
}

impl PairDwordLink {
    /// リンク先ブロックをそのまま格納して構築する。
    pub fn new(linked: Option<[u32; 2]>) -> Self {
        Self { linked }
    }

    /// 相手と異なるかどうかを返す。両方ともリンクが
    /// 無ければ偽、片方だけ無ければ真、両方あれば
    /// 2 つの DWORD を順に比べ 1 つでも異なれば真。
    pub fn differs_from(&self, other: &PairDwordLink) -> bool {
        match (self.linked, other.linked) {
            (None, None) => false,
            (Some(mine), Some(theirs)) => mine != theirs,
            _ => true,
        }
    }
}

/// ペア連鎖の先頭 (手書き残余群・第 4 弾)。
///
/// 先頭の +0x8 から (値 DWORD, 後続リンク) のペアが
/// 始まり、先頭ペアは +0x8 に印バイトを持つ。モデル
/// では印バイトと値列を保持し、値列の長さが連鎖の
/// 長さに対応する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PairChainHead {
    /// 先頭ペアの +0x8 の印バイト。
    marker_byte: u8,
    /// 走査順のペア値 DWORD 列。
    values: Vec<u32>,
}

impl PairChainHead {
    /// 印バイトと値列をそのまま格納して構築する。
    pub fn new(marker_byte: u8, values: Vec<u32>) -> Self {
        Self {
            marker_byte,
            values,
        }
    }
}

/// +0xC にペア連鎖へのリンクを持つ所有者
/// (手書き残余群・第 4 弾)。モデルでは連鎖の先頭
/// そのものを値として保持する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PairChainHolder {
    /// リンク先の連鎖先頭 (リンクが無ければ不在)。
    linked: Option<PairChainHead>,
}

impl PairChainHolder {
    /// リンク先の先頭をそのまま格納して構築する。
    pub fn new(linked: Option<PairChainHead>) -> Self {
        Self { linked }
    }

    /// 相手と異なるかどうかを返す。両方ともリンクが
    /// 無ければ偽、片方だけ無ければ真、両方あれば
    /// まず印バイトを比べ、次に値列を順に比べて
    /// 長さも含め 1 つでも異なれば真。
    pub fn differs_from(&self, other: &PairChainHolder) -> bool {
        match (&self.linked, &other.linked) {
            (None, None) => false,
            (Some(mine), Some(theirs)) => {
                mine.marker_byte != theirs.marker_byte || mine.values != theirs.values
            }
            _ => true,
        }
    }
}

/// +0x28 にバイトを持つ所有者 (手書き残余群・第 5 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagByteAt28 {
    /// +0x28 のバイト。
    byte: u8,
}

impl FlagByteAt28 {
    /// バイトをそのまま格納して構築する。
    pub fn new(byte: u8) -> Self {
        Self { byte }
    }

    /// 格納されているバイトを返す。
    pub fn byte(&self) -> u8 {
        self.byte
    }

    /// 引数が 0 ならビット 0 を立て、0 でなければ
    /// ビット 0 を落とす。他のビットは保存される。
    pub fn apply_flag_value(&mut self, value: u8) {
        if value == 0 {
            self.byte |= 1;
        } else {
            self.byte &= !1;
        }
    }
}

/// 効果アイテムの保持者の要素 (手書き残余群・第 5 弾)。
/// 保持者は無条件に参照されるため、モデルでは保持者の
/// 要素そのものを保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EffectHolder {
    /// 保持者の +0x58 のフラグ DWORD。
    flags: u32,
    /// 保持者の +0x98 の種別表添字 DWORD。
    table_index: u32,
    /// 保持者の +0x9C の範囲 DWORD。
    range_value: i32,
}

impl EffectHolder {
    /// 3 つの要素をそのまま格納して構築する。
    pub fn new(flags: u32, table_index: u32, range_value: i32) -> Self {
        Self {
            flags,
            table_index,
            range_value,
        }
    }
}

/// 効果アイテムの要素列 (手書き残余群・第 5 弾)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EffectItemFields {
    /// +0x0 の符号付き DWORD。
    value_at_0: i32,
    /// +0x4 の符号付き DWORD。
    value_at_4: i32,
    /// +0x8 の符号付き DWORD。
    value_at_8: i32,
    /// +0xC の存在 DWORD。
    presence: i32,
    /// +0x10 の符号付き DWORD。
    value_at_10: i32,
    /// +0x14 が指す保持者。
    holder: EffectHolder,
    /// +0x18 の単精度値。
    scale: f32,
    /// +0x1C のテキスト要素。
    text: String,
}

impl EffectItemFields {
    /// 要素をそのまま格納して構築する。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        value_at_0: i32,
        value_at_4: i32,
        value_at_8: i32,
        presence: i32,
        value_at_10: i32,
        holder: EffectHolder,
        scale: f32,
        text: String,
    ) -> Self {
        Self {
            value_at_0,
            value_at_4,
            value_at_8,
            presence,
            value_at_10,
            holder,
            scale,
            text,
        }
    }

    /// +0x0 の DWORD を返す。
    pub fn value_at_0(&self) -> i32 {
        self.value_at_0
    }

    /// +0x4 の DWORD を返す。
    pub fn value_at_4(&self) -> i32 {
        self.value_at_4
    }

    /// +0x8 の DWORD を返す。
    pub fn value_at_8(&self) -> i32 {
        self.value_at_8
    }

    /// +0xC の存在 DWORD を返す。
    pub fn presence(&self) -> i32 {
        self.presence
    }

    /// +0x10 の DWORD を返す。
    pub fn value_at_10(&self) -> i32 {
        self.value_at_10
    }

    /// +0x18 の単精度値を返す。
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// +0x1C のテキストを返す。
    pub fn text(&self) -> &str {
        &self.text
    }

    /// 種別引数で保持者フラグを調べる: 種別 1 はビット 5、
    /// 種別 2 はビット 6、種別 0 はビット 4 を調べ、
    /// 立っていれば種別引数を +0xC へ、-1.0 を +0x18 へ
    /// 格納して真を返す。それ以外の種別、またはビットが
    /// 落ちていれば何も格納せず偽を返す。
    pub fn apply_kind(&mut self, kind: i32) -> bool {
        let bit = match kind {
            1 => (self.holder.flags >> 5) & 1,
            2 => (self.holder.flags >> 6) & 1,
            0 => (self.holder.flags >> 4) & 1,
            _ => return false,
        };
        if bit == 0 {
            return false;
        }
        self.presence = kind;
        self.scale = -1.0;
        true
    }

    /// 供給元から要素を写す。要素の順序は原典そのまま:
    /// まず保持者を差し替え、次に供給元の存在 DWORD を
    /// 種別引数として自分の種別判定を行い (結果は捨てる)、
    /// 続いて 3 つの値をそれぞれ保持者ビットによる門と
    /// 符号判定を通して写し (門を通ればその都度 +0x18 へ
    /// -1.0 を格納してから値を格納する)、次に種別表の
    /// ビット 1 で +0x10 の値を選んで格納し、テキストを
    /// 写し、最後に +0x18 へ -1.0 を無条件に格納する。
    /// 各値の門は、供給側の値が保持者ビット 8 / 9 / 7 で
    /// 抑止されれば 0 になり、受ける側は同じビットが
    /// 立っているか (+0x4 の値ではさらに自分の存在
    /// DWORD が 0 でないか) を見て、値が負なら写さない。
    pub fn copy_from_source(&mut self, source: &EffectItemFields, table: &RecordTypeTable) {
        self.holder = source.holder;
        let _ = self.apply_kind(source.presence);
        let first = if (source.holder.flags >> 8) & 1 == 1 {
            0
        } else {
            source.value_at_0
        };
        if (self.holder.flags >> 8) & 1 == 0 && first >= 0 {
            self.scale = -1.0;
            self.value_at_0 = first;
        }
        let second = if (source.holder.flags >> 9) & 1 == 1 || source.presence == 0 {
            0
        } else {
            source.value_at_4
        };
        if (self.holder.flags >> 9) & 1 == 0 && self.presence != 0 && second >= 0 {
            self.scale = -1.0;
            self.value_at_4 = second;
        }
        let third = if (source.holder.flags >> 7) & 1 == 1 {
            0
        } else {
            source.value_at_8
        };
        if (self.holder.flags >> 7) & 1 == 0 && third >= 0 {
            self.scale = -1.0;
            self.value_at_8 = third;
        }
        let entry = table.entry(source.holder.table_index as usize);
        self.value_at_10 = if (entry[0] >> 1) & 1 == 1 {
            source.value_at_10
        } else {
            -1
        };
        self.text = source.text.clone();
        self.scale = -1.0;
    }
}

/// 6 つの大域セル (手書き残余群・第 5 弾)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlobalValueCells {
    /// 連続する 6 つの符号付きセル。
    cells: [i32; 6],
}

impl GlobalValueCells {
    /// セル列をそのまま格納して構築する。
    pub fn new(cells: [i32; 6]) -> Self {
        Self { cells }
    }

    /// 添字 (符号なし) が 0 から 5 ならそのセルを返し、
    /// それより大きければ 0 を返す。
    pub fn value_for_index(&self, index: u32) -> i32 {
        if index <= 5 {
            self.cells[index as usize]
        } else {
            0
        }
    }
}

/// バイト順変換対象のデータ塊 (手書き残余群・第 5 弾)。
/// 17 個の DWORD と、その合間にある 1 個のワードからなる。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SerialDataBlock {
    /// +0x0 から +0x47 までのバイト列。
    bytes: [u8; 72],
}

impl SerialDataBlock {
    /// バイト列をそのまま格納して構築する。
    pub fn new(bytes: [u8; 72]) -> Self {
        Self { bytes }
    }

    /// 格納されているバイト列を返す。
    pub fn bytes(&self) -> [u8; 72] {
        self.bytes
    }

    /// すべての DWORD (オフセット 0x0, 0x4, 0x44, 0x8,
    /// 0xC, 0x10, 0x18, 0x1C, 0x20, 0x24, 0x28, 0x2C,
    /// 0x30, 0x34, 0x38, 0x3C, 0x40 の順) と、+0x14 の
    /// ワードのバイト順を反転して格納し直す。門は無く
    /// 無条件に行う。ワードの隣のバイトには触れない。
    pub fn swap_all_bytes(&mut self) {
        for offset in [
            0x00usize, 0x04, 0x44, 0x08, 0x0C, 0x10, 0x18, 0x1C, 0x20, 0x24, 0x28, 0x2C, 0x30,
            0x34, 0x38, 0x3C, 0x40,
        ] {
            self.bytes[offset..offset + 4].reverse();
        }
        self.bytes[0x14..0x16].reverse();
    }
}

/// 種別バイトと項目列を持つ所有者 (手書き残余群・第 5 弾)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormListFields {
    /// +0x4 の種別バイト。
    data_type: u8,
    /// +0x10 の配列が指す項目列 (+0x14 の個数と一致する)。
    items: Vec<u32>,
}

impl FormListFields {
    /// 種別バイトと項目列をそのまま格納して構築する。
    pub fn new(data_type: u8, items: Vec<u32>) -> Self {
        Self { data_type, items }
    }

    /// 相手と異なるかどうかを返す。要素の順序は原典
    /// そのまま: まず基底比較を行い、種別バイトが一致
    /// すれば (相手が居る場合) その時点で異なるものとし
    /// て真を返す。種別バイトが異なれば、個数が異なれば
    /// 真、個数が一致すれば自分の項目を順に相手の項目列
    /// 全体から探し (一致した項目は消費されない)、1 つ
    /// でも見つからなければ真、すべて見つかれば偽を返す。
    /// 相手が不在なら真を返す (原典はその先で不在の相手を
    /// 参照するため結果は定義されない)。
    pub fn differs_from(&self, other: Option<&FormListFields>) -> bool {
        let base_differs = match other {
            None => true,
            Some(entry) => self.data_type != entry.data_type,
        };
        if !base_differs {
            return true;
        }
        let other = match other {
            Some(entry) => entry,
            None => return true,
        };
        if self.items.len() != other.items.len() {
            return true;
        }
        for item in &self.items {
            if !other.items.contains(item) {
                return true;
            }
        }
        false
    }
}

/// 効果アイテムの連鎖 (手書き残余群・第 5 弾)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EffectChain {
    /// 走査順のアイテム列。
    items: Vec<EffectItemFields>,
}

impl EffectChain {
    /// アイテム列をそのまま格納して構築する。
    pub fn new(items: Vec<EffectItemFields>) -> Self {
        Self { items }
    }

    /// 条件に合うアイテムの寄与を合計した単精度値を返す。
    /// アイテムは保持者の種別添字が原形引数と一致する
    /// ものだけが対象で、結び付き引数が 0x49 でなければ
    /// 種別表のビット 1 が立っている場合に保持者の範囲
    /// DWORD が結び付き引数と一致すること、範囲引数が
    /// 3 でなければアイテムの存在 DWORD が範囲引数と
    /// 一致することがさらに必要である (門の評価順は
    /// 結び付き側が先、範囲側が後)。寄与は、個数
    /// (保持者ビット 7 が立っていれば 0、そうでなければ
    /// +0x8 の値。0 以下なら 1 に読み替える) と基礎値
    /// (保持者ビット 8 が立っていれば 0、そうでなければ
    /// +0x0 の値) の 32 ビット符号付き積を単精度へ
    /// 丸めたもので、保持者ビット 2 が立っていれば
    /// 合計から引き、そうでなければ合計へ足す。合計は
    /// アイテムごとに単精度で格納し直される。
    pub fn total_for(
        &self,
        table: &RecordTypeTable,
        archetype: i32,
        range: i32,
        associated: i32,
    ) -> f32 {
        let mut total = 0.0f32;
        for item in &self.items {
            if item.holder.table_index != archetype as u32 {
                continue;
            }
            if associated != 0x49 {
                let first = table.entry(item.holder.table_index as usize)[0];
                if (first >> 1) & 1 == 1 && item.holder.range_value != associated {
                    continue;
                }
            }
            if range != 3 && item.presence != range {
                continue;
            }
            let raw_count = if (item.holder.flags >> 7) & 1 == 1 {
                0
            } else {
                item.value_at_8
            };
            let count = if raw_count <= 0 { 1 } else { raw_count };
            let base = if (item.holder.flags >> 8) & 1 == 1 {
                0
            } else {
                item.value_at_0
            };
            let amount = base.wrapping_mul(count) as f32;
            if (item.holder.flags >> 2) & 1 == 1 {
                total -= amount;
            } else {
                total += amount;
            }
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dword_flag_set_reads_each_of_the_four_bits() {
        for (shift, read) in [
            (6u32, DwordFlagSet::flag_bit_6 as fn(&DwordFlagSet) -> u8),
            (17, DwordFlagSet::flag_bit_17),
            (25, DwordFlagSet::flag_bit_25),
            (30, DwordFlagSet::flag_bit_30),
        ] {
            assert_eq!(read(&DwordFlagSet::new(1 << shift)), 1, "bit {shift} set");
            assert_eq!(read(&DwordFlagSet::new(0)), 0, "bit {shift} clear");
        }
    }

    #[test]
    fn dword_flag_set_ignores_neighbouring_bits() {
        // 対象ビットの両隣だけを立てても 0 でなければならない
        // (シフト量を取り違えた実装ではここで落ちる)。
        assert_eq!(DwordFlagSet::new((1 << 5) | (1 << 7)).flag_bit_6(), 0);
        assert_eq!(DwordFlagSet::new((1 << 16) | (1 << 18)).flag_bit_17(), 0);
        assert_eq!(DwordFlagSet::new((1 << 24) | (1 << 26)).flag_bit_25(), 0);
        assert_eq!(DwordFlagSet::new((1 << 29) | (1 << 31)).flag_bit_30(), 0);
        // 全ビットが立っていれば 4 つとも 1。
        let all = DwordFlagSet::new(u32::MAX);
        assert_eq!(
            (
                all.flag_bit_6(),
                all.flag_bit_17(),
                all.flag_bit_25(),
                all.flag_bit_30()
            ),
            (1, 1, 1, 1)
        );
    }

    #[test]
    fn inverted_bit_0_reads_only_the_stored_bit_0_inverted() {
        // 格納 0x00 -> 1、0x01 -> 0、0xFE -> 1、0xFF -> 0。
        // ビット 0 以外は結果に影響しない (0x02 でも 1)。
        for (stored, expected) in [
            (0x00u8, 1u32),
            (0x01, 0),
            (0xFE, 1),
            (0xFF, 0),
            (0x02, 1),
            (0x80, 1),
        ] {
            assert_eq!(InvertedFlagByteBc::new(stored).inverted_bit_0(), expected);
            assert_eq!(InvertedFlagByteA0::new(stored).inverted_bit_0(), expected);
            assert_eq!(
                ByteFlagsAt28::new(stored).inverted_bit_0(),
                expected as i32
            );
        }
    }

    #[test]
    fn inverted_setter_bc_stores_the_complement_of_its_argument() {
        let mut owner = InvertedFlagByteBc::new(0xA0);
        // 偽を渡すと格納ビット 0 が立ち、他のビットは保存される。
        owner.set_inverted_bit_0(false);
        assert_eq!(owner.byte(), 0xA1);
        assert_eq!(owner.inverted_bit_0(), 0);
        // 真を渡すと格納ビット 0 が落ちる。
        owner.set_inverted_bit_0(true);
        assert_eq!(owner.byte(), 0xA0);
        assert_eq!(owner.inverted_bit_0(), 1);
    }

    #[test]
    fn inverted_setter_a0_round_trips_through_the_getter() {
        let mut owner = InvertedFlagByteA0::new(0x00);
        owner.set_inverted_bit_0(true);
        assert_eq!(owner.byte(), 0x00);
        assert_eq!(owner.inverted_bit_0(), 1);
        owner.set_inverted_bit_0(false);
        assert_eq!(owner.byte(), 0x01);
        assert_eq!(owner.inverted_bit_0(), 0);
    }

    #[test]
    fn byte_flag_at_80_reads_bit_2_only() {
        assert_eq!(ByteFlagAt80::new(0x04).bit_2(), 1);
        assert_eq!(ByteFlagAt80::new(0x00).bit_2(), 0);
        // ビット 2 以外が全て立っていても 0 (0xFB はビット 2 だけが落ちている)。
        assert_eq!(ByteFlagAt80::new(0xFB).bit_2(), 0);
        assert_eq!(ByteFlagAt80::new(0xFF).bit_2(), 1);
    }

    #[test]
    fn byte_flags_at_28_bits_5_and_6_are_independent() {
        assert_eq!(
            (ByteFlagsAt28::new(0x20).bit_5(), ByteFlagsAt28::new(0x20).bit_6()),
            (1, 0)
        );
        assert_eq!(
            (ByteFlagsAt28::new(0x40).bit_5(), ByteFlagsAt28::new(0x40).bit_6()),
            (0, 1)
        );
        // 両ビットの両隣 (ビット 4 と 7) ではどちらも 0。
        let neighbours = ByteFlagsAt28::new(0x90);
        assert_eq!((neighbours.bit_5(), neighbours.bit_6()), (0, 0));
    }

    #[test]
    fn sign_tests_distinguish_positive_negative_and_zero() {
        assert_eq!(
            (CounterAtAc::new(1).is_positive(), CounterAtAc::new(1).is_negative()),
            (1, 0)
        );
        assert_eq!(
            (
                CounterAtAc::new(-1).is_positive(),
                CounterAtAc::new(-1).is_negative()
            ),
            (0, 1)
        );
        // 0 は正でも負でもない (setg/setl ともに 0)。
        assert_eq!(
            (CounterAtAc::new(0).is_positive(), CounterAtAc::new(0).is_negative()),
            (0, 0)
        );
        // 最小値は負として読む (符号なし比較の実装ではここで落ちる)。
        assert_eq!(CounterAtAc::new(i32::MIN).is_negative(), 1);
        assert_eq!(CounterAtAc::new(i32::MAX).is_positive(), 1);
    }

    #[test]
    fn sign_tests_at_a8_share_the_same_elements() {
        assert!(CounterAtA8::new(7).is_positive());
        assert!(!CounterAtA8::new(0).is_positive());
        assert!(!CounterAtA8::new(-7).is_positive());
        assert_eq!(CounterAtA8::new(-7).is_negative(), 1);
        assert_eq!(CounterAtA8::new(0).is_negative(), 0);
        assert_eq!(CounterAtA8::new(7).is_negative(), 0);
    }

    #[test]
    fn dword_index_3_sign_test_reads_the_fourth_dword() {
        assert_eq!(dword_index_3_is_positive(&[0, 0, 0, 5]), 1);
        assert_eq!(dword_index_3_is_positive(&[0, 0, 0, 0]), 0);
        assert_eq!(dword_index_3_is_positive(&[0, 0, 0, -5]), 0);
        // 他のインデックスが正でもインデックス 3 が負なら 0。
        assert_eq!(dword_index_3_is_positive(&[9, 9, 9, -1]), 0);
    }

    #[test]
    fn chained_flag_ref_gates_each_value_on_its_own_holder_bit() {
        // ビット 8 が立っていれば +0x0 の値は 0 になり、
        // ビット 7 の判定には影響しない。
        let bit8 = ChainedFlagRef::new(0x1111_2222, 0x3333_4444, 1 << 8);
        assert_eq!(bit8.dword_at_0_gated_by_holder_bit_8(), 0);
        assert_eq!(bit8.dword_at_8_gated_by_holder_bit_7(), 0x3333_4444);
        // ビット 7 が立っていれば +0x8 の値は 0 になり、
        // ビット 8 の判定には影響しない。
        let bit7 = ChainedFlagRef::new(0x1111_2222, 0x3333_4444, 1 << 7);
        assert_eq!(
            bit7.dword_at_0_gated_by_holder_bit_8(),
            0x1111_2222u32 as i32
        );
        assert_eq!(bit7.dword_at_8_gated_by_holder_bit_7(), 0);
        // どちらのビットも無ければ両方の値がそのまま返る。
        let clear = ChainedFlagRef::new(0xFFFF_FFFF, 0x8000_0000, 0);
        assert_eq!(clear.dword_at_0_gated_by_holder_bit_8(), -1);
        assert_eq!(clear.dword_at_8_gated_by_holder_bit_7(), 0x8000_0000);
        // 対象ビットの隣のビットでは門は閉じない。
        let neighbours = ChainedFlagRef::new(3, 4, (1 << 9) | (1 << 6));
        assert_eq!(neighbours.dword_at_0_gated_by_holder_bit_8(), 3);
        assert_eq!(neighbours.dword_at_8_gated_by_holder_bit_7(), 4);
    }

    #[test]
    fn counter_step_away_from_zero_moves_each_sign_and_zero() {
        // 正は +1、負は -1、0 は +1 側へ倒れる (0 が止まる実装では落ちる)。
        let mut pos = CounterAtAc::new(3);
        assert_eq!(pos.step_away_from_zero(), 4);
        assert_eq!(pos.value(), 4);
        let mut neg = CounterAtAc::new(-3);
        assert_eq!(neg.step_away_from_zero(), -4);
        assert_eq!(neg.value(), -4);
        let mut zero = CounterAtAc::new(0);
        assert_eq!(zero.step_away_from_zero(), 1);
        // 繰り返すと 0 を飛び越えて遠ざかり続ける。
        let mut walk = CounterAtAc::new(-1);
        assert_eq!(walk.step_away_from_zero(), -2);
        assert_eq!(walk.step_away_from_zero(), -3);
    }

    #[test]
    fn counter_step_away_from_zero_wraps_at_the_extremes() {
        // 端点は符号付き加算のまま回り込む (飽和する実装では落ちる)。
        let mut max = CounterAtAc::new(i32::MAX);
        assert_eq!(max.step_away_from_zero(), i32::MIN);
        let mut min = CounterAtAc::new(i32::MIN);
        assert_eq!(min.step_away_from_zero(), i32::MAX);
    }

    #[test]
    fn counter_step_away_at_a8_shares_the_same_elements() {
        let mut pos = CounterAtA8::new(1);
        pos.step_away_from_zero();
        assert_eq!(pos.value(), 2);
        let mut neg = CounterAtA8::new(-1);
        neg.step_away_from_zero();
        assert_eq!(neg.value(), -2);
        let mut zero = CounterAtA8::new(0);
        zero.step_away_from_zero();
        assert_eq!(zero.value(), 1);
        let mut max = CounterAtA8::new(i32::MAX);
        max.step_away_from_zero();
        assert_eq!(max.value(), i32::MIN);
    }

    #[test]
    fn counter_step_toward_zero_converges_and_stops_at_zero() {
        for owner in [CounterAtAc::new(2), CounterAtAc::new(-2)] {
            let mut owner = owner;
            owner.step_toward_zero();
            assert_eq!(owner.value().abs(), 1);
            owner.step_toward_zero();
            assert_eq!(owner.value(), 0);
            // 0 では止まり、反対側へは行かない (遠ざかる歩進との混同で落ちる)。
            owner.step_toward_zero();
            assert_eq!(owner.value(), 0);
        }
        let mut a8_pos = CounterAtA8::new(1);
        a8_pos.step_toward_zero();
        assert_eq!(a8_pos.value(), 0);
        let mut a8_neg = CounterAtA8::new(-1);
        a8_neg.step_toward_zero();
        assert_eq!(a8_neg.value(), 0);
        let mut a8_min = CounterAtA8::new(i32::MIN);
        a8_min.step_toward_zero();
        assert_eq!(a8_min.value(), i32::MIN + 1);
    }

    #[test]
    fn counter_decay_keeps_positive_values_unstored() {
        // 正なら戻り値は現在の値で、格納もされない (繰り返しても減らない)。
        let mut pos = CounterAtAc::new(5);
        assert_eq!(pos.decay(), 5);
        assert_eq!(pos.decay(), 5);
        assert_eq!(pos.value(), 5);
        // 0 と負は -1 して格納され、新しい値が返る。
        let mut zero = CounterAtAc::new(0);
        assert_eq!(zero.decay(), -1);
        assert_eq!(zero.value(), -1);
        let mut neg = CounterAtAc::new(-7);
        assert_eq!(neg.decay(), -8);
        // 最小値は回り込んで最大値になる。
        let mut min = CounterAtAc::new(i32::MIN);
        assert_eq!(min.decay(), i32::MAX);
    }

    #[test]
    fn counter_decay_at_a8_shares_the_same_elements() {
        let mut pos = CounterAtA8::new(1);
        assert_eq!(pos.decay(), 1);
        assert_eq!(pos.value(), 1);
        let mut zero = CounterAtA8::new(0);
        assert_eq!(zero.decay(), -1);
        let mut neg = CounterAtA8::new(-1);
        assert_eq!(neg.decay(), -2);
        assert_eq!(neg.value(), -2);
    }

    #[test]
    fn counter_absolute_value_via_float_rounds_before_converting() {
        // 小さい値はそのまま絶対値になる。
        for (input, expected) in [(5, 5), (-5, 5), (0, 0), (-1, 1)] {
            let mut ac = CounterAtAc::new(input);
            ac.store_absolute_value_via_float();
            assert_eq!(ac.value(), expected, "input {input}");
            let mut a8 = CounterAtA8::new(input);
            a8.store_absolute_value_via_float();
            assert_eq!(a8.value(), expected, "input {input}");
        }
        // 2^24 までは正確だが、2^24+1 は単精度で 2^24 へ丸められる
        // (整数のまま絶対値を取る実装ではここで落ちる)。
        let mut exact = CounterAtAc::new(16_777_215);
        exact.store_absolute_value_via_float();
        assert_eq!(exact.value(), 16_777_215);
        let mut rounded = CounterAtAc::new(16_777_217);
        rounded.store_absolute_value_via_float();
        assert_eq!(rounded.value(), 16_777_216);
        let mut rounded_neg = CounterAtAc::new(-16_777_217);
        rounded_neg.store_absolute_value_via_float();
        assert_eq!(rounded_neg.value(), 16_777_216);
    }

    #[test]
    fn counter_absolute_value_via_float_overflows_to_the_indefinite_value() {
        // 最大値は単精度で 2147483648.0 へ丸められ、変換ヘルパーの
        // 不定値 (最小値) になる。最小値も絶対値で同じ値に行き着く
        // (飽和する実装では最大値が返って落ちる)。
        let mut max = CounterAtAc::new(i32::MAX);
        max.store_absolute_value_via_float();
        assert_eq!(max.value(), i32::MIN);
        let mut min = CounterAtAc::new(i32::MIN);
        min.store_absolute_value_via_float();
        assert_eq!(min.value(), i32::MIN);
        let mut max_a8 = CounterAtA8::new(i32::MAX);
        max_a8.store_absolute_value_via_float();
        assert_eq!(max_a8.value(), i32::MIN);
    }

    #[test]
    fn node_chain_predicate_requires_a_matching_kind_with_bit_22_clear() {
        let clear = 0u32;
        let set = 1u32 << 22;
        // 一致する種別でビット 22 が落ちていれば真。
        let hit = NodeChain::new(vec![Some(ChainItem::new(2, clear))]);
        assert!(hit.has_kind_2_with_holder_bit_22_clear());
        // ビット 22 が立っていれば偽 (隣のビットでは門は開いたまま)。
        let gated = NodeChain::new(vec![Some(ChainItem::new(2, set))]);
        assert!(!gated.has_kind_2_with_holder_bit_22_clear());
        let neighbour = NodeChain::new(vec![Some(ChainItem::new(2, (1 << 21) | (1 << 23)))]);
        assert!(neighbour.has_kind_2_with_holder_bit_22_clear());
        // 種別が違えば偽で、種別ごとの問いは独立している。
        let other = NodeChain::new(vec![Some(ChainItem::new(1, clear))]);
        assert!(!other.has_kind_2_with_holder_bit_22_clear());
        assert!(other.has_kind_1_with_holder_bit_22_clear());
        assert!(!other.has_kind_0_with_holder_bit_22_clear());
        let kind0 = NodeChain::new(vec![Some(ChainItem::new(0, clear))]);
        assert!(kind0.has_kind_0_with_holder_bit_22_clear());
        assert!(!kind0.has_kind_1_with_holder_bit_22_clear());
    }

    #[test]
    fn node_chain_predicate_walks_past_non_matching_nodes() {
        let clear = 0u32;
        let set = 1u32 << 22;
        // 先頭が空でも後続があれば走査は続く (先頭の空判定は
        // 後続が無い場合だけ効く)。
        let chain = NodeChain::new(vec![
            None,
            Some(ChainItem::new(2, set)),
            Some(ChainItem::new(1, clear)),
            Some(ChainItem::new(2, clear)),
        ]);
        assert!(chain.has_kind_2_with_holder_bit_22_clear());
        assert!(chain.has_kind_1_with_holder_bit_22_clear());
        assert!(!chain.has_kind_0_with_holder_bit_22_clear());
        // アイテムの無いノードだけの連鎖は偽。
        let empty_nodes = NodeChain::new(vec![None, None]);
        assert!(!empty_nodes.has_kind_2_with_holder_bit_22_clear());
        // 先頭ノードが空で後続も無い場合は偽。
        let single_empty = NodeChain::new(vec![None]);
        assert!(!single_empty.has_kind_2_with_holder_bit_22_clear());
        // ノード自体が無い連鎖も偽。
        let no_nodes = NodeChain::new(vec![]);
        assert!(!no_nodes.has_kind_2_with_holder_bit_22_clear());
    }

    #[test]
    fn flag_byte_at_a_reads_only_bit_0() {
        assert_eq!(FlagByteAtA::new(0xFE).bit_0(), 0);
        assert_eq!(FlagByteAtA::new(0xFF).bit_0(), 1);
        assert_eq!(FlagByteAtA::new(0x01).bit_0(), 1);
    }

    #[test]
    fn flag_byte_at_d_reads_bits_7_and_6() {
        assert_eq!(FlagByteAtD::new(0x80).bit_7(), 1);
        assert_eq!(FlagByteAtD::new(0x7F).bit_7(), 0);
        assert_eq!(FlagByteAtD::new(0x40).bit_6(), 1);
        assert_eq!(FlagByteAtD::new(0x80).bit_6(), 0);
        assert_eq!(FlagByteAtD::new(0xBF).bit_6(), 0);
        assert_eq!(FlagByteAtD::new(0xC0).bit_6(), 1);
    }

    #[test]
    fn flag_byte_at_b_reads_bit_7() {
        assert_eq!(FlagByteAtB::new(0x80).bit_7(), 1);
        assert_eq!(FlagByteAtB::new(0x01).bit_7(), 0);
    }

    #[test]
    fn flag_byte_at_f_reads_bit_6() {
        assert_eq!(FlagByteAtF::new(0x40).bit_6(), 1);
        assert_eq!(FlagByteAtF::new(0x80).bit_6(), 0);
        assert_eq!(FlagByteAtF::new(0x7F).bit_6(), 1);
    }

    #[test]
    fn far_field_presence_is_nonzero_test() {
        assert!(!FarFieldPresence::new(0).is_present());
        assert!(FarFieldPresence::new(1).is_present());
        assert!(FarFieldPresence::new(u32::MAX).is_present());
    }

    #[test]
    fn dword_at_c_differs_compares_the_dword() {
        assert!(!DwordAtC::new(5).differs_from(&DwordAtC::new(5)));
        assert!(DwordAtC::new(5).differs_from(&DwordAtC::new(6)));
    }

    #[test]
    fn byte_swapped_dword_swaps_in_place() {
        let mut value = ByteSwappedDwordAt9C::new(0x0123_4567);
        value.swap_bytes();
        assert_eq!(value.dword(), 0x6745_2301);
        value.swap_bytes();
        assert_eq!(value.dword(), 0x0123_4567);
    }

    #[test]
    fn four_word_digest_swaps_every_word() {
        let mut digest = FourWordDigest::new([0x0123_4567, 0, 0xFFFF_FFFF, 0x89AB_CDEF]);
        digest.swap_all_bytes();
        assert_eq!(
            digest.words(),
            [0x6745_2301, 0, 0xFFFF_FFFF, 0xEFCD_AB89]
        );
    }

    #[test]
    fn flag_dword_at_58_combines_bits_25_and_26() {
        assert_eq!(FlagDwordAt58::new(0).bits_25_and_26(), 0);
        assert_eq!(FlagDwordAt58::new(1 << 26).bits_25_and_26(), 1);
        assert_eq!(FlagDwordAt58::new(1 << 25).bits_25_and_26(), 2);
        assert_eq!(FlagDwordAt58::new((1 << 26) | (1 << 25)).bits_25_and_26(), 3);
        // 隣のビットは影響しない。
        assert_eq!(FlagDwordAt58::new((1 << 24) | (1 << 27)).bits_25_and_26(), 0);
    }

    #[test]
    fn word_flags_at_c_tests_bits_with_wrapped_index() {
        let flags = WordFlagsAtC::new(0b1010);
        assert!(flags.bit(1));
        assert!(flags.bit(3));
        assert!(!flags.bit(0));
        assert!(!flags.bit(15));
        // WORD より上のビットは常に落ちている。
        assert!(!flags.bit(16));
        assert!(!flags.bit(31));
        // ビット番号は 32 で割った余りで解釈される。
        assert!(flags.bit(33));
        assert!(!flags.bit(32));
    }

    #[test]
    fn timed_record_fields_resets_store_the_two_value_sets() {
        let mut record = TimedRecordFields::new(9, 9, 9, 9);
        record.reset_with_leading_two();
        assert_eq!(record.fields(), (2, -1, -1, 0));
        record.reset_with_single_pending();
        assert_eq!(record.fields(), (0, -1, 0, 0));
    }

    #[test]
    fn unit_scale_triple_starts_at_zero_zero_one() {
        assert_eq!(UnitScaleTriple::new_unit_scale().fields(), (0, 0, 1.0));
    }

    #[test]
    fn text_holder_falls_back_to_empty_string() {
        assert_eq!(TextHolder::new(None).text_or_empty(), "");
        assert_eq!(
            TextHolder::new(Some("abc".to_string())).text_or_empty(),
            "abc"
        );
        // 空でないが空文字列そのものもそのまま返る。
        assert_eq!(TextHolder::new(Some(String::new())).text_or_empty(), "");
    }

    #[test]
    fn pending_flag_set_and_clear() {
        let mut flag = PendingFlag::new(0b1010, 77);
        flag.set_enabled(true);
        assert_eq!(flag.fields(), (0b1011, 77));
        flag.set_enabled(false);
        assert_eq!(flag.fields(), (0b1010, 0));
    }

    #[test]
    fn linked_record_dword_returns_the_stored_value() {
        assert_eq!(LinkedRecordDword::new(-12345).read_linked_dword(), -12345);
        assert_eq!(LinkedRecordDword::new(0).read_linked_dword(), 0);
    }

    #[test]
    fn table_first_dword_uses_the_owner_index() {
        let table = RecordTypeTable::new(vec![[10, 11, 12, 13], [20, 21, 22, 23], [30, 31, 32, 33]]);
        assert_eq!(TableIndexedRecord::new(0).table_first_dword(&table), 10);
        assert_eq!(TableIndexedRecord::new(2).table_first_dword(&table), 30);
        // 隣のエントリや隣の DWORD と取り違えていないこと。
        assert_eq!(TableIndexedRecord::new(1).table_first_dword(&table), 20);
    }

    #[test]
    fn claim_entry_second_dword_only_writes_into_an_empty_slot() {
        let mut table = RecordTypeTable::new(vec![[1, 0, 3, 4], [5, 9, 7, 8]]);
        assert!(table.claim_entry_second_dword(0, 42));
        assert_eq!(table.entry(0), [1, 42, 3, 4]);
        // 埋まったスロットへの再書き込みは拒否され、値は保たれる。
        assert!(!table.claim_entry_second_dword(0, 100));
        assert_eq!(table.entry(0), [1, 42, 3, 4]);
        // 最初から埋まっているスロットも拒否される。
        assert!(!table.claim_entry_second_dword(1, 100));
        assert_eq!(table.entry(1), [5, 9, 7, 8]);
    }

    #[test]
    fn linked_type_value_is_gated_by_entry_bit_1() {
        let owner = LinkedTypeValue::new(1, -77);
        // ビット 1 が立っているエントリでは値が返る。
        let enabled = RecordTypeTable::new(vec![[0, 0, 0, 0], [0, 0, 0b10, 0]]);
        assert_eq!(owner.value_if_type_enabled(&enabled), -77);
        // ビット 1 だけが条件であり、他のビットでは開かない。
        for flags in [0u32, 0b01, 0b100, 0b1111_1101] {
            let table = RecordTypeTable::new(vec![[0, 0, 0, 0], [0, 0, flags, 0]]);
            assert_eq!(owner.value_if_type_enabled(&table), -1, "flags {flags:#b}");
        }
        // ビット 1 が他のビットと一緒に立っていれば開く。
        let mixed = RecordTypeTable::new(vec![[0, 0, 0, 0], [0, 0, 0b1111_1111, 0]]);
        assert_eq!(owner.value_if_type_enabled(&mixed), -77);
    }

    #[test]
    fn initial_record_fields_reset_stores_the_initial_set() {
        let mut record = InitialRecordFields::new(5, 0xAB, 6, 2.5, 7);
        record.reset_to_initial();
        assert_eq!(record.fields(), (-1, 0, 0, 0.0, 0));
    }

    #[test]
    fn resettable_state_reset_stores_minus_one_and_zero() {
        let mut state = ResettableState::new(123, 1);
        state.reset_state();
        assert_eq!(state.fields(), (-1, 0));
    }

    #[test]
    fn value_or_shared_fallback_prefers_the_owner_and_resets_the_shared() {
        let mut owner = FloatValueHolder::new(3.25);
        let mut shared = SharedFloatFallback::new(9.5);
        {
            let value = value_or_shared_fallback(Some(&mut owner), &mut shared);
            assert_eq!(*value, 3.25);
            *value = 4.5;
        }
        // 所有者経由では共有側に触れない。
        assert_eq!(shared.value(), 9.5);
        {
            let value = value_or_shared_fallback(None, &mut shared);
            // 予備はまず 0.0 に戻されてから返る。
            assert_eq!(*value, 0.0);
            *value = 7.75;
        }
        assert_eq!(shared.value(), 7.75);
        // 所有者がいない呼び出しのたびに 0.0 へ戻る。
        let value = value_or_shared_fallback(None, &mut shared);
        assert_eq!(*value, 0.0);
    }

    #[test]
    fn global_flag_word_reads_only_bit_2() {
        assert_eq!(GlobalFlagWord::new(0b100).bit_2(), 1);
        assert_eq!(GlobalFlagWord::new(0).bit_2(), 0);
        // 隣接ビットだけでは 0 でなければならない。
        assert_eq!(GlobalFlagWord::new(0b1011).bit_2(), 0);
        assert_eq!(GlobalFlagWord::new(u32::MAX).bit_2(), 1);
    }

    #[test]
    fn pair_is_empty_requires_both_node_dwords_to_be_zero() {
        assert_eq!(PairListHead::new(0, 0).pair_is_empty(), 1);
        assert_eq!(PairListHead::new(5, 0).pair_is_empty(), 0);
        assert_eq!(PairListHead::new(0, 5).pair_is_empty(), 0);
        assert_eq!(PairListHead::new(5, 5).pair_is_empty(), 0);
    }

    #[test]
    fn pair_field_target_copies_the_pair_and_sets_both_flags() {
        let mut target = PairFieldTarget::new(1, 2, 0, 0);
        target.copy_pair_and_set_flags([0xAAAA, 0xBBBB]);
        assert_eq!(target.fields(), (0xAAAA, 0xBBBB, 1, 1));
    }

    #[test]
    fn state_code_maps_zero_four_and_everything_else() {
        assert_eq!(StateCode::new(0).code(), 1);
        assert_eq!(StateCode::new(4).code(), 0);
        assert_eq!(StateCode::new(1).code(), -1);
        assert_eq!(StateCode::new(3).code(), -1);
        assert_eq!(StateCode::new(5).code(), -1);
        assert_eq!(StateCode::new(-4).code(), -1);
    }

    #[test]
    fn payload_or_zero_checks_the_linked_bit_before_presence() {
        // ビット 9 が立っていれば、有無があっても 0。
        assert_eq!(PayloadReference::new(1 << 9, 1, 77).payload_or_zero(), 0);
        // ビット 9 が落ちていても、有無が 0 なら 0。
        assert_eq!(PayloadReference::new(0, 0, 77).payload_or_zero(), 0);
        // 両方の門を抜ければペイロードが返る。
        assert_eq!(PayloadReference::new(0, 3, 77).payload_or_zero(), 77);
        // 隣接ビットは門に影響しない。
        assert_eq!(PayloadReference::new((1 << 8) | (1 << 10), 1, 77).payload_or_zero(), 77);
    }

    #[test]
    fn swappable_triple_swaps_every_word() {
        let mut record = SwappableTriple::new([0x0102_0304, 0xA0B0_C0D0, 0]);
        record.swap_all_bytes();
        assert_eq!(record.words(), [0x0403_0201, 0xD0C0_B0A0, 0]);
    }

    #[test]
    fn swappable_header_words_swaps_all_four_words() {
        let mut record = SwappableHeaderWords::new([0x0102_0304, 0x0506_0708, 0x090A_0B0C, 0x0D0E_0F10]);
        record.swap_all_bytes();
        assert_eq!(
            record.words(),
            [0x0403_0201, 0x0807_0605, 0x0C0B_0A09, 0x100F_0E0D]
        );
    }

    #[test]
    fn triple_field_set_copy_only_runs_with_a_source() {
        let mut target = TripleFieldSet::new(1, 2, 3.5);
        target.copy_from(None);
        assert_eq!(target.fields(), (1, 2, 3.5));
        target.copy_from(Some(&TripleFieldSet::new(9, 8, 7.25)));
        assert_eq!(target.fields(), (9, 8, 7.25));
    }

    #[test]
    fn item_at_index_walks_from_the_head() {
        let list = IndexedItemList::new(vec![10, 20, 30]);
        assert_eq!(item_at_index(Some(&list), 0), 10);
        assert_eq!(item_at_index(Some(&list), 1), 20);
        assert_eq!(item_at_index(Some(&list), 2), 30);
        // 末尾を越えた番号と、リスト自体が無い場合は 0。
        assert_eq!(item_at_index(Some(&list), 3), 0);
        assert_eq!(item_at_index(None, 0), 0);
        assert_eq!(item_at_index(Some(&IndexedItemList::new(vec![])), 0), 0);
    }

    #[test]
    fn word_for_param_remaps_twenty_and_twenty_one() {
        let array = WordArrayAt4C::new(vec![100, 101, 102, 103, 104, 105]);
        assert_eq!(array.word_for_param(20), 101);
        assert_eq!(array.word_for_param(21), 104);
        // それ以外の引数はそのまま添字になる。
        assert_eq!(array.word_for_param(0), 100);
        assert_eq!(array.word_for_param(3), 103);
        assert_eq!(array.word_for_param(5), 105);
    }

    #[test]
    fn idle_check_requires_zero_counter_and_exact_unit_scale() {
        assert!(IdleCheckFields::new(0, 1.0).is_idle());
        assert!(!IdleCheckFields::new(1, 1.0).is_idle());
        assert!(!IdleCheckFields::new(0, 0.999).is_idle());
        assert!(!IdleCheckFields::new(0, 1.5).is_idle());
        assert!(!IdleCheckFields::new(0, f32::NAN).is_idle());
    }

    #[test]
    fn floor_to_float_rounds_toward_negative_infinity() {
        assert_eq!(floor_to_float(2.5), 2.0);
        assert_eq!(floor_to_float(2.0), 2.0);
        assert_eq!(floor_to_float(0.25), 0.0);
        assert_eq!(floor_to_float(-0.25), -1.0);
        assert_eq!(floor_to_float(-2.0), -2.0);
        assert_eq!(floor_to_float(-2.5), -3.0);
        // 切り捨て変換の不定値域: 非数と範囲外は -2147483648.0 を
        // 経由し、差が負になるためさらに 1 を引いた結果が
        // 単精度へ丸められて -2147483648.0 に戻る。
        assert_eq!(floor_to_float(f32::NAN), -2147483648.0);
        assert_eq!(floor_to_float(1.0e30), -2147483648.0);
        assert_eq!(floor_to_float(-1.0e30), -2147483648.0);
    }

    #[test]
    fn dword_flag_set_reads_bit_9() {
        assert_eq!(DwordFlagSet::new(1 << 9).flag_bit_9(), 1);
        assert_eq!(DwordFlagSet::new(0xFFFF_FDFF).flag_bit_9(), 0);
        assert_eq!(DwordFlagSet::new(0).flag_bit_9(), 0);
    }

    #[test]
    fn rotation_field_set_copy_stores_all_nine_and_sets_both_dirty_bytes() {
        let mut set = RotationFieldSet::new([0; 9], 0, 0);
        set.copy_rotation_and_mark_dirty([1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(set.fields(), ([1, 2, 3, 4, 5, 6, 7, 8, 9], 1, 1));
    }

    #[test]
    fn timed_value_fields_copy_only_runs_with_a_source() {
        let mut value = TimedValueFields::new(1.0, 2, 3.0, 4);
        value.copy_from_if_present(None);
        assert_eq!(value.fields(), (1.0, 2, 3.0, 4));
        value.copy_from_if_present(Some(&TimedValueFields::new(5.0, 6, 7.0, 8)));
        assert_eq!(value.fields(), (5.0, 6, 7.0, 8));
    }

    #[test]
    fn index_of_value_in_chain_walks_from_the_head() {
        assert_eq!(index_of_value_in_chain(None, 7), 0);
        let chain = SearchNodeChain::new(vec![7, 8, 9]);
        assert_eq!(index_of_value_in_chain(Some(&chain), 7), 0);
        assert_eq!(index_of_value_in_chain(Some(&chain), 9), 2);
        assert_eq!(index_of_value_in_chain(Some(&chain), 10), 0);
        assert_eq!(index_of_value_in_chain(Some(&SearchNodeChain::new(vec![])), 7), 0);
    }

    #[test]
    fn embedded_node_chain_reports_whether_all_values_are_zero() {
        assert!(EmbeddedNodeChain::new(vec![]).has_no_nonzero_values());
        assert!(EmbeddedNodeChain::new(vec![0, 0]).has_no_nonzero_values());
        assert!(!EmbeddedNodeChain::new(vec![0, 3, 0]).has_no_nonzero_values());
    }

    #[test]
    fn zeroed_record_fields_start_at_zero() {
        assert_eq!(ZeroedRecordFields::new_zeroed().fields(), (0, 0, 0));
    }

    #[test]
    fn text_record_copy_returns_the_stored_text() {
        let record = TextRecordAt3C::new("hello".to_string());
        assert_eq!(record.text_copy(), "hello");
        assert_eq!(TextRecordAt3C::new(String::new()).text_copy(), "");
    }

    #[test]
    fn sine_and_cosine_at_zero_are_exact() {
        assert_eq!(sine_and_cosine(0.0), (0.0, 1.0));
        let (sine, cosine) = sine_and_cosine(-0.0);
        assert_eq!(sine.to_bits(), (-0.0f32).to_bits());
        assert_eq!(cosine, 1.0);
    }

    #[test]
    fn clamped_value_store_clamps_and_keeps_nan() {
        let mut holder = ClampedValueAt8::new(0.5);
        holder.store_clamped(2.5);
        assert_eq!(holder.value(), 1.0);
        holder.store_clamped(-0.25);
        assert_eq!(holder.value(), 0.0);
        holder.store_clamped(0.75);
        assert_eq!(holder.value(), 0.75);
        holder.store_clamped(f32::NAN);
        assert!(holder.value().is_nan());
    }

    #[test]
    fn linked_dword_holder_difference_covers_presence_and_value() {
        assert!(!LinkedDwordHolder::new(None).differs_from(&LinkedDwordHolder::new(None)));
        assert!(LinkedDwordHolder::new(None).differs_from(&LinkedDwordHolder::new(Some(1))));
        assert!(LinkedDwordHolder::new(Some(1)).differs_from(&LinkedDwordHolder::new(None)));
        assert!(!LinkedDwordHolder::new(Some(7)).differs_from(&LinkedDwordHolder::new(Some(7))));
        assert!(LinkedDwordHolder::new(Some(7)).differs_from(&LinkedDwordHolder::new(Some(8))));
    }

    #[test]
    fn threshold_bucket_uses_the_binary_thresholds() {
        assert_eq!(threshold_bucket(-5), 0);
        assert_eq!(threshold_bucket(0), 0);
        assert_eq!(threshold_bucket(25), 1);
        assert_eq!(threshold_bucket(26), 2);
        assert_eq!(threshold_bucket(50), 2);
        assert_eq!(threshold_bucket(75), 3);
        assert_eq!(threshold_bucket(100), 4);
        assert_eq!(threshold_bucket(101), 5);
    }

    #[test]
    fn triple_field_set_difference_treats_nan_as_different() {
        let set = TripleFieldSet::new(1, 2, 3.0);
        assert!(set.differs_from(None));
        assert!(!set.differs_from(Some(&TripleFieldSet::new(1, 2, 3.0))));
        assert!(set.differs_from(Some(&TripleFieldSet::new(9, 2, 3.0))));
        assert!(set.differs_from(Some(&TripleFieldSet::new(1, 9, 3.0))));
        assert!(TripleFieldSet::new(1, 2, f32::NAN)
            .differs_from(Some(&TripleFieldSet::new(1, 2, f32::NAN))));
        assert!(!TripleFieldSet::new(1, 2, 0.0)
            .differs_from(Some(&TripleFieldSet::new(1, 2, -0.0))));
    }

    #[test]
    fn byte_or_shared_fallback_prefers_the_owner_and_resets_the_shared() {
        let mut shared = SharedByteFallback::new(0x77);
        assert_eq!(*byte_or_shared_fallback(None, &mut shared), 0);
        assert_eq!(shared.byte(), 0);
        let mut owner = ByteHolderAt4::new(0x42);
        let mut shared = SharedByteFallback::new(0x77);
        assert_eq!(*byte_or_shared_fallback(Some(&mut owner), &mut shared), 0x42);
        assert_eq!(shared.byte(), 0x77);
    }

    #[test]
    fn keyed_entry_chain_flag_checks_continue_past_key_only_matches() {
        let chain = KeyedEntryChain::new(vec![(5, -1), (5, 3), (6, -2)]);
        assert!(chain.has_key_with_flag_above_minus_one(5));
        assert!(chain.has_key_with_flag_minus_one(5));
        assert!(!chain.has_key_with_flag_above_minus_one(6));
        assert!(!chain.has_key_with_flag_minus_one(6));
        assert!(!chain.has_key_with_flag_above_minus_one(9));
    }

    #[test]
    fn cast_target_fields_a_copy_and_difference_follow_the_source_layout() {
        let source = CastSourceFieldsA::new(10, 20, 30, 40);
        let mut target = CastTargetFieldsA::new(0, 0, 0, 0);
        target.copy_from_cast_source(None);
        assert_eq!(target.fields(), (0, 0, 0, 0));
        target.copy_from_cast_source(Some(&source));
        assert_eq!(target.fields(), (10, 20, 30, 40));
        assert!(!target.differs_from_cast_source(Some(&source)));
        assert!(target.differs_from_cast_source(None));
        assert!(target.differs_from_cast_source(Some(&CastSourceFieldsA::new(10, 20, 30, 41))));
    }

    #[test]
    fn cast_target_fields_b_copy_and_difference_follow_the_source_layout() {
        let source = CastSourceFieldsB::new(0xBEEF, 0x5A);
        let mut target = CastTargetFieldsB::new(0, 0);
        target.copy_from_cast_source(None);
        assert_eq!(target.fields(), (0, 0));
        target.copy_from_cast_source(Some(&source));
        assert_eq!(target.fields(), (0xBEEF, 0x5A));
        assert!(!target.differs_from_cast_source(Some(&source)));
        assert!(target.differs_from_cast_source(None));
        assert!(target.differs_from_cast_source(Some(&CastSourceFieldsB::new(0xBEEF, 0x5B))));
    }
    #[test]
    fn bit_word_at_c_tests_and_sets_bits_below_30() {
        let mut word = BitWordAtC::new(0b1010);
        assert!(word.bit(1));
        assert!(word.bit(3));
        assert!(!word.bit(0));
        assert!(!word.bit(29));
        // 添字 30 以上はワードの内容によらず常に偽。
        let all = BitWordAtC::new(u32::MAX);
        assert!(!all.bit(30));
        assert!(!all.bit(31));
        assert!(!all.bit(1000));
        word.set_bit(0, true);
        assert_eq!(word.word(), 0b1011);
        word.set_bit(3, false);
        assert_eq!(word.word(), 0b0011);
        // 添字 30 以上では何もしない。
        word.set_bit(30, true);
        word.set_bit(31, false);
        assert_eq!(word.word(), 0b0011);
        // 最高の有効添字 29 は通常どおり扱う。
        word.set_bit(29, true);
        assert_eq!(word.word(), 0b0011 | (1 << 29));
    }

    #[test]
    fn state_value_at_c_uses_the_binary_table() {
        assert_eq!(StateValueAtC::new(0).value(), 0.25);
        assert_eq!(StateValueAtC::new(1).value(), 0.5);
        assert_eq!(StateValueAtC::new(2).value(), 0.75);
        assert_eq!(StateValueAtC::new(3).value(), 1.0);
        assert_eq!(StateValueAtC::new(4).value(), 1.0);
    }

    #[test]
    fn keyed_slot_chain_search_and_flag_write() {
        let mut chain = KeyedSlotChain::new(vec![
            Some(KeyedSlotNode::new(7, 0)),
            None,
            Some(KeyedSlotNode::new(9, 0)),
            Some(KeyedSlotNode::new(9, 1)),
        ]);
        assert_eq!(chain.find_keyed_node(7), Some(0));
        // 最初の一致が返る。
        assert_eq!(chain.find_keyed_node(9), Some(2));
        assert_eq!(chain.find_keyed_node(3), None);
        assert_eq!(chain.find_keyed_node_scanned(9), Some(2));
        assert_eq!(chain.find_keyed_node_scanned(3), None);
        // 空スロットより前にある一致へは書き込める。
        chain.set_flag_for_key(7, 0xAB);
        // 空スロットに行き当たると、後方の一致には届かない。
        chain.set_flag_for_key(9, 0xCD);
        let fields: Vec<Option<(u32, u8)>> = vec![
            Some((7, 0xAB)),
            None,
            Some((9, 0)),
            Some((9, 1)),
        ];
        assert_eq!(
            chain,
            KeyedSlotChain::new(
                fields
                    .into_iter()
                    .map(|slot| slot.map(|(key, flag)| KeyedSlotNode::new(key, flag)))
                    .collect()
            )
        );
        // 空スロットが無い連鎖では後方の一致にも書き込める。
        let mut chain = KeyedSlotChain::new(vec![
            Some(KeyedSlotNode::new(1, 0)),
            Some(KeyedSlotNode::new(2, 0)),
        ]);
        chain.set_flag_for_key(2, 0x55);
        chain.set_flag_for_key(8, 0x66);
        assert_eq!(
            chain,
            KeyedSlotChain::new(vec![
                Some(KeyedSlotNode::new(1, 0)),
                Some(KeyedSlotNode::new(2, 0x55)),
            ])
        );
    }

    #[test]
    fn typed_item_array_sets_marker_only_on_matching_type() {
        let mut array = TypedItemArray::new(vec![
            Some(TypedItem::new(0x11, 0)),
            None,
            Some(TypedItem::new(0x22, 0)),
            Some(TypedItem::new(0x11, 3)),
        ]);
        array.set_marker_for_type(0x11, 0x7F);
        assert_eq!(
            array,
            TypedItemArray::new(vec![
                Some(TypedItem::new(0x11, 0x7F)),
                None,
                Some(TypedItem::new(0x22, 0)),
                Some(TypedItem::new(0x11, 0x7F)),
            ])
        );
        // 種別バイトは 0 拡張で比べるため、256 以上の
        // 引数はどの項目にも一致しない。
        array.set_marker_for_type(0x111, 0x01);
        assert_eq!(
            array,
            TypedItemArray::new(vec![
                Some(TypedItem::new(0x11, 0x7F)),
                None,
                Some(TypedItem::new(0x22, 0)),
                Some(TypedItem::new(0x11, 0x7F)),
            ])
        );
    }

    #[test]
    fn linked_form_item_candidate_is_gated_by_table_flag_and_type_byte() {
        let table = FormTypeTable::new(vec![0x40, 0x00, 0xC0]);
        let candidate = CandidateForm::new(0x11);
        let item = LinkedFormItem::new(FormHolder::new(0, 0, Some(candidate)));
        assert!(item.candidate_if_type_flag_set(&table).is_some());
        // ビット 6 が落ちている表エントリでは得られない。
        let item = LinkedFormItem::new(FormHolder::new(0, 1, Some(candidate)));
        assert!(item.candidate_if_type_flag_set(&table).is_none());
        // ビット 7 だけでは足りない (判定はビット 6)。
        let item = LinkedFormItem::new(FormHolder::new(0, 2, Some(candidate)));
        assert!(item.candidate_if_type_flag_set(&table).is_some());
        // 候補が無ければ得られない。
        let item = LinkedFormItem::new(FormHolder::new(0, 0, None));
        assert!(item.candidate_if_type_flag_set(&table).is_none());
        // 種別バイトが 0x11 でなければ得られない。
        let item = LinkedFormItem::new(FormHolder::new(
            0,
            0,
            Some(CandidateForm::new(0x12)),
        ));
        assert!(item.candidate_if_type_flag_set(&table).is_none());
    }

    #[test]
    fn linked_form_chain_predicates_follow_holder_flags() {
        let set = 1 << 22;
        let clear = 0;
        let chain = LinkedFormChain::new(vec![
            None,
            Some(LinkedFormItem::new(FormHolder::new(clear, 0, None))),
            Some(LinkedFormItem::new(FormHolder::new(set, 0, None))),
        ]);
        assert!(chain.any_holder_bit_22_set());
        let chain = LinkedFormChain::new(vec![
            Some(LinkedFormItem::new(FormHolder::new(set | (1 << 21), 0, None))),
            None,
        ]);
        assert!(chain.any_holder_bit_22_set());
        let chain = LinkedFormChain::new(vec![Some(LinkedFormItem::new(FormHolder::new(
            clear, 0, None,
        )))]);
        assert!(!chain.any_holder_bit_22_set());
        // マスク判定: AND が 0 でなくビット 22 が落ちている
        // アイテムだけが数える。
        let chain = LinkedFormChain::new(vec![
            Some(LinkedFormItem::new(FormHolder::new(set | 0x4, 0, None))),
            Some(LinkedFormItem::new(FormHolder::new(0x4, 0, None))),
        ]);
        assert!(chain.any_holder_flags_match_mask_with_bit_22_clear(0x4));
        let chain = LinkedFormChain::new(vec![Some(LinkedFormItem::new(FormHolder::new(
            set | 0x4,
            0,
            None,
        )))]);
        assert!(!chain.any_holder_flags_match_mask_with_bit_22_clear(0x4));
        assert!(!chain.any_holder_flags_match_mask_with_bit_22_clear(0x2));
        let chain = LinkedFormChain::new(vec![Some(LinkedFormItem::new(FormHolder::new(
            0x4, 0, None,
        )))]);
        assert!(!chain.any_holder_flags_match_mask_with_bit_22_clear(0x0));
    }

    #[test]
    fn linked_form_chain_candidate_match_uses_identity_and_bit_22() {
        let table = FormTypeTable::new(vec![0x40]);
        let candidate = CandidateForm::new(0x11);
        let other = CandidateForm::new(0x11);
        let holder = FormHolder::new(0, 0, Some(candidate));
        let chain = LinkedFormChain::new(vec![Some(LinkedFormItem::new(holder))]);
        // 値が同じでも別の対象では一致しない。
        assert!(!chain.any_item_matching_candidate(&other, &table));
        // 同一の対象で、ビット 22 が落ちていれば一致する。
        let target = chain.nodes[0]
            .as_ref()
            .unwrap()
            .candidate_if_type_flag_set(&table)
            .unwrap();
        assert!(chain.any_item_matching_candidate(target, &table));
        // ビット 22 が立っていれば一致しない。
        let chain = LinkedFormChain::new(vec![Some(LinkedFormItem::new(FormHolder::new(
            1 << 22,
            0,
            Some(candidate),
        )))]);
        let target = chain.nodes[0]
            .as_ref()
            .unwrap()
            .candidate_if_type_flag_set(&table)
            .unwrap();
        assert!(!chain.any_item_matching_candidate(target, &table));
    }

    #[test]
    fn swappable_word_groups_swap_every_word() {
        let mut quad = SwappableQuad::new([0x01020304, 0, 0xFFFFFFFF, 0x80000001]);
        quad.swap_all_bytes();
        assert_eq!(quad.words(), [0x04030201, 0, 0xFFFFFFFF, 0x01000080]);
        let mut eight = SwappableEightWords::new([0x01020304; 8]);
        eight.swap_all_bytes();
        assert_eq!(eight.words(), [0x04030201; 8]);
        let mut nine = SwappableNineWords::new([0xA0B0C0D0; 9]);
        nine.swap_all_bytes();
        assert_eq!(nine.words(), [0xD0C0B0A0; 9]);
        // 2 回反転すると元に戻る。
        nine.swap_all_bytes();
        assert_eq!(nine.words(), [0xA0B0C0D0; 9]);
    }

    #[test]
    fn dword_link_difference_covers_presence_and_values() {
        let quad_none = QuadDwordLink::new(None);
        let quad_a = QuadDwordLink::new(Some([1, 2, 3, 4]));
        let quad_a2 = QuadDwordLink::new(Some([1, 2, 3, 4]));
        let quad_b = QuadDwordLink::new(Some([1, 2, 3, 5]));
        assert!(!quad_none.differs_from(&quad_none));
        assert!(quad_none.differs_from(&quad_a));
        assert!(quad_a.differs_from(&quad_none));
        assert!(!quad_a.differs_from(&quad_a2));
        assert!(quad_a.differs_from(&quad_b));
        let pair_none = PairDwordLink::new(None);
        let pair_a = PairDwordLink::new(Some([7, 8]));
        let pair_b = PairDwordLink::new(Some([7, 9]));
        assert!(!pair_none.differs_from(&pair_none));
        assert!(pair_none.differs_from(&pair_a));
        assert!(!pair_a.differs_from(&PairDwordLink::new(Some([7, 8]))));
        assert!(pair_a.differs_from(&pair_b));
    }

    #[test]
    fn pair_chain_difference_covers_marker_values_and_length() {
        let none = PairChainHolder::new(None);
        let head_a = PairChainHolder::new(Some(PairChainHead::new(1, vec![10, 20])));
        let head_a2 = PairChainHolder::new(Some(PairChainHead::new(1, vec![10, 20])));
        let head_marker = PairChainHolder::new(Some(PairChainHead::new(2, vec![10, 20])));
        let head_value = PairChainHolder::new(Some(PairChainHead::new(1, vec![10, 21])));
        let head_longer = PairChainHolder::new(Some(PairChainHead::new(1, vec![10, 20, 30])));
        assert!(!none.differs_from(&none));
        assert!(none.differs_from(&head_a));
        assert!(head_a.differs_from(&none));
        assert!(!head_a.differs_from(&head_a2));
        assert!(head_a.differs_from(&head_marker));
        assert!(head_a.differs_from(&head_value));
        assert!(head_a.differs_from(&head_longer));
        assert!(head_longer.differs_from(&head_a));
    }


    #[test]
    fn flag_byte_at_28_sets_and_clears_bit_0_by_value() {
        let mut flag = FlagByteAt28::new(0b1010_0000);
        // 値 0 でビット 0 が立ち、他のビットは保存される。
        flag.apply_flag_value(0);
        assert_eq!(flag.byte(), 0b1010_0001);
        // 0 でない値でビット 0 が落ちる。
        flag.apply_flag_value(7);
        assert_eq!(flag.byte(), 0b1010_0000);
        flag.apply_flag_value(0);
        flag.apply_flag_value(1);
        assert_eq!(flag.byte(), 0b1010_0000);
    }

    #[test]
    fn effect_item_apply_kind_gates_on_holder_bits() {
        // ビット 5 だけが立っている保持者では種別 1 だけが通る。
        let holder = EffectHolder::new(1 << 5, 0, 0);
        let mut item = EffectItemFields::new(0, 0, 0, 0, 0, holder, 9.0, String::new());
        assert!(item.apply_kind(1));
        assert_eq!(item.presence(), 1);
        assert_eq!(item.scale(), -1.0);
        // ビット 6 と 4 が落ちているため種別 2 と 0 は通らず、何も格納されない。
        let mut item = EffectItemFields::new(0, 0, 0, 7, 0, holder, 9.0, String::new());
        assert!(!item.apply_kind(2));
        assert!(!item.apply_kind(0));
        assert_eq!(item.presence(), 7);
        assert_eq!(item.scale(), 9.0);
        // それ以外の種別はビットと無関係に通らない。
        assert!(!item.apply_kind(3));
        assert!(!item.apply_kind(-1));
        // ビット 4 と 6 が立っていれば種別 0 と 2 が通る。
        let holder = EffectHolder::new((1 << 4) | (1 << 6), 0, 0);
        let mut item = EffectItemFields::new(0, 0, 0, 0, 0, holder, 0.0, String::new());
        assert!(item.apply_kind(0));
        assert_eq!(item.presence(), 0);
        assert!(item.apply_kind(2));
        assert_eq!(item.presence(), 2);
    }

    #[test]
    fn effect_item_copy_from_source_gates_each_field() {
        // 種別表のエントリ 0 のビット 1 が立っているため +0x10 が写る。
        let table = RecordTypeTable::new(vec![[0b10, 0, 0, 0], [0, 0, 0, 0]]);
        let source = EffectItemFields::new(
            10,
            20,
            30,
            0,
            40,
            EffectHolder::new(1 << 5, 0, 0),
            3.0,
            "src".to_string(),
        );
        let mut target = EffectItemFields::new(
            -1,
            -2,
            -3,
            0,
            -4,
            EffectHolder::new(0, 1, 0),
            8.0,
            "dst".to_string(),
        );
        target.copy_from_source(&source, &table);
        // 種別判定 (存在 DWORD 0 = 種別 0、保持者ビット 5 は無関係) は
        // 通らないが、3 つの値は門を通って写り、最後の格納で scale は -1.0。
        assert_eq!(target.value_at_0(), 10);
        assert_eq!(target.value_at_4(), -2);
        assert_eq!(target.value_at_8(), 30);
        assert_eq!(target.value_at_10(), 40);
        assert_eq!(target.text(), "src");
        assert_eq!(target.scale(), -1.0);
        // 存在 DWORD が 0 でない供給元では +0x4 も写る。
        let source = EffectItemFields::new(
            1,
            22,
            3,
            5,
            4,
            EffectHolder::new(0, 0, 0),
            0.0,
            String::new(),
        );
        let mut target = EffectItemFields::new(
            0,
            -9,
            0,
            1,
            0,
            EffectHolder::new(0, 0, 0),
            0.0,
            String::new(),
        );
        target.copy_from_source(&source, &table);
        assert_eq!(target.value_at_4(), 22);
        // 負の値と、保持者ビットで抑止された値は写らない。
        let source = EffectItemFields::new(
            -5,
            6,
            7,
            1,
            8,
            EffectHolder::new(1 << 7, 0, 0),
            0.0,
            String::new(),
        );
        let mut target = EffectItemFields::new(
            100,
            200,
            300,
            1,
            400,
            EffectHolder::new(0, 0, 0),
            0.0,
            String::new(),
        );
        target.copy_from_source(&source, &table);
        assert_eq!(target.value_at_0(), 100);
        assert_eq!(target.value_at_8(), 300);
        // 種別表のビット 1 が落ちていれば +0x10 は -1 になる。
        let table = RecordTypeTable::new(vec![[0, 0, 0, 0]]);
        let source = EffectItemFields::new(
            1,
            2,
            3,
            0,
            44,
            EffectHolder::new(0, 0, 0),
            0.0,
            String::new(),
        );
        let mut target = EffectItemFields::new(
            0,
            0,
            0,
            0,
            55,
            EffectHolder::new(0, 0, 0),
            0.0,
            String::new(),
        );
        target.copy_from_source(&source, &table);
        assert_eq!(target.value_at_10(), -1);
    }

    #[test]
    fn global_value_cells_return_cell_or_zero() {
        let cells = GlobalValueCells::new([10, -20, 30, -40, 50, -60]);
        assert_eq!(cells.value_for_index(0), 10);
        assert_eq!(cells.value_for_index(5), -60);
        assert_eq!(cells.value_for_index(6), 0);
        assert_eq!(cells.value_for_index(u32::MAX), 0);
    }

    #[test]
    fn serial_data_block_swaps_dwords_and_the_word() {
        let mut bytes = [0u8; 72];
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = index as u8;
        }
        let mut block = SerialDataBlock::new(bytes);
        block.swap_all_bytes();
        let out = block.bytes();
        // 先頭 DWORD と末尾 (+0x44) の DWORD は 4 バイト反転する。
        assert_eq!(&out[0..4], &[3, 2, 1, 0]);
        assert_eq!(&out[0x44..0x48], &[71, 70, 69, 68]);
        // +0x14 のワードは 2 バイトだけ反転し、隣の 2 バイトはそのまま。
        assert_eq!(&out[0x14..0x18], &[21, 20, 22, 23]);
        // もう一度行うと元に戻る。
        block.swap_all_bytes();
        assert_eq!(block.bytes(), bytes);
    }

    #[test]
    fn form_list_difference_covers_base_count_and_subset() {
        let mine = FormListFields::new(7, vec![1, 2, 3]);
        // 種別バイトが一致すれば、その時点で異なる。
        assert!(mine.differs_from(Some(&FormListFields::new(7, vec![1, 2, 3]))));
        // 種別バイトが異なり、項目が順序違いで一致すれば異ならない。
        assert!(!mine.differs_from(Some(&FormListFields::new(9, vec![3, 2, 1]))));
        // 重複項目は消費されないため、相手に 1 つあれば足りる。
        let dup = FormListFields::new(7, vec![5, 5]);
        assert!(!dup.differs_from(Some(&FormListFields::new(9, vec![5, 6]))));
        // 個数が異なれば異なる。
        assert!(mine.differs_from(Some(&FormListFields::new(9, vec![1, 2]))));
        // 項目が見つからなければ異なる。
        assert!(mine.differs_from(Some(&FormListFields::new(9, vec![1, 2, 4]))));
        // 相手が不在なら異なる。
        assert!(mine.differs_from(None));
        // 両方とも空なら異ならない。
        let empty = FormListFields::new(7, vec![]);
        assert!(!empty.differs_from(Some(&FormListFields::new(9, vec![]))));
    }

    #[test]
    fn effect_chain_total_adds_and_subtracts_gated_items() {
        // エントリ 2 のビット 1 が立っている (範囲の門が効く)。
        let table = RecordTypeTable::new(vec![[0, 0, 0, 0], [0, 0, 0, 0], [0b10, 0, 0, 0]]);
        let add = EffectItemFields::new(
            10,
            0,
            3,
            1,
            0,
            EffectHolder::new(0, 2, 7),
            0.0,
            String::new(),
        );
        let subtract = EffectItemFields::new(
            4,
            0,
            2,
            1,
            0,
            EffectHolder::new(1 << 2, 2, 7),
            0.0,
            String::new(),
        );
        // 種別添字が違うため対象外。
        let other_type = EffectItemFields::new(
            100,
            0,
            1,
            1,
            0,
            EffectHolder::new(0, 1, 7),
            0.0,
            String::new(),
        );
        // 範囲 DWORD が違うため対象外。
        let wrong_range = EffectItemFields::new(
            100,
            0,
            1,
            1,
            0,
            EffectHolder::new(0, 2, 8),
            0.0,
            String::new(),
        );
        // 個数が 0 以下なら 1 に読み替える。
        let unit_count = EffectItemFields::new(
            6,
            0,
            0,
            1,
            0,
            EffectHolder::new(0, 2, 7),
            0.0,
            String::new(),
        );
        // ビット 7 で個数が 0 になり 1 に読み替えられ、
        // ビット 8 で基礎値が 0 になるため寄与は 0。
        let suppressed = EffectItemFields::new(
            50,
            0,
            9,
            1,
            0,
            EffectHolder::new((1 << 7) | (1 << 8), 2, 7),
            0.0,
            String::new(),
        );
        let chain = EffectChain::new(vec![add, subtract, other_type, wrong_range, unit_count, suppressed]);
        // 位置対応の判別ケース: 第 2 引数 7 は存在 DWORD の門
        // (回避値 3) であり、全アイテムの存在 DWORD は 1
        // なので全て対象外になる。第 3 引数 1 も範囲 DWORD
        // の門 (回避値 0x49) で範囲値 7/8 と合わない。
        // 門を取り違えた実装では 28 になる呼び出しである。
        assert_eq!(chain.total_for(&table, 2, 7, 1), 0.0);
        // 両方の門を回避値で外すと、範囲が違うアイテムも
        // 対象になる: 10*3 - 4*2 + 100*1 + 6*1 + 0 = 128。
        assert_eq!(chain.total_for(&table, 2, 3, 0x49), 128.0);
        // 存在 DWORD の門が値 1 で通り、範囲の門が値 7 で
        // 範囲値 8 のアイテムだけを落とす:
        // 10*3 - 4*2 + 6*1 + 0 = 28。
        assert_eq!(chain.total_for(&table, 2, 1, 7), 28.0);
        // 存在側だけを回避値 3 で外し、範囲の門を値 7 で
        // 通しても同じ対象集合になる。
        assert_eq!(chain.total_for(&table, 2, 3, 7), 28.0);
        // 範囲側だけを回避値 0x49 で外し、存在の門を値 1 で
        // 通すと範囲が違うアイテムも対象になる。
        assert_eq!(chain.total_for(&table, 2, 1, 0x49), 128.0);
        // 存在 DWORD が合わなければ、範囲側を外しても
        // 全て対象外。
        assert_eq!(chain.total_for(&table, 2, 2, 0x49), 0.0);
        // 種別表のビット 1 が立っていなければ範囲の門は
        // 効かず、範囲値が合わなくても全て対象になる。
        let unflagged = RecordTypeTable::new(vec![[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]);
        assert_eq!(chain.total_for(&unflagged, 2, 1, 999), 128.0);
        // 空の連鎖は 0。
        assert_eq!(EffectChain::new(vec![]).total_for(&table, 2, 3, 0x49), 0.0);
    }

    #[test]
    fn text_record_replace_only_when_different() {
        let mut record = TextRecordAt3C::new("hello".to_string());
        // 一致するテキストでは何も起きない。
        record.replace_text_if_different(Some("hello"));
        assert_eq!(record.text_copy(), "hello");
        // 異なるテキストへ差し替わる。
        record.replace_text_if_different(Some("world"));
        assert_eq!(record.text_copy(), "world");
        // 不在の新しいテキストは、空でないテキストを空にする。
        record.replace_text_if_different(None);
        assert_eq!(record.text_copy(), "");
        // 空のテキストに不在を渡しても何も起きない。
        record.replace_text_if_different(None);
        assert_eq!(record.text_copy(), "");
        // 空のテキストへ present なテキストが入る。
        record.replace_text_if_different(Some("again"));
        assert_eq!(record.text_copy(), "again");
    }
}
