//! B026 ドラフト: 名前指定セーブファイルオープンのモード分岐。
//!
//! ファイル実体と存在確認は名前つきシーム、中核分岐はトレース通り。

/// 名前指定でセーブファイルを開く処理の結果。
#[derive(Debug, Clone, PartialEq)]
pub enum OpenByNameResult {
    /// 新規作成されたファイル (パスつき)。
    Created(String),
    /// 既存ファイルがそのまま返された。
    Existing(u64),
    /// 再帰呼び出しへ委ねられた (名前つき)。
    Recurse(Option<String>),
}

/// 名前指定オープン (部分着地: モード分岐の中核はトレース通り、
/// ファイル実体と存在確認はシーム)。
///
/// ファイルが与えられればそのパスを使い、無ければ名前 (無ければ
/// 既定名シーム) から「ディレクトリ + サブディレクトリ + 名前 +
/// .ess」の保存パスを組み立てる。モード 0 では世代数分のバックアップ
/// ローテーションを行ってから新規作成 (バッファ 0x20000) し、
/// ファイル指定時は拡張子を落としたベース名が "Save " で始まらず
/// "autosave" を含まなければその名前で再帰する。モード 1 は開いて
/// 返し、モード 2 は開く、モード 3 はそのまま返す。
#[allow(clippy::too_many_arguments)]
pub fn open_save_file_by_name(
    file: Option<(u64, String)>,
    name: Option<&str>,
    mode: i32,
    save_dir: &str,
    save_subdir: &str,
    generation_count: i32,
    mut default_name: impl FnMut() -> String,
    mut file_exists: impl FnMut(&str) -> bool,
    mut delete_file: impl FnMut(&str),
    mut rename_file: impl FnMut(&str, &str),
    mut strip_extension_step: impl FnMut(u64),
    mut open_existing: impl FnMut(u64),
) -> OpenByNameResult {
    let save_path = if let Some((_, path)) = &file {
        path.clone()
    } else {
        let resolved_name = match name {
            Some(n) => n.to_string(),
            None => default_name(),
        };
        if mode == 0 {
            // 保存先ディレクトリを作る (シーム相当は呼び出し側責務)。
            let mut rotating = String::new();
            for i in (0..generation_count).rev() {
                let mut tmp = format!("{}{}{}", save_dir, save_subdir, resolved_name);
                for _ in 0..i {
                    tmp.push_str(".bak");
                }
                let bak = format!("{}.bak", tmp);
                if i == 0 {
                    tmp = format!("{}{}{}.ess", save_dir, save_subdir, resolved_name);
                }
                if file_exists(&tmp) && file_exists(&bak) {
                    delete_file(&bak);
                    rename_file(&tmp, &bak);
                }
                rotating = tmp;
            }
            let _ = rotating;
        }
        format!("{}{}{}.ess", save_dir, save_subdir, resolved_name)
    };
    match mode {
        0 => {
            if let Some((id, path)) = &file {
                strip_extension_step(*id);
                let base_name = path.rsplit('\\').next().unwrap_or(path.as_str());
                let base_name = if base_name.len() > 4 && base_name.to_lowercase().ends_with(".ess") {
                    &base_name[..base_name.len() - 4]
                } else {
                    base_name
                };
                if !base_name.to_lowercase().starts_with("save ") && !base_name.contains("autosave") {
                    return OpenByNameResult::Recurse(Some(base_name.to_string()));
                }
                return OpenByNameResult::Recurse(None);
            }
            OpenByNameResult::Created(save_path)
        }
        1 => {
            let id = file.map(|(id, _)| id).unwrap_or(0);
            open_existing(id);
            OpenByNameResult::Existing(id)
        }
        2 => {
            let id = file.map(|(id, _)| id).unwrap_or(0);
            open_existing(id);
            OpenByNameResult::Existing(id)
        }
        _ => {
            let id = file.map(|(id, _)| id).unwrap_or(0);
            OpenByNameResult::Existing(id)
        }
    }
}

