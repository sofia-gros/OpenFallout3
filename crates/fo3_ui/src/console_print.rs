//! コンソール出力転送 (原典アドレス 0x006195d0、正典ファイル
//! `src/f3staging/f3blk_00600000_o2.cpp`、67 バイト、バイナリ逆アセンブルで照合済み)。
//!
//! 正体は printf 形式のコンソール出力関数である。呼び出し側の宣言は複数ファイルで
//! `(const char*, ...)` であり、書式文字列と可変引数を伴ってコンソールコマンドの
//! ハンドラ群から呼ばれる (例: `"Script processing %s"`)。本体は固定引数ビューでは
//! 第1引数が書式ポインタ、第2引数スロットのアドレスが可変引数ブロックへの
//! ポインタとして転送される。
//!
//! 計算トレース (バイナリ確認済み、評価順序まで一致させること):
//! 1. 大域管理シングルトン (0x01075b24) が null なら何もせず戻る。
//! 2. その先頭バイト (有効フラグ) が 0 なら何もせず戻る。
//! 3. サブシステム取得関数 (0x0062b5d0) に index 1 を渡して対象を取得する (1回目)。
//! 4. 対象の +0x38 の符号付きバイト (状態) が 0 より大きい、または大域フラグ
//!    バイト (0x0108c66c) が非 0 のときだけ転送する。`||` の短絡により、
//!    状態が正なら大域フラグは読まれない。
//! 5. 転送時は取得関数をもう一度呼び (2回目)、その戻り対象の出力メソッド
//!    (0x0062b190、書式文字列と可変引数ブロックを受ける) を呼ぶ。
//!
//! 依存先はいずれも未実装のため named seam とする:
//! - 取得関数 0x0062b5d0 と出力メソッド 0x0062b190 は台帳分類 ui_menus・未実装。
//! - 原典では取得関数の戻り値ポインタに null チェックがなく、null の場合は
//!   +0x38 読みで未定義動作になる。未定義動作は一致対象外 (オーナー規則) の
//!   ため、本下書きでは seam 側が常に対象実体を返す前提でモデル化する。

/// 可変引数ブロックの 1 要素。原典では書式側が出力メソッド内で解釈する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConsoleArg<'a> {
    /// 符号付き整数引数。
    Int(i32),
    /// 符号なし整数引数。
    UInt(u32),
    /// 浮動小数点引数。
    Float(f64),
    /// 文字列引数。
    Text(&'a str),
    /// ポインタ引数 (アドレス値そのまま)。
    Pointer(usize),
}

/// サブシステム対象の不透明ハンドル。実体は seam 側が保持する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubsystemHandle(pub u32);

/// コンソール出力転送が触るホスト側の依存一式 (named seam)。
pub trait ConsoleHost {
    /// 大域管理シングルトンの有効フラグを読む。
    ///
    /// 戻り値: シングルトンのポインタ自体が null なら `None`、
    /// 存在すれば先頭バイトが非 0 かどうかを `Some` で返す。
    fn manager_enabled(&self) -> Option<bool>;

    /// サブシステム取得 (原典 0x0062b5d0)。本関数からは index は常に 1。
    fn get_subsystem(&mut self, index: i32) -> SubsystemHandle;

    /// 取得済み対象の状態バイト (+0x38、符号付き) を読む。
    fn subsystem_state(&self, handle: SubsystemHandle) -> i8;

    /// 大域フラグバイト (0x0108c66c) が非 0 かどうか。
    fn force_output_flag(&self) -> bool;

    /// 対象の書式付き出力メソッド (原典 0x0062b190)。
    ///
    /// `args` は可変引数ブロック全体であり、原典では第2引数スロットの
    /// アドレスがそのまま渡る (中身は本関数では一切解釈しない)。
    fn subsystem_print(&mut self, handle: SubsystemHandle, format: &str, args: &[ConsoleArg<'_>]);
}

/// コンソールへ書式付きで出力する (原典 0x006195d0)。
///
/// ゲート条件が成立しない場合は何も起きない。成立した場合は取得を
/// 2 回目として行い、その対象へ `format` と `args` をそのまま転送する。
pub fn console_print<H: ConsoleHost>(host: &mut H, format: &str, args: &[ConsoleArg<'_>]) {
    let enabled = match host.manager_enabled() {
        None => return,
        Some(enabled) => enabled,
    };
    if !enabled {
        return;
    }
    let first = host.get_subsystem(1);
    if host.subsystem_state(first) > 0 || host.force_output_flag() {
        let second = host.get_subsystem(1);
        host.subsystem_print(second, format, args);
    }
}
