//! Seventeenth group: the stream token reader (00a4a360) with a
//! concrete mark/rewind stream model.

/// A byte stream with mark/rewind, modelling the canon reader:
/// setMark records the position, rewindToMark returns to it, skip
/// and read advance.
pub struct TokenStream {
    pub bytes: Vec<u8>,
    pub pos: usize,
    mark: usize,
}

impl TokenStream {
    pub fn new(bytes: Vec<u8>) -> Self {
        TokenStream { bytes, pos: 0, mark: 0 }
    }

    fn set_mark(&mut self) {
        self.mark = self.pos;
    }

    fn rewind_to_mark(&mut self) {
        self.pos = self.mark;
    }

    fn read(&mut self, n: usize) -> &[u8] {
        let start = self.pos;
        let end = (self.pos + n).min(self.bytes.len());
        self.pos = end;
        &self.bytes[start..end]
    }

    fn skip(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.bytes.len());
    }

    fn read_char(&mut self) -> i32 {
        if self.pos >= self.bytes.len() {
            return -1;
        }
        let c = self.bytes[self.pos] as i32;
        self.pos += 1;
        c
    }
}

fn is_space(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\r' || c == b'\n'
}

fn skip_whitespace(stream: &mut TokenStream) {
    loop {
        stream.set_mark();
        let chunk = stream.read(64).to_vec();
        let n = chunk.len();
        let mut done = false;
        for (i, c) in chunk.iter().enumerate() {
            if !is_space(*c) {
                stream.rewind_to_mark();
                stream.skip(i);
                done = true;
                break;
            }
        }
        if done || n == 0 {
            return;
        }
    }
}

/// 00a4a360: extracts the next token: whitespace is skipped in
/// marked 64-byte chunks, then characters accumulate until
/// whitespace or end of stream; the stream rewinds to the mark
/// taken before the final character; the token (with its
/// terminator) is assigned to the output string.
pub fn read_token(stream: &mut TokenStream) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::new();
    skip_whitespace(stream);
    stream.set_mark();
    let mut c = stream.read_char();
    while c != -1 && !is_space(c as u8) {
        buf.push(c as u8);
        stream.set_mark();
        c = stream.read_char();
    }
    stream.rewind_to_mark();
    buf.push(0);
    // The string assignment copies the buffer including its
    // terminator; an empty token still yields one zero byte.
    buf
}
