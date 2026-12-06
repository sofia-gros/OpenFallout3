// Group g1c: container assign/insert, LOD buffer release, state reset, ctor defaults.
// Evidence: 0x00bb5fe0, 0x00ba57f0, 0x00bb3070, 0x00ba1dd0, 0x00bae3d0.

pub type Elem24 = [u32; 6]; // 24-byte element
pub type Elem28 = [i32; 7]; // 28-byte element

#[derive(Clone, Debug, Default)]
pub struct VecModel<T: Clone> {
    pub data: Vec<T>,
    pub capacity: usize,
}

impl<T: Clone> VecModel<T> {
    pub fn size(&self) -> usize { self.data.len() }
}

pub trait AssignHost {
    fn clear(&self, v: &mut VecModel<Elem24>); // seam: destroy-all helper
    fn copy_range(&self, src: &[Elem24], dst: &mut VecModel<Elem24>, dst_off: usize) -> usize; // returns end offset written
    fn erase_range(&self, v: &mut VecModel<Elem24>, from: usize, to: usize);
    fn construct_range(&self, src: &[Elem24], dst: &mut VecModel<Elem24>, dst_off: usize) -> usize;
    fn grow_to(&self, v: &mut VecModel<Elem24>, count: usize) -> bool; // seam: reserve helper, returns success
    fn size_query(&self, v: &VecModel<Elem24>) -> usize; // seam: size helper used for the split point
}

// 0x00bb5fe0: vector copy-assignment.
pub fn vec_assign_5fe0<H: AssignHost>(host: &H, v: &mut VecModel<Elem24>, other: &VecModel<Elem24>, self_id: usize, other_id: usize) {
    if self_id != other_id {
        let count = other.size();
        if count == 0 {
            host.clear(v);
            v.data.clear();
            v.capacity = v.capacity; // storage retained by canon clear helper
        } else if count <= v.size() {
            let copied = host.copy_range(&other.data, v, 0);
            host.erase_range(v, copied, v.size());
            let new_size = other.size();
            v.data.truncate(new_size);
        } else if count <= v.capacity {
            let split = host.size_query(other);
            host.copy_range(&other.data[..split], v, 0);
            let end = host.construct_range(&other.data[split..], v, v.size());
            v.data = other.data.clone();
            let _ = end;
        } else {
            host.erase_range(v, 0, v.size());
            v.data.clear();
            v.capacity = 0;
            if host.grow_to(v, host.size_query(other)) {
                host.construct_range(&other.data, v, 0);
                v.data = other.data.clone();
                v.capacity = count.max(v.capacity);
            }
        }
    }
}

pub trait InsertHost {
    fn length_error(&self) -> !; // seam: noreturn length-error helper
    fn max_size(&self) -> usize; // seam: max_size helper
    fn alloc(&self, cap: usize) -> Vec<Elem28>; // seam: allocate helper (capacity elems, uninit modelled zeroed)
    fn heap_free(&self, old: Vec<Elem28>); // seam: heap free of old storage
    fn copy_range(&self, src: &[Elem28], dst: &mut [Elem28], dst_off: usize) -> usize;
    fn construct_fill(&self, dst: &mut [Elem28], off: usize, count: usize, val: &Elem28) -> usize;
    fn move_range(&self, v: &mut VecModel<Elem28>, from: usize, to: usize, dst: usize);
    fn fill_range(&self, v: &mut VecModel<Elem28>, from: usize, to: usize, val: &Elem28);
}

// 0x00ba57f0: vector insert-fill.
pub fn vec_insert_fill_57f0<H: InsertHost>(host: &H, v: &mut VecModel<Elem28>, pos: usize, count: usize, value: &Elem28) {
    let tmp = *value;
    if count == 0 {
        return;
    }
    if 0x0924_9249usize - v.size() < count {
        host.length_error();
    }
    if v.capacity < v.size() + count {
        let mut cap = if 0x0924_9249usize - v.capacity / 2 < v.capacity { 0 } else { v.capacity + v.capacity / 2 };
        if cap < v.size() + count {
            cap = host.max_size() + count;
        }
        let mut newvec = host.alloc(cap);
        let mut ptr = host.copy_range(&v.data[..pos], &mut newvec, 0);
        ptr = host.construct_fill(&mut newvec, ptr, count, &tmp);
        host.copy_range(&v.data[pos..], &mut newvec, ptr);
        let total = count + v.size();
        let old = std::mem::replace(&mut v.data, newvec[..total].to_vec());
        v.capacity = cap;
        host.heap_free(old);
    } else if (v.data.len() - pos) < count {
        // canon: move [pos, end) to pos+count; construct (count - tail) fills at
        // old end; last += count; fill [pos, old_end). Net: insert copies at pos.
        host.move_range(v, pos, v.data.len(), pos + count);
        host.fill_range(v, pos, v.data.len(), &tmp);
        let mut nd: Vec<Elem28> = Vec::new();
        nd.extend_from_slice(&v.data[..pos]);
        nd.extend(std::iter::repeat(tmp).take(count));
        nd.extend_from_slice(&v.data[pos..]);
        v.data = nd;
    } else {
        // canon: append-move [oldend-count, oldend) to oldend; move
        // [pos, oldend-count) to pos+count; fill [pos, pos+count).
        let oldend = v.data.len();
        host.move_range(v, oldend - count, oldend, oldend);
        host.move_range(v, pos, oldend - count, pos + count);
        host.fill_range(v, pos, pos + count, &tmp);
        let mut nd: Vec<Elem28> = Vec::new();
        nd.extend_from_slice(&v.data[..pos]);
        nd.extend(std::iter::repeat(tmp).take(count));
        nd.extend_from_slice(&v.data[pos..]);
        v.data = nd;
    }
}

