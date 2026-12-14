//! Windows 版の tee 設置: `CreatePipe` + `SetStdHandle` による付け替え。
//!
//! 手順:
//! 1. 継承可能な匿名パイプを作る。継承を許可するのは、Bink 再生で
//!    起動する ffmpeg 等の子プロセスの標準エラーも同じパイプへ合流させ、
//!    ログに残すためである。
//! 2. 元の標準出力ハンドル (無効なら標準エラー) を書き戻し先として
//!    保存する。
//! 3. ポンプスレッド起動後、`activate` が `SetStdHandle` で標準出力と
//!    標準エラーの両方をパイプ書き込み端へ向ける。Rust 標準ライブラリは
//!    標準ハンドルを初回利用時に取得するため、`main` 冒頭での付け替えが
//!    そのまま全ての `println!` / `eprintln!` に効く。
//!
//! 書き戻しの文字コード: 書き戻し先が実コンソールの場合は `WriteFile`
//! では UTF-8 バイト列がコードページで誤解釈され日本語が文字化けする
//! ため、標準ライブラリ自身と同様に UTF-8 を UTF-16 へ変換して
//! `WriteConsoleW` で書く。チャンク境界で分断されたマルチバイト文字は
//! 未完バイト列として保持し、次のチャンクと結合してから変換する。
//! 書き戻し先がファイル/パイプ (リダイレクト時) の場合は生バイトを
//! `WriteFile` で書く。
//!
//! Win32 API は `windows-sys` 等に依存せず、本モジュール内で最小限の
//! 宣言を自前で持つ (必要 API が小さく安定しているため)。

use std::fs::File;
use std::io::{self, Write};
use std::os::windows::io::FromRawHandle;

use super::Prepared;

/// Win32 の汎用ハンドル。
type Handle = *mut core::ffi::c_void;
/// Win32 の BOOL。
type Bool = i32;

/// スレッド間で受け渡せるハンドルラッパ。
///
/// `core::ffi::c_void` が `!Send` のため、生のハンドル値を持つ構造体や
/// クロージャは自動では `Send` にならない。Win32 の標準ハンドルや
/// パイプハンドルはプロセス全体で有効で、どのスレッドから使っても
/// 安全であるため、この薄い包みで `Send` を明示する。
#[derive(Clone, Copy)]
struct SendHandle(Handle);

// SAFETY: 上記コメントの通り、包むハンドルはプロセス全体で有効で
// スレッドを跨いだ使用が Win32 の契約上安全である。
unsafe impl Send for SendHandle {}

// STD_OUTPUT_HANDLE ((DWORD)-11) / STD_ERROR_HANDLE ((DWORD)-12)。
const STD_OUTPUT_HANDLE: u32 = 0xFFFF_FFF5;
const STD_ERROR_HANDLE: u32 = 0xFFFF_FFF4;
const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;

/// `CreatePipe` に渡す SECURITY_ATTRIBUTES (ハンドル継承の許可に使う)。
#[repr(C)]
struct SecurityAttributes {
    length: u32,
    security_descriptor: *mut core::ffi::c_void,
    inherit_handle: Bool,
}

/// `GetLocalTime` が埋める SYSTEMTIME。
#[repr(C)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

extern "system" {
    fn GetStdHandle(which: u32) -> Handle;
    fn CreatePipe(
        read: *mut Handle,
        write: *mut Handle,
        attrs: *mut SecurityAttributes,
        size: u32,
    ) -> Bool;
    fn SetStdHandle(which: u32, handle: Handle) -> Bool;
    fn CloseHandle(handle: Handle) -> Bool;
    fn GetConsoleMode(handle: Handle, mode: *mut u32) -> Bool;
    fn WriteConsoleW(
        handle: Handle,
        buffer: *const u16,
        chars: u32,
        written: *mut u32,
        reserved: *mut core::ffi::c_void,
    ) -> Bool;
    fn WriteFile(
        handle: Handle,
        buffer: *const u8,
        bytes: u32,
        written: *mut u32,
        overlapped: *mut core::ffi::c_void,
    ) -> Bool;
    fn GetLocalTime(time: *mut SystemTime);
}

