//! バッチ1: 木探索、表引き、初期化、入力キー割当などの下書き。
//! 外部呼び出しと大域はシーム (引数) で受け、本体の評価順序と副作用の順序を保つ。

// ---- 木探索 (キー述語シーム) ----

/// 探索木のエントリ: 次リンクと子ノード。
#[derive(Clone, Copy, Debug, Default)]
pub struct TreeEntry<'a> {
    /// 次のエントリ。
    pub next: Option<&'a TreeEntry<'a>>,
    /// 子ノード。
    pub node: Option<&'a TreeNode<'a>>,
}

/// 探索木のノード: 子エントリ列とキー (同一性値、0 はなし)。
#[derive(Clone, Copy, Debug, Default)]
pub struct TreeNode<'a> {
    /// 先行フィールド (未使用)。
    pub leading: i32,
    /// 子エントリの先頭。
    pub children: Option<&'a TreeEntry<'a>>,
    /// キーの同一性 (0 はなし)。
    pub key: usize,
}

/// ノードがなければ None。キーがあり述語が偽ならそのノードを返す。
/// そうでなければ子を先頭から再帰的に探し、最初に見つかったものを返す。
pub fn find_node_by_key<'a>(
    node: Option<&'a TreeNode<'a>>,
    arg: i32,
    key_matches: impl Fn(usize, i32) -> bool,
) -> Option<&'a TreeNode<'a>> {
    let node = node?;
    if node.key != 0 && !key_matches(node.key, arg) {
        return Some(node);
    }
    let mut entry = node.children;
    while let Some(e) = entry {
        let child = e.node;
        entry = e.next;
        if let Some(found) = find_node_by_key(child, arg, &key_matches) {
            return Some(found);
        }
    }
    None
}

// ---- レコード初期化 ----

/// 初期化対象レコード (ワード列とバイト列)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordInit {
    /// ワード 0x00。
    pub word00: u32,
    /// ワード 0x04。
    pub word04: u32,
    /// ワード 0x08。
    pub word08: u32,
    /// ワード 0x0c。
    pub word0c: u32,
    /// ワード 0x10。
    pub word10: u32,
    /// ワード 0x14。
    pub word14: u32,
    /// ワード 0x18。
    pub word18: u32,
    /// バイト 0x1c。
    pub byte1c: u8,
    /// バイト 0x1d。
    pub byte1d: u8,
    /// バイト 0x1e。
    pub byte1e: u8,
    /// バイト 0x1f。
    pub byte1f: u8,
    /// ワード 0x20。
    pub word20: u32,
    /// ワード 0x24。
    pub word24: u32,
}

impl RecordInit {
    /// 規定値で初期化する。代入順序は原典どおり:
    /// word00 = 0xeaa924、word08/0c/04/10/14 を 0、word24 = 4、byte1d = 1、word18 = 0、byte1c = 0。
    pub fn new_initialized() -> Self {
        let zero: u32 = 0;
        let mut record = RecordInit::default();
        record.word00 = 0xeaa924;
        record.word08 = zero;
        record.word0c = zero;
        record.word04 = zero;
        record.word10 = zero;
        record.word14 = zero;
        record.word24 = 4;
        record.byte1d = 1;
        record.word18 = zero;
        record.byte1c = zero as u8;
        record
    }
}

// ---- 表引き ----

/// 40 列の表を持つ構造。セル値が 0xffff (符号なし短整数として) なら -1、
/// そうでなければ value / 4500 + 32 を返す。
pub fn table_lookup(cells: &[i32], row: i32, col: i32) -> i32 {
    let v = cells[(row * 40 + col) as usize];
    if v as u16 == 0xffff {
        return -1;
    }
    v / 4500 + 32
}

// ---- 入力キー割当 ----

/// デバイスごとのキー表 (デバイス × 28 枠)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyTable {
    /// [device][slot] のキーコード。
    pub slots: Vec<Vec<u8>>,
}

impl KeyTable {
    /// 空の表 (デバイス数 × 28)。
    pub fn new(device_count: usize) -> Self {
        KeyTable { slots: vec![vec![0u8; 28]; device_count] }
    }

    /// キー割当。デバイス 0 では禁止キーを、デバイス 3 では許可キー以外を拒否する。
    /// 次に同一キーが既にある枠を探し、その枠へ現在の control 枠の値を移す (最初に見つかった枠で停止)。
    /// 最後に control 枠へキーを格納し true を返す。
    pub fn assign_key(&mut self, control: i32, device: i32, key: u8) -> bool {
        if device == 0
            && (key == 1
                || key == 0x29
                || key == 0xb7
                || key == 2
                || key == 3
                || key == 4
                || key == 5
                || key == 6
                || key == 7
                || key == 8
                || key == 9
                || key == 0x3b
                || key == 0x3c
                || key == 0x3d
                || key == 0x3e
                || key == 0xc7)
        {
            return false;
        }
        if device == 3
            && key != 8
            && key != 9
            && key != 0xa
            && key != 0xb
            && key != 0xc
            && key != 0xd
            && key != 0xe
            && key != 0xf
            && key != 0x10
            && key != 7
            && key != 0x11
        {
            return false;
        }
        let d = device as usize;
        for i in 0..28usize {
            if self.slots[d][i] == key {
                self.slots[d][i] = self.slots[d][control as usize];
                break;
            }
        }
        self.slots[d][control as usize] = key;
        true
    }
}