pub trait FreeHost {
    fn free_buffer(&self, id: u32); // seam: delete[] on a heap buffer
}

#[derive(Clone, Debug, Default)]
pub struct LodEntry {
    // slot order in memory: p10 p14 p18 p1c p20 p24 p28 p2c p30 p34 p38, then p40
    pub slots: [Option<u32>; 12],
}

// Canon free order per entry: p10,p14,p18,p24,p28,p2c,p30,p1c,p20,p34,p38,p40
// expressed as indices into `slots` ([p10,p14,p18,p1c,p20,p24,p28,p2c,p30,p34,p38,p40]).
const FREE_ORDER: [usize; 12] = [0, 1, 2, 5, 6, 7, 8, 3, 4, 9, 10, 11];

// 0x00bb3070: release all LOD buffers.
pub fn lod_release_3070<H: FreeHost>(host: &H, lods: Option<&mut [LodEntry]>, count: u16) {
    if let Some(lods) = lods {
        if count != 0 {
            for i in 0..count as usize {
                for &si in FREE_ORDER.iter() {
                    if let Some(id) = lods[i].slots[si].take() {
                        host.free_buffer(id);
                    } else {
                        // canon calls delete[] on null too (no-op); recorded only when present in model
                    }
                    lods[i].slots[si] = None;
                }
            }
        }
    }
}

// 0x00ba1dd0: zero 50 named fields (byte offsets / 4 = indices), canon order.
pub const RESET_INDICES: [usize; 50] = [
    0x11c / 4, 0x120 / 4, 0x108 / 4, 0x10c / 4, 0x0f4 / 4, 0x0f8 / 4, 0x0c4 / 4, 0x0c8 / 4,
    0x0cc / 4, 0x0d8 / 4, 0x0dc / 4, 0x0e0 / 4, 0x0e4 / 4, 0x0d0 / 4, 0x0d4 / 4, 0x0e8 / 4,
    0x0ec / 4, 0x088 / 4, 0x08c / 4, 0x090 / 4, 0x09c / 4, 0x0a0 / 4, 0x0a4 / 4, 0x0a8 / 4,
    0x094 / 4, 0x098 / 4, 0x0ac / 4, 0x0b0 / 4, 0x050 / 4, 0x054 / 4, 0x058 / 4, 0x05c / 4,
    0x060 / 4, 0x064 / 4, 0x068 / 4, 0x06c / 4, 0x070 / 4, 0x044 / 4, 0x048 / 4, 0x014 / 4,
    0x018 / 4, 0x01c / 4, 0x020 / 4, 0x024 / 4, 0x028 / 4, 0x02c / 4, 0x030 / 4, 0x034 / 4,
    0x008 / 4, 0x00c / 4,
];

