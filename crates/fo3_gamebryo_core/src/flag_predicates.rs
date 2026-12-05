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
}
