// Table-driven decode helpers for the inflate port.
use crate::inflate::{InflateSeams, Mode, StreamState, TableKind, update_window, ORDER};
use crate::inflate_run::Ctx;

pub fn lenlens<S: InflateSeams>(seams: &mut S, st: &mut StreamState, cx: &mut Ctx) -> Result<bool, ()> {
    while st.have < st.ncode {
        if !cx.need(3) {
            return Err(());
        }
        st.lens[ORDER[st.have as usize]] = (cx.hold & 7) as u16;
        st.have += 1;
        cx.drop_bits(3);
    }
    while st.have < 19 {
        st.lens[ORDER[st.have as usize]] = 0;
        st.have += 1;
    }
    match seams.build_table(TableKind::Codes, &st.lens[..19], 19, 7) {
        Ok((table, bits)) => {
            st.lencode = table;
            st.lenbits = bits;
        }
        Err(_) => {
            st.msg = Some("invalid code lengths set");
            st.mode = Mode::Bad;
            return Ok(false);
        }
    }
    st.have = 0;
    st.mode = Mode::CodeLens;
    codelens(seams, st, cx)
}

pub fn codelens<S: InflateSeams>(seams: &mut S, st: &mut StreamState, cx: &mut Ctx) -> Result<bool, ()> {
    while st.have < st.nlen + st.ndist {
        let here = loop {
            let idx = (cx.hold & ((1u32 << st.lenbits) - 1)) as usize;
            let h = st.lencode[idx];
            if (h.bits as u32) <= cx.bits {
                break h;
            }
            if cx.have == 0 {
                return Err(());
            }
            cx.have -= 1;
            cx.hold += (cx.input[cx.in_pos] as u32) << cx.bits;
            cx.in_pos += 1;
            cx.bits += 8;
        };
        if here.val < 16 {
            if !cx.need(here.bits as u32) {
                return Err(());
            }
            cx.drop_bits(here.bits as u32);
            st.lens[st.have as usize] = here.val;
            st.have += 1;
        } else {
            let (len, copy): (u32, u32);
            if here.val == 16 {
                if !cx.need(here.bits as u32 + 2) {
                    return Err(());
                }
                cx.drop_bits(here.bits as u32);
                if st.have == 0 {
                    st.msg = Some("invalid bit length repeat");
                    st.mode = Mode::Bad;
                    return Ok(false);
                }
                len = st.lens[(st.have - 1) as usize] as u32;
                copy = 3 + (cx.hold & 3);
                cx.drop_bits(2);
            } else if here.val == 17 {
                if !cx.need(here.bits as u32 + 3) {
                    return Err(());
                }
                cx.drop_bits(here.bits as u32);
                len = 0;
                copy = 3 + (cx.hold & 7);
                cx.drop_bits(3);
            } else {
                if !cx.need(here.bits as u32 + 7) {
                    return Err(());
                }
                cx.drop_bits(here.bits as u32);
                len = 0;
                copy = 11 + (cx.hold & 127);
                cx.drop_bits(7);
            }
            if st.have + copy > st.nlen + st.ndist {
                st.msg = Some("invalid bit length repeat");
                st.mode = Mode::Bad;
                return Ok(false);
            }
            let mut c = copy;
            while c != 0 {
                st.lens[st.have as usize] = len as u16;
                st.have += 1;
                c -= 1;
            }
        }
    }
    let nlen = st.nlen as usize;
    let ndist = st.ndist as usize;
    match seams.build_table(TableKind::Lens, &st.lens[..nlen], nlen, 9) {
        Ok((table, bits)) => {
            st.lencode = table;
            st.lenbits = bits;
        }
        Err(_) => {
            st.msg = Some("invalid literal/lengths set");
            st.mode = Mode::Bad;
            return Ok(false);
        }
    }
    match seams.build_table(TableKind::Dists, &st.lens[nlen..nlen + ndist], ndist, 6) {
        Ok((table, bits)) => {
            st.distcode = table;
            st.distbits = bits;
        }
        Err(_) => {
            st.msg = Some("invalid distances set");
            st.mode = Mode::Bad;
            return Ok(false);
        }
    }
    st.mode = Mode::Len;
    Ok(true)
}

pub fn decode_len<S: InflateSeams>(_seams: &mut S, st: &mut StreamState, cx: &mut Ctx) -> Result<bool, ()> {
    let mut here = loop {
        let idx = (cx.hold & ((1u32 << st.lenbits) - 1)) as usize;
        let h = st.lencode[idx];
        if (h.bits as u32) <= cx.bits {
            break h;
        }
        if cx.have == 0 {
            return Err(());
        }
        cx.have -= 1;
        cx.hold += (cx.input[cx.in_pos] as u32) << cx.bits;
        cx.in_pos += 1;
        cx.bits += 8;
    };
    if here.op != 0 && (here.op & 0xf0) == 0 {
        let last = here;
        loop {
            let idx = (last.val as u32
                + (((cx.hold & ((1u32 << (last.bits as u32 + last.op as u32)) - 1))
                    >> last.bits))) as usize;
            here = st.lencode[idx];
            if (last.bits as u32 + here.bits as u32) <= cx.bits {
                break;
            }
            if cx.have == 0 {
                return Err(());
            }
            cx.have -= 1;
            cx.hold += (cx.input[cx.in_pos] as u32) << cx.bits;
            cx.in_pos += 1;
            cx.bits += 8;
        }
        cx.drop_bits(last.bits as u32);
    }
    cx.drop_bits(here.bits as u32);
    st.length = here.val as u32;
    if here.op == 0 {
        st.mode = Mode::Lit;
        return Ok(true);
    }
    if (here.op & 32) != 0 {
        st.mode = Mode::Type;
        return Ok(true);
    }
    if (here.op & 64) != 0 {
        st.msg = Some("invalid literal/length code");
        st.mode = Mode::Bad;
        return Ok(false);
    }
    st.extra = (here.op & 15) as u32;
    st.mode = Mode::LenExt;
    Ok(true)
}

