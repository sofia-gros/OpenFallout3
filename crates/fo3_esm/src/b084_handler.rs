//! B084 データハンドラ登録群。
//!
//! ファイル走査によるプラグイン収集、フォームID配列への登録、フォーム種別
//! ごとの振り分け表、モデル検査の核計算を実装する。

/// パスをフォルダ部と名前部へ分ける（ドライブ＋ディレクトリ、ファイル名＋拡張子）。
pub fn split_plugin_path(path: &str) -> (String, String, String) {
    let (dir_part, fname) = match path.rfind(['\\', '/']) {
        Some(i) => (&path[..=i], &path[i + 1..]),
        None => ("", path),
    };
    let ext = match fname.rfind('.') {
        Some(i) => &fname[i..],
        None => "",
    };
    (dir_part.to_string(), fname.to_string(), ext.to_string())
}

/// 走査対象エントリ。
#[derive(Clone, Debug)]
pub struct ScanEntry {
    /// 次エントリがあるか（末尾判定用）。
    pub has_next: bool,
    /// パス（無い場合は走査終了）。
    pub path: Option<String>,
}

/// ファイル走査でプラグインを集める（L3）。
///
/// 末尾かつ中身なしで終了。拡張子が .esp/.esm（大小無視）で重複名でなければ
/// 新規ファイルとして登録し数える。.bik は動画登録シームへ回す。
pub fn scan_plugin_files(entries: &[ScanEntry], existing_names: &[String], mut on_movie: impl FnMut(&str, &str)) -> Vec<(String, String)> {
    let mut added = Vec::new();
    for e in entries {
        if !e.has_next && e.path.is_none() {
            break;
        }
        if let Some(path) = &e.path {
            let (folder, name, ext) = split_plugin_path(path);
            if ext.eq_ignore_ascii_case(".esp") || ext.eq_ignore_ascii_case(".esm") {
                if !existing_names.iter().any(|n| n == &name) && !added.iter().any(|(_, n)| n == &name) {
                    added.push((folder, name));
                }
            } else if ext.eq_ignore_ascii_case(".bik") {
                on_movie(&name, path);
            }
        }
    }
    added
}

/// フォーム配列への登録（L5）。
///
/// 既存スロットに別フォームがあれば警告シームを呼び、インデックスを無効化して
/// 末尾追加に切り替える。容量不足なら 成長分を足して拡張する。
pub struct FormArray {
    /// スロット列（容量は Vec の capacity で模す）。
    pub slots: Vec<Option<u32>>,
    /// 成長単位。
    pub grow: usize,
    /// 警告回数（警告シームの記録）。
    pub warnings: u32,
}

impl FormArray {
    /// フォーム（IDで表す）を登録し、最終インデックスを返す。
    pub fn register(&mut self, form_id: u32, index: u32) -> u32 {
        let mut idx = index;
        if (idx as usize) < self.slots.len() {
            if let Some(prev) = self.slots[idx as usize] {
                if prev != form_id {
                    self.warnings += 1;
                    idx = u32::MAX;
                }
            }
        }
        if idx == u32::MAX {
            self.slots.push(Some(form_id));
            (self.slots.len() - 1) as u32
        } else {
            if idx as usize >= self.slots.capacity() {
                let need = idx as usize + self.grow;
                self.slots.reserve(need.saturating_sub(self.slots.capacity()));
            }
            if idx as usize >= self.slots.len() {
                self.slots.resize(idx as usize + 1, None);
            }
            self.slots[idx as usize] = Some(form_id);
            idx
        }
    }
}

/// フォーム種別の振り分け先。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RouteDest {
    /// 室内セル一覧へ。
    InteriorCell,
    /// 特殊164一覧へ。
    Special164,
    /// 種別ごとの通常一覧（フィールドオフセットで表す）。
    List(u32),
    /// 参照フォームとして親セルへ配置。
    Reference,
    /// 効果設定として登録。
    EffectSetting,
    /// フォーム配列登録（種別88）。
    FormArray88,
    /// 汎用オブジェクト一覧へ。
    GenericObject,
    /// 未知種別（警告して false）。
    Unknown,
}

/// フォーム種別から振り分け先を決める（L12 の完全な対応表）。
pub fn route_form_type(form_type: u32, is_interior_cell: bool) -> RouteDest {
    match form_type {
        57 => {
            if is_interior_cell {
                RouteDest::InteriorCell
            } else {
                RouteDest::List(0x168)
            }
        }
        55 => RouteDest::Special164,
        58 | 61 | 62 | 63 | 64 => RouteDest::Reference,
        16 => RouteDest::EffectSetting,
        88 => RouteDest::FormArray88,
        8 => RouteDest::List(0x84),
        7 => RouteDest::List(0x7c),
        49 => RouteDest::List(0x12c),
        9 => RouteDest::List(0x44),
        10 => RouteDest::List(0x4c),
        11 => RouteDest::List(0x54),
        12 => RouteDest::List(0x5c),
        97 => RouteDest::List(0x64),
        71 => RouteDest::List(0xd4),
        13 => RouteDest::List(0x94),
        14 => RouteDest::List(0x9c),
        18 => RouteDest::List(0x6c),
        91 => RouteDest::List(0x74),
        17 => RouteDest::List(0x8c),
        54 => RouteDest::List(0x14),
        83 => RouteDest::List(0x1c),
        84 => RouteDest::List(0x24),
        53 => RouteDest::List(0x2c),
        65 => RouteDest::List(0x0c),
        73 => RouteDest::List(0x04),
        6 => RouteDest::List(0xac),
        93 => RouteDest::List(0xb4),
        94 => RouteDest::List(0xbc),
        95 => RouteDest::List(0xc4),
        5 => RouteDest::List(0x13c),
        85 => RouteDest::List(0x134),
        20 => RouteDest::List(0x3c),
        19 => RouteDest::List(0x34),
        74 => RouteDest::List(0xdc),
        75 => RouteDest::List(0xe4),
        78 => RouteDest::List(0xec),
        77 => RouteDest::List(0x144),
        79 => RouteDest::List(0xf4),
        51 => RouteDest::List(0xfc),
        81 => RouteDest::List(0x104),
        82 => RouteDest::List(0x114),
        86 => RouteDest::List(0x11c),
        87 => RouteDest::List(0x124),
        90 => RouteDest::List(0x10c),
        98 => RouteDest::List(0x14c),
        99 => RouteDest::List(0xa4),
        101 => RouteDest::List(0x154),
        102 => RouteDest::List(0x15c),
        _ => RouteDest::Unknown,
    }
}

