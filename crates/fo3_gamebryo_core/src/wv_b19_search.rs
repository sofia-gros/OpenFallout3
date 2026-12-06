//! 走査・検索・ハッシュ・走査しながらの追加処理。
//! 走査の順序、早期終了、呼び出しの回数は正典どおりに保つ。

/// フォーム識別子の一覧に対する所属判定。
/// 一覧側の件数フィールドを走査上限とし、各要素の指すフォームの
/// 識別子を探す対象の識別子と比べる。
#[derive(Debug, Clone, Default)]
pub struct FormIdList {
    /// 各要素の指すフォームの識別子。
    pub pointed_form_ids: Vec<u32>,
    /// 件数。
    pub count: u32,
}

impl FormIdList {
    /// 対象の識別子を持つ要素があれば真を返す。
    /// 走査は件数が 0 でない場合にだけ始まり、一致で即座に止まる。
    pub fn contains_form(&self, target_form_id: u32) -> bool {
        let id = target_form_id;
        let size = self.count;
        let mut i: u32 = 0;
        if i < size {
            let mut cursor: usize = 0;
            loop {
                if self.pointed_form_ids[cursor] == id {
                    return true;
                }
                i += 1;
                cursor += 1;
                if i >= size {
                    break;
                }
            }
        }
        false
    }
}

/// 32 ビット値の配列に対する線形検索。
#[derive(Debug, Clone, Copy, Default)]
pub struct WordArrayView<'a> {
    /// 配列本体（なしは空ポインタ相当）。
    pub data: Option<&'a [u32]>,
    /// 件数。
    pub size: u32,
}

impl<'a> WordArrayView<'a> {
    /// 値の添字を返す。なければ -1。
    /// 各反復で本体の有無を確かめてから比べる。
    pub fn find_index(&self, value: u32) -> i32 {
        for i in 0..self.size {
            if self.data.is_some() && self.data.unwrap()[i as usize] == value {
                return i as i32;
            }
        }
        -1
    }
    /// 値が含まれていれば真を返す。
    pub fn contains(&self, value: u32) -> bool {
        self.find_index(value) != -1
    }
}

/// 参照識別子の一覧に対する所属判定（要素の指す対象の識別子で比べる）。
#[derive(Debug, Clone, Default)]
pub struct ReferenceIdList {
    /// 各要素の指す対象の識別子。
    pub pointed_reference_ids: Vec<u32>,
    /// 件数。
    pub count: u32,
}

impl ReferenceIdList {
    /// 対象の識別子を持つ要素があれば真を返す。
    pub fn contains_reference(&self, target_reference_id: u32) -> bool {
        let id = target_reference_id;
        let mut i: u32 = 0;
        if i < self.count {
            let mut cursor: usize = 0;
            loop {
                if self.pointed_reference_ids[cursor] == id {
                    return true;
                }
                i += 1;
                cursor += 1;
                if i >= self.count {
                    break;
                }
            }
        }
        false
    }
}

/// ハッシュ用の参照ペア。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HashReference {
    /// オフセット 0x00 の値。
    pub value_at_0x00: i32,
    /// オフセット 0x04 の値。
    pub value_at_0x04: i32,
}

/// キャッシュつきハッシュ保持者。
/// キャッシュが未計算の印（全ビット 1）でなければそのまま返す。
#[derive(Debug, Clone, Default)]
pub struct CachedHash {
    /// 4 組 × 5 値のキー。
    pub keys: [[i32; 5]; 4],
    /// スロットの指す参照（件数分だけ使う）。
    pub slot_references: Vec<Option<HashReference>>,
    /// オフセット 0xdc の件数。
    pub count_at_0xdc: u32,
    /// オフセット 0xe0 のキャッシュ。
    pub cached_at_0xe0: u32,
}

impl CachedHash {
    /// ハッシュを計算してキャッシュへ書き、返す。
    /// 順序: キー全値、件数、スロット参照の 2 値を、毎回
    /// 「掛けてから排他的論理和」で混ぜる。
    pub fn hash_value(&mut self) -> u32 {
        if self.cached_at_0xe0 != 0xffff_ffff {
            return self.cached_at_0xe0;
        }
        self.cached_at_0xe0 = 2_166_136_261;
        for i in 0..4 {
            for j in 0..5 {
                self.cached_at_0xe0 = (self.cached_at_0xe0.wrapping_mul(16_777_619)) ^ (self.keys[i][j] as u32);
            }
        }
        self.cached_at_0xe0 = (self.cached_at_0xe0.wrapping_mul(16_777_619)) ^ self.count_at_0xdc;
        for i in 0..self.count_at_0xdc {
            let reference = self.slot_references[i as usize].unwrap();
            self.cached_at_0xe0 = (self.cached_at_0xe0.wrapping_mul(16_777_619)) ^ (reference.value_at_0x00 as u32);
            self.cached_at_0xe0 = (self.cached_at_0xe0.wrapping_mul(16_777_619)) ^ (reference.value_at_0x04 as u32);
        }
        self.cached_at_0xe0
    }
}

/// バケット表の走査。先頭位置は空でない最初のバケット。
/// 継ぎ目の前進呼び出しが位置・キー・値を更新する（キーと値は
/// 本体側では使われない）。
pub fn traverse_map_buckets(buckets: &[Option<usize>], advance: &mut dyn FnMut(&mut Option<usize>)) {
    let mut position: Option<usize> = None;
    for bucket in buckets {
        if bucket.is_some() {
            position = *bucket;
            break;
        }
    }
    while position.is_some() {
        advance(&mut position);
    }
}

