use fo3_vfs::inflate::{Code, InflateSeams, Mode, StreamState, TableKind};

// ---------- Inflate ----------
struct InflateDouble {
    crc_inputs: Vec<Vec<u8>>,
    builder_error: bool,
    fast_calls: u32,
}
fn crc32_std(mut crc: u32, buf: &[u8]) -> u32 {
    crc = !crc;
    for &b in buf {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB88320 } else { crc >> 1 };
        }
    }
    !crc
}
fn adler32_std(mut a: u32, buf: &[u8]) -> u32 {
    let (mut s1, mut s2) = (a & 0xffff, (a >> 16) & 0xffff);
    if buf.is_empty() && a == 0 {
        return 1;
    }
    for &b in buf {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}
impl InflateSeams for InflateDouble {
    fn crc32(&mut self, crc: u32, buf: &[u8]) -> u32 {
        self.crc_inputs.push(buf.to_vec());
        crc32_std(crc, buf)
    }
    fn adler32(&mut self, a: u32, buf: &[u8]) -> u32 {
        adler32_std(a, buf)
    }
    fn build_table(&mut self, _k: TableKind, _l: &[u16], _n: usize, _r: u32) -> Result<(Vec<Code>, u32), i32> {
        if self.builder_error {
            Err(1)
        } else {
            Err(1) // dynamic success path not exercised in this lane's tests
        }
    }
    fn fast_path(&mut self, _st: &mut StreamState) -> bool {
        self.fast_calls += 1;
        false
    }
}
fn run(wrap: i32, input: &[u8], cap: usize) -> (i32, Vec<u8>, StreamState, InflateDouble) {
    let mut seams = InflateDouble { crc_inputs: vec![], builder_error: false, fast_calls: 0 };
    let mut st = StreamState::new(wrap, 15);
    let (ret, out) = fo3_vfs::inflate::inflate(&mut seams, &mut st, input, cap, 0);
    (ret, out, st, seams)
}

#[test]
fn t_inflate_stored_raw() {
    let input: [u8; 23] = [1, 18, 0, 237, 255, 104, 101, 108, 108, 111, 32, 115, 116, 111, 114, 101, 100, 32, 119, 111, 114, 108, 100];
    let (ret, out, st, _) = run(0, &input, 258);
    assert_eq!(ret, 1);
    assert_eq!(out, b"hello stored world");
    assert_eq!(st.mode, Mode::Done);
}

#[test]
fn t_inflate_fixed_literals_and_match() {
    let input: [u8; 7] = [75, 76, 74, 78, 68, 69, 0];
    let (ret, out, _, _) = run(0, &input, 258);
    assert_eq!(ret, 1);
    assert_eq!(out, b"abcabcabcabcabcabc");
    let input2: [u8; 5] = [75, 76, 196, 7, 0];
    let (ret2, out2, _, _) = run(0, &input2, 258);
    assert_eq!(ret2, 1);
    assert_eq!(out2, vec![b'a'; 30]);
}

#[test]
fn t_inflate_zlib_header_stored() {
    let input: [u8; 13] = [120, 1, 1, 2, 0, 253, 255, 104, 105, 1, 59, 0, 210];
    let (ret, out, _, _) = run(1, &input, 258);
    assert_eq!(ret, 1);
    assert_eq!(out, b"hi");
}

#[test]
fn t_inflate_bad_header_check() {
    // hold = 0x0278: ((0x78 << 8) + 0x02) % 31 == 1 -> header check fails.
    let (ret, _out, st, _) = run(1, &[0x78, 0x02], 258);
    assert_eq!(ret, -3);
    assert_eq!(st.msg, Some("incorrect header check"));
    // hold = 0 passes % 31, then method 0 != 8 fails.
    let (ret2, _o2, st2, _) = run(1, &[0x00, 0x00], 258);
    assert_eq!(ret2, -3);
    assert_eq!(st2.msg, Some("unknown compression method"));
}

#[test]
fn t_inflate_too_many_symbols() {
    let (ret, _out, st, _) = run(0, &[244, 0, 0], 258);
    assert_eq!(ret, -3);
    assert_eq!(st.msg, Some("too many length or distance symbols"));
}

#[test]
fn t_inflate_gzip_magic_goes_flags() {
    // gzip magic + method 8 + no flags, then zeros for time/os; header only:
    // stream ends during EXTRA/NAME chain -> buffer error -5, mode Type reached
    // only after HCRC; with FHCRC unset it reaches Type then needs block bits.
    let input: [u8; 10] = [0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0];
    let (ret, _out, st, seams) = run(3, &input, 258);
    assert_eq!(seams.crc_inputs[0], Vec::<u8>::new());
    assert_eq!(seams.crc_inputs[1], vec![0x1f, 0x8b]); // LE byte order of magic
    // Canon inf_leave: input was consumed, so ret stays 0 (not BUF_ERROR).
    assert_eq!(ret, 0);
    let _ = st;
}

#[test]
fn t_fixed_tables_spot_check() {
    use fo3_vfs::fixed_tables::{DISTFIX, LENFIX};
    assert_eq!(LENFIX[0], (96, 7, 0));
    assert_eq!(DISTFIX[0], (16, 5, 1));
    assert_eq!(DISTFIX[31], (64, 5, 0));
    assert!(LENFIX.iter().any(|&e| e == (16, 8, 258)));
}
