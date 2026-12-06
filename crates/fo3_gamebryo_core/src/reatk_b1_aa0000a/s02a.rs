//! s02a: 0x00aa2be0〜0x00ab5680 帯（10件）。
/// 0x00aa2be0: TLS を 6 に差し替えてキュー群を構築し、抜けるときに元へ戻す。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueueSet {
    pub queues: Vec<u32>,
    pub size: u32,
    pub count: u32,
}

impl QueueSet {
    pub fn construct(
        n: u32,
        a: u32,
        b: u32,
        tls: &mut i32,
        make_queue: &mut dyn FnMut(u32, u32) -> u32,
    ) -> QueueSet {
        let saved = *tls;
        *tls = 6;
        let mut set = QueueSet { queues: Vec::new(), size: n, count: 0 };
        let mut i = 0;
        while i < n {
            set.queues.push(make_queue(a, b));
            i += 1;
        }
        *tls = saved;
        set
    }
}

/// 0x00ab61a0: 基底複製の後、グループ3件と浮動小数6件を写す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grouped {
    pub groups: [[u32; 4]; 3],
    pub values: [f32; 6],
}

impl Grouped {
    pub fn copy_to(&self, dest: &mut Grouped, base_copy: &mut dyn FnMut(&mut Grouped)) {
        base_copy(dest);
        dest.groups = self.groups;
        dest.values = self.values;
    }
}

/// 0x00aa0ae0: 大域関数→メンバ1→メンバ2 の順に同値を設定する。
pub fn dual_set(
    value: i32,
    global: &mut dyn FnMut(i32),
    first: &mut dyn FnMut(i32),
    second: &mut dyn FnMut(i32),
) {
    global(value);
    first(value);
    second(value);
}

/// 0x00aa80d0: バッファ拡張。原典どおり capacity を書き換えるのは「データなし」分岐だけ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer {
    pub items: Vec<u32>,
    pub capacity: u32,
    pub has_data: bool,
}

impl Buffer {
    /// 戻り値は分岐名（"realloc" / "alloc_copy" / "alloc_new"）。
    pub fn grow(&mut self, new_capacity: u32, count: u32) -> &'static str {
        if self.has_data {
            if count == self.capacity {
                self.items.truncate(count as usize);
                "realloc"
            } else {
                let kept: Vec<u32> = self.items.iter().take(count as usize).copied().collect();
                self.items = kept;
                "alloc_copy"
            }
        } else {
            self.items = Vec::new();
            self.has_data = true;
            self.capacity = new_capacity;
            "alloc_new"
        }
    }
}

/// 0x00aac320 の三つ組レコード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Triple {
    pub first: u16,
    pub second: u16,
    pub third: u16,
}

/// 0x00aac320: count 件を順に述語へ渡し、最初に真になった時点で true。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordSet {
    pub entries: Vec<Triple>,
    pub count: i32,
}

impl RecordSet {
    pub fn any_match(
        &self,
        first_arg: u32,
        second_arg: u32,
        pred: &mut dyn FnMut(u32, u32, u16, u16, u16) -> bool,
    ) -> bool {
        let total = self.count;
        let mut i: i32 = 0;
        if total > 0 {
            loop {
                let cur = self.entries[i as usize];
                if pred(first_arg, second_arg, cur.first, cur.second, cur.third) {
                    return true;
                }
                i += 1;
                if i >= total {
                    break;
                }
            }
        }
        false
    }
}

/// 0x00aba1f0: 名前付き配列の構築。count が 0 でなければ確保し capacity=count。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedArray {
    pub name: String,
    pub capacity: u32,
    pub size: u32,
    pub alloc_result: u32,
}

impl NamedArray {
    pub fn new(name: &str, count: u32, alloc: &mut dyn FnMut(u32) -> u32) -> NamedArray {
        let mut arr = NamedArray { name: name.to_string(), capacity: 0, size: 0, alloc_result: 0 };
        if count != 0 {
            arr.alloc_result = alloc(count);
            arr.capacity = count;
        }
        arr
    }
}

/// 0x00aa8030 の配置構築される平面集合。構築で activePlanes=63。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlaneSet {
    pub active_planes: u32,
}

/// 0x00aa8030: count 件を順に配置構築する（負数・0 は 0 件）。
pub fn construct_plane_sets(count: i32) -> Vec<PlaneSet> {
    let mut out = Vec::new();
    let mut index: u32 = 0;
    while index < count as u32 {
        out.push(PlaneSet { active_planes: 63 });
        index += 1;
    }
    out
}

/// 0x00aa6490: スレッドホスト構築。wake(0, 0x7fffffff)、lock(1,1) の順に作り、
/// スレッド生成後に名前があれば名前付け seam を呼ぶ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThreadHost {
    pub wake: (i64, i64),
    pub lock_sem: (i64, i64),
    pub thread: u32,
    pub thread_id: u32,
}

impl ThreadHost {
    pub fn new(
        name: Option<&str>,
        create_thread: &mut dyn FnMut() -> (u32, u32),
        name_thread: &mut dyn FnMut(u32, &str),
    ) -> ThreadHost {
        let wake = (0i64, 0x7fff_ffffi64);
        let lock_sem = (1i64, 1i64);
        let (thread, thread_id) = create_thread();
        if let Some(n) = name {
            name_thread(thread_id, n);
        }
        ThreadHost { wake, lock_sem, thread, thread_id }
    }
}

/// 0x00aae690: 子を切り離し、切り離せたらそのスロットを -1 にする。結果は切り離した子。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotNode {
    pub slots: Vec<i32>,
}

impl SlotNode {
    pub fn detach(
        &mut self,
        child: u32,
        detach: &mut dyn FnMut(u32) -> Option<(u32, i32)>,
    ) -> Option<u32> {
        let detached = detach(child);
        if let Some((id, slot)) = detached {
            self.slots[slot as usize] = -1;
            return Some(id);
        }
        None
    }
}

/// 0x00ab5680: ライト複製。values を写してから基底複製を呼ぶ（順序が原典どおり）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightClone {
    pub values: [i32; 4],
}

impl LightClone {
    pub fn clone_light(&self, cloning: u32, base_copy: &mut dyn FnMut(&mut LightClone, u32)) -> LightClone {
        let mut clone = LightClone::default();
        clone.values = self.values;
        base_copy(&mut clone, cloning);
        clone
    }
}