pub fn state_reset_1dd0(fields: &mut [i32; 73]) {
    for &i in RESET_INDICES.iter() {
        fields[i] = 0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParamBlock {
    pub f: [f32; 13],
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefaultsE3d0 {
    pub unk00: i32,
    pub block_a: ParamBlock,
    pub unk38: i32,
    pub block_b: ParamBlock,
    pub unk70: f32,
    pub unk74: i32,
    pub unk78: i32,
    pub block_c: ParamBlock,
}

// 0x00bae3d0: constructor defaults.
pub fn ctor_defaults_e3d0() -> DefaultsE3d0 {
    let mut a = [0.0f32; 13];
    a[0] = 0.8; a[1] = 0.8; a[2] = 0.8; a[3] = 0.2; a[4] = 0.2; a[5] = 0.2;
    let mut b = [0.0f32; 13];
    b[0] = 1.0; b[1] = 1.0; b[2] = 1.0; b[3] = 0.5; b[4] = 0.5; b[5] = 0.5;
    let c = b;
    DefaultsE3d0 {
        unk00: 0,
        block_a: ParamBlock { f: a },
        unk38: 0,
        block_b: ParamBlock { f: b },
        unk70: 0.5,
        unk74: 0,
        unk78: 0,
        block_c: ParamBlock { f: c },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct LogHost {
        log: RefCell<Vec<String>>,
    }
    impl AssignHost for LogHost {
        fn clear(&self, _v: &mut VecModel<Elem24>) { self.log.borrow_mut().push("clear".into()); }
        fn copy_range(&self, src: &[Elem24], dst: &mut VecModel<Elem24>, dst_off: usize) -> usize {
            self.log.borrow_mut().push(format!("copy {}", src.len()));
            for (i, e) in src.iter().enumerate() {
                if dst_off + i < dst.data.len() { dst.data[dst_off + i] = *e; } else { dst.data.push(*e); }
            }
            dst_off + src.len()
        }
        fn erase_range(&self, _v: &mut VecModel<Elem24>, from: usize, to: usize) {
            self.log.borrow_mut().push(format!("erase {from}..{to}"));
        }
        fn construct_range(&self, src: &[Elem24], dst: &mut VecModel<Elem24>, dst_off: usize) -> usize {
            self.log.borrow_mut().push(format!("construct {}", src.len()));
            let _ = dst_off;
            src.len()
        }
        fn grow_to(&self, _v: &mut VecModel<Elem24>, _count: usize) -> bool {
            self.log.borrow_mut().push("grow".into());
            true
        }
        fn size_query(&self, v: &VecModel<Elem24>) -> usize { v.size() }
    }

    #[test]
    fn assign_branches() {
        let host = LogHost::default();
        let mut v = VecModel { data: vec![[1; 6], [2; 6], [3; 6]], capacity: 10 };
        let other = VecModel { data: vec![[9; 6]], capacity: 1 };
        vec_assign_5fe0(&host, &mut v, &other, 1, 2);
        assert_eq!(v.data, vec![[9; 6]]);
        assert!(host.log.borrow().iter().any(|s| s.starts_with("copy")));
        // empty other -> clear
        let empty: VecModel<Elem24> = VecModel { data: vec![], capacity: 0 };
        vec_assign_5fe0(&host, &mut v, &empty, 1, 2);
        assert!(v.data.is_empty());
        // self assign no-op
        let mut v2 = VecModel { data: vec![[5; 6]], capacity: 4 };
        vec_assign_5fe0(&host, &mut v2, &VecModel { data: vec![[5; 6]], capacity: 4 }, 7, 7);
        assert_eq!(v2.data, vec![[5; 6]]);
    }

    #[test]
    fn reset_fields() {
        let mut f = [7i32; 73];
        state_reset_1dd0(&mut f);
        let zeroed = f.iter().filter(|&&x| x == 0).count();
        assert_eq!(zeroed, 50);
        assert_eq!(f[0], 7);
        assert_eq!(f[1], 7);
        assert_eq!(f[2], 0); // 0x008
        assert_eq!(f[0x10 / 4], 7); // 0x010 untouched
    }

    #[test]
    fn ctor_blocks() {
        let d = ctor_defaults_e3d0();
        assert_eq!(d.block_a.f[0], 0.8);
        assert_eq!(d.block_a.f[3], 0.2);
        assert_eq!(d.block_b.f[0], 1.0);
        assert_eq!(d.block_b.f[3], 0.5);
        assert_eq!(d.block_b, d.block_c);
        assert_eq!(d.unk70, 0.5);
    }

    struct FreeLog(RefCell<Vec<u32>>);
    impl FreeHost for FreeLog {
        fn free_buffer(&self, id: u32) { self.0.borrow_mut().push(id); }
    }

    #[test]
    fn lod_free_order() {
        let host = FreeLog(RefCell::new(vec![]));
        let mut e = LodEntry::default();
        for i in 0..12 { e.slots[i] = Some(100 + i as u32); }
        let mut lods = vec![e];
        lod_release_3070(&host, Some(&mut lods), 1);
        // slots array order [p10,p14,p18,p1c,p20,p24,p28,p2c,p30,p34,p38,p40] ids 100..111
        // canon free order: p10 p14 p18 p24 p28 p2c p30 p1c p20 p34 p38 p40
        assert_eq!(*host.0.borrow(), vec![100, 101, 102, 105, 106, 107, 108, 103, 104, 109, 110, 111]);
        assert!(lods[0].slots.iter().all(|s| s.is_none()));
    }
}
