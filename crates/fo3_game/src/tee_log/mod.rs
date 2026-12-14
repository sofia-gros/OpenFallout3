//! # tee_log — コンソール出力の `.log` ファイルへの二重化 (tee)
//!
//! オーナー指示 (2026-12-15): ゲームのログ出力は全て `.log` ファイルに
//! まとめ、同時にコンソールにも同じ内容を出すこと。
//!
//! 本モジュールは `main` の冒頭で一度だけ [`install`] を呼び、標準出力と
//! 標準エラーを OS のパイプへ付け替える。ポンプスレッドがパイプを読み、
//! 各チャンクを「元のコンソール出力先」と「ログファイル」の両方へ書き写す。
//! 既存の `println!` / `eprintln!` 呼び出し箇所 (全クレートで約450箇所) は
//! 一切変更しない。パニック出力は標準エラーを通るため、同じ経路で
//! ログファイルにも残る。
//!
//! ログファイルはプロセスのカレントディレクトリに `fo3_game.log` として
//! 追記モードで開き、起動ごとにバナー行 (現地日時と pid) を1行書く。
//!
//! 終了時の保証: パイプには排出保証がないため、素朴な実装ではプロセス
//! 終了直前の出力 (末尾の行やパニックメッセージ) がポンプに届く前に
//! 失われる。そこで [`install`] は [`TeeGuard`] を返し、`main` がそれを
//! 保持することで、正常終了時もパニックの巻き戻し時も `Drop` から
//! 排出処理 ([`drain`]) が走る: 標準出力/標準エラーを元の出力先へ
//! 戻してパイプへの流入を止め、ポンプが残りを全て書き切るのを
//! 上限付きで待つ。
//!
//! 失敗時は決して起動を妨げない: ファイルが開けなければ何もせず、
//! パイプの設置に失敗したらファイルへその旨を1行残して素のコンソール
//! 出力のまま続行する。

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
use unix as platform;
#[cfg(windows)]
use windows as platform;
#[cfg(not(any(unix, windows)))]
use fallback as platform;

/// 未対応プラットフォーム用の代替実装 (日時整形のみ)。
#[cfg(not(any(unix, windows)))]
mod fallback {
    /// 現地時刻 API を持たない環境向けに、UNIX エポック秒をそのまま返す。
    pub(super) fn local_timestamp() -> String {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("epoch-{secs}")
    }
}

/// ログファイル名 (カレントディレクトリに作成する)。
const LOG_FILE_NAME: &str = "fo3_game.log";

/// プラットフォーム側の準備結果。
///
/// `activate` を呼んだ時点で標準出力/標準エラーがパイプへ向き直る。
/// ポンプスレッドの起動に成功してから有効化できるよう、生成と有効化を
/// 分けている (ポンプ不在のまま付け替えるとパイプが詰まるため)。
pub(crate) struct Prepared {
    /// パイプの読み取り端 (ポンプが読む)。
    reader: File,
    /// 元のコンソール出力先への書き込み口。
    console: Box<dyn Write + Send>,
    /// 標準出力/標準エラーをパイプ書き込み端へ付け替える手続き。
    activate: Box<dyn FnOnce() + Send>,
    /// 終了時に標準出力/標準エラーを元の出力先へ戻し、プロセス内の
    /// パイプ書き込み端を全て閉じる手続き (ポンプが EOF を得るため)。
    restore: Box<dyn FnOnce() + Send>,
}

/// 排出処理の状態 (`install` 成功時に一度だけ設定される)。
struct DrainState {
    /// プラットフォーム側の復旧手続き。
    restore: Box<dyn FnOnce() + Send>,
    /// ポンプスレッドが終了したら立つフラグ。
    done: Arc<AtomicBool>,
}

/// 排出処理の登録先と二重実行防止フラグ。
static DRAIN: Mutex<Option<DrainState>> = Mutex::new(None);
static DRAINED: AtomicBool = AtomicBool::new(false);

/// ログ二重化の保持ガード。`main` がローカル変数として保持し、スコープを
/// 抜ける (正常終了・パニックの巻き戻し) 際に排出処理を行う。
pub struct TeeGuard {
    /// ダミー (型に中身は要らない: 振る舞いは Drop と static 側にある)。
    _private: (),
}

