// Group g1i3: table-driven compress_block and state-form send block.
// Evidence: 0x00ba0230.
use crate::g1i::{send_bits, CtData, DeflateState};
use crate::g1i_tables::{EXTRA_LBITS, EXTRA_DBITS, BASE_LENGTH, BASE_DIST};
use crate::g1i_tables2::{LENGTH_CODE, DIST_CODE};

pub struct BlockTables {
    pub length_code: &'static [u8],
    pub dist_code: &'static [u8],
    pub extra_lbits: &'static [i32],
    pub extra_dbits: &'static [i32],
    pub base_length: &'static [i32],
    pub base_dist: &'static [i32],
}

pub fn default_tables() -> BlockTables {
    BlockTables {
        length_code: &LENGTH_CODE,
        dist_code: &DIST_CODE,
        extra_lbits: &EXTRA_LBITS,
        extra_dbits: &EXTRA_DBITS,
        base_length: &BASE_LENGTH,
        base_dist: &BASE_DIST,
    }
}

pub fn compress_block_230(s: &mut DeflateState, ltree: &[CtData], dtree: &[CtData], t: &BlockTables) {
    let mut lx = 0usize;
    if s.last_lit != 0 {
        loop {
            let mut dist = s.d_buf[lx] as u32;
            let mut lc = s.l_buf[lx] as i32;
            lx += 1;
            if dist == 0 {
                let e = ltree[lc as usize];
                send_bits(s, e.fc as i32, e.dl as i32);
            } else {
                let code = t.length_code[lc as usize] as usize;
                let e = ltree[code + 256 + 1];
                send_bits(s, e.fc as i32, e.dl as i32);
                let extra = t.extra_lbits[code];
                if extra != 0 {
                    lc -= t.base_length[code];
                    send_bits(s, lc, extra);
                }
                dist -= 1;
                let dcode = if dist < 256 {
                    t.dist_code[dist as usize] as usize
                } else {
                    t.dist_code[256 + (dist >> 7) as usize] as usize
                };
                let e = dtree[dcode];
                send_bits(s, e.fc as i32, e.dl as i32);
                let extra = t.extra_dbits[dcode];
                if extra != 0 {
                    dist -= t.base_dist[dcode] as u32;
                    send_bits(s, dist as i32, extra);
                }
            }
            if lx >= s.last_lit as usize { break; }
        }
    }
    let e = ltree[256];
    send_bits(s, e.fc as i32, e.dl as i32);
    s.last_eob_len = e.dl as i32;
}

// State-field form of 0x00ba0230 (unk1690 values / unk169c dists / unk1698 count).
pub struct SendBlockState {
    pub values: Vec<u32>,
    pub dists: Vec<u32>,
    pub count: u32,
    pub pending: Vec<u8>,
    pub bi_buf: u16,
    pub bi_valid: i32,
    pub last_eob_len: i32,
}

pub trait SendTablesHost {
    fn length_code_of(&self, value: u32) -> usize; // seam table at 0x00ea6e80
    fn extra_lbits(&self, code: usize) -> i32; // seam table at 0x00ea6638
    fn base_length(&self, code: usize) -> u32; // seam table at 0x00ea6f80
    fn dist_code_of(&self, dist: u32) -> usize; // seam tables at 0x00ea6c80 / 0x00ea6d80
    fn extra_dbits(&self, code: usize) -> i32; // seam table at 0x00ea66c0
    fn base_dist(&self, code: usize) -> u32; // seam table at 0x00ea6ff8
    fn literal_code(&self, index: usize) -> (u16, u16); // seam: literal code table entry (code, len)
    fn distance_code(&self, index: usize) -> (u16, u16); // seam: distance code table entry
}

fn send_bits_raw(st: &mut SendBlockState, val: u32, len: i32) {
    if st.bi_valid > 16 - len {
        st.bi_buf |= (val as u16) << (st.bi_valid as u32);
        st.pending.push((st.bi_buf & 0xff) as u8);
        st.pending.push((st.bi_buf >> 8) as u8);
        st.bi_buf = ((val as u16) >> ((16 - st.bi_valid) as u32)) as u16;
        st.bi_valid += len - 16;
    } else {
        st.bi_buf |= (val as u16) << (st.bi_valid as u32);
        st.bi_valid += len;
    }
}

pub fn send_block_230<H: SendTablesHost>(host: &H, st: &mut SendBlockState) {
    let mut i = 0usize;
    if st.count != 0 {
        loop {
            let dist = st.dists[i];
            let value = st.values[i];
            i += 1;
            if dist == 0 {
                let (code, len) = host.literal_code(value as usize);
                send_bits_raw(st, code as u32, len as i32);
            } else {
                let code = host.length_code_of(value);
                let (c, len) = host.literal_code(code + 257);
                send_bits_raw(st, c as u32, len as i32);
                let extra = host.extra_lbits(code);
                let mut value = value;
                if extra != 0 {
                    value -= host.base_length(code);
                    send_bits_raw(st, value, extra);
                }
                let mut dist = dist - 1;
                let dcode = host.dist_code_of(dist);
                let (c, len) = host.distance_code(dcode);
                send_bits_raw(st, c as u32, len as i32);
                let extra = host.extra_dbits(dcode);
                if extra != 0 {
                    dist -= host.base_dist(dcode);
                    send_bits_raw(st, dist, extra);
                }
            }
            if i >= st.count as usize { break; }
        }
    }
    let (code, len) = host.literal_code(256);
    send_bits_raw(st, code as u32, len as i32);
    st.last_eob_len = len as i32;
}

// 0x00ba0cd0: _tr_align.
