//! # パス文字列の正規化と絶対パス構築
//!
//! パス文字列をその場で書き換えるユーティリティ群。区切り文字の統一、
//! 「\.」区間の除去、「\..」親区間の除去、基底パスと相対パスの結合を
//! 行う。いずれも計算トレース（走査順序、代入順序、終了条件）を
//! 原典の処理手順どおりに再現する。

/// 区切り文字を統一し、連続する区切りを（先頭側の1文字を除いて）圧縮する。
///
/// 内部ヘルパー。先頭から1文字ずつ走査し、`/` は `\` へ置換する。
/// 区切りが連続した場合、走査位置が 1 より大きいときはその文字を
/// 落とし（出力へ書かない）、そうでなければ出力へ書く。末尾に
/// 終端文字を書いて、変更があったかどうかを返す。
fn normalize_path_slashes(path: &mut [u8]) -> bool {
    let mut changed = false;
    // 終端文字の位置を文字列長とする。
    let len = path.iter().position(|&c| c == 0).unwrap_or(path.len());
    let mut prev_slash = false;
    let mut out = 0usize;
    for i in 0..len {
        let mut c = path[i];
        if c == b'/' {
            changed = true;
            c = b'\\';
        }
        let is_slash = c == b'\\';
        if is_slash && prev_slash && i > 1 {
            changed = true;
        } else {
            path[out] = c;
            prev_slash = is_slash;
            out += 1;
        }
    }
    if out < path.len() {
        path[out] = 0;
    }
    changed
}

/// バイト列中の部分列の最初の出現位置を探す。
fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    (0..=haystack.len() - needle.len()).find(|&i| &haystack[i..i + needle.len()] == needle)
}

/// 文字列長（終端文字まで）。
fn byte_strlen(bytes: &[u8]) -> usize {
    bytes.iter().position(|&c| c == 0).unwrap_or(bytes.len())
}

/// 「\.」区間をすべて除去する。
///
/// パターン `\.` ＋区切り（計4文字相当の並び「\\.\\」）を繰り返し探し、
/// 見つかるたびにその位置へ「見つかった位置＋2」以降をコピーして
/// 2文字分短縮する。見つからなくなるまで繰り返す。
pub fn remove_dot_slash(path: &mut [u8]) {
    let pattern: [u8; 4] = [b'\\', b'.', b'\\', 0];
    loop {
        let len = byte_strlen(path);
        let Some(found) = find_subslice(&path[..len], &pattern[..3]) else {
            break;
        };
        // pcAfterDot = found + 2 以降を found へコピーする（strcpy_s 相当）。
        let tail_len = byte_strlen(&path[found + 2..]);
        for j in 0..tail_len {
            path[found + j] = path[found + 2 + j];
        }
        path[found + tail_len] = 0;
        let _ = pattern;
    }
}

/// 接頭辞（ドライブ指定等）を読み飛ばした開始位置を返すシーム。
///
/// 原典ではパス接頭辞の解析結果に依存するため、呼び出し側が
/// 「接頭辞の長さ」を与える形の名前つきシームとして分離する。
pub fn skip_path_prefix_len(path: &[u8]) -> usize {
    // 既定のモデル: 「X:」形式のドライブ接頭辞のみを読み飛ばす。
    if path.len() >= 2 && path[1] == b':' {
        2
    } else {
        0
    }
}

/// パスがルート相対（区切りまたは `.` で始まる）かどうか。
fn is_rooted_or_relative_dot(path: &[u8]) -> bool {
    // 原典の判定関数のモデル: 先頭が区切りなら真。
    !path.is_empty() && path[0] == b'\\'
}

