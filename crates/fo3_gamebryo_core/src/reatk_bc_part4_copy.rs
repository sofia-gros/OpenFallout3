//! Reader callbacks and checked copy / fill helpers. Each helper
//! forwards to the callee seam with the exact argument order of the
//! original; tag arguments of the original templates carry no
//! runtime value and are represented by the seam choice itself.

// ---- reader callback (ledger S023:242) ----

/// Trace: a zero size returns 0 without reading. Otherwise the
/// reader seam reads (data, size) and its result is kept; when an
/// extra block is present, the decode seam is called with
/// (data, size, extra, extra_arg); the read result is returned.
pub fn reader_callback(
    data: &mut [u8],
    size: u32,
    extra: Option<usize>,
    extra_arg: usize,
    read: fn(&mut [u8], u32) -> i32,
    decode: fn(&[u8], u32, usize, usize),
) -> i32 {
    if size == 0 {
        return 0;
    }
    let result = read(data, size);
    if let Some(e) = extra {
        decode(data, size, e, extra_arg);
    }
    result
}

// ---- reader loop (ledger S023:546) ----

/// Reader state for the chunked read loop; the chunk seam is a
/// function pointer so tests can script its returns.
pub struct ChunkReader {
    /// Chunk seam: (reader, data offset, remaining, 0, 2, 1, out)
    /// returning the number of units consumed.
    pub chunk: fn(&mut ChunkReader, usize, u32, i32, i32, i32, &mut u32) -> u32,
    pub script: Vec<u32>,
    pub calls: Vec<(usize, u32, i32, i32, i32)>,
}

/// Read-loop trace: starting with sum = 0 and the data cursor at the
/// start, while sum <= length: call the chunk seam with
/// (cursor, length - sum, 0, 2, 1, &mut out), add its return to sum
/// and advance the cursor by it; when a call returns zero, length is
/// set to zero (which ends the loop unless sum is also zero — the
/// original would then spin, an unbounded case not exercised here).
/// Returns sum. The data buffer itself is represented by the cursor
/// offset, as the seam owns the actual transfer.
pub fn reader_read_loop(reader: &mut ChunkReader, data_len: u32, mut length: u32) -> u32 {
    let _ = data_len;
    let mut cur: u32;
    let mut sum: u32 = 0;
    let mut out_tmp: u32 = 0;
    let mut cursor: usize = 0;
    while sum <= length {
        cur = (reader.chunk)(reader, cursor, length - sum, 0, 2, 1, &mut out_tmp);
        sum += cur;
        cursor += cur as usize;
        if cur == 0 {
            length = 0;
        }
    }
    sum
}

// ---- checked copy forwards (ledger S023:569, S023:589) ----

/// Six-byte record used by the second checked copy.
pub type Record6 = [u8; 6];

/// Trace (both forwards): return the copy seam's result, called
/// with the checked forms of (first..last, dest) — in this model
/// the slices themselves — unchanged.
pub fn checked_copy<T: Copy>(
    first: &[T],
    dest: &mut [T],
    copy: fn(&[T], &mut [T]) -> usize,
) -> usize {
    copy(first, dest)
}

/// Allocator-method checked copy (ledger S023:572): forwards
/// (first..last, dest) plus the allocator token to the copy seam
/// and returns its result.
pub fn checked_copy_with_alloc<T: Copy>(
    first: &[T],
    dest: &mut [T],
    alloc_token: usize,
    copy: fn(&[T], &mut [T], usize) -> usize,
) -> usize {
    copy(first, dest, alloc_token)
}

// ---- backward byte copy (ledger S023:576) ----

/// Trace: count = last - first; head = dest - count; only when
/// count > 0 the copy seam is called with (head, count, first,
/// count); head is returned either way. Indices are positions in
/// `buf`, which the seam copies within.
pub fn copy_backward(
    buf: &mut [u8],
    first: usize,
    last: usize,
    dest: usize,
    copy: fn(&mut [u8], usize, usize, usize, usize),
) -> usize {
    let count = last as i64 - first as i64;
    let head = (dest as i64 - count) as usize;
    if count > 0 {
        copy(buf, head, count as usize, first, count as usize);
    }
    head
}

/// The default copy seam: a forward element copy of `count` bytes
/// from `src` to `dst` inside one buffer (the original calls a
/// checked memory-copy entry with those arguments).
pub fn default_byte_copy(buf: &mut [u8], dst: usize, count: usize, src: usize, _n: usize) {
    buf.copy_within(src..src + count, dst);
}

// ---- uninitialised fill (ledger S023:581) ----

/// A 64-byte element.
pub type FillElem = [u32; 16];

