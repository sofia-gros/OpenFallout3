//! # BSA 64-bit ハッシュ生成モジュール
//!
//! BSA (v104) におけるディレクトリ名およびファイル名の 64-bit ハッシュを計算します。
//! アルゴリズムは原典ゲーム実行ファイルの名前ハッシュ処理そのもので、
//! 以下の要素から構成されます。
//!
//! - 名前部分: 先頭文字・末尾文字・末尾から2番目の文字・文字数・中間文字の
//!   乗算ハッシュ (乗数 0x1003F) を 1 つの u64 に詰める
//! - 拡張子部分: 拡張子文字列の中間文字と同じ乗算ハッシュを加算し、
//!   拡張子コード表のインデックスから導かれるフラグビットを
//!   名前部分の 3 バイトへ加算する
//! - パス分割: ドライブ・ディレクトリ・ファイル名・拡張子への分割を行い、
//!   ディレクトリ側はドライブ+ディレクトリ文字列を対象とする

/// 拡張子コード表 (出現順)。
///
/// 各要素は拡張子の先頭 4 バイト (ドット含む、小文字化済み) で、
/// 末尾が NUL で埋められる。インデックス `i` の拡張子が一致した場合、
/// 名前ハッシュのバイトへ以下のビットが加算される。
///
/// - 先頭文字バイト: `(i << 5) & 0x80`
/// - 末尾文字バイト: `(i << 6) & 0x80`
/// - 末尾から2番目の文字バイト: `(i << 7) & 0x80`
const EXTENSION_CODES: [[u8; 4]; 6] = [
    [0, 0, 0, 0],        // "" (拡張子なし)
    *b".nif",            // 1
    [b'.', b'k', b'f', 0], // 2: ".kf"
    *b".dds",            // 3
    *b".wav",            // 4
    *b".adp",            // 5
];

/// 1 バイトの小文字化。原典の小文字化ヘルパーと同じく ASCII 範囲のみ変換する。
fn lowercase_byte(b: u8) -> u8 {
    b.to_ascii_lowercase()
}

/// 中間文字ハッシュの 1 ステップ: `c + (h << 6) + (h << 16) - h` (u32 ラップ演算)。
fn hash_step(hash: u32, c: u8) -> u32 {
    (c as u32)
        .wrapping_add(hash << 6)
        .wrapping_add(hash << 16)
        .wrapping_sub(hash)
}

/// 名前と拡張子から 64-bit ハッシュを計算する中核処理 (バイト列版)。
///
/// 戻り値のバイト配置 (リトルエンディアン順):
/// byte0 = 末尾文字、byte1 = 末尾から2番目の文字、byte2 = 文字数、
/// byte3 = 先頭文字、byte4..8 = 中間文字ハッシュ (u32)。
///
/// `extension` が `None` の場合は拡張子処理自体を行わない。
/// 名前の先頭バイトが 0 の場合は全フィールド 0 で即座に返り、
/// 拡張子処理も行われない。
fn name_hash(name: &[u8], extension: Option<&[u8]>) -> u64 {
    let mut first = lowercase_byte(name.first().copied().unwrap_or(0));
    let mut hash: u32 = 0;
    if first == 0 {
        return 0;
    }

    let mut last: u8;
    let mut second_last: u8;
    let mut length: u8;

    // p = name + 1 として、p[0] と p[1] が共に存在するかで分岐する
    let second = name.get(1).copied().unwrap_or(0);
    let third = name.get(2).copied().unwrap_or(0);
    if second != 0 && third != 0 {
        let mut count: u32 = 3;
        let mut index: usize = 1;
        // aEnd = p + 2 が終端 (0) に達するまで中間文字をハッシュする
        while name.get(index + 2).copied().unwrap_or(0) != 0 {
            hash = hash_step(hash, lowercase_byte(name[index]));
            count += 1;
            index += 1;
        }
        length = count as u8;
        second_last = lowercase_byte(name[index]);
        last = lowercase_byte(name[index + 1]);
    } else if second != 0 {
        last = lowercase_byte(second);
        length = 2;
        second_last = 0;
    } else {
        length = 1;
        last = first;
        second_last = 0;
    }

    if let Some(extension) = extension {
        // 拡張子を小文字化しながら 16 バイトのバッファへコピーし、
        // 同時に中間文字ハッシュを計算する
        let mut ext_buffer = [0u8; 16];
        let mut ext_hash: u32 = 0;
        for (i, &b) in extension.iter().enumerate() {
            let c = lowercase_byte(b);
            if i < ext_buffer.len() {
                ext_buffer[i] = c;
            }
            ext_hash = hash_step(ext_hash, c);
        }
        hash = hash.wrapping_add(ext_hash);

        // 拡張子の先頭 4 バイトをコード表と照合し、最初に一致した
        // インデックスからフラグビットを 3 バイトへ加算する
        let code = [ext_buffer[0], ext_buffer[1], ext_buffer[2], ext_buffer[3]];
        for (i, table_code) in EXTENSION_CODES.iter().enumerate() {
            if *table_code == code {
                let i = i as u32;
                first = first.wrapping_add(((i << 5) & 0x80) as u8);
                last = last.wrapping_add(((i << 6) & 0x80) as u8);
                second_last = second_last.wrapping_add(((i << 7) & 0x80) as u8);
                break;
            }
        }
    }

    (last as u64)
        | ((second_last as u64) << 8)
        | ((length as u64) << 16)
        | ((first as u64) << 24)
        | ((hash as u64) << 32)
}