// ---- タイル木の名前探索 ----

/// 名前付きタイルの子リストノード。
#[derive(Clone, Copy, Debug, Default)]
pub struct TileListNode<'a> {
    /// 次のノード。
    pub next: Option<&'a TileListNode<'a>>,
    /// 前のノード (未使用)。
    pub prev: Option<&'a TileListNode<'a>>,
    /// 対象タイル。
    pub item: Option<&'a NamedTile<'a>>,
}

/// 名前 (なしの場合あり) を持つタイル。
#[derive(Clone, Copy, Debug, Default)]
pub struct NamedTile<'a> {
    /// 先行フィールド (未使用)。
    pub leading: i32,
    /// 子リスト。
    pub children: Option<&'a TileListNode<'a>>,
    /// 名前 (バイト列、なしの場合あり)。
    pub name: Option<&'a [u8]>,
}

impl<'a> NamedTile<'a> {
    /// 子ツリーを深さ優先で名前探索する。各ノードでまずキーなし判定を行い
    /// (キーがなければ即座に None を返す)、子の名前がキーと一致すればその子を返し、
    /// そうでなければ子へ再帰する。
    pub fn find_child_by_name(&self, key: Option<&[u8]>) -> Option<&'a NamedTile<'a>> {
        let mut node = self.children;
        while let Some(n) = node {
            if key.is_none() {
                return None;
            }
            let child = n.item;
            node = n.next;
            let child = child?;
            if let Some(text) = child.name {
                if text == key.unwrap() {
                    return Some(child);
                }
            }
            if let Some(found) = child.find_child_by_name(key) {
                return Some(found);
            }
        }
        None
    }
}

// ---- タスク木へのフラグ伝播 ----

/// タスクノード。
#[derive(Clone, Copy)]
pub struct TaskNode<'a> {
    /// 次のノード。
    pub next: Option<&'a TaskNode<'a>>,
    /// 対象タスクへの参照スロット。
    pub item: &'a std::cell::Cell<Option<&'a Task<'a>>>,
}

/// 子を持つタスク (フラグワード付き)。フラグのビットは (flags >> bit) & 1 で判定する。
pub struct Task<'a> {
    /// 子リスト。
    pub children: Option<&'a TaskNode<'a>>,
    /// フラグワード。
    pub flags: std::cell::Cell<u32>,
}

impl<'a> Task<'a> {
    fn flag(&self, bit: u32) -> bool {
        ((self.flags.get() >> bit) & 1) != 0
    }

    /// ビット 13 か 14 が立っていれば何もしない。そうでなければビット 14 (0x4000) を立て、
    /// 子全てへ順に同じ処理を再帰適用する。
    pub fn mark_tree(&self) {
        if self.flag(13) || self.flag(14) {
            return;
        }
        self.flags.set(self.flags.get() | 0x4000);
        let mut node = self.children;
        while let Some(n) = node {
            let child = n.item.get();
            node = n.next;
            if let Some(child) = child {
                child.mark_tree();
            }
        }
    }
}

// ---- バッファ登録 ----

/// 転送バッファの記述。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransferBuffer {
    /// 開始位置。
    pub start: u16,
    /// 幅。
    pub width: u32,
    /// 容量 (0 のとき幅で補う)。
    pub capacity: u32,
    /// 高さ。
    pub height: u32,
    /// 現在位置。
    pub current: u16,
    /// ピッチ。
    pub pitch: u32,
    /// 終了位置。
    pub end: u16,
}

/// 2 面のバッファ登録先。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BufferOwner {
    /// 第 1 面の幅。
    pub first_width: u32,
    /// 第 1 面の高さ。
    pub first_height: u32,
    /// 第 1 面のピッチ。
    pub first_pitch: u32,
    /// 第 1 面の X。
    pub first_x: u32,
    /// 第 1 面の Y。
    pub first_y: u32,
    /// 第 2 面の幅。
    pub second_width: u32,
    /// 第 2 面の高さ。
    pub second_height: u32,
    /// 第 2 面のピッチ。
    pub second_pitch: u32,
    /// 第 2 面の X。
    pub second_x: u32,
    /// 第 2 面の Y。
    pub second_y: u32,
}

