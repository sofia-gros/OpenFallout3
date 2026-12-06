use crate::g1i::{build_tree_960, TreeDesc, TreeKind};
use crate::g1i3::{send_block_230, SendBlockState, SendTablesHost};
pub use crate::g1i_tables::{EXTRA_LBITS, EXTRA_DBITS, EXTRA_BLBITS, BL_ORDER, BASE_LENGTH, BASE_DIST};
pub use crate::g1i_tables2::{LENGTH_CODE, DIST_CODE};
// Group g1i2: deflate align and flush-block.
// Evidence: 0x00ba0cd0, 0x00ba0ec0.
use crate::g1i::{send_bits, bi_flush, bi_windup, CtData, DeflateState};
use crate::g1i3::{compress_block_230, default_tables};
use crate::g1i_tables2::{STATIC_LTREE, STATIC_DTREE};

pub trait AlignHost {
    fn static_eob(&self) -> (u16, u16); // seam: static tree entry 256 (code, len)
}

pub fn tr_align_cd0<H: AlignHost>(host: &H, s: &mut DeflateState) {
    send_bits(s, 1 << 1, 3);
    let (code, len) = host.static_eob();
    send_bits(s, code as i32, len as i32);
    bi_flush(s);
    if 1 + s.last_eob_len + 10 - s.bi_valid < 9 {
        send_bits(s, 1 << 1, 3);
        let (code, len) = host.static_eob();
        send_bits(s, code as i32, len as i32);
        bi_flush(s);
    }
    s.last_eob_len = 7;
}

pub trait FlushHost {
    fn build_tree(&self, s: &mut DeflateState, which: u8); // seam: tree builder (0 = literal, 1 = distance)
    fn send_all_trees(&self, s: &mut DeflateState) -> i32; // seam: returns max_blindex
    fn send_tree_header(&self, s: &mut DeflateState, lcodes: i32, dcodes: i32, blcodes: i32); // seam: tree header sender
    fn stored_block(&self, s: &mut DeflateState, buf: Option<&[u8]>, stored_len: u64, eof: bool); // seam: stored block sender (0x00ba0c30)
    fn detect_data_type(&self, s: &mut DeflateState); // seam: data-type detection (0x00ba0640)
    fn reset_state(&self, s: &mut DeflateState); // seam: state reset helper
}