/// 引数エントリ。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArgumentEntry {
    /// 1 つ目のポインタ値（0 は空）。
    pub first: usize,
    /// 2 つ目のポインタ値（0 は空）。
    pub second: usize,
    /// オフセット 0x08 のフラグ。
    pub flag_at_0x08: bool,
    /// オフセット 0x09 のフラグ。
    pub flag_at_0x09: bool,
    /// オフセット 0x0a のフラグ。
    pub flag_at_0x0a: bool,
}

/// 引数エントリの表へ、重複がなければ追加する。
/// 追加時は継ぎ目で得た対象を 2 回引いて（1 回目は有無判定、
/// 2 回目は格納）使い、フラグは 0x08、0x0a、0x09 の順に落とす。
pub fn add_argument_entry(
    entries: &mut Vec<ArgumentEntry>,
    count: u32,
    argument: usize,
    object_of: &mut dyn FnMut(usize) -> Option<usize>,
    value_of: &mut dyn FnMut(usize) -> Option<usize>,
    reserve_slot: &mut dyn FnMut(&mut Vec<ArgumentEntry>) -> usize,
) {
    for i in 0..count {
        if entries[i as usize].first == argument || entries[i as usize].second == argument {
            return;
        }
    }
    if let Some(object) = object_of(argument) {
        if value_of(object).is_some() {
            let index = reserve_slot(entries);
            entries[index].first = argument;
            let second = value_of(object);
            entries[index].second = second.unwrap();
            entries[index].flag_at_0x08 = false;
            entries[index].flag_at_0x0a = false;
            entries[index].flag_at_0x09 = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_id_membership() {
        let list = FormIdList { pointed_form_ids: vec![10, 20, 30], count: 3 };
        assert!(list.contains_form(20));
        assert!(!list.contains_form(99));
        let empty = FormIdList { pointed_form_ids: vec![], count: 0 };
        assert!(!empty.contains_form(10));
        let limited = FormIdList { pointed_form_ids: vec![10, 20], count: 1 };
        assert!(!limited.contains_form(20));
    }

    #[test]
    fn word_array_find() {
        let view = WordArrayView { data: Some(&[5, 6, 7]), size: 3 };
        assert_eq!(view.find_index(6), 1);
        assert_eq!(view.find_index(9), -1);
        assert!(view.contains(5));
        let none = WordArrayView { data: None, size: 2 };
        assert_eq!(none.find_index(5), -1);
    }

    #[test]
    fn reference_id_membership() {
        let list = ReferenceIdList { pointed_reference_ids: vec![1, 2], count: 2 };
        assert!(list.contains_reference(2));
        assert!(!list.contains_reference(3));
    }

    #[test]
    fn cached_hash_computation_and_cache() {
        let mut hash = CachedHash { keys: [[0; 5]; 4], slot_references: vec![], count_at_0xdc: 0, cached_at_0xe0: 0xffff_ffff };
        let first = hash.hash_value();
        let mut expected: u32 = 2_166_136_261;
        for _ in 0..20 {
            expected = (expected.wrapping_mul(16_777_619)) ^ 0;
        }
        expected = (expected.wrapping_mul(16_777_619)) ^ 0;
        assert_eq!(first, expected);
        hash.keys[0][0] = 12345;
        assert_eq!(hash.hash_value(), first);
        let preset = CachedHash { cached_at_0xe0: 42, ..Default::default() };
        let mut preset = preset;
        assert_eq!(preset.hash_value(), 42);
    }

    #[test]
    fn bucket_traversal_visits_until_none() {
        let buckets = [None, Some(10usize), Some(20)];
        let mut visited = Vec::new();
        let mut advance = |position: &mut Option<usize>| {
            visited.push(position.unwrap());
            *position = if position.unwrap() == 10 { Some(20) } else { None };
        };
        traverse_map_buckets(&buckets, &mut advance);
        assert_eq!(visited, vec![10, 20]);
    }

    #[test]
    fn add_argument_entry_paths() {
        let mut entries: Vec<ArgumentEntry> = Vec::new();
        let mut object_calls = 0;
        let mut value_calls = 0;
        {
            let mut object_of = |argument: usize| { object_calls += 1; if argument == 7 { Some(70usize) } else { None } };
            let mut value_of = |_: usize| { value_calls += 1; Some(700usize) };
            let mut reserve = |entries: &mut Vec<ArgumentEntry>| { entries.push(ArgumentEntry { first: 0, second: 0, flag_at_0x08: true, flag_at_0x09: true, flag_at_0x0a: true }); entries.len() - 1 };
            add_argument_entry(&mut entries, 0, 7, &mut object_of, &mut value_of, &mut reserve);
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0], ArgumentEntry { first: 7, second: 700, flag_at_0x08: false, flag_at_0x09: false, flag_at_0x0a: false });
            // 重複は早期終了し、継ぎ目は呼ばれない。
            add_argument_entry(&mut entries, 1, 7, &mut object_of, &mut value_of, &mut reserve);
            assert_eq!(entries.len(), 1);
            // 対象が得られない引数は追加されない。
            add_argument_entry(&mut entries, 1, 8, &mut object_of, &mut value_of, &mut reserve);
            assert_eq!(entries.len(), 1);
        }
        assert_eq!(object_calls, 2);
        assert_eq!(value_calls, 2);
    }
}
