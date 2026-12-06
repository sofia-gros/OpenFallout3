//! 第一群その1: 付着・生成・配列追加などの小規模本体群。
//! 未同定の呼び先・大域値は seam（引数・クロージャ）として受け取る。
//! ポインタは識別子値（u32）で表す。

/// 付着先の状態（0x00aa0b30 の相手側）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttachTarget {
    pub received_handle: Option<u32>,
    pub position: [i32; 3],
}

/// 付着元の状態（0x00aa0b30）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttachOwner {
    pub handle: u32,
    pub position: [i32; 3],
}

impl AttachOwner {
    /// 0x00aa0b30: 基底処理を呼び、相手へ自分のハンドルを設定し、位置をコピーする。
    pub fn apply(&self, other: &mut AttachTarget, argument: i32, base: &mut dyn FnMut(i32)) {
        base(argument);
        other.received_handle = Some(self.handle);
        other.position = self.position;
    }
}

/// テーブルポインタを持つ状態（0x00ab5d80 / 0x00aa9650 共通形）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TableState {
    pub table: u32,
}

impl TableState {
    /// 0x00ab5d80: テーブルを大域テーブル識別子へ差し替えてから基底処理を呼ぶ。
    pub fn cleanup(&mut self, table_id: u32, base: &mut dyn FnMut()) {
        self.table = table_id;
        base();
    }
    /// 0x00aa9650: テーブルを差し替えてから基底処理を呼ぶ。
    pub fn dispatch_assign(&mut self, table_id: u32, base: &mut dyn FnMut()) {
        self.table = table_id;
        base();
    }
}

/// キュー済みスロット配列（0x00aa56b0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueuedSlots {
    pub slots: Vec<u32>,
}

impl QueuedSlots {
    /// 0x00aa56b0: 空き位置取得 seam の戻り位置へ要素を置き、その位置を返す。
    pub fn insert(&mut self, item: u32, next_index: &mut dyn FnMut() -> usize) -> usize {
        let index = next_index();
        if self.slots.len() <= index {
            self.slots.resize(index + 1, 0);
        }
        self.slots[index] = item;
        index
    }
}

/// 名前付きオブジェクトの構築結果（0x00aa5fa0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NamedObj {
    pub name_value: u32,
}

/// 0x00aa5fa0: 構築時に大域名値で名前設定 seam を呼ぶ。
pub fn construct_named_a(global_name: u32, set_name: &mut dyn FnMut(u32)) -> NamedObj {
    let mut obj = NamedObj::default();
    set_name(global_name);
    obj.name_value = global_name;
    obj
}

/// 0x00aa60f0: オブジェクトがあれば追加情報を取得し、その型タグが期待識別子と
/// 一致する場合だけ追加情報の識別子を返す。どちらかが無ければ無し。
pub fn guarded_extra(
    has_object: bool,
    expected_tag: u32,
    get_extra: &mut dyn FnMut() -> Option<(u32, u32)>,
) -> Option<u32> {
    let mut result = None;
    if has_object {
        let extra = get_extra();
        let ok = match extra {
            None => false,
            Some((_, tag)) => tag == expected_tag,
        };
        if ok {
            result = extra.map(|(id, _)| id);
        }
    }
    result
}

/// メンバ初期化オブジェクト（0x00aa67b0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MemberInit {
    pub member: u32,
}

impl MemberInit {
    /// 0x00aa67b0: メンバを 0 にしてから初期化 seam へ引数を渡す。
    pub fn new(argument: u32, init: &mut dyn FnMut(u32)) -> Self {
        let mut obj = MemberInit { member: 0 };
        init(argument);
        obj.member = 0;
        obj
    }
}

/// 成長可能な項目リスト（0x00aa8700 / 0x00aa8780 / 0x00aa8740 共通形）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GrowList {
    pub capacity: i32,
    pub kinds: Vec<i32>,
    pub dirty: bool,
}

impl GrowList {
    fn grow_if_needed(&mut self, grow: &mut dyn FnMut(i32, bool)) {
        let cap = self.capacity;
        if self.kinds.len() as i32 + 1 >= cap {
            let c = self.capacity;
            grow(c + 10, true);
            self.capacity = c + 10;
        }
    }
    /// 0x00aa8700: 必要なら成長し、種別4の項目を追加する。
    pub fn append_kind4(&mut self, grow: &mut dyn FnMut(i32, bool)) {
        self.grow_if_needed(grow);
        self.kinds.push(4);
    }
    /// 0x00aa8780: 必要なら成長し、dirty を 0 にしてから種別6の項目を追加する。
    pub fn append_kind6(&mut self, grow: &mut dyn FnMut(i32, bool)) {
        self.grow_if_needed(grow);
        self.dirty = false;
        self.kinds.push(6);
    }
    /// 0x00aa8740: 必要なら成長し、先頭バイト相当を 0 にしてから種別5を追加する。
    pub fn append_kind5(&mut self, grow: &mut dyn FnMut(i32, bool)) {
        self.grow_if_needed(grow);
        self.dirty = false;
        self.kinds.push(5);
    }
}

/// 0x00aad720: 生成 seam の結果をそのまま返す。
pub fn create_object_a(create: &mut dyn FnMut() -> u32) -> u32 {
    create()
}

/// 数値修飾オブジェクト（0x00ab9250）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Modifier {
    pub value: f32,
}

impl Modifier {
    /// 0x00ab9250: 新規生成し、コピー seam を通してから自分の値を写す。
    pub fn clone_modifier(
        &self,
        create: &mut dyn FnMut() -> u32,
        copy_into: &mut dyn FnMut(u32),
    ) -> Modifier {
        let id = create();
        copy_into(id);
        Modifier { value: self.value }
    }
}
