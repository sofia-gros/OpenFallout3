//! アーカイブ管理側の生成手順モデル。
//!
//! 登録済みアーカイブ一覧からパスに対応するアーカイブを探す生成手順と、
//! アーカイブ構築手順（モード／ヘッダのみ／準備フラグ付き）を、
//! 外部効果をシームとして分離した形で実装する。

/// 生成手順のシーム群: パス正規化、拡張子からの種別フラグ導出、
/// ディレクトリ／ファイルハッシュ対の計算、各アーカイブの
/// フラグ保持判定と検索シーム。
pub struct FactorySeams<'a> {
    /// パスを正規化する。
    pub normalise: &'a mut dyn FnMut(&str) -> String,
    /// パス末尾3文字から種別フラグを導出する。
    pub type_from_extension: &'a mut dyn FnMut(&str) -> u32,
    /// 正規化済みパスから (ディレクトリハッシュ, ファイルハッシュ) を作る。
    pub create_hashes: &'a mut dyn FnMut(&str) -> (u64, u64),
    /// アーカイブが種別フラグを保持するか。
    pub has_flags: &'a mut dyn FnMut(usize, u32) -> bool,
    /// 前回ヒットしたアーカイブ向けの合体検索（フォルダ＋ファイル）。
    pub combined_lookup: &'a mut dyn FnMut(usize, u64, u64, &str) -> bool,
    /// フォルダ検索。成功時はフォルダ添字を返す。
    pub folder_lookup: &'a mut dyn FnMut(usize, u64, &str) -> Option<u32>,
    /// ファイル検索。
    pub file_lookup: &'a mut dyn FnMut(usize, u32, u64, &str) -> bool,
}

/// アーカイブ生成手順: 一覧がなければ何も返さない。パスを正規化し、
/// フラグが 0xffff なら末尾3文字から導出し、ハッシュ対を計算する。
/// 前回のアーカイブ（キャッシュ）があればフラグ保持と合体検索で
/// 先に試し、だめなら一覧を順に歩いてフォルダ検索＋ファイル検索で
/// 探し、ヒットしたアーカイブをキャッシュへ格納して返す。
pub fn find_archive(
    has_archive_list: bool,
    archives: &[usize],
    cached: &mut Option<usize>,
    path: &str,
    flags: u32,
    seams: &mut FactorySeams,
) -> Option<usize> {
    if !has_archive_list {
        return None;
    }
    let path = (seams.normalise)(path);
    let mut flags = flags;
    if flags == 0xffff {
        let tail = &path[path.len().saturating_sub(3)..];
        flags = (seams.type_from_extension)(tail);
    }
    let (dir_hash, file_hash) = (seams.create_hashes)(&path);
    if let Some(sp_cached) = *cached {
        if (seams.has_flags)(sp_cached, flags)
            && (seams.combined_lookup)(sp_cached, dir_hash, file_hash, &path)
        {
            return Some(sp_cached);
        }
    }
    for &archive in archives {
        if Some(archive) == *cached {
            continue;
        }
        if !(seams.has_flags)(archive, flags) {
            continue;
        }
        if let Some(folder_index) = (seams.folder_lookup)(archive, dir_hash, &path) {
            if (seams.file_lookup)(archive, folder_index, file_hash, &path) {
                *cached = Some(archive);
                return Some(archive);
            }
        }
    }
    None
}

/// 構築手順が読むヘッダ情報（0x24 バイトのヘッダ読み取り結果）。
#[derive(Clone, Debug)]
pub struct CtorHeader {
    pub valid: bool,
    pub version_valid: bool,
    pub version: u32,
    pub count: u32,
    pub has_dir_names: bool,
    pub has_file_names: bool,
    pub dir_names_size: u32,
    pub file_names_size: u32,
    pub file_counts: Vec<u32>,
}

/// 構築後のアーカイブ状態。
#[derive(Clone, Debug, Default)]
pub struct ArchiveCtorState {
    pub cache_index: i32,
    pub cache_offset: i32,
    pub entries: usize,
    pub directory_names: usize,
    pub directory_offsets: usize,
    pub file_names: usize,
    pub file_offsets: usize,
    pub status: u32,
    pub version_flag: bool,
    pub names_offset: u32,
    pub stamp: u64,
}

