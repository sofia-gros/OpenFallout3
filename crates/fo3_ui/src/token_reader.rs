//! Token-stream reader for INI-style text, matching the original game's
//! stream reader element for element.
//!
//! The original does not parse a whole INI document up front for this
//! layer: it walks a character stream with a peek protocol. A read is
//! bracketed by a prepare step that remembers the current position and a
//! reset step that returns to it, and a successful parse then advances
//! past exactly the characters it consumed. The typed readers in this
//! module all sit on that one stream and share its single core integer
//! parser, including its quirks:
//!
//! - Radix selection: a `0x`/`0X` prefix followed by a hex digit selects
//!   base 16, a leading `0` followed by a digit selects base 8, anything
//!   else is base 10.
//! - The hex digit tests are strict inequalities: the condition is
//!   `> 'A'` (and `> 'a'`), so the letters `A` and `a` themselves are NOT
//!   accepted as hex digits and terminate the parse. Uppercase `B`..=`F`
//!   convert by subtracting `'7'`, lowercase `b`..=`f` by subtracting
//!   `'W'`.
//! - The float reader accepts digits, signs, `E`/`e`, `.` and `,`, and
//!   rewrites both `.` and `,` to `.` before converting; a token that
//!   does not start with a digit, sign, `.` or `,` yields -1.0.
//! - The boolean reader compares only the first four bytes against both
//!   spellings, so the false spelling is effectively matched on its
//!   first four letters while still advancing five characters.

/// The peek-protocol character stream the token readers walk.
///
/// `prepare` remembers the current position (the read window size is a
/// hint the original passes through; the in-memory stream ignores it),
/// `read` copies bytes starting at the current position and moves it,
/// `reset` returns to the remembered position, and `advance` moves the
/// position forward from wherever it currently is.
pub trait TokenStream {
    /// Read up to `count` bytes into `buffer`; returns how many were read.
    fn read(&mut self, buffer: &mut [u8], count: usize) -> usize;
    /// Move the current position forward by `count` bytes.
    fn advance(&mut self, count: usize);
    /// Remember the current position for a later `reset`.
    fn prepare(&mut self, count: usize);
    /// Return to the position remembered by `prepare`.
    fn reset(&mut self);
    /// Read one character, or -1 at the end of the stream.
    fn read_char(&mut self) -> i32;
    /// Positioned read used by the seek entry point: the original calls
    /// the stream's slot with the pair (offset, 1).
    fn seek(&mut self, offset: i32, flag: i32);
}

/// An in-memory [`TokenStream`] over a byte slice.
#[derive(Clone, Debug, Default)]
pub struct SliceTokenStream<'a> {
    data: &'a [u8],
    position: usize,
    remembered: usize,
}

impl<'a> SliceTokenStream<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            position: 0,
            remembered: 0,
        }
    }

    /// The bytes not yet consumed.
    pub fn remaining(&self) -> &'a [u8] {
        &self.data[self.position..]
    }

    /// Current position in the underlying bytes.
    pub fn position(&self) -> usize {
        self.position
    }
}

impl TokenStream for SliceTokenStream<'_> {
    fn read(&mut self, buffer: &mut [u8], count: usize) -> usize {
        let available = self.data.len() - self.position;
        let n = count.min(buffer.len()).min(available);
        buffer[..n].copy_from_slice(&self.data[self.position..self.position + n]);
        self.position += n;
        n
    }

    fn advance(&mut self, count: usize) {
        self.position = (self.position + count).min(self.data.len());
    }

    fn prepare(&mut self, _count: usize) {
        self.remembered = self.position;
    }

    fn reset(&mut self) {
        self.position = self.remembered;
    }

    fn read_char(&mut self) -> i32 {
        if self.position >= self.data.len() {
            -1
        } else {
            let c = self.data[self.position] as i32;
            self.position += 1;
            c
        }
    }

    fn seek(&mut self, offset: i32, _flag: i32) {
        self.position = if offset < 0 {
            0
        } else {
            (offset as usize).min(self.data.len())
        };
    }
}

/// Whether a byte is one of the four whitespace characters the original
/// skips: space, tab, carriage return, line feed.
fn is_space(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\r' || c == b'\n'
}

/// Skip whitespace in 64-byte chunks: peek a chunk, and if it is all
/// whitespace peek the next one; on the first non-whitespace byte,
/// reset to the chunk start and advance to that byte.
pub fn skip_whitespace<S: TokenStream>(stream: &mut S) {
    let mut buffer = [0u8; 64];
    stream.prepare(64);
    let mut count = stream.read(&mut buffer, 64);
    if count != 0 {
        loop {
            let mut i = 0;
            while i < count {
                if !is_space(buffer[i]) {
                    stream.reset();
                    stream.advance(i);
                    return;
                }
                i += 1;
            }
            stream.prepare(64);
            count = stream.read(&mut buffer, 64);
            if count == 0 {
                return;
            }
        }
    }
}