/// Fill trace: walk from the first element while n > 0, decrementing
/// n and advancing after each construct-seam call. If a construct
/// call panics, every element constructed so far is destroyed in
/// order through the destroy seam and the panic propagates —
/// matching the original's catch-and-rethrow.
pub fn uninit_fill(
    elems: &mut [FillElem],
    n: usize,
    value: &FillElem,
    construct: fn(&mut FillElem, &FillElem),
    destroy: fn(&mut FillElem),
) {
    let mut first = 0usize;
    let mut remaining = n;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        while remaining > 0 {
            construct(&mut elems[first], value);
            remaining -= 1;
            first += 1;
        }
    }));
    if let Err(payload) = result {
        let mut next = 0usize;
        while next != first {
            destroy(&mut elems[next]);
            next += 1;
        }
        std::panic::resume_unwind(payload);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
    fn take() -> Vec<String> {
        std::mem::take(&mut *LOG.lock().unwrap())
    }
    fn log(s: String) {
        LOG.lock().unwrap().push(s);
    }

    #[test]
    fn callback_paths() {
        take();
        fn read(_: &mut [u8], n: u32) -> i32 {
            log(format!("read:{n}"));
            7
        }
        fn decode(_: &[u8], n: u32, e: usize, a: usize) {
            log(format!("decode:{n}:{e}:{a}"));
        }
        let mut buf = [0u8; 8];
        assert_eq!(reader_callback(&mut buf, 0, Some(1), 2, read, decode), 0);
        assert!(take().is_empty());
        assert_eq!(reader_callback(&mut buf, 4, None, 2, read, decode), 7);
        assert_eq!(take(), vec!["read:4"]);
        assert_eq!(reader_callback(&mut buf, 4, Some(0xE), 0xA6, read, decode), 7);
        assert_eq!(take(), vec!["read:4", "decode:4:14:166"]);
    }

    fn scripted_chunk(
        r: &mut ChunkReader,
        off: usize,
        rem: u32,
        a: i32,
        b: i32,
        c: i32,
        out: &mut u32,
    ) -> u32 {
        r.calls.push((off, rem, a, b, c));
        *out = 0;
        if r.script.is_empty() {
            0
        } else {
            r.script.remove(0)
        }
    }

    #[test]
    fn read_loop_script() {
        let mut r = ChunkReader { chunk: scripted_chunk, script: vec![3, 2, 0], calls: vec![] };
        let sum = reader_read_loop(&mut r, 10, 10);
        assert_eq!(sum, 5);
        assert_eq!(
            r.calls,
            vec![(0, 10, 0, 2, 1), (3, 7, 0, 2, 1), (5, 5, 0, 2, 1)]
        );
    }

    #[test]
    fn read_loop_full_consumption() {
        // returns exactly the remaining amount: sum becomes 10,
        // loop condition 10 <= 10 still holds, next call gets 0
        // remaining and returns 0, which zeroes the length and ends.
        let mut r = ChunkReader { chunk: scripted_chunk, script: vec![10, 0], calls: vec![] };
        assert_eq!(reader_read_loop(&mut r, 10, 10), 10);
        assert_eq!(r.calls.len(), 2);
        assert_eq!(r.calls[1], (10, 0, 0, 2, 1));
    }

    #[test]
    fn checked_copy_forwards() {
        fn copy(first: &[u32], dest: &mut [u32]) -> usize {
            dest[..first.len()].copy_from_slice(first);
            first.len()
        }
        let mut dest = [0u32; 3];
        assert_eq!(checked_copy(&[9, 8, 7], &mut dest, copy), 3);
        assert_eq!(dest, [9, 8, 7]);
        fn copy6(first: &[Record6], dest: &mut [Record6]) -> usize {
            dest[..first.len()].copy_from_slice(first);
            42
        }
        let mut dest6 = [[0u8; 6]; 2];
        assert_eq!(checked_copy(&[[1u8; 6], [2u8; 6]], &mut dest6, copy6), 42);
        assert_eq!(dest6, [[1u8; 6], [2u8; 6]]);
        fn copy_alloc(first: &[u32], dest: &mut [u32], tok: usize) -> usize {
            log(format!("alloc:{tok}:{}", first.len()));
            dest[..first.len()].copy_from_slice(first);
            tok
        }
        let mut d3 = [0u32; 1];
        assert_eq!(checked_copy_with_alloc(&[5], &mut d3, 77, copy_alloc), 77);
        assert_eq!(take(), vec!["alloc:77:1"]);
    }

    #[test]
    fn backward_copy_cases() {
        let mut buf = *b"0123456789";
        // copy "234" (first 2..5) to dest 8 -> head = 8-3 = 5
        let head = copy_backward(&mut buf, 2, 5, 8, default_byte_copy);
        assert_eq!(head, 5);
        assert_eq!(&buf, b"0123423489");
        // count == 0: no copy, returns dest
        let head2 = copy_backward(&mut buf, 4, 4, 9, default_byte_copy);
        assert_eq!(head2, 9);
        assert_eq!(&buf, b"0123423489");
    }

    #[test]
    fn fill_success_and_panic_cleanup() {
        take();
        fn construct(dst: &mut FillElem, v: &FillElem) {
            *dst = *v;
            log("ctor".into());
        }
        fn destroy(e: &mut FillElem) {
            *e = [0; 16];
            log("dtor".into());
        }
        let val = [3u32; 16];
        let mut elems = [[0u32; 16]; 3];
        uninit_fill(&mut elems, 3, &val, construct, destroy);
        assert_eq!(elems, [val; 3]);
        assert_eq!(take(), vec!["ctor", "ctor", "ctor"]);

        static COUNT: Mutex<usize> = Mutex::new(0);
        fn flaky(dst: &mut FillElem, v: &FillElem) {
            let mut c = COUNT.lock().unwrap();
            *c += 1;
            if *c == 3 {
                panic!("boom");
            }
            *dst = *v;
            log("ctor".into());
        }
        *COUNT.lock().unwrap() = 0;
        let mut elems2 = [[0u32; 16]; 4];
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            uninit_fill(&mut elems2, 4, &val, flaky, destroy);
        }));
        assert!(r.is_err());
        // two constructed, then both destroyed in order
        assert_eq!(take(), vec!["ctor", "ctor", "dtor", "dtor"]);
        assert_eq!(elems2[0], [0; 16]);
        assert_eq!(elems2[1], [0; 16]);
    }
}
