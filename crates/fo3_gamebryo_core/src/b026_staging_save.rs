//! B026 ドラフト: セーブ/ロード管理 (ファイルオープン・バックアップ
//! ローテーション・セーブ列挙・クラッシュヘッダ書式) の関数群。
//!
//! ファイルシステム作用は名前つきシーム (クロージャ) とし、パス文字列
//! の組み立て・ローテーション順序・バッファサイズ選択はトレース通り
//! 写す。パスバッファは元実装の 260 文字 (0x104) を上限とする。

/// パスバッファ上限。
pub const PATH_CAPACITY: usize = 260;

/// 所有オブジェクト保持体 (大きな固定レイアウトの要約)。
#[derive(Debug, Default)]
pub struct OwnedHolder {
    /// 所有する子オブジェクトの識別子 (あれば)。
    pub owned: Option<u64>,
    /// ロックが有効か。
    pub lock_alive: bool,
}

impl OwnedHolder {
    /// 破棄: 所有物があれば削除シームを呼び、その後にロック破棄
    /// シームを呼ぶ (順序はトレース通り)。
    pub fn destroy(
        &mut self,
        mut delete_owned: impl FnMut(u64),
        mut delete_lock: impl FnMut(),
    ) {
        if let Some(owned) = self.owned.take() {
            delete_owned(owned);
        }
        if self.lock_alive {
            self.lock_alive = false;
            delete_lock();
        }
    }
}

/// 時刻スナップショット。
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalTimeParts {
    /// 月。
    pub month: u16,
    /// 日。
    pub day: u16,
    /// 年。
    pub year: u16,
    /// 時。
    pub hour: u16,
    /// 分。
    pub minute: u16,
    /// 秒。
    pub second: u16,
}

/// クラッシュヘッダ文字列を組み立てる: ユーザー名シームと現在時刻
/// シームを取得し、日時書式で日時文字列を作ってから、出力書式で
/// (ユーザー名, 日時, ビルド文字列, 48, 21) を出力バッファへ書く。
/// 書式文字列そのものはバイナリ側文字列のため引数で受ける。
pub fn format_crash_header(
    capacity: usize,
    date_format: &str,
    output_format: &str,
    build_string: &str,
    mut user_name: impl FnMut() -> String,
    mut local_time: impl FnMut() -> LocalTimeParts,
) -> String {
    let user = user_name();
    let t = local_time();
    let date_time = format!(
        "{}",
        render_format(date_format, &[
            t.month.to_string(),
            t.day.to_string(),
            t.year.to_string(),
            t.hour.to_string(),
            t.minute.to_string(),
            t.second.to_string(),
        ])
    );
    let full = render_format(output_format, &[
        user,
        date_time,
        build_string.to_string(),
        "48".to_string(),
        "21".to_string(),
    ]);
    full.chars().take(capacity.saturating_sub(1).max(0)).collect()
}