impl Drop for TeeGuard {
    fn drop(&mut self) {
        drain();
    }
}

/// 終了時の排出処理: 標準出力/標準エラーを元へ戻してパイプへの流入を
/// 止め、ポンプが残りの全チャンクを書き切るのを上限付き (500ms) で待つ。
///
/// 上限があるのは、子プロセス (ffmpeg 等) がパイプ書き込み端を継承して
/// 保持し続ける場合に EOF が来ず、終了が無期限に延びるのを防ぐため。
/// 二重に呼ばれても2回目以降は何もしない。
fn drain() {
    if DRAINED.swap(true, Ordering::SeqCst) {
        return;
    }
    let state = DRAIN.lock().ok().and_then(|mut slot| slot.take());
    if let Some(state) = state {
        (state.restore)();
        for _ in 0..100 {
            if state.done.load(Ordering::SeqCst) {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}

/// ログの二重化を設置する。`main` の最初の文として呼び、返った
/// [`TeeGuard`] を `main` の終了まで保持すること。
///
/// どの段階で失敗しても例外を出さず、素のコンソール出力へフォール
/// バックする (その場合のガードは何もしない)。
pub fn install() -> TeeGuard {
    let mut log = match OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_FILE_NAME)
    {
        Ok(file) => file,
        Err(_) => {
            return TeeGuard { _private: () };
        }
    };
    // バナーはポンプ起動前に単独で書くため、ファイル先頭への出現が保証される。
    let _ = writeln!(log, "{}", banner_line());
    let _ = log.flush();
    if !start_pump(&log) {
        let _ = writeln!(
            log,
            "[tee_log] tee の設置に失敗したため、このセッションはコンソール出力のみです。"
        );
        let _ = log.flush();
    }
    TeeGuard { _private: () }
}

/// 起動バナー行 (現地日時と pid を含むセッション区切り)。
fn banner_line() -> String {
    format!(
        "==== fo3_game セッション開始: {} (pid {}) ====",
        platform::local_timestamp(),
        std::process::id()
    )
}

/// ポンプスレッドを起動し、成功したら標準出力/標準エラーを付け替える。
/// あわせて終了時の排出処理 (復旧手続きとポンプ終了フラグ) を登録する。
#[cfg(any(unix, windows))]
fn start_pump(log: &File) -> bool {
    let Ok(pump_log) = log.try_clone() else {
        return false;
    };
    let Some(prepared) = platform::prepare() else {
        return false;
    };
    let Prepared {
        reader,
        console,
        activate,
        restore,
    } = prepared;
    let done = Arc::new(AtomicBool::new(false));
    let pump_done = Arc::clone(&done);
    let spawned = thread::Builder::new()
        .name("tee-log-pump".to_string())
        .spawn(move || {
            pump_loop(reader, console, pump_log);
            pump_done.store(true, Ordering::SeqCst);
        });
    match spawned {
        Ok(_) => {
            if let Ok(mut slot) = DRAIN.lock() {
                *slot = Some(DrainState { restore, done });
            }
            activate();
            true
        }
        Err(_) => false,
    }
}

/// 未対応プラットフォームでは二重化しない (バナーと注記のみが残る)。
#[cfg(not(any(unix, windows)))]
fn start_pump(_log: &File) -> bool {
    false
}

/// ポンプ本体: パイプから読み、コンソールとログファイルの両方へ書き写す。
///
/// 書き込みはチャンク単位で即座にフラッシュし、コンソール表示が
/// リアルタイムに追随するようにする。読み取りが EOF/エラーになったら
/// (通常はプロセス終了時) スレッドを終える。
fn pump_loop(mut reader: File, mut console: Box<dyn Write + Send>, mut log: File) {
    let mut buf = [0u8; 8192];
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let chunk = &buf[..n];
                let _ = console.write_all(chunk);
                let _ = console.flush();
                let _ = log.write_all(chunk);
                let _ = log.flush();
            }
            Err(_) => break,
        }
    }
}
