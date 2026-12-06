//! m09: 0x0047e400, 0x00474f10, 0x0047e310, 0x0047e910, 0x004609a0 の下書き。

// ---------- 共通 ----------

fn sentinel_items<'a, T>(nodes: &'a [Option<T>]) -> impl Iterator<Item = &'a T> {
    let len = nodes.len();
    nodes.iter().enumerate().filter_map(move |(i, n)| {
        if i + 1 == len && n.is_none() {
            None
        } else {
            n.as_ref()
        }
    })
}

// ---------- 0x0047e400 ----------

/// 種別検索エントリ。
pub struct TypeEntry {
    /// コンテナ側の個数。
    pub count: i32,
    /// インベントリ側の差分。
    pub delta: i32,
    /// フォームのインデックス。
    pub form: usize,
}

/// 0x0047e400 の所有者。
pub struct TypeOwner {
    /// コンテナのノード列（末尾の None はセンチネル）。
    pub container: Option<Vec<Option<TypeEntry>>>,
    /// エントリのノード列（末尾の None はセンチネル）。
    pub entries: Vec<Option<TypeEntry>>,
    /// フォームの種別表。
    pub forms: Vec<u8>,
    /// コンテナにフォームが含まれるか。
    pub contains: Box<dyn Fn(usize) -> bool>,
}

/// 0x0047e400: 種別が一致するフォームをコンテナ→エントリの順に探し、
/// 実効個数を count へ書く。コンテナが無い場合は原典が NULL 解参照する
/// （未定義動作のため第1ループをスキップし記録のみ）。
pub fn find_by_type(owner: &TypeOwner, type_id: u8, count: &mut i32) -> Option<usize> {
    let mut result: Option<usize> = None;
    if let Some(nodes) = &owner.container {
        for node in nodes.iter() {
            if result.is_some() {
                break;
            }
            let entry = match node {
                Some(e) => e,
                None => break,
            };
            if owner.forms[entry.form] == type_id {
                let found = sentinel_items(&owner.entries).find(|e| e.form == entry.form);
                match found {
                    Some(ie) => {
                        if ie.delta + entry.count != 0 {
                            *count = ie.delta + entry.count;
                        }
                    }
                    None => *count = entry.count,
                }
                result = Some(entry.form);
            }
        }
    }
    for node in owner.entries.iter() {
        if result.is_some() {
            break;
        }
        let ie = match node {
            Some(e) => e,
            None => break,
        };
        if owner.forms[ie.form] == type_id {
            if !(owner.contains)(ie.form) && ie.delta > 0 {
                *count = ie.delta;
            }
            result = Some(ie.form);
        }
    }
    result
}

// ---------- 0x00474f10 ----------

/// 参照エントリ。
pub struct RefEntry {
    /// キートークン。
    pub key: usize,
    /// 参照トークンの列（長さが参照数）。
    pub refs: Vec<usize>,
    /// 生存フラグ。
    pub alive: bool,
}

/// 0x00474f10 の seam 群。
pub struct DropSeams {
    /// 参照を1つ落とす。
    pub remove_ref: Box<dyn FnMut(&mut RefEntry)>,
    /// エントリの削除（インデックスで通知）。
    pub delete_entry: Box<dyn FnMut(usize)>,
}

/// 0x00474f10 のエントリリスト。
pub struct RefEntryList {
    /// エントリ群。
    pub entries: Vec<RefEntry>,
}

impl RefEntryList {
    /// （キー, 参照数）の列から構築する。
    pub fn new(items: Vec<(usize, usize)>) -> Self {
        RefEntryList {
            entries: items
                .into_iter()
                .map(|(key, n)| RefEntry { key, refs: vec![1; n], alive: true })
                .collect(),
        }
    }
    /// 生存エントリのキー列。
    pub fn remaining_keys(&self) -> Vec<usize> {
        self.entries.iter().filter(|e| e.alive).map(|e| e.key).collect()
    }
    /// 0x00474f10: キー一致エントリから count 個まで参照を落とし、
    /// 空になればリストから除去して削除する。
    pub fn drop_refs(&mut self, key: Option<usize>, count: u32, seams: &mut DropSeams) {
        let key = match key {
            Some(k) => k,
            None => return,
        };
        let found = self.entries.iter().position(|e| e.alive && e.key == key);
        let idx = match found {
            Some(i) => i,
            None => return,
        };
        for _ in 0..count {
            if self.entries[idx].refs.is_empty() {
                break;
            }
            (seams.remove_ref)(&mut self.entries[idx]);
        }
        if self.entries[idx].refs.is_empty() {
            self.entries[idx].alive = false;
            (seams.delete_entry)(idx);
        }
    }
}

// ---------- 0x0047e310 ----------

/// キー検索エントリ。
pub struct KeyEntry {
    /// コンテナ側の個数。
    pub count: i32,
    /// インベントリ側の差分。
    pub delta: i32,
    /// フォームのインデックス。
    pub form: usize,
}

/// 0x0047e310 の所有者。
pub struct KeyOwner {
    /// コンテナのノード列（末尾の None はセンチネル）。
    pub container: Option<Vec<Option<KeyEntry>>>,
    /// エントリのノード列（末尾の None はセンチネル）。
    pub entries: Vec<Option<KeyEntry>>,
    /// フォームからキーを引く seam。
    pub key_of: Box<dyn Fn(usize) -> i32>,
    /// コンテナにフォームが含まれるか。
    pub contains: Box<dyn Fn(usize) -> bool>,
}

