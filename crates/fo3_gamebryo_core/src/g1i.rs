// Group g1i: deflate tree building and block emission.
// Evidence: 0x00ba0960, 0x00ba0230, 0x00ba0cd0, 0x00ba0ec0.
use crate::g1i_tables::*;
use crate::g1i_tables2::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CtData {
    pub fc: u16, // freq or code (union)
    pub dl: u16, // dad or len (union)
}

#[derive(Clone, Debug)]
pub struct DeflateState {
    pub pending: Vec<u8>,
    pub bi_buf: u16,
    pub bi_valid: i32,
    pub last_eob_len: i32,
    pub opt_len: u64,
    pub static_len: u64,
    pub last_lit: u32,
    pub l_buf: Vec<u8>,
    pub d_buf: Vec<u16>,
    pub dyn_ltree: Vec<CtData>,
    pub dyn_dtree: Vec<CtData>,
    pub bl_tree: Vec<CtData>,
    pub bl_count: [u16; 16],
    pub heap: [i32; 573],
    pub heap_len: i32,
    pub heap_max: i32,
    pub depth: [u8; 573],
    pub level: i32,
    pub l_max_code: i32,
    pub d_max_code: i32,
    pub data_type: u8,
    pub matches: u32,
    pub lit_bufsize: u32,
}

impl Default for DeflateState {
    fn default() -> Self {
        DeflateState {
            pending: Vec::new(),
            bi_buf: 0,
            bi_valid: 0,
            last_eob_len: 0,
            opt_len: 0,
            static_len: 0,
            last_lit: 0,
            l_buf: Vec::new(),
            d_buf: Vec::new(),
            dyn_ltree: vec![CtData::default(); 573],
            dyn_dtree: vec![CtData::default(); 61],
            bl_tree: vec![CtData::default(); 39],
            bl_count: [0; 16],
            heap: [0; 573],
            heap_len: 0,
            heap_max: 0,
            depth: [0; 573],
            level: 0,
            l_max_code: 0,
            d_max_code: 0,
            data_type: 0,
            matches: 0,
            lit_bufsize: 0,
        }
    }
}

pub fn send_bits(s: &mut DeflateState, val: i32, len: i32) {
    if s.bi_valid > 16 - len {
        s.bi_buf |= (val as u16) << (s.bi_valid as u32);
        let b = (s.bi_buf & 0xff) as u8;
        s.pending.push(b);
        let b2 = ((s.bi_buf as u16) >> 8) as u8;
        s.pending.push(b2);
        s.bi_buf = ((val as u16) >> ((16 - s.bi_valid) as u32)) as u16;
        s.bi_valid += len - 16;
    } else {
        s.bi_buf |= (val as u16) << (s.bi_valid as u32);
        s.bi_valid += len;
    }
}

pub fn bi_flush(s: &mut DeflateState) {
    if s.bi_valid == 16 {
        let b = (s.bi_buf & 0xff) as u8;
        s.pending.push(b);
        let b2 = (s.bi_buf >> 8) as u8;
        s.pending.push(b2);
        s.bi_buf = 0;
        s.bi_valid = 0;
    } else if s.bi_valid >= 8 {
        let b = s.bi_buf as u8;
        s.pending.push(b);
        s.bi_buf >>= 8;
        s.bi_valid -= 8;
    }
}

pub fn bi_windup(s: &mut DeflateState) {
    if s.bi_valid > 8 {
        let b = (s.bi_buf & 0xff) as u8;
        s.pending.push(b);
        let b2 = (s.bi_buf >> 8) as u8;
        s.pending.push(b2);
    } else if s.bi_valid > 0 {
        let b = s.bi_buf as u8;
        s.pending.push(b);
    }
    s.bi_buf = 0;
    s.bi_valid = 0;
}

fn bi_reverse(mut code: u32, mut len: i32) -> u32 {
    let mut res: u32 = 0;
    loop {
        res |= code & 1;
        code >>= 1;
        res <<= 1;
        len -= 1;
        if len <= 0 { break; }
    }
    res >> 1
}

