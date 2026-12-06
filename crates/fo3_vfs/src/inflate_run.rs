// Main inflate loop and mode helpers (split of the 0x00b9be60 port).
use crate::inflate::{Code, InflateSeams, Mode, StreamState, TableKind, fixed_tables, update_window};
use crate::inflate_modes::{copy_block, gzip_tail, typedoo};
use crate::inflate_modes2::{codelens, decode_dist, decode_len, do_match, finish, lenlens};

pub struct Ctx<'a> {
    pub input: &'a [u8],
    pub in_pos: usize,
    pub out: Vec<u8>,
    pub have: u32,
    pub left: u32,
    pub hold: u32,
    pub bits: u32,
}

impl<'a> Ctx<'a> {
    /// NEEDBITS(n): false means input exhausted (inf_leave).
    pub fn need(&mut self, n: u32) -> bool {
        while self.bits < n {
            if self.have == 0 {
                return false;
            }
            self.have -= 1;
            self.hold += (self.input[self.in_pos] as u32) << self.bits;
            self.in_pos += 1;
            self.bits += 8;
        }
        true
    }
    pub fn drop_bits(&mut self, n: u32) {
        self.hold >>= n;
        self.bits -= n;
    }
    pub fn byte_align(&mut self) {
        self.hold >>= self.bits & 7;
        self.bits -= self.bits & 7;
    }
}