/// 0x0047e310: 0x0047e400 と同形だが、一致判定は key_of(form) == key。
/// コンテナが無い場合は原典が NULL 解参照する（未定義動作のため
/// 第1ループをスキップし記録のみ）。
pub fn find_by_key(owner: &KeyOwner, key: i32, out: &mut i32) -> Option<usize> {
    let mut result: Option<usize> = None;
    if let Some(nodes) = &owner.container {
        for node in nodes.iter() {
            if result.is_some() {
                break;
            }
            let entry = match node {
                Some(e) => e,
                None => break,
            };
            if (owner.key_of)(entry.form) == key {
                let found = sentinel_items(&owner.entries).find(|e| e.form == entry.form);
                match found {
                    Some(ie) => {
                        if ie.delta + entry.count != 0 {
                            *out = ie.delta + entry.count;
                        }
                    }
                    None => *out = entry.count,
                }
                result = Some(entry.form);
            }
        }
    }
    for node in owner.entries.iter() {
        if result.is_some() {
            break;
        }
        let ie = match node {
            Some(e) => e,
            None => break,
        };
        if (owner.key_of)(ie.form) == key {
            if !(owner.contains)(ie.form) && ie.delta > 0 {
                *out = ie.delta;
            }
            result = Some(ie.form);
        }
    }
    result
}

// ---------- 0x0047e910 ----------

/// レベルド検索のコンテナエントリ。
pub struct LevEntry {
    /// フォームトークン。
    pub form: usize,
}

/// レベルド検索のインベントリエントリ。
pub struct LevInvEntry {
    /// フォームトークン。
    pub form: usize,
    /// 追加リストトークンのノード列。
    pub extras: Vec<Option<usize>>,
}

/// 0x0047e910 の所有者。
pub struct LevOwner {
    /// コンテナのノード列（末尾の None はセンチネル）。
    pub container: Option<Vec<Option<LevEntry>>>,
    /// エントリのノード列（末尾の None はセンチネル）。
    pub entries: Vec<Option<LevInvEntry>>,
    /// レベルドフォームかどうか。
    pub is_leveled: Box<dyn Fn(usize) -> bool>,
    /// 追加リストのインデックス取得 seam。
    pub extra_index: Box<dyn Fn(usize) -> i32>,
}

/// 0x0047e910: コンテナ内で対象より前に現れるレベルドフォームの数を数え、
/// その数を返す追加リストを持つエントリのフォームを返す（外側ループは
/// 原典どおり継続し、後の一致で上書きされ得る）。
pub fn find_leveled(owner: &LevOwner, lev: Option<usize>) -> Option<usize> {
    let lev = lev?;
    let mut result: Option<usize> = None;
    let mut index: i32 = 0;
    if let Some(nodes) = &owner.container {
        for entry in sentinel_items(nodes) {
            if (owner.is_leveled)(entry.form) {
                if entry.form == lev {
                    break;
                }
                index += 1;
            }
        }
    }
    for entry in sentinel_items(&owner.entries) {
        for extra in &entry.extras {
            let x = match extra {
                Some(x) => *x,
                None => break,
            };
            if (owner.extra_index)(x) == index {
                result = Some(entry.form);
                break;
            }
        }
    }
    result
}

// ---------- 0x004609a0 ----------

/// ホルダ内のオブジェクト。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct HolderObj {
    /// 種別。
    pub type_id: i32,
    /// アイテムトークン。
    pub item: Option<usize>,
    /// オブジェクトトークン。
    pub token: usize,
}

fn slot_index(type_id: i32) -> usize {
    match type_id {
        0x14 => 1,
        0x15 => 4,
        other => other as usize,
    }
}

/// 0x004609a0 の seam 群。
pub struct HolderSeams {
    /// オブジェクトの解放（スロットを空にする）。
    pub release: Box<dyn FnMut(&mut Option<HolderObj>)>,
}

/// 0x004609a0 のホルダ。
pub struct Holder {
    /// 処理中フラグ。
    pub flag: bool,
    /// スロット列（14件）。
    pub slots: Vec<Option<usize>>,
    /// 現在のオブジェクト。
    pub cur: Option<HolderObj>,
    /// 次のオブジェクト。
    pub next: Option<HolderObj>,
    /// 追加オブジェクト（2件）。
    pub extra: [Option<HolderObj>; 2],
}

impl Holder {
    fn clear_slot(&mut self, obj: &HolderObj) {
        let s = slot_index(obj.type_id);
        if let Some(item) = obj.item {
            if self.slots.get(s) == Some(&Some(item)) {
                self.slots[s] = None;
            }
        }
    }
    /// 0x004609a0: flag を立て、cur と next をクリアして解放し（next が
    /// なければ cur へ next を代入する原典の分岐を含む）、extra を解放する。
    pub fn clear(&mut self, seams: &mut HolderSeams) {
        self.flag = true;
        if let Some(cur) = self.cur {
            self.clear_slot(&cur);
            (seams.release)(&mut self.cur);
        }
        if let Some(next) = self.next {
            self.clear_slot(&next);
            (seams.release)(&mut self.next);
        } else {
            self.cur = self.next;
            self.next = None;
        }
        for i in 0..2 {
            if self.extra[i].is_some() {
                (seams.release)(&mut self.extra[i]);
                self.extra[i] = None;
            }
        }
    }
}