/// The core integer parser. Skips whitespace, reads an optional `+`/`-`
/// sign (reported through `negative`), selects the radix from the
/// prefix, then accumulates digits until one fails the digit test or
/// reaches the radix. The stream is reset to the token start and then
/// advanced past exactly the characters consumed (sign and radix prefix
/// included). Returns 0 without touching the stream position when the
/// peeked read is empty.
pub fn parse_unsigned<S: TokenStream>(stream: &mut S, negative: &mut bool) -> u64 {
    let mut storage = [0u8; 256];
    skip_whitespace(stream);
    *negative = false;
    let mut value: u64 = 0;
    let mut cursor: usize = 0;
    stream.prepare(255);
    let count = stream.read(&mut storage, 255);
    if count != 0 {
        if storage[0] == b'+' || storage[0] == b'-' {
            if storage[0] == b'-' {
                *negative = true;
            }
            cursor = 1;
        }
        let radix: u32;
        if cursor + 3 < count
            && storage[cursor] == b'0'
            && (storage[cursor + 1] == b'x' || storage[cursor + 1] == b'X')
            && ((storage[cursor + 2] >= b'0' && storage[cursor + 2] <= b'9')
                || (storage[cursor + 2] >= b'a' && storage[cursor + 2] <= b'f')
                || (storage[cursor + 2] >= b'A' && storage[cursor + 2] <= b'F'))
        {
            radix = 16;
            cursor += 2;
        } else if cursor + 2 < count
            && storage[cursor] == b'0'
            && storage[cursor + 1] >= b'0'
            && storage[cursor + 1] <= b'9'
        {
            radix = 8;
            cursor += 1;
        } else {
            radix = 10;
        }
        let mut i = cursor;
        while i < count {
            let mut digit: u32 = 0xffff_ffff;
            if storage[i] >= b'0' && storage[i] <= b'9' {
                digit = (storage[i] - b'0') as u32;
            } else if storage[i] > b'A' && storage[i] <= b'F' {
                digit = (storage[i] - b'7') as u32;
            } else if storage[i] > b'a' && storage[i] <= b'f' {
                digit = (storage[i] - b'W') as u32;
            }
            if digit >= radix {
                break;
            }
            value = value * radix as u64 + digit as u64;
            i += 1;
        }
        stream.reset();
        stream.advance(i);
        return value;
    }
    0
}

/// The float token parser. Skips whitespace, peeks up to 255 bytes, and
/// if the first byte can start a number, scans the longest run of
/// number characters (digits, `+`, `-`, `E`, `e`, `.`, `,`), rewriting
/// `.` and `,` to `.`. The stream is reset and advanced by the token
/// length either way; the token is converted with C `strtod` semantics
/// (longest valid prefix, 0.0 when nothing converts). A token that does
/// not start converts to -1.0.
pub fn parse_float<S: TokenStream>(stream: &mut S) -> f32 {
    let mut buffer = [0u8; 256];
    skip_whitespace(stream);
    let mut n: usize = 0;
    stream.prepare(255);
    let len = stream.read(&mut buffer, 255);
    if len != 0 {
        let c = buffer[0];
        if (c >= b'0' && c <= b'9') || c == b'+' || c == b'-' || c == b'.' || c == b',' {
            n = 1;
            while n < len {
                let ch = buffer[n];
                if !((ch >= b'0' && ch <= b'9')
                    || ch == b'+'
                    || ch == b'-'
                    || ch == b'E'
                    || ch == b'e'
                    || ch == b'.'
                    || ch == b',')
                {
                    break;
                }
                if ch == b'.' || ch == b',' {
                    buffer[n] = b'.';
                }
                n += 1;
            }
        }
    }
    stream.reset();
    stream.advance(n);
    if n > 0 {
        strtod_prefix(&buffer[..n]) as f32
    } else {
        -1.0
    }
}

/// C `strtod` longest-valid-prefix conversion over a token drawn from
/// the float parser's character set: trailing characters that cannot
/// complete a number are dropped one at a time until the remainder
/// parses, and a token with no valid prefix converts to 0.0.
fn strtod_prefix(token: &[u8]) -> f64 {
    let text = core::str::from_utf8(token).unwrap_or("");
    let mut end = text.len();
    while end > 0 {
        if let Ok(v) = text[..end].parse::<f64>() {
            return v;
        }
        end -= 1;
    }
    0.0
}

/// A typed reader over one token stream, mirroring the original's
/// reader objects, which all hold their stream in the same field and
/// return themselves from each read.
pub struct TokenReader<'a> {
    stream: SliceTokenStream<'a>,
}