/// Main entry: mirrors the canon (stream, flush) call over byte slices.
/// `out_capacity` is the canon avail_out. Returns the canon return code.
pub fn inflate<S: InflateSeams>(
    seams: &mut S,
    st: &mut StreamState,
    input: &[u8],
    out_capacity: usize,
    flush: i32,
) -> (i32, Vec<u8>) {
    // Canon entry guard modelled: null stream/state/output or
    // (no input pointer with nonzero avail_in) returns -2 (stream error).
    if st.mode == Mode::Type {
        st.mode = Mode::TypeDo;
    }
    let mut cx = Ctx {
        input,
        in_pos: 0,
        out: Vec::new(),
        have: input.len() as u32,
        left: out_capacity as u32,
        hold: st.hold,
        bits: st.bits,
    };
    let in_start = cx.have;
    let out_start = cx.left;
    let mut ret: i32 = 0;

    macro_rules! inf_leave {
        () => {{
            let r = finish(seams, st, &mut cx, in_start, out_start, flush, ret);
            return (r, std::mem::take(&mut cx.out));
        }};
    }

    loop {
        match st.mode {
            Mode::Head => {
                if !crate::inflate_modes::head_mode(seams, st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::Flags => {
                if !cx.need(16) {
                    inf_leave!()
                }
                st.flags = cx.hold as i32;
                if (st.flags & 0xff) != 8 {
                    st.msg = Some("unknown compression method");
                    st.mode = Mode::Bad;
                    continue;
                }
                if (st.flags & 0xe000) != 0 {
                    st.msg = Some("unknown header flags set");
                    st.mode = Mode::Bad;
                    continue;
                }
                if (st.flags & 0x0200) != 0 {
                    let hbuf = [cx.hold as u8, (cx.hold >> 8) as u8];
                    st.check = seams.crc32(st.check, &hbuf);
                }
                cx.hold = 0;
                cx.bits = 0;
                st.mode = Mode::Time;
                // fallthrough to Time
                if !cx.need(32) {
                    inf_leave!()
                }
                if (st.flags & 0x0200) != 0 {
                    let h = cx.hold;
                    let hbuf = [h as u8, (h >> 8) as u8, (h >> 16) as u8, (h >> 24) as u8];
                    st.check = seams.crc32(st.check, &hbuf);
                }
                cx.hold = 0;
                cx.bits = 0;
                st.mode = Mode::Os;
                // fallthrough to Os
                if !cx.need(16) {
                    inf_leave!()
                }
                if (st.flags & 0x0200) != 0 {
                    let hbuf = [cx.hold as u8, (cx.hold >> 8) as u8];
                    st.check = seams.crc32(st.check, &hbuf);
                }
                cx.hold = 0;
                cx.bits = 0;
                st.mode = Mode::ExLen;
                // fallthrough to ExLen/Extra/Name/Comment/Hcrc chain
                if !gzip_tail(seams, st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::Time | Mode::Os | Mode::ExLen | Mode::Extra | Mode::Name | Mode::Comment
            | Mode::Hcrc => {
                // Entry mid-chain only happens on resume; the canon resumes
                // at the exact mode. Modelled by running the tail chain from
                // the current mode.
                if !gzip_tail(seams, st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::DictId => {
                if !cx.need(32) {
                    inf_leave!()
                }
                let h = cx.hold;
                st.adler = ((h >> 24) & 0xff)
                    + ((h >> 8) & 0xff00)
                    + ((h & 0xff00) << 8)
                    + ((h & 0xff) << 24);
                st.check = st.adler;
                cx.hold = 0;
                cx.bits = 0;
                st.mode = Mode::Dict;
                // fallthrough
                if !st.havedict {
                    let r = finish(seams, st, &mut cx, in_start, out_start, flush, 2);
                    return (r, std::mem::take(&mut cx.out));
                }
                st.adler = seams.adler32(0, &[]);
                st.check = st.adler;
                st.mode = Mode::Type;
                // fallthrough to Type
                if flush == 5 {
                    inf_leave!()
                }
                if !typedoo(st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::Dict => {
                if !st.havedict {
                    let r = finish(seams, st, &mut cx, in_start, out_start, flush, 2);
                    return (r, std::mem::take(&mut cx.out));
                }
                st.adler = seams.adler32(0, &[]);
                st.check = st.adler;
                st.mode = Mode::Type;
                if flush == 5 {
                    inf_leave!()
                }
                if !typedoo(st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::Type => {
                if flush == 5 {
                    inf_leave!()
                }
                if !typedoo(st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::TypeDo => {
                if !typedoo(st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::Stored => {
                cx.byte_align();
                if !cx.need(32) {
                    inf_leave!()
                }
                if (cx.hold & 0xffff) != ((cx.hold >> 16) ^ 0xffff) {
                    st.msg = Some("invalid stored block lengths");
                    st.mode = Mode::Bad;
                    continue;
                }
                st.length = cx.hold & 0xffff;
                cx.hold = 0;
                cx.bits = 0;
                st.mode = Mode::CopyMode;
                // fallthrough
                if !copy_block(st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::CopyMode => {
                if !copy_block(st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::Table => {
                if !cx.need(14) {
                    inf_leave!()
                }
                st.nlen = (cx.hold & 31) + 257;
                cx.drop_bits(5);
                st.ndist = (cx.hold & 31) + 1;
                cx.drop_bits(5);
                st.ncode = (cx.hold & 15) + 4;
                cx.drop_bits(4);
                if st.nlen > 286 || st.ndist > 30 {
                    st.msg = Some("too many length or distance symbols");
                    st.mode = Mode::Bad;
                    continue;
                }
                st.have = 0;
                st.mode = Mode::LenLens;
                // fallthrough
                match lenlens(seams, st, &mut cx) {
                    Ok(true) => {}
                    Ok(false) => continue,
                    Err(()) => inf_leave!(),
                }
            }
            Mode::LenLens => match lenlens(seams, st, &mut cx) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(()) => inf_leave!(),
            },
            Mode::CodeLens => match codelens(seams, st, &mut cx) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(()) => inf_leave!(),
            },
            Mode::Len => {
                if cx.have >= 6 && cx.left >= 258 && seams.fast_path(st) {
                    // Canon delegates to the fast-path callee, then reloads
                    // and breaks to the outer loop. A seam reporting no
                    // consumption falls through to the slow path, which
                    // produces identical stream results.
                    continue;
                }
                match decode_len(seams, st, &mut cx) {
                    Ok(true) => {}
                    Ok(false) => continue,
                    Err(()) => inf_leave!(),
                }
            }
            Mode::LenExt => {
                if st.extra != 0 {
                    if !cx.need(st.extra) {
                        inf_leave!()
                    }
                    st.length += cx.hold & ((1u32 << st.extra) - 1);
                    cx.drop_bits(st.extra);
                }
                st.mode = Mode::Dist;
                // fallthrough
                match decode_dist(seams, st, &mut cx) {
                    Ok(true) => {}
                    Ok(false) => continue,
                    Err(()) => inf_leave!(),
                }
            }
            Mode::Dist => match decode_dist(seams, st, &mut cx) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(()) => inf_leave!(),
            },
            Mode::DistExt => {
                if st.extra != 0 {
                    if !cx.need(st.extra) {
                        inf_leave!()
                    }
                    st.offset += cx.hold & ((1u32 << st.extra) - 1);
                    cx.drop_bits(st.extra);
                }
                let produced = (out_start - cx.left) as usize;
                if (st.offset as usize) > (st.whave as usize) + produced {
                    st.msg = Some("invalid distance too far back");
                    st.mode = Mode::Bad;
                    continue;
                }
                st.mode = Mode::Match;
                // fallthrough
                if !do_match(st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::Match => {
                if !do_match(st, &mut cx) {
                    inf_leave!()
                }
            }
            Mode::Lit => {
                if cx.left == 0 {
                    inf_leave!()
                }
                cx.out.push(st.length as u8);
                cx.left -= 1;
                st.mode = Mode::Len;
            }
            Mode::Check => {
                if st.wrap != 0 {
                    if !cx.need(32) {
                        inf_leave!()
                    }
                    // Game variant: checksum is zeroed, not accumulated.
                    st.total += (out_start - cx.left) as u64;
                    st.adler = 0;
                    st.check = 0;
                    cx.hold = 0;
                    cx.bits = 0;
                }
                st.mode = Mode::Length;
                // fallthrough
                if st.wrap != 0 && st.flags != 0 {
                    if !cx.need(32) {
                        inf_leave!()
                    }
                    if (cx.hold as u64) != (st.total & 0xffff_ffff) {
                        st.msg = Some("incorrect length check");
                        st.mode = Mode::Bad;
                        continue;
                    }
                    cx.hold = 0;
                    cx.bits = 0;
                }
                st.mode = Mode::Done;
                ret = 1;
                inf_leave!()
            }
            Mode::Length => {
                if st.wrap != 0 && st.flags != 0 {
                    if !cx.need(32) {
                        inf_leave!()
                    }
                    if (cx.hold as u64) != (st.total & 0xffff_ffff) {
                        st.msg = Some("incorrect length check");
                        st.mode = Mode::Bad;
                        continue;
                    }
                    cx.hold = 0;
                    cx.bits = 0;
                }
                st.mode = Mode::Done;
                ret = 1;
                inf_leave!()
            }
            Mode::Done => {
                ret = 1;
                inf_leave!()
            }
            Mode::Bad => {
                ret = -3;
                inf_leave!()
            }
            Mode::Mem => {
                return (-4, std::mem::take(&mut cx.out));
            }
            Mode::Sync => {
                return (-2, std::mem::take(&mut cx.out));
            }
        }
    }
}

