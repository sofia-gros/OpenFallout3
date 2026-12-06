//! B084 説明文（エディタ説明）バッファ群。

/// 説明文タグ 'CSED'。
pub const DESC_TAG: u32 = 0x4353_4544;

/// 説明文バッファの状態。
#[derive(Clone, Default, Debug)]
pub struct DescBuffer {
    /// バッファ本体（None は未確保）。
    pub data: Option<Vec<u8>>,
    /// 容量。
    pub capacity: u32,
    /// 長さ。
    pub length: u32,
    /// 件数。
    pub count: u32,
    /// 所有者側の件数。
    pub owner_count: u32,
}

impl DescBuffer {
    /// バッファを解放して全寸法を 0 に戻す（L359）。
    pub fn clear_storage(&mut self) {
        self.data = None;
        self.capacity = 0;
        self.length = 0;
        self.count = 0;
        self.owner_count = 0;
    }
    /// 文字列として取り出す（L363）：空なら既定の空文字列を返す。
    pub fn as_text(&self) -> &[u8] {
        match &self.data {
            Some(d) if self.length > 0 => d,
            _ => b"",
        }
    }
}

/// 説明文の書き出し（L357）。
///
/// 対象があれば、バッファに文字列がある場合はその内容＋終端分を、
/// 無い場合は 0 を1件、書き出しシームへ渡す。
pub fn write_description(has_object: bool, buffer: &DescBuffer, mut sink: impl FnMut(u32, u32)) {
    if has_object {
        if buffer.length > 0 {
            sink(DESC_TAG, buffer.length + 1);
        } else {
            sink(DESC_TAG, 1);
        }
    }
}

/// 説明文の読み込み（L361）：型が合えば読み取り結果でバッファを置換し件数を移す。
pub fn read_description(buffer: &mut Vec<u8>, type_matches: bool, read_result: Option<Vec<u8>>, source_count: u32, owner_count: &mut u32) {
    if type_matches {
        if let Some(v) = read_result {
            *buffer = v;
        }
        *owner_count = source_count;
    }
}

/// 説明文の遅延読み込み（L362・核）。
///
/// 同一所有者で既に文字列があれば何もしない。ファイル種別が期待と異なれば
/// 何もしない。一致するIDのレコードを探して読み込む流れの判定部を実装する。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DescLoadOutcome {
    /// 既に読み込み済み。
    AlreadyLoaded,
    /// 所有者が差し替わった直後で中断。
    OwnerSwitched,
    /// 元ファイルが無い。
    NoSource,
    /// 種別不一致。
    TypeMismatch,
    /// 対象レコード発見。
    Found,
    /// 走査しても見つからなかった。
    NotFound,
}

/// 遅延読み込みの判定。
#[allow(clippy::too_many_arguments)]
pub fn desc_load_outcome(
    same_owner: bool,
    has_text: bool,
    source_present: bool,
    file_present: bool,
    seek_ok: bool,
    file_type: u32,
    expected_type: u32,
    records: &[u32],
    want_id: u32,
) -> DescLoadOutcome {
    if same_owner && has_text {
        return DescLoadOutcome::AlreadyLoaded;
    }
    if !source_present || !file_present {
        return DescLoadOutcome::NoSource;
    }
    if !seek_ok {
        return DescLoadOutcome::OwnerSwitched;
    }
    if file_type != expected_type {
        return DescLoadOutcome::TypeMismatch;
    }
    if records.iter().any(|r| *r == want_id) {
        DescLoadOutcome::Found
    } else {
        DescLoadOutcome::NotFound
    }
}

/// 説明文比較コールバック（L358）。
///
/// レコードが無ければ true。両文字列の長さが異なれば true。
/// 見つかった文字列と手持ち文字列の比較結果が非0なら true。
pub fn desc_differs(record_present: bool, len_a: usize, len_b: usize, found: Option<&str>, text: Option<&str>) -> bool {
    if !record_present {
        return true;
    }
    if len_a != 0 || len_b != 0 {
        if len_a != len_b {
            return true;
        }
        let result = match (found, text) {
            (Some(f), Some(t)) => f.cmp(t),
            (None, None) => std::cmp::Ordering::Equal,
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
        };
        if result != std::cmp::Ordering::Equal {
            return true;
        }
    }
    false
}

/// 保存バッファ解凍の前段判定（L371・部分）。
/// ヘッダがあり、サイズが 0x18 を超える場合のみ進む。
pub fn save_decompress_precheck(has_header: bool, size: u32) -> bool {
    has_header && size > 0x18
}

/// 解凍出力サイズの初期値（L371・核）：入力サイズの2倍。
pub fn save_decompress_out_size(size: u32) -> u32 {
    (size - 0x18) * 2
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clear_storage_zeroes() {
        let mut b = DescBuffer { data: Some(vec![1, 2]), capacity: 9, length: 2, count: 3, owner_count: 4 };
        b.clear_storage();
        assert_eq!(b.capacity, 0);
        assert_eq!(b.owner_count, 0);
        assert!(b.data.is_none());
    }
    #[test]
    fn write_description_sizes() {
        let mut got = Vec::new();
        let b = DescBuffer { length: 4, ..Default::default() };
        write_description(true, &b, |t, n| got.push((t, n)));
        assert_eq!(got, vec![(DESC_TAG, 5)]);
        let mut got2 = Vec::new();
        write_description(true, &DescBuffer::default(), |t, n| got2.push((t, n)));
        assert_eq!(got2, vec![(DESC_TAG, 1)]);
        let mut got3 = Vec::new();
        write_description(false, &b, |t, n| got3.push((t, n)));
        assert!(got3.is_empty());
    }
    #[test]
    fn differs_cases() {
        assert!(desc_differs(false, 0, 0, None, None));
        assert!(desc_differs(true, 3, 4, Some("abc"), Some("abcd")));
        assert!(!desc_differs(true, 3, 3, Some("abc"), Some("abc")));
        assert!(desc_differs(true, 3, 3, Some("abc"), Some("abd")));
        assert!(!desc_differs(true, 0, 0, None, None));
    }
    #[test]
    fn load_outcome_order() {
        assert_eq!(desc_load_outcome(true, true, true, true, true, 1, 1, &[5], 5), DescLoadOutcome::AlreadyLoaded);
        assert_eq!(desc_load_outcome(false, false, false, true, true, 1, 1, &[5], 5), DescLoadOutcome::NoSource);
        assert_eq!(desc_load_outcome(false, false, true, true, true, 1, 2, &[5], 5), DescLoadOutcome::TypeMismatch);
        assert_eq!(desc_load_outcome(false, false, true, true, true, 1, 1, &[5], 5), DescLoadOutcome::Found);
        assert_eq!(desc_load_outcome(false, false, true, true, true, 1, 1, &[6], 5), DescLoadOutcome::NotFound);
    }
    #[test]
    fn save_decompress_sizes() {
        assert!(save_decompress_precheck(true, 0x19));
        assert!(!save_decompress_precheck(true, 0x18));
        assert_eq!(save_decompress_out_size(0x28), 0x20);
    }
}

/// 自分自身を対象にした説明文書き出し（L360）。
pub fn write_own_description(buffer: &DescBuffer, sink: impl FnMut(u32, u32)) {
    write_description(true, buffer, sink);
}