/// モデル検査のパス数（L2 の核）：モデル持ちなら1、両性モデル持ちなら4、それ以外0。
pub fn model_test_passes(has_model: bool, has_biped: bool) -> u32 {
    if has_model {
        1
    } else if has_biped {
        4
    } else {
        0
    }
}

/// モデル検査のパスごとのラベルとモデル種別（L2）。
/// パス1..4 = 男性世界／女性世界／男性装備／女性装備。
pub fn model_test_pass_label(pass: u32) -> &'static str {
    match pass {
        1 => "Male World ",
        2 => "Female World ",
        3 => "Male Biped ",
        4 => "Female Biped ",
        _ => "",
    }
}

/// 種別テーブル（73件）からフォーム種別コードを探し、見つからなければ73を返す（L2）。
pub fn find_type_index(table: &[u32; 73], form_kind: u32) -> usize {
    for (i, v) in table.iter().enumerate() {
        if *v == form_kind {
            return i;
        }
    }
    73
}

/// モデルパス構築（L2）：種別10は Trees、それ以外は Meshes を前置する。
pub fn model_test_path(form_type: usize, model_name: &str) -> String {
    if form_type == 10 {
        format!("Trees\\{model_name}")
    } else {
        format!("Meshes\\{model_name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scan_collects_plugins_and_movies() {
        let entries = vec![
            ScanEntry { has_next: true, path: Some("Data\\Foo.ESP".into()) },
            ScanEntry { has_next: true, path: Some("Data\\Bar.esm".into()) },
            ScanEntry { has_next: true, path: Some("Data\\Foo.ESP".into()) },
            ScanEntry { has_next: true, path: Some("Data\\intro.bik".into()) },
            ScanEntry { has_next: false, path: None },
        ];
        let mut movies = Vec::new();
        let added = scan_plugin_files(&entries, &[], |n, p| movies.push((n.to_string(), p.to_string())));
        assert_eq!(added.len(), 2);
        assert_eq!(movies.len(), 1);
        assert_eq!(movies[0].0, "intro.bik");
    }
    #[test]
    fn split_path_parts() {
        let (f, n, e) = split_plugin_path("Data\\Sub\\Foo.esp");
        assert_eq!(f, "Data\\Sub\\");
        assert_eq!(n, "Foo.esp");
        assert_eq!(e, ".esp");
    }
    #[test]
    fn register_conflict_appends() {
        let mut a = FormArray { slots: vec![Some(10)], grow: 4, warnings: 0 };
        let idx = a.register(20, 0);
        assert_eq!(a.warnings, 1);
        assert_eq!(idx, 1);
        assert_eq!(a.slots[1], Some(20));
    }
    #[test]
    fn register_same_slot_ok() {
        let mut a = FormArray { slots: vec![Some(10)], grow: 4, warnings: 0 };
        assert_eq!(a.register(10, 0), 0);
        assert_eq!(a.warnings, 0);
    }
    #[test]
    fn route_table_spot_checks() {
        assert_eq!(route_form_type(57, true), RouteDest::InteriorCell);
        assert_eq!(route_form_type(8, false), RouteDest::List(0x84));
        assert_eq!(route_form_type(102, false), RouteDest::List(0x15c));
        assert_eq!(route_form_type(61, false), RouteDest::Reference);
        assert_eq!(route_form_type(88, false), RouteDest::FormArray88);
        assert_eq!(route_form_type(200, false), RouteDest::Unknown);
    }
    #[test]
    fn passes_and_labels() {
        assert_eq!(model_test_passes(true, true), 1);
        assert_eq!(model_test_passes(false, true), 4);
        assert_eq!(model_test_passes(false, false), 0);
        assert_eq!(model_test_pass_label(3), "Male Biped ");
    }
    #[test]
    fn type_index_and_path() {
        let mut t = [0u32; 73];
        t[10] = 42;
        assert_eq!(find_type_index(&t, 42), 10);
        assert_eq!(find_type_index(&t, 99), 73);
        assert_eq!(model_test_path(10, "a.nif"), "Trees\\a.nif");
        assert_eq!(model_test_path(3, "a.nif"), "Meshes\\a.nif");
    }
}
