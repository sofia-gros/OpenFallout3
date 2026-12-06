//! s04: 0x00ab7d50〜0x00ab0f60 帯（16件）。
use crate::reatk_b1_aa0000a::s03a::StringList;

/// 0x00ab7d50: 基底記述→大域ラベル→"m_uiSize" 値ラベルの順に追加。
pub fn describe_size(
    strings: &mut StringList,
    size: u32,
    base: &mut dyn FnMut(&mut StringList),
    label: &mut dyn FnMut() -> String,
    value_label: &mut dyn FnMut(&str, u32) -> String,
) {
    base(strings);
    strings.add(label());
    strings.add(value_label("m_uiSize", size));
}

/// 0x00aa4cc0: ワーカープール構築。基底 (reserved+n, slot_count, 12) →スロット零初期化→
/// ワーカーを id+2 で順に生成し起動する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkerPool {
    pub slots: Vec<u32>,
    pub count34: u32,
    pub threads: Vec<u32>,
}

impl WorkerPool {
    pub fn new(
        reserved: u32,
        workers: u32,
        slot_count: u32,
        base: &mut dyn FnMut(u32, u32, u32),
        make_worker: &mut dyn FnMut(u32) -> u32,
        start: &mut dyn FnMut(u32),
    ) -> WorkerPool {
        base(reserved + workers, slot_count, 12);
        let slots = vec![0u32; slot_count as usize];
        let mut threads = Vec::new();
        let mut i = 0;
        while i < workers {
            let worker = make_worker(i + 2);
            threads.push(worker);
            start(worker);
            i += 1;
        }
        WorkerPool { slots, count34: 0, threads }
    }
}

/// 0x00aabf90: 破棄。field28==0 の時だけ、オブジェクトがあれば V0(1) を呼ぶ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cleanup {
    pub field28: i32,
    pub obj: u32,
}

impl Cleanup {
    pub fn destroy(&self, call: &mut dyn FnMut(u32, i32) -> i32) {
        if self.field28 == 0 {
            if self.obj != 0 {
                let _ = call(self.obj, 1);
            }
        }
    }
}

/// 0x00aa70b0: 基底呼びの後、flags&1 なら大域ブロックを写す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlockState {
    pub block: [i32; 9],
    pub flags: u8,
}

impl BlockState {
    pub fn apply(&mut self, arg: i32, base: &mut dyn FnMut(i32), global_block: [i32; 9]) {
        base(arg);
        if self.flags & 1 != 0 {
            self.block = global_block;
        }
    }
}

/// 0x00aaa1d0: パレット付け替え。基底リンク→新パレット取得→異なれば旧を減算（0 で削除）→差替→新を加算。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaletteLink {
    pub palette: u32,
}

impl PaletteLink {
    pub fn link(
        &mut self,
        base: &mut dyn FnMut(),
        get_palette: &mut dyn FnMut() -> u32,
        decrement: &mut dyn FnMut(u32) -> i32,
        delete: &mut dyn FnMut(u32),
        increment: &mut dyn FnMut(u32),
    ) {
        base();
        let new_palette = get_palette();
        let old = self.palette;
        if old != new_palette {
            if old != 0 && decrement(old) == 0 {
                delete(old);
            }
            self.palette = new_palette;
            if new_palette != 0 {
                increment(new_palette);
            }
        }
    }
}

/// 0x00aa7d20: 展開。m90=src[0]、以後 100バイト間隔位置（u32 スロット換算 25*i-1）へ写し、最後に解放 seam。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Unpacker {
    pub m24: i32,
    pub m10: i32,
    pub m90: u32,
    pub buffer: Vec<u32>,
}

impl Unpacker {
    pub fn unpack(&mut self, src: &[u32], dealloc: &mut dyn FnMut()) {
        self.m90 = src[0];
        let mut i: i32 = 1;
        if self.m24 + 1 > 1 {
            loop {
                if i >= self.m10 {
                    break;
                }
                self.buffer[(25 * i - 1) as usize] = src[i as usize];
                i += 1;
                if i >= self.m24 + 1 {
                    break;
                }
            }
        }
        dealloc();
    }
}

/// 0x00ab5000: フラグ複製。生成直後は extra=0, flags=0。基底複製の後に flags を自値で上書き。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlagClone {
    pub extra: i32,
    pub flags: u16,
}

impl FlagClone {
    pub fn clone(
        &self,
        process: u32,
        make: &mut dyn FnMut() -> FlagClone,
        base_clone: &mut dyn FnMut(&mut FlagClone, u32),
    ) -> FlagClone {
        let mut obj = make();
        base_clone(&mut obj, process);
        obj.flags = self.flags;
        obj
    }
}

/// 0x00ab9350: 基底記述→大域ラベル→"Damping" 値ラベルの順に追加。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DampingDescriber {
    pub damping: f32,
}

impl DampingDescriber {
    pub fn describe(
        &self,
        strings: &mut StringList,
        base: &mut dyn FnMut(&mut StringList),
        label: &mut dyn FnMut() -> String,
        value_label: &mut dyn FnMut(&str, f32) -> String,
    ) {
        base(strings);
        strings.add(label());
        strings.add(value_label("Damping", self.damping));
    }
}

