//! s03b: 0x00ab5bd0〜0x00aa53e0 帯（6件）。
use crate::reatk_b1_aa0000a::s03a::StringList;
/// 0x00ab5bd0: "RegSettings" を追加→基底記述で total→"Total RegSettings" を追加し total を返す。
pub fn describe_reg_settings(
    strings: &mut StringList,
    base: &mut dyn FnMut(&mut StringList) -> u32,
    make_label: &mut dyn FnMut(&str) -> String,
    make_value: &mut dyn FnMut(&str, u32) -> String,
) -> u32 {
    strings.add(make_label("RegSettings"));
    let total = base(strings);
    strings.add(make_value("Total RegSettings", total));
    total
}

/// 0x00aa1ea0 の文脈。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UpdateCtx {
    pub mode: i32,
    pub token: u32,
}

/// 0x00aa1ea0: 再帰更新。ゲート→mode/token 差替→子訪問→復元の順序を原典どおりに守る。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateNode {
    pub active: u16,
    pub extra: u32,
    pub kind: i32,
    pub mode: i32,
    pub token: u32,
    pub children: Vec<u32>,
}

impl UpdateNode {
    pub fn update(
        &self,
        ctx: &mut UpdateCtx,
        visit: &mut dyn FnMut(u32, &mut UpdateCtx),
        touch: &mut dyn FnMut(u32),
    ) {
        if self.active == 0 && self.extra == 0 {
            return;
        }
        let kind = self.kind;
        if ctx.mode != 3 && ctx.mode != 1 && kind != 1 {
            return;
        }
        let old_token = ctx.token;
        let current = self.token;
        let old_mode = ctx.mode;
        if ctx.mode != 3 {
            ctx.mode = self.mode;
        }
        if ctx.mode != 3 && ctx.mode != 1 {
            if current != 0 {
                touch(current);
            }
            ctx.token = current;
            if current != 0 {
                touch(current);
            }
        }
        let mut i = 0;
        while i < self.children.len() {
            let child = self.children[i];
            if child != 0 {
                visit(child, ctx);
            }
            i += 1;
        }
        ctx.mode = old_mode;
        if old_mode != 3 && old_mode != 1 {
            ctx.token = old_token;
        }
    }
}

/// 0x00aabed0 の shrink 判定（原典の符号なし演算のラップを再現）。
pub fn should_shrink(capacity: u32, count: u32) -> bool {
    if capacity > 0x400 {
        if count <= capacity.wrapping_sub(0x800) {
            return true;
        }
    } else if count <= capacity >> 2 {
        return true;
    }
    false
}

/// 0x00aabed0 の shrink 後サイズ。
pub fn shrink_size(capacity: u32) -> u32 {
    if capacity > 0x800 {
        capacity - 0x400
    } else {
        capacity >> 1
    }
}

/// 0x00aabed0: 要素削除。resize かつ shrink 条件なら新バッファへ index を飛ばして写し替え。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct U16Array {
    pub data: Vec<u16>,
    pub capacity: u32,
}

impl U16Array {
    pub fn erase(&mut self, index: u32, resize: bool, alloc: &mut dyn FnMut(u32) -> Vec<u16>) {
        let count = self.data.len() as u32;
        if resize && should_shrink(self.capacity, count) {
            let new_size = shrink_size(self.capacity);
            let mut new_data = alloc(new_size);
            let mut i = 0;
            while i < index {
                new_data[i as usize] = self.data[i as usize];
                i += 1;
            }
            let mut j = index + 1;
            while j < count {
                new_data[(j - 1) as usize] = self.data[j as usize];
                j += 1;
            }
            new_data.truncate((count - 1) as usize);
            self.data = new_data;
            self.capacity = new_size;
        } else {
            self.data.remove(index as usize);
        }
    }
}

/// 0x00ab51d0: スカラー削除デストラクタ。テーブル書替→value=0→基底→(flags&1) なら解放 (size 0x64)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DtorState {
    pub table: u32,
    pub value: u32,
}

impl DtorState {
    pub fn destroy(
        &mut self,
        table_id: u32,
        self_id: u32,
        flags: u32,
        base: &mut dyn FnMut(),
        free: &mut dyn FnMut(u32, u32),
    ) -> u32 {
        self.table = table_id;
        self.value = 0;
        base();
        if flags & 1 != 0 {
            free(self_id, 0x64);
        }
        self_id
    }
}

/// ポインタ配列（0x00aa0a00 の相手）。Add 相当: index=size、index>=max なら grow(index+grow_by)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PtrArray {
    pub max: u16,
    pub grow_by: u16,
    pub items: Vec<u32>,
    pub grow_calls: Vec<u32>,
}

impl PtrArray {
    pub fn new(max: u16, grow_by: u16) -> PtrArray {
        PtrArray { max, grow_by, items: Vec::new(), grow_calls: Vec::new() }
    }

    pub fn add(&mut self, value: u32) {
        let index = self.items.len() as u32;
        if index >= self.max as u32 {
            let target = index + self.grow_by as u32;
            self.grow_calls.push(target);
            self.max = target as u16;
        }
        self.items.push(value);
    }
}

/// 0x00aa0a00: 基底記述→大域ラベル追加→メンバ取得 "Axis" 追加。
pub struct AxisDescriber;

impl AxisDescriber {
    pub fn describe(
        &self,
        array: &mut PtrArray,
        base: &mut dyn FnMut(&mut PtrArray),
        global_label: &mut dyn FnMut() -> u32,
        member_get: &mut dyn FnMut(&str) -> u32,
    ) {
        base(array);
        let result = global_label();
        array.add(result);
        let result = member_get("Axis");
        array.add(result);
    }
}

/// 0x00aa4730: ノード取得（TLS にあればそれ、なければ確保）→ハッシュ→照合。
pub fn map_lookup(
    key: i64,
    tls_get: &mut dyn FnMut() -> Option<u32>,
    alloc_node: &mut dyn FnMut() -> u32,
    hash: &mut dyn FnMut(i64) -> u32,
    check: &mut dyn FnMut(u32, u32, i64) -> bool,
) -> bool {
    let node = match tls_get() {
        Some(n) => n,
        None => alloc_node(),
    };
    check(node, hash(key), key)
}

/// 0x00aa53e0: 部品があれば ID を採番して送信 seam へ、なければフォールバック。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubDispatch {
    pub has_sub: bool,
    pub sub_value: i32,
    pub packed: i64,
}

impl SubDispatch {
    pub fn dispatch(
        &self,
        next_id: &mut dyn FnMut() -> i64,
        kind_of: &mut dyn FnMut() -> u8,
        send: &mut dyn FnMut(u8, i32, u8, u16),
        fallback: &mut dyn FnMut(),
    ) {
        if self.has_sub {
            let id = next_id() as u16;
            let b = (self.packed >> 16) as i8 as u8;
            let v = self.sub_value;
            send(kind_of(), v, b, id);
            return;
        }
        fallback();
    }
}
