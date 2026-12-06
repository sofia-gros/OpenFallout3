/// 005bba50 の配列。本体どおり data の有無で Clear/SetSize が分岐する。
pub struct ElemArray {
    pub data: Option<Vec<[i32; 4]>>,
    pub count: u32,
    pub capacity: u32,
}
pub struct ArraySeams<'a> {
    pub allocate: &'a mut dyn FnMut(u32) -> Vec<[i32; 4]>,
    pub free: &'a mut dyn FnMut(),
    pub resize: &'a mut dyn FnMut(&mut Vec<[i32; 4]>, u32, u32),
}
impl ElemArray {
    pub fn clear(&mut self, free_buffer: bool, seams: &mut ArraySeams) {
        if self.data.is_some() {
            if free_buffer {
                (seams.free)();
                self.data = None;
                self.capacity = 0;
            }
            self.count = 0;
        }
    }
    pub fn set_size(&mut self, size: u32, free_buffer: bool, seams: &mut ArraySeams) {
        if size == 0 {
            self.clear(free_buffer, seams);
            return;
        }
        if size > self.capacity {
            if self.capacity == 0 {
                self.data = Some((seams.allocate)(size));
                self.capacity = size;
            } else {
                let mut data = self.data.take().unwrap_or_default();
                (seams.resize)(&mut data, size, self.count);
                self.data = Some(data);
                self.capacity = size;
            }
            self.count = size;
        } else if size < self.count {
            self.count = size;
            if free_buffer && size <= self.capacity / 4 {
                let mut data = self.data.take().unwrap_or_default();
                (seams.resize)(&mut data, size, size);
                self.data = Some(data);
                self.capacity = size;
            }
        } else {
            self.count = size;
        }
    }
    /// 005bba50 本体: 宛先のサイズを自分の count に合わせ、要素を順にコピーする。
    pub fn copy_to(&self, destination: &mut ElemArray, seams: &mut ArraySeams) {
        destination.set_size(self.count, true, seams);
        if let (Some(src), Some(dst)) = (&self.data, &mut destination.data) {
            for index in 0..self.count as usize {
                dst[index] = src[index];
            }
        }
    }
}

/// 参照カウントプール (005bc940 の InterlockedIncrement/Decrement と破棄呼び出しの seam)。
pub struct RefPool {
    pub counts: Vec<i64>,
    pub destroyed: Vec<usize>,
}
impl RefPool {
    pub fn assign(slot: &mut Option<usize>, other: Option<usize>, pool: &mut RefPool) {
        let old = *slot;
        if old != other {
            if let Some(o) = old {
                pool.counts[o] -= 1;
                if pool.counts[o] == 0 {
                    pool.destroyed.push(o);
                }
            }
            *slot = other;
            if let Some(p) = *slot {
                pool.counts[p] += 1;
            }
        }
    }
}

/// 005bc940: 宛先を resize seam (count, flag=1) で用意し、参照要素を順に代入する。
pub fn copy_ref_array(
    source: &[Option<usize>],
    destination: &mut Vec<Option<usize>>,
    pool: &mut RefPool,
    resize: impl Fn(u32, i32),
) {
    resize(source.len() as u32, 1);
    if destination.len() < source.len() {
        destination.resize(source.len(), None);
    }
    for i in 0..source.len() {
        RefPool::assign(&mut destination[i], source[i], pool);
    }
}

/// 005bf390 の記録: Clear(mask) は flags &= ~mask。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FlagRecord {
    pub flags: u32,
}

/// 005bf390: id が一致する要素について、記録の 0x1000 フラグを消してから要素を除去する。
/// 要素除去は本体の RemoveAt 形 (末尾側から n=min(残り,1) 要素をコピー、count-=1)。
/// 走査インデックスは除去後に i-- して同じ位置を再検査する。戻り値は常に true。
pub struct EntryOwner {
    pub records: Vec<FlagRecord>,
    pub entries: Vec<(u32, u16)>,
    pub entry_count: u32,
}
impl EntryOwner {
    fn remove_entry_at(&mut self, i: usize, num: u32) {
        let mut n = self.entry_count - i as u32 - num;
        if n >= num {
            n = num;
        }
        let base = (self.entry_count - n) as usize;
        for k in 0..n as usize {
            self.entries[i + k] = self.entries[base + k];
        }
        self.entry_count -= num;
        self.entries.truncate(self.entry_count as usize);
    }
    pub fn remove_by_id(&mut self, id: u32) -> bool {
        let mut i: u32 = 0;
        while i < self.entry_count {
            if self.entries[i as usize].0 == id {
                let r = self.entries[i as usize].1 as usize;
                if r < self.records.len() {
                    self.records[r].flags &= !0x1000;
                }
                self.remove_entry_at(i as usize, 1);
                i = i.wrapping_sub(1);
            }
            i = i.wrapping_add(1);
        }
        true
    }
}