/// 0x00aa39f0 の共有出力先。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shared {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// 0x00aa39f0: 先行チェック成功時のみロックしてノードフラグを確認する。
/// 成否によらず最後に共有3件を 0 にする。
pub fn locked_check(
    shared: &mut Shared,
    a: i32,
    b: i32,
    c: i32,
    base_addr: u32,
    base_check: &mut dyn FnMut(i32, i32, i32) -> bool,
    lock_it: &mut dyn FnMut(u32),
    node_flags: &mut dyn FnMut(u32) -> i32,
) -> bool {
    let mut ok = base_check(a, b, c);
    if ok {
        let node = base_addr & !1u32;
        lock_it(node + 8);
        if node_flags(node) & 1 != 0 {
            ok = false;
        }
    }
    shared.x = 0;
    shared.y = 0;
    shared.z = 0;
    ok
}

/// 0x00ab6580 の部品。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EqPart {
    pub v: [u32; 4],
}

/// 0x00ab6580: 等価判定。基底→浮動小数6件→部品3件の短絡順序を原典どおりに守る。
/// 部品比較は相手側部品が receiver、自側部品が引数という原典の向きを seam 引数順で表す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EqObj {
    pub floats: [f32; 6],
    pub parts: [EqPart; 3],
}

impl EqObj {
    pub fn equals(
        &self,
        other: &EqObj,
        base: &mut dyn FnMut(&EqObj, &EqObj) -> bool,
        part_eq: &mut dyn FnMut(&EqPart, &EqPart) -> bool,
    ) -> bool {
        if !base(self, other) {
            return false;
        }
        if other.floats[0] == self.floats[0]
            && other.floats[1] == self.floats[1]
            && other.floats[2] == self.floats[2]
            && other.floats[3] == self.floats[3]
            && other.floats[4] == self.floats[4]
            && other.floats[5] == self.floats[5]
            && part_eq(&other.parts[0], &self.parts[0])
            && part_eq(&other.parts[1], &self.parts[1])
            && part_eq(&other.parts[2], &self.parts[2])
        {
            return true;
        }
        false
    }
}

/// 0x00ab0d80: 大域文字列スロットを "BBX" で初期化する。
pub fn init_global_bbx(slot: &mut Option<u32>, make: &mut dyn FnMut(&str) -> u32) {
    *slot = Some(make("BBX"));
}

/// 0x00aba530: 大域文字列スロットを "ATP" で初期化する。
pub fn init_global_atp(slot: &mut Option<u32>, make: &mut dyn FnMut(&str) -> u32) {
    *slot = Some(make("ATP"));
}

/// 0x00ab8b10 の生成物。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItemObj {
    pub mark: i32,
}

/// 0x00ab8b10: 生成→初期化 seam へ引数を渡す。
pub fn create_item(
    argument: i32,
    make: &mut dyn FnMut() -> ItemObj,
    init: &mut dyn FnMut(&mut ItemObj, i32),
) -> ItemObj {
    let mut obj = make();
    init(&mut obj, argument);
    obj
}

/// 0x00ab9a00 のデカール新規オブジェクト。生成直後は count/list 類が全て 0、群は全て 0。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecalNew {
    pub count: u16,
    pub groups: [u32; 8],
    pub list_head: u32,
    pub list_tail: u32,
    pub list_count: u32,
}

impl Default for DecalNew {
    fn default() -> Self {
        DecalNew { count: 0, groups: [0; 8], list_head: 0, list_tail: 0, list_count: 0 }
    }
}

/// 0x00ab9a00: 新規生成→複製 seam へ process を渡す。
pub fn create_decal_clone(
    process: u32,
    make: &mut dyn FnMut() -> DecalNew,
    copy: &mut dyn FnMut(&mut DecalNew, u32),
) -> DecalNew {
    let mut obj = make();
    copy(&mut obj, process);
    obj
}

/// 0x00aa1f90: イベント配送。primary が処理すれば終了。件数 0 なら一覧を回らない。
/// 一覧は処理されるまで順に試す。
pub fn dispatch_event(
    event: i32,
    primary: u32,
    handlers: &[u32],
    count: i32,
    handle: &mut dyn FnMut(u32, i32) -> bool,
) {
    if handle(primary, event) {
        return;
    }
    if count == 0 {
        return;
    }
    let mut index = 0usize;
    let mut handled = false;
    while !handled {
        if index >= handlers.len() {
            break;
        }
        let handler = handlers[index];
        index += 1;
        handled = handle(handler, event);
    }
}

/// 0x00ab0f60: 基底記述→大域ラベル→"Center"→"Extents" の順に追加。
pub fn describe_points(
    strings: &mut StringList,
    base: &mut dyn FnMut(&mut StringList),
    label: &mut dyn FnMut() -> String,
    point_label: &mut dyn FnMut(&str) -> String,
) {
    base(strings);
    strings.add(label());
    strings.add(point_label("Center"));
    strings.add(point_label("Extents"));
}