// Which dynamic tree a build operates on.
#[derive(Clone, Copy, PartialEq)]
pub enum TreeKind {
    Literal,
    Distance,
    Bitlen,
}

fn tree_mut<'a>(s: &'a mut DeflateState, kind: TreeKind) -> &'a mut Vec<CtData> {
    match kind {
        TreeKind::Literal => &mut s.dyn_ltree,
        TreeKind::Distance => &mut s.dyn_dtree,
        TreeKind::Bitlen => &mut s.bl_tree,
    }
}

fn tree_ref<'a>(s: &'a DeflateState, kind: TreeKind) -> &'a Vec<CtData> {
    match kind {
        TreeKind::Literal => &s.dyn_ltree,
        TreeKind::Distance => &s.dyn_dtree,
        TreeKind::Bitlen => &s.bl_tree,
    }
}

fn pqdownheap(s: &mut DeflateState, kind: TreeKind, k0: i32) {
    let mut k = k0;
    let v = s.heap[k as usize];
    let mut j = k << 1;
    while j <= s.heap_len {
        let hj = s.heap[j as usize];
        let hj1 = s.heap[(j + 1) as usize];
        let smaller = {
            let tree = tree_ref(s, kind);
            tree[hj1 as usize].fc < tree[hj as usize].fc
                || (tree[hj1 as usize].fc == tree[hj as usize].fc && s.depth[hj1 as usize] <= s.depth[hj as usize])
        };
        if j < s.heap_len && smaller {
            j += 1;
        }
        let hj = s.heap[j as usize];
        let brk = {
            let tree = tree_ref(s, kind);
            tree[v as usize].fc < tree[hj as usize].fc
                || (tree[v as usize].fc == tree[hj as usize].fc && s.depth[v as usize] <= s.depth[hj as usize])
        };
        if brk {
            break;
        }
        s.heap[k as usize] = s.heap[j as usize];
        k = j;
        j <<= 1;
    }
    s.heap[k as usize] = v;
}

pub struct TreeDesc {
    pub kind: TreeKind,
    pub max_code: i32,
    pub static_tree: Option<&'static [(u16, u16)]>,
    pub extra_bits: &'static [i32],
    pub extra_base: i32,
    pub elems: i32,
    pub max_length: i32,
}

fn gen_bitlen(s: &mut DeflateState, desc: &TreeDesc) {
    let max_code = desc.max_code;
    let base = desc.extra_base;
    let max_length = desc.max_length;
    let mut overflow = 0i32;
    for bits in 0..=15usize {
        s.bl_count[bits] = 0;
    }
    {
        let idx = s.heap[s.heap_max as usize] as usize;
        let tree = tree_mut(s, desc.kind);
        tree[idx].dl = 0;
    }
    let mut h = s.heap_max + 1;
    while h < 573 {
        let n = s.heap[h as usize];
        let bits0 = {
            let tree = tree_mut(s, desc.kind);
            let dad = tree[n as usize].dl as usize;
            tree[dad].dl as i32 + 1
        };
        let mut bits = bits0;
        if bits > max_length {
            bits = max_length;
            overflow += 1;
        }
        {
            let tree = tree_mut(s, desc.kind);
            tree[n as usize].dl = bits as u16;
        }
        if n > max_code {
            h += 1;
            continue;
        }
        s.bl_count[bits as usize] += 1;
        let mut xbits = 0i32;
        if n >= base {
            xbits = desc.extra_bits[(n - base) as usize];
        }
        let f = tree_mut(s, desc.kind)[n as usize].fc;
        s.opt_len += f as u64 * (bits + xbits) as u64;
        if let Some(stree) = desc.static_tree {
            s.static_len += f as u64 * (stree[n as usize].1 as i32 + xbits) as u64;
        }
        h += 1;
    }
    if overflow == 0 {
        return;
    }
    loop {
        let mut bits = max_length - 1;
        while s.bl_count[bits as usize] == 0 {
            bits -= 1;
        }
        s.bl_count[bits as usize] -= 1;
        s.bl_count[(bits + 1) as usize] += 2;
        s.bl_count[max_length as usize] -= 1;
        overflow -= 2;
        if overflow <= 0 { break; }
    }
    let mut bits = max_length;
    while bits != 0 {
        let mut n = s.bl_count[bits as usize] as i32;
        while n != 0 {
            h -= 1;
            let m = s.heap[h as usize];
            if m > max_code {
                continue;
            }
            let cur = tree_mut(s, desc.kind)[m as usize].dl as i32;
            if cur != bits {
                s.opt_len = (s.opt_len as i64 + (bits as i64 - cur as i64) * tree_mut(s, desc.kind)[m as usize].fc as i64) as u64;
                tree_mut(s, desc.kind)[m as usize].dl = bits as u16;
            }
            n -= 1;
        }
        bits -= 1;
    }
}

