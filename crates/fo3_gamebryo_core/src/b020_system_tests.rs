use crate::b020_system::*;

struct FakeFile {
    pos: i64,
    len: i64,
}
impl FileOps for FakeFile {
    fn tell(&mut self) -> i64 {
        self.pos
    }
    fn seek(&mut self, offset: i64, whence: i32) -> i32 {
        self.pos = match whence {
            0 => offset,
            1 => self.pos + offset,
            _ => self.len + offset,
        };
        0
    }
}

/// ファイルサイズ: 現在位置 3、長さ 10 のとき 10 を返し位置は戻る。
#[test]
fn file_size_restores_position() {
    let mut f = FakeFile { pos: 3, len: 10 };
    assert_eq!(get_file_size(&mut f), 10);
    assert_eq!(f.pos, 3);
}

/// フラッシュ: 書き出し量不足なら正常フラグが落ちて偽を返す。
#[test]
fn flush_failure_marks_bad() {
    let mut s = FileStreamState {
        total_file_size: 0,
        mode: 1,
        file: Some(1),
        good: true,
        buffer_alloc_size: 8,
        buffer_read_size: 0,
        pos: 4,
        buffer: Some(2),
        stream_flags: 0,
    };
    assert!(!file_stream_flush(&mut s, &|_, _, _| 3));
    assert!(!s.good);
}

/// 読み取りモードのフラッシュは読み取り済みサイズを 0 にする。
#[test]
fn flush_read_mode_clears_read_size() {
    let mut s = FileStreamState {
        total_file_size: 0,
        mode: 0,
        file: Some(1),
        good: true,
        buffer_alloc_size: 8,
        buffer_read_size: 6,
        pos: 2,
        buffer: Some(2),
        stream_flags: 0,
    };
    assert!(file_stream_flush(&mut s, &|_, _, _| 0));
    assert_eq!(s.buffer_read_size, 0);
    assert_eq!(s.pos, 0);
}

/// 行読み取り: "a\r\nb" は 'a' までで止まり、戻り値は 3。
#[test]
fn read_line_stops_at_newline() {
    let input = [b'a', b'\r', b'\n', b'b'];
    let mut idx = 0usize;
    let mut out = [0u8; 16];
    let n = read_line(&mut out, 16, &mut || {
        let c = input[idx];
        idx += 1;
        (1, c)
    });
    assert_eq!(n, 3);
    assert_eq!(out[0], b'a');
    assert_eq!(out[1], 0);
}

/// メモリ書き込み: 容量 4・位置 4・有効長 4 へ 2 バイト書くと
/// 容量は 8 へ倍増し、有効長は 6 になる。
#[test]
fn mem_write_doubles_capacity() {
    let mut s = MemStream {
        buffer: vec![1, 2, 3, 4],
        pos: 4,
        length: 4,
        read_only: false,
        swap_read: false,
        swap_write: false,
    };
    assert_eq!(mem_stream_write(&mut s, &[9, 8]), 2);
    assert_eq!(s.capacity(), 8);
    assert_eq!(s.length, 6);
    assert_eq!(&s.buffer[4..6], &[9, 8]);
}

/// メモリ書き込み: 大きな要求では有効長＋要求量まで広がる。
#[test]
fn mem_write_grows_to_fit() {
    let mut s = MemStream {
        buffer: vec![0; 4],
        pos: 4,
        length: 4,
        read_only: false,
        swap_read: false,
        swap_write: false,
    };
    assert_eq!(mem_stream_write(&mut s, &[0; 10]), 10);
    assert_eq!(s.capacity(), 14);
    assert_eq!(s.length, 14);
}

/// 読み取り専用なら書き込みは 0 を返す。
#[test]
fn mem_write_read_only() {
    let mut s = MemStream { read_only: true, ..Default::default() };
    assert_eq!(mem_stream_write(&mut s, &[1]), 0);
}

/// 相対シークは容量範囲内でのみ動く。
#[test]
fn mem_seek_relative_bounds() {
    let mut s = MemStream { buffer: vec![0; 10], pos: 3, length: 10, ..Default::default() };
    mem_stream_seek_relative(&mut s, 4);
    assert_eq!(s.pos, 7);
    mem_stream_seek_relative(&mut s, 3);
    assert_eq!(s.pos, 7);
    mem_stream_seek_relative(&mut s, -8);
    assert_eq!(s.pos, 7);
}

/// 読み取りは残量へ丸められる。
#[test]
fn mem_read_clamps_to_available() {
    let mut s = MemStream {
        buffer: vec![5, 6, 7],
        pos: 1,
        length: 3,
        read_only: false,
        swap_read: false,
        swap_write: false,
    };
    let mut dest = [0u8; 8];
    assert_eq!(mem_stream_read(&mut s, &mut dest, 8), 2);
    assert_eq!(&dest[..2], &[6, 7]);
    assert_eq!(s.pos, 3);
}
