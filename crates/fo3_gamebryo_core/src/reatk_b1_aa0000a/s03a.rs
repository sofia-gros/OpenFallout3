//! s03a: 0x00aa5440〜0x00aaf8a0 帯（10件）。
/// 文字列リスト（ViewerStrings 相当）。Add: index=size、index>=capacity なら grow(index+grow_by)。
#[derive(Clone, Debug, PartialEq)]
pub struct StringList {
    pub capacity: u32,
    pub grow_by: u32,
    pub items: Vec<String>,
    pub grow_calls: Vec<u32>,
}

impl StringList {
    pub fn new(capacity: u32, grow_by: u32) -> StringList {
        StringList { capacity, grow_by, items: Vec::new(), grow_calls: Vec::new() }
    }

    pub fn add(&mut self, value: String) {
        let index = self.items.len() as u32;
        if index >= self.capacity {
            let target = index + self.grow_by;
            self.grow_calls.push(target);
            self.capacity = target;
        }
        self.items.push(value);
    }
}

/// 0x00aa5440: 名前があればパスを作り、ハッシュして検索結果を保持する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileLookup {
    pub name: Option<String>,
    pub handle: u32,
}

impl FileLookup {
    pub fn resolve(
        &mut self,
        archive: i32,
        build_path: &mut dyn FnMut(&str) -> String,
        hash: &mut dyn FnMut(&str) -> (u32, u32),
        find: &mut dyn FnMut(i32, u32, u32, &str) -> u32,
    ) {
        if let Some(name) = self.name.clone() {
            let path;
            if archive == 0 {
                path = build_path(&name);
            } else {
                path = name;
            }
            let (dir_hash, file_hash) = hash(&path);
            self.handle = find(archive, dir_hash, file_hash, &path);
        }
    }
}

/// 0x00aa7f70: エントリ列の圧縮。type 4/5 の直後に type 6 が続くペアを読み飛ばし、
/// type 7/8 は次エントリごと写す。範囲外参照は原典では未定義動作のため、無いものとして扱う（記録のみ）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntryCompactor {
    pub entries: Vec<[i32; 3]>,
    pub count: i32,
}

impl EntryCompactor {
    fn type_at(&self, index: i32) -> Option<i32> {
        if index < 0 {
            return None;
        }
        self.entries.get(index as usize).map(|e| e[0])
    }

    pub fn compact(&mut self) {
        let mut original: i32 = 0;
        let removed = self.count;
        let mut i: i32 = 0;
        while i < self.count {
            while i < self.count
                && self.count > 0
                && matches!(self.type_at(i + original), Some(4) | Some(5))
                && self.type_at(i + original + 1) == Some(6)
            {
                original += 2;
                self.count -= 2;
            }
            if i + original < removed {
                let source = self.entries[(i + original) as usize];
                self.entries[i as usize] = source;
                if source[0] == 7 || source[0] == 8 {
                    let next = self.entries[(i + original + 1) as usize];
                    self.entries[(i + 1) as usize] = next;
                    i += 1;
                }
            }
            i += 1;
        }
    }
}

/// 0x00ab0630 の色エントリ。既定値は value=0, flag=0, color=(0,0,0)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorEntry {
    pub color: [f32; 3],
    pub value: u16,
    pub flag: u8,
}

impl ColorEntry {
    pub fn default_entry() -> ColorEntry {
        ColorEntry { color: [0.0; 3], value: 0, flag: 0 }
    }

    fn differs_from_default(&self) -> bool {
        let d = ColorEntry::default_entry();
        !(self.color[0] == d.color[0]
            && self.color[1] == d.color[1]
            && self.color[2] == d.color[2]
            && self.flag == d.flag
            && self.value == d.value)
    }
}

impl Default for ColorEntry {
    fn default() -> Self {
        ColorEntry::default_entry()
    }
}

/// 0x00ab0630: 配列リサイズ。n==capacity は無動作。縮小時は既定と違う要素を戻して count--。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntryArray {
    pub entries: Vec<ColorEntry>,
    pub size: u32,
    pub count: u32,
    pub capacity: u32,
}

