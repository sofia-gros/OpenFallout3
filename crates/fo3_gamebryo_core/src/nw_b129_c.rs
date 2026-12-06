//! B129 下書き (c): ハッシュ表・登録表・遅延生成ディスパッチのモデル。
//!
//! 表の実体はキーと要素の対応として保持し、ハッシュ・同値判定・
//! 要素生成/破棄は名前付きシームとして分離する。取得→無ければ生成→
//! 登録→本体呼び出し、という順序はトレースどおりに保つ。

use std::collections::HashMap;

/// ポインタの代替トークン (0 = 無効)。
pub type Token = usize;

/// 登録表の要素。
#[derive(Clone, Copy, Default)]
pub struct RegEntry {
    /// フラグ群。
    pub flags: u32,
    /// 状態値 (0 でない要素は再登録を拒む行がある)。
    pub state_value: u32,
    /// 値トークン。
    pub value: Token,
    /// 第一の数値。
    pub first: u32,
    /// 第二の数値。
    pub second: u32,
}

/// キー→要素の登録表。
#[derive(Default)]
pub struct Registry {
    /// 要素実体。
    pub entries: HashMap<u32, RegEntry>,
}

impl Registry {
    /// 原典 0x006cd030: 要素があればその値を、無ければ 0 を返す。
    pub fn lookup_value(&self, key: u32) -> Token {
        match self.entries.get(&key) {
            Some(e) => e.value,
            None => 0,
        }
    }

    /// 原典 0x006cd080: 要素を取得し、無ければ生成して登録する。
    /// 既存要素の状態値が 0 でなければ何もせず戻る。
    /// 最後にフラグを OR で立てる。生成はシーム (新規要素を返す)。
    pub fn add_flags(&mut self, key: Token, flags: u32, make: &dyn Fn() -> RegEntry) {
        let exists = self.entries.contains_key(&(key as u32));
        if !exists {
            self.entries.insert(key as u32, make());
        } else if self.entries[&(key as u32)].state_value != 0 {
            return;
        }
        if let Some(e) = self.entries.get_mut(&(key as u32)) {
            e.flags |= flags;
        }
    }

    /// 原典 0x006cd200: 要素が無ければ生成・登録してから値対を設定する。
    /// 設定はシーム。
    pub fn set_pair(
        &mut self,
        key: u32,
        first: u32,
        second: u32,
        make: &dyn Fn() -> RegEntry,
        set: &mut dyn FnMut(&mut RegEntry, u32, u32),
    ) {
        if !self.entries.contains_key(&key) {
            let fresh = make();
            self.entries.insert(key, fresh);
            let e = self.entries.get_mut(&key).unwrap();
            set(e, first, second);
            return;
        }
        let e = self.entries.get_mut(&key).unwrap();
        set(e, first, second);
    }

    /// 原典 0x006cd2d0: 要素があれば破棄シーム→除去の順で消し true。
    pub fn remove_with_destroy(&mut self, key: u32, destroy: &mut dyn FnMut(&RegEntry)) -> bool {
        if let Some(e) = self.entries.get(&key) {
            let copy = *e;
            destroy(&copy);
            self.entries.remove(&key);
            return true;
        }
        false
    }

    /// 原典 0x006ccff0: 要素があればフラグとマスクの AND 結果を返す。
    pub fn test_flags(&self, key: i32, mask: u32, lookup: &dyn Fn(i32) -> Option<RegEntry>) -> bool {
        if let Some(entry) = lookup(key) {
            return (entry.flags & mask) != 0;
        }
        false
    }

    /// 原典 0x006cd140: 要素が引けなければ生成して登録し、値を書く。
    pub fn chip_set(
        &mut self,
        key: u32,
        value: u32,
        lookup: &dyn Fn(u32) -> Option<Token>,
        make_and_register: &mut dyn FnMut(u32) -> Token,
        write_value: &mut dyn FnMut(Token, u32),
    ) {
        let chip = lookup(key);
        let chip = match chip {
            Some(t) if t != 0 => t,
            _ => make_and_register(key),
        };
        write_value(chip, value);
    }
}

/// 原典 0x006ca230: バケット連鎖を辿る検索。
/// ハッシュと同値判定はシーム。
pub fn bucket_lookup(
    buckets: &[Vec<(u32, Token, Option<usize>)>],
    chain_nodes: &[(u32, Token, Option<usize>)],
    key: u32,
    hash_index: &dyn Fn(u32) -> usize,
    key_equal: &dyn Fn(u32, u32) -> bool,
    out: &mut Token,
) -> bool {
    let idx = hash_index(key);
    let mut item = buckets.get(idx).and_then(|b| b.first()).map(|f| (f.0, f.1, f.2));
    while let Some((k, v, next)) = item {
        if key_equal(key, k) {
            *out = v;
            return true;
        }
        item = next.map(|n| chain_nodes[n]);
    }
    false
}

/// 原典 0x006ca340: 走査してフラグが立つ要素があれば true。
/// 次要素取得はシーム (位置を進め、キーと要素を返す)。
pub fn any_entry_flag(
    first: Token,
    mask: u32,
    next_entry: &mut dyn FnMut(&mut Token) -> Option<RegEntry>,
) -> bool {
    let mut pos = first;
    if pos != 0 {
        let saved = mask;
        loop {
            let item = next_entry(&mut pos);
            if let Some(e) = item {
                if (e.flags & saved) != 0 {
                    return true;
                }
            }
            if pos == 0 {
                break;
            }
        }
    }
    false
}

/// 原典 0x006ca3c0: 表全体で述語が真になる要素があるか。
/// 位置列挙と要素判定はシーム。
pub fn map_any(
    first_pos: Token,
    arg: i32,
    next_pos: &mut dyn FnMut(Token) -> (Token, Option<RegEntry>),
    check: &dyn Fn(&RegEntry, i32) -> bool,
) -> bool {
    let mut pos = first_pos;
    while pos != 0 {
        let (next, value) = next_pos(pos);
        if let Some(v) = value {
            if check(&v, arg) {
                return true;
            }
        }
        pos = next;
    }
    false
}

/// 原典 0x006ca440: 自要素のフラグ、次に各子要素の述語を順に試す。
pub fn entry_or_children_flag(
    own: Option<&RegEntry>,
    mask: u32,
    first_child: Token,
    next_child: &mut dyn FnMut(&mut Token) -> Option<RegEntry>,
    child_check: &dyn Fn(&RegEntry, u32) -> bool,
) -> bool {
    if let Some(e) = own {
        if (e.flags & mask) != 0 {
            return true;
        }
    }
    let mut cur = first_child;
    if cur != 0 {
        loop {
            let entry = next_child(&mut cur);
            if let Some(e) = entry {
                if child_check(&e, mask) {
                    return true;
                }
            }
            if cur == 0 {
                break;
            }
        }
    }
    false
}