fn gen_codes(tree: &mut [CtData], max_code: i32, bl_count: &[u16; 16]) {
    let mut next_code = [0u16; 16];
    let mut code: u16 = 0;
    for bits in 1..=15usize {
        next_code[bits] = {
            code = (code + bl_count[bits - 1]) << 1;
            code
        };
    }
    for n in 0..=max_code {
        let len = tree[n as usize].dl as i32;
        if len == 0 {
            continue;
        }
        let c = bi_reverse(next_code[len as usize] as u32, len) as u16;
        tree[n as usize].fc = c;
        next_code[len as usize] += 1;
    }
}

// 0x00ba0960: build one Huffman tree (build_tree).
pub fn build_tree_960(s: &mut DeflateState, desc: &mut TreeDesc) {
    let elems = desc.elems;
    s.heap_len = 0;
    s.heap_max = 573;
    let mut max_code = -1i32;
    for n in 0..elems {
        if tree_mut(s, desc.kind)[n as usize].fc != 0 {
            s.heap_len += 1;
            s.heap[s.heap_len as usize] = n;
            max_code = n;
            s.depth[n as usize] = 0;
        } else {
            tree_mut(s, desc.kind)[n as usize].dl = 0;
        }
    }
    while s.heap_len < 2 {
        s.heap_len += 1;
        let node = if max_code < 2 { max_code += 1; max_code } else { 0 };
        s.heap[s.heap_len as usize] = node;
        tree_mut(s, desc.kind)[node as usize].fc = 1;
        s.depth[node as usize] = 0;
        s.opt_len -= 1;
        if let Some(stree) = desc.static_tree {
            s.static_len -= stree[node as usize].1 as u64;
        }
    }
    desc.max_code = max_code;
    let mut n = s.heap_len / 2;
    while n >= 1 {
        pqdownheap(s, desc.kind, n);
        n -= 1;
    }
    let mut node = elems;
    loop {
        let n1 = s.heap[1];
        s.heap[1] = s.heap[s.heap_len as usize];
        s.heap_len -= 1;
        pqdownheap(s, desc.kind, 1);
        let m = s.heap[1];
        s.heap_max -= 1;
        s.heap[s.heap_max as usize] = n1;
        s.heap_max -= 1;
        s.heap[s.heap_max as usize] = m;
        {
            let tree = tree_mut(s, desc.kind);
            tree[node as usize].fc = tree[n1 as usize].fc + tree[m as usize].fc;
        }
        s.depth[node as usize] = (std::cmp::max(s.depth[n1 as usize], s.depth[m as usize]) as u16 + 1) as u8;
        {
            let tree = tree_mut(s, desc.kind);
            tree[n1 as usize].dl = node as u16;
            tree[m as usize].dl = node as u16;
        }
        s.heap[1] = node;
        node += 1;
        pqdownheap(s, desc.kind, 1);
        if s.heap_len < 2 { break; }
    }
    s.heap_max -= 1;
    s.heap[s.heap_max as usize] = s.heap[1];
    gen_bitlen(s, desc);
    let bl = s.bl_count;
    let kind = desc.kind;
    let mc = desc.max_code;
    gen_codes(tree_mut(s, kind), mc, &bl);
}

// 0x00ba0230: compress_block over explicit code tables (the canon body in this
// lane operates on state fields; the table-driven form in the sibling body is
// the same trace — see MAPPING).