impl BufferOwner {
    /// バッファを登録する。which == 0 が第 1 面、それ以外が第 2 面。
    /// 順序: 座標を 0 にする、容量が 0 なら幅を入れる、バッファを保持し、
    /// 幅・高さ・ピッチを写し、バッファの end と current を start に戻す。
    /// 戻り値は登録された面のバッファ (呼び出し側が保持する)。
    pub fn register_buffer(&mut self, which: i32, buffer: &mut TransferBuffer) -> bool {
        if which == 0 {
            self.first_x = 0;
            self.first_y = 0;
            if buffer.capacity == 0 {
                buffer.capacity = buffer.width;
            }
            self.first_width = buffer.width;
            self.first_height = buffer.height;
            self.first_pitch = buffer.pitch;
            buffer.end = buffer.start;
            buffer.current = buffer.start;
            true
        } else {
            self.second_x = 0;
            self.second_y = 0;
            if buffer.capacity == 0 {
                buffer.capacity = buffer.width;
            }
            self.second_width = buffer.width;
            self.second_height = buffer.height;
            self.second_pitch = buffer.pitch;
            buffer.end = buffer.start;
            buffer.current = buffer.start;
            false
        }
    }
}

// ---- オブジェクト種別フラグの集計 ----

/// 既知の識別子群 (各 4 ワード) と照合し、一致ごとにフラグビットを立てる。
/// 次に種別の下位バイトに 0x0c のビットがあれば、第 2 ワードへ
/// 1 << ((type >> 8) & 0xffff) を立てる。常時 1 を返す。
/// シフト量が 32 以上の場合の原典動作は未定義のため、ラップするシフトで記録する。
pub fn object_type_flags(guid: &[u32; 4], known: &[[u32; 4]; 6], object_type: u32, flags: &mut [u32; 2]) -> i32 {
    if guid == &known[0] {
        flags[0] |= 1;
    }
    if guid == &known[1] {
        flags[0] |= 2;
    }
    if guid == &known[2] {
        flags[0] |= 4;
    }
    if guid == &known[3] {
        flags[0] |= 8;
    }
    if guid == &known[4] {
        flags[0] |= 16;
    }
    if guid == &known[5] {
        flags[0] |= 32;
    }
    if (object_type as u8) & 0xc != 0 {
        flags[1] |= 1u32.wrapping_shl((object_type >> 8) & 0xffff);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_init_values() {
        let r = RecordInit::new_initialized();
        assert_eq!(r.word00, 0xeaa924);
        assert_eq!(r.word24, 4);
        assert_eq!(r.byte1d, 1);
        assert_eq!(r.word08, 0);
        assert_eq!(r.byte1c, 0);
    }

    #[test]
    fn table_lookup_rules() {
        let mut cells = vec![0i32; 40 * 4];
        cells[0] = 9000;
        assert_eq!(table_lookup(&cells, 0, 0), 34);
        cells[1] = 0xffff;
        assert_eq!(table_lookup(&cells, 0, 1), -1);
        cells[2] = -1;
        assert_eq!(table_lookup(&cells, 0, 2), -1);
        cells[40] = 4499;
        assert_eq!(table_lookup(&cells, 1, 0), 32);
    }

    #[test]
    fn key_assignment_rejections_and_swap() {
        let mut table = KeyTable::new(4);
        assert!(!table.assign_key(0, 0, 1));
        assert!(!table.assign_key(0, 0, 0xc7));
        assert!(table.assign_key(0, 0, 0x20));
        assert!(!table.assign_key(0, 3, 0x20));
        assert!(table.assign_key(5, 3, 8));
        // 同一キーの再割当: 既存枠へ control 枠の値が移り、control 枠へキーが入る。
        let mut t2 = KeyTable::new(4);
        assert!(t2.assign_key(2, 1, 0x41));
        assert!(t2.assign_key(7, 1, 0x42));
        assert!(t2.assign_key(7, 1, 0x41));
        assert_eq!(t2.slots[1][2], 0x42);
        assert_eq!(t2.slots[1][7], 0x41);
    }

    #[test]
    fn buffer_registration() {
        let mut owner = BufferOwner::default();
        let mut buffer = TransferBuffer { start: 3, width: 10, height: 5, pitch: 40, ..Default::default() };
        assert!(owner.register_buffer(0, &mut buffer));
        assert_eq!(buffer.capacity, 10);
        assert_eq!(buffer.end, 3);
        assert_eq!(buffer.current, 3);
        assert_eq!(owner.first_width, 10);
        let mut buffer2 = TransferBuffer { start: 1, width: 8, height: 2, pitch: 9, capacity: 99, ..Default::default() };
        assert!(!owner.register_buffer(1, &mut buffer2));
        assert_eq!(buffer2.capacity, 99);
        assert_eq!(owner.second_pitch, 9);
    }

    #[test]
    fn object_type_flag_aggregation() {
        let known = [[1, 0, 0, 0], [2, 0, 0, 0], [3, 0, 0, 0], [4, 0, 0, 0], [5, 0, 0, 0], [6, 0, 0, 0]];
        let mut flags = [0u32; 2];
        assert_eq!(object_type_flags(&[3, 0, 0, 0], &known, 0, &mut flags), 1);
        assert_eq!(flags, [4, 0]);
        let mut flags2 = [0u32; 2];
        object_type_flags(&[9, 9, 9, 9], &known, 0x0404, &mut flags2);
        assert_eq!(flags2, [0, 16]);
    }
}