impl<'a> TokenReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            stream: SliceTokenStream::new(data),
        }
    }

    /// The underlying stream (position, peek protocol).
    pub fn stream(&mut self) -> &mut SliceTokenStream<'a> {
        &mut self.stream
    }

    /// Seek entry point: forwards the (offset, 1) pair to the stream.
    pub fn seek(&mut self, offset: i32) -> &mut Self {
        self.stream.seek(offset, 1);
        self
    }

    /// Read a signed 16-bit value through the core integer parser: the
    /// parsed magnitude is truncated to 16 bits and negated when the
    /// sign flag was set.
    pub fn read_signed_short(&mut self, out: &mut u16) -> &mut Self {
        let mut flag = false;
        let r = parse_unsigned(&mut self.stream, &mut flag) as i16;
        *out = if flag {
            r.wrapping_neg() as u16
        } else {
            r as u16
        };
        self
    }

    /// Read a signed 32-bit value through the core integer parser,
    /// applying the sign flag.
    pub fn read_signed_int(&mut self, out: &mut i32) -> &mut Self {
        let mut flag = false;
        let value = parse_unsigned(&mut self.stream, &mut flag) as i32;
        *out = if flag {
            value.wrapping_neg()
        } else {
            value
        };
        self
    }

    /// Read a signed 64-bit value: parse, then negate when the sign
    /// flag was set.
    pub fn read_signed_int64(&mut self, out: &mut i64) -> &mut Self {
        let mut negative = false;
        let mut value = parse_unsigned(&mut self.stream, &mut negative) as i64;
        if negative {
            value = value.wrapping_neg();
        }
        *out = value;
        self
    }

    /// Read a float through the float token parser.
    pub fn get_float_value(&mut self, out: &mut f32) -> &mut Self {
        *out = parse_float(&mut self.stream);
        self
    }

    /// Read a double by converting at the stream's current position
    /// with `strtod` semantics and advancing past the consumed prefix.
    /// (This reader family works on a raw cursor rather than the peek
    /// protocol, and `strtod` itself skips leading whitespace.)
    pub fn read_double(&mut self, out: &mut f64) -> &mut Self {
        let text = core::str::from_utf8(self.stream.remaining()).unwrap_or("");
        let (value, consumed) = strtod_at_cursor(text);
        self.stream.advance(consumed);
        *out = value;
        self
    }

    /// Read bytes into `buffer` until the terminator byte or the end of
    /// the stream, NUL-terminating the buffer and returning the byte
    /// count, or -1 when `length` bytes were read without meeting the
    /// terminator. The stream is first reset through the helper that
    /// consumes up to four characters, stopping at the end.
    pub fn read_until_value(&mut self, buffer: &mut [u8], value: u8) -> i32 {
        self.reset_helper();
        let length = buffer.len() as i32;
        let mut index: i32 = 0;
        if length > 0 {
            loop {
                let result = self.stream.read_char();
                if result == -1 || result == value as i32 {
                    buffer[index as usize] = 0;
                    return index;
                }
                buffer[index as usize] = result as u8;
                index += 1;
                if index >= length {
                    break;
                }
            }
        }
        -1
    }

    /// The reset helper used by `read_until_value`: read characters
    /// while they are not the end and fewer than four have been read,
    /// and return how many were consumed.
    fn reset_helper(&mut self) -> i32 {
        let mut count: i32 = 0;
        let mut c = self.stream.read_char();
        while c != -1 && count < 4 {
            count += 1;
            c = self.stream.read_char();
        }
        count
    }

    /// Read one whitespace-delimited token, appending it to `out`
    /// followed by a NUL byte (the original appends into the owner's
    /// growable buffer and counts the terminator in its length).
    pub fn read_token(&mut self, out: &mut Vec<u8>) -> &mut Self {
        skip_whitespace(&mut self.stream);
        self.stream.prepare(1);
        let mut c = self.stream.read_char();
        if c != -1 {
            loop {
                if c == 0x20 || c == 9 || c == 0xd || c == 0xa {
                    break;
                }
                out.push(c as u8);
                self.stream.prepare(1);
                c = self.stream.read_char();
                if c == -1 {
                    break;
                }
            }
        }
        self.stream.reset();
        out.push(0);
        self
    }

    /// Read a boolean: skip whitespace, peek six bytes, and accept the
    /// token when its first four bytes match. The true spelling needs a
    /// terminator (or end of token) at index 4 and advances four; the
    /// false spelling is also compared on four bytes only, needs its
    /// terminator at index 5, and advances five. Anything else leaves
    /// `value` untouched and consumes nothing past the whitespace.
    pub fn read_bool(&mut self, value: &mut bool) -> &mut Self {
        skip_whitespace(&mut self.stream);
        let mut buffer = [0u8; 6];
        self.stream.prepare(6);
        let count = self.stream.read(&mut buffer, 6);
        if count >= 4
            && buffer.starts_with(b"true")
            && (count == 4 || is_space(buffer[4]))
        {
            *value = true;
            self.stream.reset();
            self.stream.advance(4);
            return self;
        }
        if count >= 5
            && buffer.starts_with(b"fals")
            && (count == 5 || is_space(buffer[5]))
        {
            *value = false;
            self.stream.reset();
            self.stream.advance(5);
            return self;
        }
        self.stream.reset();
        self
    }
}