// 0x00ba0ec0: _tr_flush_block.
pub fn flush_block_ec0<H: FlushHost>(host: &H, s: &mut DeflateState, buf: Option<&[u8]>, stored_len: u64, eof: bool) {
    let mut opt_lenb: u64;
    let mut static_lenb: u64;
    let mut max_blindex = 0i32;
    if s.level > 0 {
        if s.data_type == 2 {
            host.detect_data_type(s);
        }
        host.build_tree(s, 0);
        host.build_tree(s, 1);
        max_blindex = host.send_all_trees(s);
        opt_lenb = (s.opt_len + 3 + 7) >> 3;
        static_lenb = (s.static_len + 3 + 7) >> 3;
        if static_lenb <= opt_lenb {
            opt_lenb = static_lenb;
        }
    } else {
        opt_lenb = stored_len + 5;
        static_lenb = stored_len + 5;
    }
    if stored_len + 4 <= opt_lenb && buf.is_some() {
        host.stored_block(s, buf, stored_len, eof);
    } else if static_lenb == opt_lenb {
        send_bits(s, (1 << 1) + eof as i32, 3);
        let lt: Vec<CtData> = STATIC_LTREE.iter().map(|&(c, l)| CtData { fc: c, dl: l }).collect();
        let dt: Vec<CtData> = STATIC_DTREE.iter().map(|&(c, l)| CtData { fc: c, dl: l }).collect();
        compress_block_230(s, &lt, &dt, &default_tables());
    } else {
        send_bits(s, (2 << 1) + eof as i32, 3);
        host.send_tree_header(s, s.l_max_code + 1, s.d_max_code + 1, max_blindex + 1);
        let lt = s.dyn_ltree.clone();
        let dt = s.dyn_dtree.clone();
        compress_block_230(s, &lt, &dt, &default_tables());
    }
    host.reset_state(s);
    if eof {
        bi_windup(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_sanity() {
        assert_eq!(LENGTH_CODE.len(), 256);
        assert_eq!(DIST_CODE.len(), 512);
        assert_eq!(&DIST_CODE[0..8], &[0, 1, 2, 3, 4, 4, 5, 5]);
        assert_eq!(STATIC_LTREE.len(), 288);
        assert_eq!(STATIC_LTREE[256].1, 7);
        assert_eq!(STATIC_DTREE.len(), 30);
        assert!(STATIC_DTREE.iter().all(|&(_, l)| l == 5));
    }

    #[test]
    fn build_tree_two_symbols() {
        let mut s = DeflateState::default();
        s.dyn_ltree[0].fc = 1;
        s.dyn_ltree[1].fc = 1;
        let mut desc = TreeDesc {
            kind: TreeKind::Literal,
            max_code: -1,
            static_tree: Some(&STATIC_LTREE),
            extra_bits: &EXTRA_LBITS,
            extra_base: 257,
            elems: 2,
            max_length: 15,
        };
        build_tree_960(&mut s, &mut desc);
        assert_eq!(s.dyn_ltree[0].dl, 1);
        assert_eq!(s.dyn_ltree[1].dl, 1);
        assert_eq!(s.dyn_ltree[0].fc, 0);
        assert_eq!(s.dyn_ltree[1].fc, 1);
        assert_eq!(s.opt_len, 2);
        assert_eq!(s.static_len, 16);
    }

    struct AlignH;
    impl AlignHost for AlignH {
        fn static_eob(&self) -> (u16, u16) { (0, 7) }
    }

    #[test]
    fn align_trace() {
        let mut s = DeflateState::default();
        s.last_eob_len = 8;
        tr_align_cd0(&AlignH, &mut s);
        assert_eq!(s.pending, vec![2]);
        assert_eq!(s.bi_valid, 2);
        assert_eq!(s.last_eob_len, 7);
    }

    struct SendH;
    impl SendTablesHost for SendH {
        fn length_code_of(&self, _v: u32) -> usize { 0 }
        fn extra_lbits(&self, _c: usize) -> i32 { 0 }
        fn base_length(&self, _c: usize) -> u32 { 0 }
        fn dist_code_of(&self, _d: u32) -> usize { 0 }
        fn extra_dbits(&self, _c: usize) -> i32 { 0 }
        fn base_dist(&self, _c: usize) -> u32 { 0 }
        fn literal_code(&self, index: usize) -> (u16, u16) {
            if index == 256 { (1, 2) } else { (5, 3) }
        }
        fn distance_code(&self, _i: usize) -> (u16, u16) { (3, 2) }
    }

    struct FlushH {
        log: std::cell::RefCell<Vec<String>>,
    }
    impl FlushHost for FlushH {
        fn build_tree(&self, _s: &mut DeflateState, which: u8) { self.log.borrow_mut().push(format!("build {which}")); }
        fn send_all_trees(&self, _s: &mut DeflateState) -> i32 { self.log.borrow_mut().push("trees".into()); 3 }
        fn send_tree_header(&self, _s: &mut DeflateState, _a: i32, _b: i32, _c: i32) { self.log.borrow_mut().push("header".into()); }
        fn stored_block(&self, _s: &mut DeflateState, _b: Option<&[u8]>, _l: u64, _e: bool) { self.log.borrow_mut().push("stored".into()); }
        fn detect_data_type(&self, _s: &mut DeflateState) {}
        fn reset_state(&self, _s: &mut DeflateState) { self.log.borrow_mut().push("reset".into()); }
    }

    #[test]
    fn flush_stored_and_static() {
        // level 0: stored path (stored+4 <= stored+5, buf present)
        let h = FlushH { log: Default::default() };
        let mut s = DeflateState::default();
        flush_block_ec0(&h, &mut s, Some(&[1, 2, 3]), 3, true);
        assert_eq!(*h.log.borrow(), vec!["stored", "reset"]);
        // level >0 static path: opt_len = static_len = 0 -> both 1; stored_len 0 -> 0+4 > 1
        let h2 = FlushH { log: Default::default() };
        let mut s2 = DeflateState::default();
        s2.level = 1;
        s2.data_type = 0;
        s2.last_lit = 0;
        flush_block_ec0(&h2, &mut s2, Some(&[]), 0, true);
        // header bits (1<<1)+1 = 3 at bi_valid 0, then EOB from static tree, then windup pushes byte 3 | eob<<3
        assert_eq!(*h2.log.borrow(), vec!["build 0", "build 1", "trees", "reset"]);
        assert_eq!(s2.pending, vec![3, 0]); // windup with bi_valid 10 emits both bytes
        assert_eq!(s2.bi_valid, 0);
    }

    #[test]
    fn send_block_literals() {
        let mut st = SendBlockState {
            values: vec![65, 66],
            dists: vec![0, 0],
            count: 2,
            pending: vec![],
            bi_buf: 0,
            bi_valid: 0,
            last_eob_len: 0,
        };
        send_block_230(&SendH, &mut st);
        assert_eq!(st.bi_buf, 109);
        assert_eq!(st.bi_valid, 8);
        assert_eq!(st.last_eob_len, 2);
    }

    #[test]
    fn send_block_match() {
        // value=3 (lc), dist=1: length code 0 -> literal[257] stub (5,3)?? use dedicated host
        struct MH;
        impl SendTablesHost for MH {
            fn length_code_of(&self, _v: u32) -> usize { 0 }
            fn extra_lbits(&self, _c: usize) -> i32 { 0 }
            fn base_length(&self, _c: usize) -> u32 { 0 }
            fn dist_code_of(&self, _d: u32) -> usize { 0 }
            fn extra_dbits(&self, _c: usize) -> i32 { 0 }
            fn base_dist(&self, _c: usize) -> u32 { 0 }
            fn literal_code(&self, index: usize) -> (u16, u16) {
                if index == 256 { (1, 2) } else { (7, 2) }
            }
            fn distance_code(&self, _i: usize) -> (u16, u16) { (3, 2) }
        }
        let mut st = SendBlockState {
            values: vec![3],
            dists: vec![1],
            count: 1,
            pending: vec![],
            bi_buf: 0,
            bi_valid: 0,
            last_eob_len: 0,
        };
        send_block_230(&MH, &mut st);
        // canon send_bits ORs the full value: 7 (len 2) sets bits 0..2 -> 0b111;
        // dist code 3<<2 contributes bits 2..3 (bit 2 already set) -> 0b1111 = 15;
        // eob 1<<4 -> 31. bi_valid = 6.
        assert_eq!(st.bi_buf, 31);
        assert_eq!(st.bi_valid, 6);
    }
}
