// Deflate decompression state machine (canon VA 0x00b9be60; the canon body is
// the zlib 1.2.1 inflate algorithm with the game variant noted in the canon
// header: payload checksum fields are zeroed rather than accumulated).
// Table construction, checksum primitives and the fast path are named seams;
// every mode transition, bit operation and error string follows the canon.

use crate::fixed_tables::{DISTFIX, LENFIX};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Code {
    pub op: u8,
    pub bits: u8,
    pub val: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Head,
    Flags,
    Time,
    Os,
    ExLen,
    Extra,
    Name,
    Comment,
    Hcrc,
    DictId,
    Dict,
    Type,
    TypeDo,
    Stored,
    CopyMode,
    Table,
    LenLens,
    CodeLens,
    Len,
    LenExt,
    Dist,
    DistExt,
    Match,
    Lit,
    Check,
    Length,
    Done,
    Bad,
    Mem,
    Sync,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TableKind {
    Codes,
    Lens,
    Dists,
}

/// Named seams for callees outside this body.
pub trait InflateSeams {
    /// CRC-32 primitive (gzip header/checksum callee).
    fn crc32(&mut self, crc: u32, buf: &[u8]) -> u32;
    /// Adler-32 primitive (zlib checksum callee).
    fn adler32(&mut self, adler: u32, buf: &[u8]) -> u32;
    /// Huffman table builder callee. On success returns (table, root bits);
    /// on failure returns the canon non-zero return code.
    fn build_table(
        &mut self,
        kind: TableKind,
        lens: &[u16],
        codes_available: usize,
        root_bits: u32,
    ) -> Result<(Vec<Code>, u32), i32>;
    /// Fast-path decoder callee, invoked when have >= 6 and left >= 258.
    /// Returning false means "not consumed; continue with the slow path",
    /// which produces identical stream results.
    fn fast_path(&mut self, st: &mut StreamState) -> bool;
}

pub struct StreamState {
    pub mode: Mode,
    pub last: bool,
    pub wrap: i32,
    pub havedict: bool,
    pub flags: i32,
    pub check: u32,
    pub total: u64,
    pub wbits: u32,
    pub wsize: u32,
    pub whave: u32,
    pub write: u32,
    pub window: Option<Vec<u8>>,
    pub hold: u32,
    pub bits: u32,
    pub length: u32,
    pub offset: u32,
    pub extra: u32,
    pub lencode: Vec<Code>,
    pub distcode: Vec<Code>,
    pub lenbits: u32,
    pub distbits: u32,
    pub ncode: u32,
    pub nlen: u32,
    pub ndist: u32,
    pub have: u32,
    pub lens: [u16; 320],
    pub msg: Option<&'static str>,
    pub total_in: u64,
    pub total_out: u64,
    pub adler: u32,
    pub data_type: i32,
}

impl StreamState {
    pub fn new(wrap: i32, wbits: u32) -> Self {
        StreamState {
            mode: Mode::Head,
            last: false,
            wrap,
            havedict: false,
            flags: 0,
            check: 0,
            total: 0,
            wbits,
            wsize: 0,
            whave: 0,
            write: 0,
            window: None,
            hold: 0,
            bits: 0,
            length: 0,
            offset: 0,
            extra: 0,
            lencode: Vec::new(),
            distcode: Vec::new(),
            lenbits: 0,
            distbits: 0,
            ncode: 0,
            nlen: 0,
            ndist: 0,
            have: 0,
            lens: [0; 320],
            msg: None,
            total_in: 0,
            total_out: 0,
            adler: 0,
            data_type: 0,
        }
    }
}

pub const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

pub fn fixed_tables(st: &mut StreamState) {
    st.lencode = LENFIX.iter().map(|&(op, bits, val)| Code { op, bits, val }).collect();
    st.lenbits = 9;
    st.distcode = DISTFIX.iter().map(|&(op, bits, val)| Code { op, bits, val }).collect();
    st.distbits = 5;
}

/// Canon window-update helper (same file): returns 1 on allocation failure.
pub fn update_window(st: &mut StreamState, produced: &[u8]) -> i32 {
    if st.window.is_none() {
        st.window = Some(vec![0u8; (1u32 << st.wbits) as usize]);
    }
    if st.wsize == 0 {
        st.wsize = 1u32 << st.wbits;
        st.write = 0;
        st.whave = 0;
    }
    let copy_total = produced.len() as u32;
    let wsize = st.wsize;
    let win = st.window.as_mut().unwrap();
    if copy_total >= wsize {
        let start = produced.len() - wsize as usize;
        win.copy_from_slice(&produced[start..]);
        st.write = 0;
        st.whave = wsize;
    } else {
        let mut copy = copy_total;
        let mut src = 0usize;
        let mut dist = wsize - st.write;
        if dist > copy {
            dist = copy;
        }
        let w = st.write as usize;
        win[w..w + dist as usize].copy_from_slice(&produced[src..src + dist as usize]);
        copy -= dist;
        src += dist as usize;
        if copy > 0 {
            win[..copy as usize].copy_from_slice(&produced[src..src + copy as usize]);
            st.write = copy;
            st.whave = wsize;
        } else {
            st.write += dist;
            if st.write == wsize {
                st.write = 0;
            }
            if st.whave < wsize {
                st.whave += dist;
            }
        }
    }
    0
}

pub use crate::inflate_run::inflate;