/// Read a single byte through an attached byte source; with no source
/// attached, write 0 into `value` instead. Returns the value pointer's
/// contents either way, mirroring the original's forwarding wrapper.
pub fn read_byte_value(source: Option<&mut SliceTokenStream>, value: &mut u8) {
    match source {
        Some(stream) => {
            let mut buf = [0u8; 1];
            if stream.read(&mut buf, 1) == 1 {
                *value = buf[0];
            }
        }
        None => {
            *value = 0;
        }
    }
}

/// `strtod` over a text cursor: returns the converted value and how
/// many bytes it consumed (including any leading whitespace strtod
/// skips). Nothing convertible consumes 0 and yields 0.0.
fn strtod_at_cursor(text: &str) -> (f64, usize) {
    let bytes = text.as_bytes();
    let mut start = 0;
    while start < bytes.len() && (bytes[start] as char).is_whitespace() {
        start += 1;
    }
    let mut end = text.len();
    while end > start {
        if let Ok(v) = text[start..end].parse::<f64>() {
            return (v, end);
        }
        end -= 1;
    }
    (0.0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> (u64, bool, usize) {
        let mut stream = SliceTokenStream::new(text.as_bytes());
        let mut negative = false;
        let value = parse_unsigned(&mut stream, &mut negative);
        (value, negative, stream.position())
    }

    #[test]
    fn decimal_octal_hex_radices() {
        assert_eq!(parse("42"), (42, false, 2));
        assert_eq!(parse("010"), (8, false, 3));
        assert_eq!(parse("0x1F"), (31, false, 4));
        assert_eq!(parse("-0X10"), (16, true, 5));
        assert_eq!(parse("+7"), (7, false, 2));
    }

    #[test]
    fn hex_letter_a_terminates_the_parse() {
        // A 3-byte token is too short for the hex-prefix test
        // (cursor + 3 < count fails), so no prefix is recognised:
        // radix stays 10 and the parse stops at 'x' after the '0'.
        assert_eq!(parse("0xA"), (0, false, 1));
        assert_eq!(parse("0xa"), (0, false, 1));
        assert_eq!(parse("0xB"), (0, false, 1));
        assert_eq!(parse("0xb"), (0, false, 1));
        // On 4-byte tokens the prefix is recognised, and the digit
        // test is > 'A' / > 'a': A and a are not hex digits, so the
        // parse stops right after the prefix; B is a hex digit.
        assert_eq!(parse("0xAB"), (0, false, 2));
        assert_eq!(parse("0xB1"), (177, false, 4));
    }

    #[test]
    fn whitespace_and_sign_are_consumed_exactly() {
        assert_eq!(parse("  \t -12x"), (12, true, 7));
        assert_eq!(parse(""), (0, false, 0));
    }

    #[test]
    fn float_tokens_and_comma_decimal() {
        let mut stream = SliceTokenStream::new(b"1,5 rest");
        assert_eq!(parse_float(&mut stream), 1.5);
        assert_eq!(stream.position(), 3);
        let mut stream = SliceTokenStream::new(b"abc");
        assert_eq!(parse_float(&mut stream), -1.0);
        assert_eq!(stream.position(), 0);
    }

    #[test]
    fn bool_reader_quirks() {
        let mut reader = TokenReader::new(b"true false falsx");
        let mut v = false;
        reader.read_bool(&mut v);
        assert!(v);
        reader.read_bool(&mut v);
        assert!(!v);
        // Only four bytes are compared, so "falsx " converts to false
        // (the byte at index 5 is the terminator check), while "falsxy"
        // does not convert.
        let mut reader = TokenReader::new(b"falsx ");
        let mut v = true;
        reader.read_bool(&mut v);
        assert!(!v);
        let mut reader = TokenReader::new(b"falsxy");
        let mut v = true;
        reader.read_bool(&mut v);
        assert!(v);
    }

    #[test]
    fn signed_readers_apply_the_sign_flag() {
        let mut reader = TokenReader::new(b"-24 0x10");
        let mut out = 0i32;
        reader.read_signed_int(&mut out);
        assert_eq!(out, -24);
        reader.read_signed_int(&mut out);
        assert_eq!(out, 16);
    }
}