impl EntryArray {
    pub fn resize(
        &mut self,
        n: u32,
        alloc: &mut dyn FnMut(u32) -> Vec<ColorEntry>,
        free: &mut dyn FnMut(usize),
    ) {
        if n == self.capacity {
            return;
        }
        if n < self.size {
            let mut i = n;
            while i < self.size {
                if self.entries[i as usize].differs_from_default() {
                    self.entries[i as usize] = ColorEntry::default_entry();
                    self.count -= 1;
                }
                i += 1;
            }
            self.size = n;
        }
        let old_len = self.entries.len();
        self.capacity = n;
        if n > 0 {
            let mut new_entries = alloc(self.capacity);
            let mut i = 0;
            while i < self.size {
                new_entries[i as usize] = self.entries[i as usize];
                i += 1;
            }
            self.entries = new_entries;
        } else {
            self.entries = Vec::new();
        }
        free(old_len);
    }
}

/// 0x00ab43a0: 値を線形探索し、見つかれば erase(index, 1)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValueOwner {
    pub values: Vec<u32>,
}

impl ValueOwner {
    pub fn remove_value(&mut self, value: u32, erase: &mut dyn FnMut(usize, u32)) {
        let mut found: Option<usize> = None;
        let mut i = 0;
        while i < self.values.len() {
            if self.values[i] == value {
                found = Some(i);
                break;
            }
            i += 1;
        }
        if let Some(index) = found {
            erase(index, 1);
            self.values.remove(index);
        }
    }
}

/// 0x00ab5fe0: (a - entry) が閾値を超えた index だけ点を追加する。差は倍精度で計算して単精度へ戻す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrailOwner {
    pub threshold: f32,
}

impl TrailOwner {
    pub fn add_points(
        &self,
        a: f32,
        count: u16,
        get_entry: &mut dyn FnMut(u16) -> f32,
        add: &mut dyn FnMut(u16, f32),
    ) {
        let mut i: u16 = 0;
        while i < count {
            let d = (a as f64 - get_entry(i) as f64) as f32;
            if d > self.threshold {
                add(i, a);
            }
            i += 1;
        }
    }
}

/// 0x00aa0130 の所有側: 36バイトブロックを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlockOwner {
    pub block: [u32; 9],
}

/// 0x00aa0130 の生成物。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlockObj {
    pub block: [u32; 9],
}

impl BlockOwner {
    pub fn create(
        &self,
        argument: i32,
        make: &mut dyn FnMut() -> BlockObj,
        attach: &mut dyn FnMut(&mut BlockObj, i32),
    ) -> BlockObj {
        let mut obj = make();
        attach(&mut obj, argument);
        obj.block = self.block;
        obj
    }
}

/// 0x00ab6050 の生成物。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlainObj {
    pub mark: i32,
}

/// 0x00ab6050: 生成→基底複製 seam へ引数を渡す。
pub fn create_via_base(
    argument: i32,
    make: &mut dyn FnMut() -> PlainObj,
    base_clone: &mut dyn FnMut(&mut PlainObj, i32),
) -> PlainObj {
    let mut obj = make();
    base_clone(&mut obj, argument);
    obj
}

/// 0x00ab6110: 基底記述→大域ラベル→"fUpdateDeltaTime" 値ラベルの順に追加。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ValueDescriber {
    pub value: f32,
}

impl ValueDescriber {
    pub fn describe(
        &self,
        strings: &mut StringList,
        base: &mut dyn FnMut(&mut StringList),
        label: &mut dyn FnMut() -> String,
        value_label: &mut dyn FnMut(&str, f32) -> String,
    ) {
        base(strings);
        strings.add(label());
        strings.add(value_label("fUpdateDeltaTime", self.value));
    }
}

/// 0x00aaf8a0: 複製。初期化 seam の後、field34/field38 を自値で上書きする。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FieldObj {
    pub field34: u32,
    pub field38: u32,
}

impl FieldObj {
    pub fn clone_obj(
        &self,
        argument: i32,
        make: &mut dyn FnMut() -> FieldObj,
        init: &mut dyn FnMut(&mut FieldObj, i32),
    ) -> FieldObj {
        let mut obj = make();
        init(&mut obj, argument);
        obj.field34 = self.field34;
        obj.field38 = self.field38;
        obj
    }
}
