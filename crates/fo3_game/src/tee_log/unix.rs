//! Unix 版の tee 設置: `pipe(2)` / `dup(2)` / `dup2(2)` による fd の付け替え。
//!
//! 手順:
//! 1. パイプを作り、元の標準出力 (fd 1) を `dup` で保存する
//!    (fd 1 が無効なら標準エラー fd 2 の保存を使う)。
//! 2. ポンプスレッド起動後、`activate` が fd 1 と fd 2 の両方を同じ
//!    パイプ書き込み端へ `dup2` する。両ストリームを1本のパイプに
//!    合流させることで、コンソールで見えていた通りの出現順序が
//!    ログファイルにもそのまま残る。
//!
//! 制約: 標準出力と標準エラーが別々の出力先を指している場合、合流した
//! 出力は標準出力側の保存先にのみ書き戻される (標準エラー側の出力先へは
//! 届かなくなる)。通常の対話実行や両方とも同一ファイルへのリダイレクト
//! ではこの制約は表面化しない。

use std::fs::File;
use std::io::Write;
use std::os::unix::io::FromRawFd;

use super::Prepared;

/// パイプと保存済みコンソール fd を用意する。失敗したら `None`。
pub(super) fn prepare() -> Option<Prepared> {
    // SAFETY: 以下の libc 呼び出しは全て戻り値を確認し、失敗時は fd を
    // 閉じてから None を返す。所有権は File へ移した時点で Rust 側へ移る。
    unsafe {
        let mut fds: [libc::c_int; 2] = [0; 2];
        if libc::pipe(fds.as_mut_ptr()) != 0 {
            return None;
        }
        let (read_fd, write_fd) = (fds[0], fds[1]);

        // 元のコンソール出力先を保存する (fd 1 優先、無ければ fd 2)。
        let saved_out = libc::dup(libc::STDOUT_FILENO);
        let saved_err = libc::dup(libc::STDERR_FILENO);
        let console_fd = if saved_out >= 0 {
            if saved_err >= 0 {
                libc::close(saved_err);
            }
            saved_out
        } else if saved_err >= 0 {
            saved_err
        } else {
            libc::close(read_fd);
            libc::close(write_fd);
            return None;
        };

        // 終了時の復旧用に、コンソール出力先の独立した複製も用意する
        // (ポンプが所有する console_fd とは別 fd なので競合しない)。
        let restore_fd = libc::dup(console_fd);
        if restore_fd < 0 {
            libc::close(read_fd);
            libc::close(write_fd);
            libc::close(console_fd);
            return None;
        }

        let reader = File::from_raw_fd(read_fd);
        let console: Box<dyn Write + Send> = Box::new(File::from_raw_fd(console_fd));
        let activate = Box::new(move || {
            // fd 1/2 の両方をパイプ書き込み端へ向ける。片方の dup2 が
            // 失敗しても (例: 起動時に fd が閉じられていた) もう片方は
            // 生かすため、戻り値はあえて確認しない。
            libc::dup2(write_fd, libc::STDOUT_FILENO);
            libc::dup2(write_fd, libc::STDERR_FILENO);
            libc::close(write_fd);
        }) as Box<dyn FnOnce() + Send>;
        let restore = Box::new(move || {
            // fd 1/2 をコンソール出力先へ戻す。これでプロセス内の
            // パイプ書き込み端への参照が消え、ポンプは残りを読み切って
            // EOF に到達できる。標準エラーが元は別の出力先だった場合も
            // 終了直前の残余は標準出力側の出力先へ行く (排出は終了時に
            // 一度だけであり、既にパイプへ入った分の行き先は変わらない)。
            libc::dup2(restore_fd, libc::STDOUT_FILENO);
            libc::dup2(restore_fd, libc::STDERR_FILENO);
            libc::close(restore_fd);
        }) as Box<dyn FnOnce() + Send>;
        Some(Prepared {
            reader,
            console,
            activate,
            restore,
        })
    }
}

/// 現地日時を `YYYY-MM-DD HH:MM:SS` 形式で返す (`localtime_r` 使用)。
pub(super) fn local_timestamp() -> String {
    // SAFETY: time/localtime_r はスレッドセーフな現地時刻取得 API。
    // 失敗時はエポック秒の素値を返すため、ここで異常終了することはない。
    unsafe {
        let mut time: libc::time_t = 0;
        libc::time(&mut time);
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&time, &mut tm).is_null() {
            return format!("epoch-{time}");
        }
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            tm.tm_year + 1900,
            tm.tm_mon + 1,
            tm.tm_mday,
            tm.tm_hour,
            tm.tm_min,
            tm.tm_sec
        )
    }
}