/// 位置指定の簡易書式レンダラ (%s / %d を順に置換する内部用)。
fn render_format(format: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut arg_iter = args.iter();
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            match chars.next() {
                Some('s') | Some('d') => {
                    if let Some(a) = arg_iter.next() {
                        out.push_str(a);
                    }
                }
                Some(other) => {
                    out.push('%');
                    out.push(other);
                }
                None => out.push('%'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// バッファ種別からバッファサイズを選ぶ: 0 → 0x10000、1 → 0x200000、
/// それ以外 → 0x10000。
pub fn buffer_size_for_type(buffer_type: i32) -> usize {
    match buffer_type {
        0 => 0x10000,
        1 => 0x200000,
        _ => 0x10000,
    }
}

/// セーブファイルを開く: フルパス解決シーム→バッファサイズ選択→
/// 書き込み時に対象が存在すれば削除→生成シーム→名前設定シーム→
/// 確定シームの順に処理し、生成されたファイル識別子を返す。
#[allow(clippy::too_many_arguments)]
pub fn open_save_file(
    filename: &str,
    write: bool,
    buffer_type: i32,
    _device_id: i32,
    mut resolve_full_path: impl FnMut(&str, bool) -> String,
    mut file_exists: impl FnMut(&str) -> bool,
    mut delete_file: impl FnMut(&str),
    mut create_file: impl FnMut(&str, bool, usize) -> u64,
    mut set_file_name: impl FnMut(u64, &str),
    mut finalize_file: impl FnMut(u64),
) -> u64 {
    let full_path = resolve_full_path(filename, write);
    let buffer_size = buffer_size_for_type(buffer_type);
    if write && file_exists(&full_path) {
        delete_file(&full_path);
    }
    let file = create_file(&full_path, write, buffer_size);
    set_file_name(file, filename);
    finalize_file(file);
    file
}

/// 文字列の長さ (終端 NUL を含まない文字数)。
pub fn string_length(text: &str) -> usize {
    text.chars().count()
}

/// バックアップローテーション: ベース名 (末尾 4 文字を落としたもの)
/// に対して、count = 世代数-1 から 0 まで降順に「.bak を count 個
/// 付けた元 → さらに .bak を付けた先」へ改名する (元が存在する場合
/// のみ、先が存在すれば先に削除)。最後に現行ファイルをベース名へ
/// 改名する。
pub fn rotate_backups(
    full_path: &str,
    generation_count: i32,
    mut resolve_full_path: impl FnMut(&str) -> String,
    mut file_exists: impl FnMut(&str) -> bool,
    mut delete_file: impl FnMut(&str),
    mut rename_file: impl FnMut(&str, &str),
) -> String {
    let resolved = resolve_full_path(full_path);
    let mut base = resolved.clone();
    if base.len() > 4 {
        base.truncate(base.len() - 4);
    }
    let mut count = generation_count - 1;
    while count >= 0 {
        let mut source = base.clone();
        for _ in 0..count {
            source.push_str(".bak");
        }
        let mut destination = source.clone();
        destination.push_str(".bak");
        if file_exists(&source) {
            if file_exists(&destination) {
                delete_file(&destination);
            }
            rename_file(&source, &destination);
        }
        count -= 1;
    }
    rename_file(&resolved, &base);
    base
}

/// セーブファイルが存在するか: ディレクトリシームで得たパスへ
/// "*" と ".fos" を続けて検索し、最初に見つかれば真。検索ハンドルは
/// 成否によらず閉じる。
pub fn has_save_files(
    mut directory_path: impl FnMut() -> String,
    mut find_first: impl FnMut(&str) -> bool,
    mut find_close: impl FnMut(),
) -> bool {
    let mut path = directory_path();
    path.push('*');
    path.push_str(".fos");
    let found = find_first(&path);
    find_close();
    found
}

/// セーブ列挙の 1 件。
#[derive(Debug, Clone, PartialEq)]
pub struct SaveEntry {
    /// ファイル名。
    pub name: String,
    /// ファイルサイズ下位。
    pub size_low: u32,
}

/// セーブ一覧を列挙する (部分着地: 列挙の中核フローはトレース通り、
/// 一覧の内部管理はシーム)。
///
/// 順序: 初期化シームを呼び、既存一覧があれば消去シームを呼び、
/// 一覧を新規作成して数 = 1 とする。ディレクトリ + 接尾辞 2 つの
/// パターンで検索し、サイズ下位が 0 でないエントリを追加シームへ
/// (-1, 0 の引数で) 渡す。検索を閉じた後、先頭エントリがあり数が
/// 1 以下なら先頭を検証シームに通し、数 = 先頭のフィールド値とし、
/// 2 つの検証がどちらも偽なら数を 1 増やす。
#[allow(clippy::too_many_arguments)]
pub fn enumerate_saves(
    suffix_a: &str,
    suffix_b: &str,
    mut reset: impl FnMut(),
    mut clear_list: impl FnMut(),
    has_existing_list: bool,
    mut directory_path: impl FnMut() -> String,
    mut find_entries: impl FnMut(&str) -> Vec<SaveEntry>,
    mut add_entry: impl FnMut(&str, i32, i32),
    mut inspect_head: impl FnMut() -> Option<(u32, bool, bool)>,
) -> u32 {
    reset();
    if has_existing_list {
        clear_list();
    }
    let mut count: u32 = 1;
    let mut path = directory_path();
    path.push_str(suffix_a);
    path.push_str(suffix_b);
    let entries = find_entries(&path);
    for entry in &entries {
        if entry.size_low != 0 {
            add_entry(&entry.name, -1, 0);
        }
    }
    if !entries.is_empty() && count <= 1 {
        if let Some((head_value, check_a, check_b)) = inspect_head() {
            count = head_value;
            if !check_a && !check_b {
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_sizes_match_trace() {
        assert_eq!(buffer_size_for_type(0), 0x10000);
        assert_eq!(buffer_size_for_type(1), 0x200000);
        assert_eq!(buffer_size_for_type(7), 0x10000);
    }

    #[test]
    fn rotate_backups_renames_in_descending_order() {
        let ops = std::cell::RefCell::new(Vec::<String>::new());
        let existing = std::cell::RefCell::new(vec!["save".to_string(), "save.bak".to_string()]);
        let base = rotate_backups(
            "save.ess",
            2,
            |p| p.to_string(),
            |p| existing.borrow().iter().any(|e| e == p),
            |p| {
                ops.borrow_mut().push(format!("del {}", p));
                existing.borrow_mut().retain(|e| e != p);
            },
            |a, b| {
                ops.borrow_mut().push(format!("{} -> {}", a, b));
                let mut fs = existing.borrow_mut();
                fs.retain(|e| e != a);
                fs.push(b.to_string());
            },
        );
        assert_eq!(base, "save");
        // count=1: save.bak -> save.bak.bak / count=0: save -> save.bak / 最後に save.ess -> save
        assert_eq!(
            ops.borrow().as_slice(),
            [
                "save.bak -> save.bak.bak",
                "save -> save.bak",
                "save.ess -> save",
            ]
        );
    }

    #[test]
    fn has_save_files_builds_pattern() {
        let mut pattern = String::new();
        let found = has_save_files(
            || "C:/saves/".to_string(),
            |p| {
                pattern = p.to_string();
                true
            },
            || {},
        );
        assert!(found);
        assert_eq!(pattern, "C:/saves/*.fos");
    }

    #[test]
    fn crash_header_renders_args_in_order() {
        let out = format_crash_header(
            260,
            "%d/%d/%d %d:%d:%d",
            "user=%s date=%s build=%s a=%d b=%d",
            "B",
            || "gros".to_string(),
            || LocalTimeParts { month: 12, day: 6, year: 2026, hour: 13, minute: 20, second: 5 },
        );
        assert_eq!(out, "user=gros date=12/6/2026 13:20:5 build=B a=48 b=21");
    }
}