/// パイプと書き戻し先ハンドルを用意する。失敗したら `None`。
pub(super) fn prepare() -> Option<Prepared> {
    // SAFETY: 以下の Win32 呼び出しは全て戻り値を確認する。読み取り端の
    // 所有権は File へ移し、書き込み端は SetStdHandle で標準ハンドルへ
    // 設定した後、終了時の restore で CloseHandle する (それまでは
    // 標準ハンドル経由の参照があるため閉じない)。
    unsafe {
        let console_out = GetStdHandle(STD_OUTPUT_HANDLE);
        let console_err = GetStdHandle(STD_ERROR_HANDLE);
        let usable = |h: Handle| !h.is_null() && h != INVALID_HANDLE_VALUE;
        let target = if usable(console_out) {
            console_out
        } else if usable(console_err) {
            console_err
        } else {
            return None;
        };

        let mut read: Handle = std::ptr::null_mut();
        let mut write: Handle = std::ptr::null_mut();
        let mut attrs = SecurityAttributes {
            length: std::mem::size_of::<SecurityAttributes>() as u32,
            security_descriptor: std::ptr::null_mut(),
            inherit_handle: 1,
        };
        if CreatePipe(&mut read, &mut write, &mut attrs, 0) == 0 {
            return None;
        }

        let mut mode = 0u32;
        let is_console = GetConsoleMode(target, &mut mode) != 0;
        let reader = File::from_raw_handle(read);
        let console: Box<dyn Write + Send> = Box::new(ConsoleWriter {
            handle: SendHandle(target),
            is_console,
            pending: Vec::new(),
        });
        // ハンドルはコピー可能な素値なので、有効化用と復旧用に分ける。
        let write_for_activate = SendHandle(write);
        let write_for_restore = SendHandle(write);
        let target_for_restore = SendHandle(target);
        let activate = Box::new(move || {
            // ラッパ全体を束縛してから中身を使う (フィールド単位の
            // 分離キャプチャで生ポインタだけが捕捉されるのを防ぐ)。
            let write_h = write_for_activate;
            SetStdHandle(STD_OUTPUT_HANDLE, write_h.0);
            SetStdHandle(STD_ERROR_HANDLE, write_h.0);
        }) as Box<dyn FnOnce() + Send>;
        let restore = Box::new(move || {
            // 標準ハンドルを元の出力先へ戻し、パイプ書き込み端を閉じる。
            // これでプロセス内の書き込み端への参照が消え、ポンプは
            // 残りを読み切って EOF に到達できる (子プロセスが継承した
            // 書き込み端を保持している場合は EOF はその終了待ちになるが、
            // 排出側に上限があるため終了が無期限に延びることはない)。
            let target_h = target_for_restore;
            let write_h = write_for_restore;
            SetStdHandle(STD_OUTPUT_HANDLE, target_h.0);
            SetStdHandle(STD_ERROR_HANDLE, target_h.0);
            CloseHandle(write_h.0);
        }) as Box<dyn FnOnce() + Send>;
        Some(Prepared {
            reader,
            console,
            activate,
            restore,
        })
    }
}

/// 現地日時を `YYYY-MM-DD HH:MM:SS` 形式で返す (`GetLocalTime` 使用)。
pub(super) fn local_timestamp() -> String {
    // SAFETY: GetLocalTime は呼び出し側が用意した SYSTEMTIME を埋めるだけの
    // 単純な取得 API で、失敗を返さない。
    unsafe {
        let mut st: SystemTime = std::mem::zeroed();
        GetLocalTime(&mut st);
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            st.year, st.month, st.day, st.hour, st.minute, st.second
        )
    }
}

/// 元の標準ハンドルへの書き戻し口。
///
/// 実コンソール向けは UTF-16 化して `WriteConsoleW`、それ以外は
/// 生バイトを `WriteFile` で書く。どちらも OS 呼び出し時点で即時に
/// 書き込まれるため `flush` は不要 (バッファを持たない)。
struct ConsoleWriter {
    /// 書き戻し先の標準ハンドル (所有しない: プロセス標準のもの)。
    handle: SendHandle,
    /// 書き戻し先が実コンソールかどうか。
    is_console: bool,
    /// チャンク境界で分断された UTF-8 の未完バイト列 (コンソール時)。
    pending: Vec<u8>,
}

impl ConsoleWriter {
    /// UTF-16 化してコンソールへ全て書く。
    fn write_wide(&mut self, text: &str) -> io::Result<()> {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut offset = 0usize;
        while offset < wide.len() {
            let mut written = 0u32;
            // SAFETY: handle は prepare で有効性を確認済みの標準ハンドル。
            // バッファは wide の未送信部分を正確に指す。
            let ok = unsafe {
                WriteConsoleW(
                    self.handle.0,
                    wide.as_ptr().add(offset),
                    (wide.len() - offset) as u32,
                    &mut written,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            if written == 0 {
                break;
            }
            offset += written as usize;
        }
        Ok(())
    }

    /// `pending` 内の変換可能な分をコンソールへ送り出す。
    ///
    /// 末尾の未完マルチバイト列は次チャンクまで保持する。不正なバイト列は
    /// 置換文字 (U+FFFD) で進め、ここで詰まらないようにする。
    fn drain_pending(&mut self) -> io::Result<()> {
        loop {
            match std::str::from_utf8(&self.pending) {
                Ok(_) => {
                    let text = String::from_utf8_lossy(&self.pending).into_owned();
                    self.pending.clear();
                    return self.write_wide(&text);
                }
                Err(e) => {
                    let valid = e.valid_up_to();
                    if valid > 0 {
                        let text = String::from_utf8_lossy(&self.pending[..valid]).into_owned();
                        self.pending.drain(..valid);
                        self.write_wide(&text)?;
                        continue;
                    }
                    match e.error_len() {
                        Some(len) => {
                            self.pending.drain(..len);
                            self.write_wide("\u{FFFD}")?;
                        }
                        None => return Ok(()),
                    }
                }
            }
        }
    }
}

impl Write for ConsoleWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.is_console {
            self.pending.extend_from_slice(buf);
            self.drain_pending()?;
            return Ok(buf.len());
        }
        let mut offset = 0usize;
        while offset < buf.len() {
            let mut written = 0u32;
            // SAFETY: handle は prepare で有効性を確認済みの標準ハンドル。
            // バッファは buf の未送信部分を正確に指す。
            let ok = unsafe {
                WriteFile(
                    self.handle.0,
                    buf.as_ptr().add(offset),
                    (buf.len() - offset) as u32,
                    &mut written,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            if written == 0 {
                break;
            }
            offset += written as usize;
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        // WriteFile/WriteConsoleW は呼び出し時点で書き込みが完了するため、
        // ここで送り出すべき保留データはない (pending は未完文字の保持用)。
        Ok(())
    }
}