/// 単一の文字列と拡張子から BSA 互換の 64-bit ハッシュを計算する。
///
/// `extension` はドットを含む拡張子文字列 (例: `".nif"`) を渡す。
/// 文字の小文字化のみが行われ、'/' から '\\' への置換は行われない。
pub fn generate_hash(str: &str, extension: &str) -> u64 {
    name_hash(str.as_bytes(), Some(extension.as_bytes()))
}

/// パスをドライブ・ディレクトリ・ファイル名・拡張子へ分割した結果。
struct SplitPath<'a> {
    /// ドライブ部分 (例: `"C:"`)。無ければ空文字列。
    drive: &'a str,
    /// ディレクトリ部分。末尾の区切り文字を含む。無ければ空文字列。
    directory: &'a str,
    /// 拡張子を除いたファイル名部分。
    file_name: &'a str,
    /// ドットを含む拡張子部分。無ければ空文字列。
    extension: &'a str,
}

/// 原典のパス分割処理: 区切り文字は '\\' と '/' の両方、
/// 拡張子はファイル名部分に現れる最後の '.' から取る。
fn split_path(path: &str) -> SplitPath<'_> {
    let (drive, rest) = if path.len() >= 2 && path.as_bytes()[1] == b':' {
        (&path[..2], &path[2..])
    } else {
        ("", path)
    };

    let (directory, component) = match rest.rfind(|c| c == '\\' || c == '/') {
        Some(pos) => (&rest[..pos + 1], &rest[pos + 1..]),
        None => ("", rest),
    };

    let (file_name, extension) = match component.rfind('.') {
        Some(pos) => (&component[..pos], &component[pos..]),
        None => (component, ""),
    };

    SplitPath {
        drive,
        directory,
        file_name,
        extension,
    }
}

/// ディレクトリ文字列からディレクトリハッシュを計算する。
///
/// 空文字列は `"."` に置き換えられ、末尾の '\\' は 1 つ取り除かれる。
/// 拡張子処理は行われない。
fn directory_hash(directory: &str) -> u64 {
    let mut dir = directory;
    if dir.is_empty() {
        dir = ".";
    }
    if dir.ends_with('\\') {
        dir = &dir[..dir.len() - 1];
    }
    name_hash(dir.as_bytes(), None)
}

/// フルパスからディレクトリハッシュとファイルハッシュの組を計算する。
///
/// ファイル側はファイル名部分と拡張子部分から、
/// ディレクトリ側はドライブ+ディレクトリ文字列から計算される。
pub fn hash_directory_and_file(path: &str) -> (u64, u64) {
    let split = split_path(path);
    let file_hash = name_hash(split.file_name.as_bytes(), Some(split.extension.as_bytes()));
    let directory_string = format!("{}{}", split.drive, split.directory);
    let dir_hash = directory_hash(&directory_string);
    (dir_hash, file_hash)
}

/// ディレクトリパスのハッシュを計算する。
///
/// 対象は既に切り分けられたディレクトリ文字列で、
/// 空文字列は `"."` として扱われ、末尾の '\\' は 1 つ取り除かれる。
pub fn hash_folder(folder_path: &str) -> u64 {
    directory_hash(folder_path)
}

