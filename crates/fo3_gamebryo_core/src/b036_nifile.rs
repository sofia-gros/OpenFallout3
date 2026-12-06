//! ファイルアクセス基盤の下書き: 存在確認ハンドラ、相対シーク、
//! 転送コールバック選択、ファイル生成ファクトリ、ディレクトリ保証、
//! キャッシュディレクトリ保証。

/// ファイル開モード（値そのものは呼び出し側の定義に従う）。
pub type OpenMode = u32;

/// 存在確認ハンドラの型: パスと開モードを受け取り真偽を返す。
pub type ExistsHandler = fn(&str, OpenMode) -> bool;

/// 存在確認の転送: 現在登録されているハンドラをそのまま呼ぶ。
pub fn forward_exists_probe(handler: ExistsHandler, name: &str, mode: OpenMode) {
    let _ = handler(name, mode);
}

/// 存在確認の実装中核: ファイルを開いて（シーム）正常フラグを読む。
pub fn exists_by_opening(open_good: impl Fn(&str, OpenMode) -> bool, name: &str, mode: OpenMode) -> bool {
    open_good(name, mode)
}

/// 存在確認ハンドラ登録: 既定ハンドラを現在値とし、非ヌル（Some）の
/// ハンドラが渡された場合のみ差し替える。戻り値は登録後のハンドラ。
pub fn register_exists_handler(default: ExistsHandler, replacement: Option<ExistsHandler>) -> ExistsHandler {
    match replacement {
        Some(h) => h,
        None => default,
    }
}

/// 相対シーク: 現在位置からの相対移動として表す。
pub fn relative_seek(distance: i32) -> std::io::SeekFrom {
    std::io::SeekFrom::Current(distance as i64)
}

/// 転送コールバックの組。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferCallbackPair {
    /// バイトスワップ版の読み/書き
    Swapped,
    /// 通常版の読み/書き
    Plain,
}

/// 転送コールバック選択: スワップ有効ならスワップ版の組、無効なら通常版の組。
pub fn select_transfer_callbacks(enable_swap: bool) -> TransferCallbackPair {
    if enable_swap {
        TransferCallbackPair::Swapped
    } else {
        TransferCallbackPair::Plain
    }
}

/// ファイル生成ファクトリの型: ファイル名・開モード・バッファサイズを受け取り識別子を返す。
pub type FileFactory = fn(&str, OpenMode, u32) -> Option<u64>;

/// 既定ファクトリの中核: 0x30 バイトの領域確保（シーム）が成功したら
/// その場で構築（シーム）し、失敗したら None。
pub fn default_file_factory(
    allocate_ok: bool,
    construct: impl Fn(&str, OpenMode, u32) -> Option<u64>,
    filename: &str,
    mode: OpenMode,
    buffer_size: u32,
) -> Option<u64> {
    if allocate_ok {
        construct(filename, mode, buffer_size)
    } else {
        None
    }
}

/// 既定ファクトリが確保する領域のバイト数。
pub const FILE_OBJECT_ALLOC_SIZE: usize = 0x30;

/// ファクトリ登録: 既定ファクトリを現在値とし、非ヌル（Some）の
/// 差し替えが渡された場合のみ差し替える。
pub fn register_file_factory(default: FileFactory, replacement: Option<FileFactory>) -> FileFactory {
    match replacement {
        Some(f) => f,
        None => default,
    }
}

/// パスの最大長（この長さを超えるパスは保証対象外）。
pub const MAX_PATH_LEN: usize = 0x104;