pub fn decode_dist<S: InflateSeams>(_seams: &mut S, st: &mut StreamState, cx: &mut Ctx) -> Result<bool, ()> {
    let mut here = loop {
        let idx = (cx.hold & ((1u32 << st.distbits) - 1)) as usize;
        let h = st.distcode[idx];
        if (h.bits as u32) <= cx.bits {
            break h;
        }
        if cx.have == 0 {
            return Err(());
        }
        cx.have -= 1;
        cx.hold += (cx.input[cx.in_pos] as u32) << cx.bits;
        cx.in_pos += 1;
        cx.bits += 8;
    };
    if (here.op & 0xf0) == 0 {
        let last = here;
        loop {
            let idx = (last.val as u32
                + (((cx.hold & ((1u32 << (last.bits as u32 + last.op as u32)) - 1))
                    >> last.bits))) as usize;
            here = st.distcode[idx];
            if (last.bits as u32 + here.bits as u32) <= cx.bits {
                break;
            }
            if cx.have == 0 {
                return Err(());
            }
            cx.have -= 1;
            cx.hold += (cx.input[cx.in_pos] as u32) << cx.bits;
            cx.in_pos += 1;
            cx.bits += 8;
        }
        cx.drop_bits(last.bits as u32);
    }
    cx.drop_bits(here.bits as u32);
    if (here.op & 64) != 0 {
        st.msg = Some("invalid distance code");
        st.mode = Mode::Bad;
        return Ok(false);
    }
    st.offset = here.val as u32;
    st.extra = (here.op & 15) as u32;
    st.mode = Mode::DistExt;
    Ok(true)
}

pub fn do_match(st: &mut StreamState, cx: &mut Ctx) -> bool {
    if cx.left == 0 {
        return false;
    }
    let produced_total = cx.out.len();
    let mut copy = st.length;
    // Source selection mirrors the canon: window when offset exceeds the
    // bytes produced in this call, otherwise back-reference into output.
    let out_start_index = produced_total; // bytes in cx.out are this call's output
    let _ = out_start_index;
    if (st.offset as usize) > produced_total {
        // From window.
        let mut c = st.offset as usize - produced_total;
        if c > st.write as usize {
            c -= st.write as usize;
            let from_index = (st.wsize - c as u32) as usize;
            copy_from_window(st, cx, from_index, &mut copy);
        } else {
            let from_index = (st.write - c as u32) as usize;
            copy_from_window(st, cx, from_index, &mut copy);
        }
    } else {
        let mut from = produced_total - st.offset as usize;
        let mut c = copy;
        if c > cx.left {
            c = cx.left;
        }
        // Byte-at-a-time copy (overlap repeats), as the canon does.
        for _ in 0..c {
            let b = cx.out[from];
            cx.out.push(b);
            from += 1;
        }
        copy = c;
        cx.left -= c;
        st.length -= c;
        if st.length == 0 {
            st.mode = Mode::Len;
        }
        return true;
    }
    if st.length == 0 {
        st.mode = Mode::Len;
    }
    true
}

fn copy_from_window(st: &mut StreamState, cx: &mut Ctx, from_index: usize, copy: &mut u32) {
    if *copy > st.length {
        *copy = st.length;
    }
    if *copy > cx.left {
        *copy = cx.left;
    }
    let n = *copy as usize;
    let win = st.window.as_ref().unwrap();
    let wsize = st.wsize as usize;
    for i in 0..n {
        let b = win[(from_index + i) % wsize];
        cx.out.push(b);
    }
    cx.left -= *copy;
    st.length -= *copy;
}

pub fn finish<S: InflateSeams>(
    _seams: &mut S,
    st: &mut StreamState,
    cx: &mut Ctx,
    in_start: u32,
    out_start: u32,
    flush: i32,
    mut ret: i32,
) -> i32 {
    // inf_leave: save hold/bits (modelled in st), update window, totals.
    st.hold = cx.hold;
    st.bits = cx.bits;
    let produced = out_start - cx.left;
    let consumed = in_start - cx.have;
    if st.wsize != 0 || ((st.mode as u8) < (Mode::Check as u8) && produced != 0) {
        let slice = cx.out.clone();
        if update_window(st, &slice) != 0 {
            st.mode = Mode::Mem;
            return -4;
        }
    }
    st.total_in += consumed as u64;
    st.total_out += produced as u64;
    st.total += produced as u64;
    // Game variant: wrap checksum is zeroed on leave as in CHECK.
    if st.wrap != 0 && produced != 0 {
        st.adler = 0;
        st.check = 0;
    }
    st.data_type = (cx.bits as i32)
        + (if st.last { 64 } else { 0 })
        + (if st.mode == Mode::Type { 128 } else { 0 });
    if ((consumed == 0 && produced == 0) || flush == 4) && ret == 0 {
        ret = -5;
    }
    ret
}
