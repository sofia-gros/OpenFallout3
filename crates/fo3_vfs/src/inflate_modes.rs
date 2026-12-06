// Mode helper functions for the inflate port (split of the 0x00b9be60 port).
use crate::inflate::{InflateSeams, Mode, StreamState, TableKind, fixed_tables, update_window};
use crate::inflate_run::Ctx;
pub use crate::inflate::Code;

/// TYPE/TYPEDO body. Returns false on input exhaustion (inf_leave).
pub fn typedoo(st: &mut StreamState, cx: &mut Ctx) -> bool {
    if st.mode == Mode::Type && st.last {
        cx.byte_align();
        st.mode = Mode::Check;
        return true;
    }
    if st.mode == Mode::Type {
        // TYPE with flush==5 handled by caller; plain TYPE falls into TYPEDO.
    }
    if st.last {
        cx.byte_align();
        st.mode = Mode::Check;
        return true;
    }
    if !cx.need(3) {
        return false;
    }
    st.last = (cx.hold & 1) != 0;
    cx.drop_bits(1);
    match cx.hold & 3 {
        0 => {
            st.mode = Mode::Stored;
        }
        1 => {
            fixed_tables(st);
            st.mode = Mode::Len;
        }
        2 => {
            st.mode = Mode::Table;
        }
        _ => {
            st.msg = Some("invalid block type");
            st.mode = Mode::Bad;
        }
    }
    cx.drop_bits(2);
    true
}

pub fn copy_block(st: &mut StreamState, cx: &mut Ctx) -> bool {
    let mut copy = st.length;
    if copy != 0 {
        if copy > cx.have {
            copy = cx.have;
        }
        if copy > cx.left {
            copy = cx.left;
        }
        if copy == 0 {
            return false;
        }
        let start = cx.in_pos;
        cx.out.extend_from_slice(&cx.input[start..start + copy as usize]);
        cx.have -= copy;
        cx.in_pos += copy as usize;
        cx.left -= copy;
        st.length -= copy;
        return true;
    }
    st.mode = Mode::Type;
    true
}

/// gzip header tail: EXLEN..HCRC. Returns false on input exhaustion.
pub fn gzip_tail<S: InflateSeams>(seams: &mut S, st: &mut StreamState, cx: &mut Ctx) -> bool {
    // EXLEN
    if st.mode == Mode::ExLen || st.mode == Mode::Time || st.mode == Mode::Os || st.mode == Mode::Flags {
        if (st.flags & 0x0400) != 0 {
            if !cx.need(16) {
                return false;
            }
            st.length = cx.hold;
            if (st.flags & 0x0200) != 0 {
                let hbuf = [cx.hold as u8, (cx.hold >> 8) as u8];
                st.check = seams.crc32(st.check, &hbuf);
            }
            cx.hold = 0;
            cx.bits = 0;
        }
        st.mode = Mode::Extra;
    }
    if st.mode == Mode::Extra {
        if (st.flags & 0x0400) != 0 {
            let mut copy = st.length;
            if copy > cx.have {
                copy = cx.have;
            }
            if copy != 0 {
                if (st.flags & 0x0200) != 0 {
                    let seg = &cx.input[cx.in_pos..cx.in_pos + copy as usize];
                    st.check = seams.crc32(st.check, seg);
                }
                cx.have -= copy;
                cx.in_pos += copy as usize;
                st.length -= copy;
            }
            if st.length != 0 {
                return false;
            }
        }
        st.mode = Mode::Name;
    }
    if st.mode == Mode::Name {
        if (st.flags & 0x0800) != 0 {
            if cx.have == 0 {
                return false;
            }
            let mut copy = 0u32;
            let mut len: u32;
            loop {
                len = cx.input[cx.in_pos + copy as usize] as u32;
                copy += 1;
                if !(len != 0 && copy < cx.have) {
                    break;
                }
            }
            if (st.flags & 0x2000) != 0 {
                // Canon tests 0x2000 here (not 0x0200) for NAME/COMMENT.
                let seg = &cx.input[cx.in_pos..cx.in_pos + copy as usize];
                st.check = seams.crc32(st.check, seg);
            }
            cx.have -= copy;
            cx.in_pos += copy as usize;
            if len != 0 {
                return false;
            }
        }
        st.mode = Mode::Comment;
    }
    if st.mode == Mode::Comment {
        if (st.flags & 0x1000) != 0 {
            if cx.have == 0 {
                return false;
            }
            let mut copy = 0u32;
            let mut len: u32;
            loop {
                len = cx.input[cx.in_pos + copy as usize] as u32;
                copy += 1;
                if !(len != 0 && copy < cx.have) {
                    break;
                }
            }
            if (st.flags & 0x2000) != 0 {
                let seg = &cx.input[cx.in_pos..cx.in_pos + copy as usize];
                st.check = seams.crc32(st.check, seg);
            }
            cx.have -= copy;
            cx.in_pos += copy as usize;
            if len != 0 {
                return false;
            }
        }
        st.mode = Mode::Hcrc;
    }
    // HCRC
    if (st.flags & 0x0200) != 0 {
        if !cx.need(16) {
            return false;
        }
        if (cx.hold as u64) != (st.check as u64 & 0xffff) {
            st.msg = Some("header crc mismatch");
            st.mode = Mode::Bad;
            return true;
        }
        cx.hold = 0;
        cx.bits = 0;
    }
    st.adler = seams.crc32(0, &[]);
    st.check = st.adler;
    st.mode = Mode::Type;
    true
}


/// HEAD mode body. Returns false on input exhaustion (inf_leave).
pub fn head_mode<S: InflateSeams>(seams: &mut S, st: &mut StreamState, cx: &mut Ctx) -> bool {
    if st.wrap == 0 {
        st.mode = Mode::TypeDo;
        return true;
    }
    if !cx.need(16) {
        return false;
    }
    if (st.wrap & 2) != 0 && cx.hold == 0x8b1f {
        st.check = seams.crc32(0, &[]);
        let hbuf = [cx.hold as u8, (cx.hold >> 8) as u8];
        st.check = seams.crc32(st.check, &hbuf);
        cx.hold = 0;
        cx.bits = 0;
        st.mode = Mode::Flags;
        return true;
    }
    st.flags = 0;
    if (st.wrap & 1) == 0 || ((((cx.hold & 0xff) << 8) + (cx.hold >> 8)) % 31) != 0 {
        st.msg = Some("incorrect header check");
        st.mode = Mode::Bad;
        return true;
    }
    if (cx.hold & 0xf) != 8 {
        st.msg = Some("unknown compression method");
        st.mode = Mode::Bad;
        return true;
    }
    cx.drop_bits(4);
    if ((cx.hold & 0xf) + 8) > st.wbits {
        st.msg = Some("invalid window size");
        st.mode = Mode::Bad;
        return true;
    }
    st.adler = seams.adler32(0, &[]);
    st.check = st.adler;
    st.mode = if cx.hold & 0x200 != 0 { Mode::DictId } else { Mode::Type };
    cx.hold = 0;
    cx.bits = 0;
    true
}