/// ディレクトリ保証の中核: まず全体が存在すれば真。長さが上限を超えたら偽。
/// 標準化（シーム）後、先頭のドライブ文字（2文字目が ':'）を読み飛ばし、
/// 続く区切り文字も読み飛ばしてから、各区切り位置で文字列を切り、
/// 存在しなければ作成（シーム）を試み、作成もできなければ偽。
/// 最後に全体の存在または作成可否で真偽を返す。
pub fn ensure_directory(
    path: &str,
    mut exists: impl FnMut(&str) -> bool,
    mut create: impl FnMut(&str) -> bool,
    standardize: impl Fn(&str) -> String,
) -> bool {
    if exists(path) {
        return true;
    }
    if path.len() > MAX_PATH_LEN {
        return false;
    }
    let mut buf: Vec<char> = standardize(path).chars().collect();
    buf.resize(MAX_PATH_LEN.min(buf.len()), '\0');
    let bytes: Vec<u8> = path.bytes().collect();
    let _ = bytes;
    let mut n = 0usize;
    if buf.len() > 1 && buf[1] == ':' {
        n = 2;
    }
    while n < buf.len() && (buf[n] == '\\' || buf[n] == '/') {
        n += 1;
    }
    let mut i = n;
    while i < buf.len() {
        let c = buf[i];
        if c == '/' || c == '\\' {
            let segment: String = buf[..i].iter().collect();
            if !exists(&segment) && !create(&segment) {
                return false;
            }
        }
        i += 1;
    }
    let whole: String = buf.iter().collect();
    exists(&whole) || create(&whole)
}

/// キャッシュディレクトリ保証: 作業ディレクトリが空マーカーと異なる場合のみ、
/// 存在すれば真、無ければディレクトリ保証（シーム）の結果を返す。
/// 空マーカーの場合は何もせず偽。
pub fn ensure_cache_directory(
    working_directory: &str,
    empty_marker: &str,
    exists_check: impl Fn(&str) -> bool,
    ensure: impl Fn(&str) -> bool,
) -> bool {
    if working_directory != empty_marker {
        if exists_check(working_directory) {
            return true;
        }
        return ensure(working_directory);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builtin(_: &str, _: OpenMode) -> bool {
        true
    }
    fn other(_: &str, _: OpenMode) -> bool {
        false
    }

    #[test]
    fn handler_registration() {
        assert_eq!(register_exists_handler(builtin, None), builtin as ExistsHandler);
        assert_eq!(register_exists_handler(builtin, Some(other)), other as ExistsHandler);
        assert!(exists_by_opening(|_, _| true, "a", 0));
        assert!(!exists_by_opening(|_, _| false, "a", 0));
    }

    #[test]
    fn seek_and_callbacks() {
        assert_eq!(relative_seek(-4), std::io::SeekFrom::Current(-4));
        assert_eq!(select_transfer_callbacks(true), TransferCallbackPair::Swapped);
        assert_eq!(select_transfer_callbacks(false), TransferCallbackPair::Plain);
    }

    #[test]
    fn factory_rules() {
        assert_eq!(default_file_factory(true, |_, _, _| Some(9), "f", 0, 16), Some(9));
        assert_eq!(default_file_factory(false, |_, _, _| Some(9), "f", 0, 16), None);
        assert_eq!(FILE_OBJECT_ALLOC_SIZE, 48);
    }

    #[test]
    fn ensure_directory_walk() {
        // 全体が存在すれば即真
        assert!(ensure_directory("C:\\a\\b", |_| true, |_| false, |s| s.to_string()));
        // 長すぎるパスは偽
        let long = "x".repeat(0x105);
        assert!(!ensure_directory(&long, |_| false, |_| true, |s| s.to_string()));
        // 区切りごとに作成され、最後も作成できれば真
        assert!(ensure_directory("C:\\a\\b", |_| false, |_| true, |s| s.to_string()));
        // 途中の区切りで作成失敗なら偽
        assert!(!ensure_directory(
            "C:\\a\\b",
            |_| false,
            |seg| seg != "C:\\a",
            |s| s.to_string()
        ));
    }

    #[test]
    fn cache_directory_rules() {
        assert!(!ensure_cache_directory("", "", |_| true, |_| true));
        assert!(ensure_cache_directory("C:\\cache", "", |_| true, |_| false));
        assert!(ensure_cache_directory("C:\\cache", "", |_| false, |_| true));
        assert!(!ensure_cache_directory("C:\\cache", "", |_| false, |_| false));
    }
}