/// ファイル名 (名前 + 拡張子) のハッシュを計算する。
/// 例: `"10mmpistol.nif"` -> 名前 `"10mmpistol"`, 拡張子 `".nif"`
pub fn hash_filename(filename: &str) -> u64 {
    let split = split_path(filename);
    name_hash(split.file_name.as_bytes(), Some(split.extension.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_calculation() {
        // 基本的なハッシュが非ゼロで一貫して算出されることを確認
        let h1 = hash_folder("meshes");
        assert_eq!(h1, 0x322f_3a9a_6d06_6573);

        let h2 = hash_folder("meshes\\weapons");
        assert_ne!(h2, 0);
        assert_ne!(h1, h2);

        // 大文字小文字の正規化
        assert_eq!(
            hash_folder("Meshes\\Weapons"),
            hash_folder("meshes\\weapons")
        );

        // ファイル名ハッシュ
        let f_hash = hash_filename("10mmpistol.nif");
        assert_eq!(f_hash, 0xa686_a5a7_310a_ef6c);
        assert_eq!(hash_filename("10MMPISTOL.NIF"), f_hash);
    }

    #[test]
    fn test_extension_flag_table() {
        // コード表のインデックスから導かれるフラグビット (パック後の値で確認)
        assert_eq!(generate_hash("file", ".nif"), 0x92cd_4666_6604_ec65);
        assert_eq!(generate_hash("file", ".kf"), 0x1711_e452_6604_6ce5);
        assert_eq!(generate_hash("file", ".dds"), 0x8ddb_aa2e_6604_ece5);
        assert_eq!(generate_hash("file", ".wav"), 0x9733_d007_e604_6c65);
        // .adp はインデックス 5: 先頭文字バイトと末尾から2番目の
        // 文字バイトへ 0x80 が加算される
        assert_eq!(generate_hash("file", ".adp"), 0x8c61_7ba8_e604_ec65);
        // 表に無い拡張子はフラグビットを持たない
        assert_eq!(generate_hash("file", ".ogg"), 0x9349_556a_6604_6c65);
        // 拡張子なし (コード表インデックス 0、フラグビットなし)
        assert_eq!(generate_hash("file", ""), 0x0000_0069_6604_6c65);
    }

    #[test]
    fn test_directory_and_file_split() {
        // フルパスからの分割: ディレクトリ側は末尾の '\\' を取り除いて計算する
        let (dir_hash, file_hash) = hash_directory_and_file("meshes\\weapons\\10mmpistol.nif");
        assert_eq!(dir_hash, 0x8833_3e3e_6d0e_6e73);
        assert_eq!(file_hash, 0xa686_a5a7_310a_ef6c);
        assert_eq!(dir_hash, hash_folder("meshes\\weapons"));
        assert_eq!(file_hash, hash_filename("10mmpistol.nif"));

        // ディレクトリ部分が無いパスでは "." のハッシュになる
        let (root_dir_hash, _) = hash_directory_and_file("10mmpistol.nif");
        assert_eq!(root_dir_hash, 0x0000_0000_2e01_002e);
        assert_eq!(hash_folder(""), root_dir_hash);

        // 末尾の '\\' は 1 つ取り除かれる
        assert_eq!(hash_folder("meshes\\weapons\\"), hash_folder("meshes\\weapons"));

        // ドライブ付きパス
        let (drive_dir_hash, drive_file_hash) = hash_directory_and_file("C:\\games\\meshes\\a.dds");
        assert_eq!(drive_dir_hash, 0x7bc2_f62a_630f_6573);
        assert_eq!(drive_file_hash, 0x8ddb_a9c5_6101_80e1);
    }

    #[test]
    fn test_no_slash_substitution() {
        // 名前ハッシュ自体は '/' を '\\' へ置換しない
        assert_ne!(generate_hash("a/b", ""), generate_hash("a\\b", ""));
        // 空の名前は拡張子があっても 0 (拡張子処理へ進まない)
        assert_eq!(generate_hash("", ".nif"), 0);
        // 1 文字・2 文字の名前
        assert_eq!(generate_hash("a", ""), 0x0000_0000_6101_0061);
        assert_eq!(generate_hash("ab", ""), 0x0000_0000_6102_0062);
        assert_eq!(generate_hash("abc", ""), 0x0000_0000_6103_6263);
    }
}