/// 「\..」親ディレクトリ区間をすべて除去する。
///
/// まず区切りを正規化し、「\.」区間を除去する。次にパス種別に応じて
/// 走査開始位置を決め（ルート相対なら先頭の `.` と区切りを読み飛ばし、
/// それ以外は接頭辞を読み飛ばす）、`\..` パターンを繰り返し探して、
/// 直前の区切りまでを巻き戻して残りを前へ詰める。
pub fn remove_parent_dir_segments(path: &mut [u8]) {
    normalize_path_slashes(path);
    remove_dot_slash(path);
    let mut start;
    if is_rooted_or_relative_dot(path) {
        // 先頭の '.' と '\\' を読み飛ばす。
        start = 0;
        loop {
            let c = path.get(start).copied().unwrap_or(0);
            if c == 0 {
                return;
            }
            if c != b'.' && c != b'\\' {
                break;
            }
            start += 1;
        }
    } else {
        start = skip_path_prefix_len(path);
    }
    // 走査対象は start 以降。
    let pattern: [u8; 3] = [b'\\', b'.', b'.'];
    loop {
        let len = byte_strlen(path);
        if start >= len {
            return;
        }
        let Some(rel_found) = find_subslice(&path[start..len], &pattern) else {
            return;
        };
        let found = start + rel_found;
        let end = len + 1; // 終端文字を含む末尾位置
        // 直前の区切りを探す。無ければ開始位置まで巻き戻す。
        let mut dst = start;
        let mut scan = found;
        let mut has_prev_sep = false;
        while scan > start {
            scan -= 1;
            if path[scan] == b'\\' {
                dst = scan;
                has_prev_sep = true;
                break;
            }
        }
        let mut src = if has_prev_sep {
            found + 3
        } else if found + 3 < len {
            found + 4
        } else {
            // 残りが無い場合は詰め替え元を末尾にする。
            end - 1
        };
        if !has_prev_sep {
            dst = start;
        }
        let mut remaining = end as isize - src as isize;
        if remaining > 0 {
            let shift = src as isize - dst as isize;
            let mut d = dst;
            while remaining > 0 {
                path[d] = path[(d as isize + shift) as usize];
                d += 1;
                remaining -= 1;
            }
        } else {
            path[dst] = 0;
        }
        let _ = &mut src;
    }
}

/// 基底パスと相対パスを結合して絶対パスを構築する。
///
/// 出力バッファ長が不足する場合は先頭に終端文字を書いて 0 を返す。
/// 結合後に親区間除去を行い、最終文字列長を返す。
/// バッファは終端文字付きのバイト列として扱う。
pub fn build_absolute_path(
    out_path: &mut [u8],
    relative_path: &[u8],
    base_path: &[u8],
) -> usize {
    let out_size = out_path.len();
    let base_len = byte_strlen(base_path);
    let rel_len = byte_strlen(relative_path);
    let append_slash = base_len > 0 && base_path[base_len - 1] != b'\\';
    let total_len = base_len + if append_slash { 1 } else { 0 } + rel_len + 1;
    if out_size < total_len {
        if out_size > 0 {
            out_path[0] = 0;
        }
        return 0;
    }
    // strcpy_s: 基底パスをコピーする。
    out_path[..base_len].copy_from_slice(&base_path[..base_len]);
    let mut pos = base_len;
    if append_slash {
        out_path[pos] = b'\\';
        pos += 1;
    }
    // strcat_s: 相対パスを連結する。
    out_path[pos..pos + rel_len].copy_from_slice(&relative_path[..rel_len]);
    pos += rel_len;
    out_path[pos] = 0;
    remove_parent_dir_segments(out_path);
    byte_strlen(out_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf(s: &str) -> Vec<u8> {
        let mut v = s.as_bytes().to_vec();
        v.push(0);
        v
    }

    fn text(b: &[u8]) -> String {
        let len = byte_strlen(b);
        String::from_utf8_lossy(&b[..len]).into_owned()
    }

    #[test]
    fn dot_slash_is_removed() {
        let mut p = buf("a\\.\\b");
        remove_dot_slash(&mut p);
        assert_eq!(text(&p), "a\\b");
    }

    #[test]
    fn parent_segments_are_removed() {
        let mut p = buf("a\\b\\..\\c");
        remove_parent_dir_segments(&mut p);
        assert_eq!(text(&p), "a\\c");
    }

    #[test]
    fn forward_slashes_normalize() {
        let mut p = buf("a/b//c");
        remove_parent_dir_segments(&mut p);
        assert_eq!(text(&p), "a\\b\\c");
    }

    #[test]
    fn build_absolute_joins_and_cleans() {
        let mut out = vec![0u8; 64];
        let n = build_absolute_path(&mut out, buf("sub\\..\\file.txt").as_slice(), buf("C:\\base").as_slice());
        assert_eq!(text(&out), "C:\\base\\file.txt");
        assert_eq!(n, "C:\\base\\file.txt".len());
    }

    #[test]
    fn build_absolute_too_small_buffer() {
        let mut out = vec![0u8; 4];
        let n = build_absolute_path(&mut out, buf("file.txt").as_slice(), buf("C:\\base").as_slice());
        assert_eq!(n, 0);
        assert_eq!(out[0], 0);
    }
}