/// 構築手順のシーム群。
pub struct CtorSeams<'a> {
    /// 名前キャッシュが有効か（フォルダ／ファイル共通の判定）。
    pub names_cached: &'a mut dyn FnMut() -> bool,
    /// 割当てシーム。サイズを受け取りトークンを返す。
    pub alloc: &'a mut dyn FnMut(u32) -> usize,
    /// フォルダ i のファイル群を読み込む。
    pub read_folder_files: &'a mut dyn FnMut(u32),
    /// ファイル名オフセット表を構築する。
    pub build_file_offsets: &'a mut dyn FnMut(),
    /// 現在の読み取り位置を返す。
    pub true_pos: &'a mut dyn FnMut() -> u32,
    /// ルーズファイル確認の副作用。
    pub loose_check: &'a mut dyn FnMut(),
    /// 準備段階のエントリ処理。
    pub prepare_entry: &'a mut dyn FnMut(u32, u32),
    /// ファイルの時刻印を読む。
    pub read_stamp: &'a mut dyn FnMut() -> u64,
    /// 最後のバッファサイズ設定。
    pub set_buffer_size: &'a mut dyn FnMut(u32),
    /// ファイルサイズ取得の締め。
    pub finish_size: &'a mut dyn FnMut(),
}

/// アーカイブ構築手順: キャッシュ添字／オフセットは -1、ポインタ
/// 類は 0、状態は 0 で初期化する。基礎ファイルが良好でなければ
/// そこで終わる。ヘッダのみ指定なら状態ビット 8 を立てる。
/// ヘッダ (0x24 バイト) を読み、有効でなければ状態ビット 1 を
/// 立てて戻る。バージョンが 0x68 未満ならバージョンフラグを立てる。
/// ヘッダのみでなければエントリ配列を割り当て、名前キャッシュが
/// 有効な場合に限りディレクトリ名／ファイル名の表を割り当てて
/// 状態ビット 0x10／0x20 を立て、各フォルダのファイル群を読み、
/// ファイル名オフセット表を作る。最後に時刻印を取り、準備指定が
/// あれば全エントリを準備シームへ渡し、バッファサイズ設定と
/// サイズ取得で締める。
#[allow(clippy::too_many_arguments)]
pub fn construct_archive(
    good: bool,
    header_only: bool,
    prepare: bool,
    loose_global: bool,
    header: &CtorHeader,
    seams: &mut CtorSeams,
) -> ArchiveCtorState {
    let mut state = ArchiveCtorState {
        cache_index: -1,
        cache_offset: -1,
        ..ArchiveCtorState::default()
    };
    if !good {
        return state;
    }
    if header_only {
        state.status |= 8;
    }
    if !header.valid || !header.version_valid {
        state.status |= 1;
        return state;
    }
    if header.version < 0x68 {
        state.version_flag = true;
    }
    if state.status & 8 == 0 {
        state.entries = (seams.alloc)(header.count);
        if header.has_dir_names && (seams.names_cached)() {
            state.status |= 0x10;
            state.directory_names = (seams.alloc)(header.dir_names_size);
            state.directory_offsets = (seams.alloc)(header.count);
        }
        if header.has_file_names && (seams.names_cached)() {
            state.status |= 0x20;
            state.file_names = (seams.alloc)(header.file_names_size);
            state.file_offsets = (seams.alloc)(header.count);
        }
        for i in 0..header.count {
            (seams.read_folder_files)(i);
        }
        if header.has_file_names {
            state.names_offset = (seams.true_pos)();
            if (seams.names_cached)() {
                (seams.build_file_offsets)();
            }
        }
    }
    state.stamp = (seams.read_stamp)();
    if state.status & 8 == 0 {
        if loose_global {
            (seams.loose_check)();
        }
        if prepare {
            for i in 0..header.count {
                for j in 0..header.file_counts.get(i as usize).copied().unwrap_or(0) {
                    (seams.prepare_entry)(i, j);
                }
            }
        }
    }
    (seams.set_buffer_size)(0x2800);
    (seams.finish_size)();
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    fn factory_seams<'a>() -> FactorySeams<'a> {
        FactorySeams {
            normalise: Box::leak(Box::new(|p: &str| p.to_string())),
            type_from_extension: Box::leak(Box::new(|_| 7)),
            create_hashes: Box::leak(Box::new(|_| (11, 22))),
            has_flags: Box::leak(Box::new(|_, _| true)),
            combined_lookup: Box::leak(Box::new(|_, _, _, _| false)),
            folder_lookup: Box::leak(Box::new(|_, _, _| Some(0))),
            file_lookup: Box::leak(Box::new(|_, _, _, _| true)),
        }
    }

    #[test]
    fn factory_no_list_returns_none() {
        let mut cached = None;
        let mut seams = factory_seams();
        assert_eq!(find_archive(false, &[1], &mut cached, "a.bsa", 0xffff, &mut seams), None);
    }

    #[test]
    fn factory_cached_hit_and_walk_caches() {
        // Cached archive serves through the combined lookup.
        let mut cached = Some(9usize);
        let mut seams = FactorySeams {
            normalise: &mut |p| p.to_string(),
            type_from_extension: &mut |_| 7,
            create_hashes: &mut |_| (11, 22),
            has_flags: &mut |_, _| true,
            combined_lookup: &mut |a, dh, fh, _| a == 9 && dh == 11 && fh == 22,
            folder_lookup: &mut |_, _, _| Some(0),
            file_lookup: &mut |_, _, _, _| true,
        };
        assert_eq!(find_archive(true, &[9, 3], &mut cached, "a.bsa", 0xffff, &mut seams), Some(9));

        // Otherwise the walk skips the cached archive, finds 3, and
        // caches it.
        let mut cached = Some(9usize);
        let mut seams = FactorySeams {
            normalise: &mut |p| p.to_string(),
            type_from_extension: &mut |_| 7,
            create_hashes: &mut |_| (11, 22),
            has_flags: &mut |_, _| true,
            combined_lookup: &mut |_, _, _, _| false,
            folder_lookup: &mut |a, _, _| if a == 3 { Some(1) } else { None },
            file_lookup: &mut |_, _, _, _| true,
        };
        assert_eq!(find_archive(true, &[9, 3], &mut cached, "a.bsa", 0xffff, &mut seams), Some(3));
        assert_eq!(cached, Some(3));
    }

    fn header() -> CtorHeader {
        CtorHeader {
            valid: true,
            version_valid: true,
            version: 0x68,
            count: 2,
            has_dir_names: true,
            has_file_names: true,
            dir_names_size: 40,
            file_names_size: 50,
            file_counts: vec![2, 1],
        }
    }

    #[test]
    fn ctor_not_good_stops_after_init() {
        let mut seams = CtorSeams {
            names_cached: &mut || panic!("unused"),
            alloc: &mut |_| panic!("unused"),
            read_folder_files: &mut |_| panic!("unused"),
            build_file_offsets: &mut || panic!("unused"),
            true_pos: &mut || panic!("unused"),
            loose_check: &mut || panic!("unused"),
            prepare_entry: &mut |_, _| panic!("unused"),
            read_stamp: &mut || panic!("unused"),
            set_buffer_size: &mut |_| panic!("unused"),
            finish_size: &mut || panic!("unused"),
        };
        let state = construct_archive(false, false, false, false, &header(), &mut seams);
        assert_eq!(state.cache_index, -1);
        assert_eq!(state.cache_offset, -1);
        assert_eq!(state.status, 0);
    }

    #[test]
    fn ctor_invalid_header_sets_status_bit1() {
        let mut h = header();
        h.valid = false;
        let mut seams = CtorSeams {
            names_cached: &mut || true,
            alloc: &mut |_| 0,
            read_folder_files: &mut |_| {},
            build_file_offsets: &mut || {},
            true_pos: &mut || 0,
            loose_check: &mut || {},
            prepare_entry: &mut |_, _| {},
            read_stamp: &mut || 0,
            set_buffer_size: &mut |_| {},
            finish_size: &mut || {},
        };
        let state = construct_archive(true, false, false, false, &h, &mut seams);
        assert_eq!(state.status & 1, 1);
        assert_eq!(state.entries, 0);
    }

    #[test]
    fn ctor_full_sequence() {
        let mut prepared = Vec::new();
        let mut buffer_sizes = Vec::new();
        let mut seams = CtorSeams {
            names_cached: &mut || true,
            alloc: &mut |size| size as usize + 1000,
            read_folder_files: &mut |_| {},
            build_file_offsets: &mut || {},
            true_pos: &mut || 999,
            loose_check: &mut || {},
            prepare_entry: &mut |i, j| prepared.push((i, j)),
            read_stamp: &mut || 12345,
            set_buffer_size: &mut |v| buffer_sizes.push(v),
            finish_size: &mut || {},
        };
        let state = construct_archive(true, false, true, false, &header(), &mut seams);
        assert_eq!(state.status, 0x30);
        assert_eq!(state.entries, 1002);
        assert_eq!(state.directory_names, 1040);
        assert_eq!(state.file_names, 1050);
        assert_eq!(state.stamp, 12345);
        assert_eq!(state.names_offset, 999);
        assert_eq!(prepared, vec![(0, 0), (0, 1), (1, 0)]);
        assert_eq!(buffer_sizes, vec![0x2800]);
    }

    #[test]
    fn ctor_header_only_skips_entries() {
        let mut seams = CtorSeams {
            names_cached: &mut || true,
            alloc: &mut |_| panic!("no allocation in header-only mode"),
            read_folder_files: &mut |_| panic!("unused"),
            build_file_offsets: &mut || panic!("unused"),
            true_pos: &mut || panic!("unused"),
            loose_check: &mut || panic!("unused"),
            prepare_entry: &mut |_, _| panic!("unused"),
            read_stamp: &mut || 7,
            set_buffer_size: &mut |_| {},
            finish_size: &mut || {},
        };
        let state = construct_archive(true, true, true, false, &header(), &mut seams);
        assert_eq!(state.status & 8, 8);
        assert_eq!(state.stamp, 7);
    }
}
