//! Stream and record writing helpers: size reads, allocation, encoded
//! prefixes and field writes, with every external entry point as a seam.

/// A readable stream seam: raw reads plus the two encoded-size helpers.
pub trait ReadStream {
    fn read_raw(&mut self, out: &mut [u8]);
    fn read_value(&mut self, out: &mut [u8]);
    fn read_length(&mut self) -> u32;
    fn read_byte(&mut self) -> u8;
    fn get_key(&mut self) -> u32;
    fn remaining(&self) -> &[u8];
    fn position(&self) -> usize;
    fn advance(&mut self, by: usize);
}

/// Allocation seam for the shared heap.
pub trait Heap {
    fn allocate(&mut self, size: u32) -> Vec<u8>;
}

/// Encoded-size seam: returns how many bytes the encoding of a size uses.
pub fn encoded_size_of(size: u32, encode: &mut dyn FnMut(u32) -> u32) -> u32 {
    encode(size)
}

/// Read a size, allocate that many bytes, then read the payload into it.
/// Returns the allocated buffer (now filled by the read).
pub fn read_sized_allocation(
    stream: &mut dyn ReadStream,
    heap: &mut dyn Heap,
    read_u32: &mut dyn FnMut(&mut dyn ReadStream, &mut [u8; 4]),
) -> Vec<u8> {
    let mut size_bytes = [0u8; 4];
    read_u32(stream, &mut size_bytes);
    let size = u32::from_le_bytes(size_bytes);
    let mut data = heap.allocate(size);
    stream.read_raw(&mut data);
    data
}

/// Build a tagged record buffer: tag byte, encoded size prefix, payload.
/// Nothing is allocated when the payload size is zero.
pub fn build_tagged_record(
    tag: u8,
    payload: &[u8],
    heap: &mut dyn Heap,
    encode: &mut dyn FnMut(u32) -> u32,
    write_encoded: &mut dyn FnMut(&mut [u8], u32),
) -> Option<Vec<u8>> {
    let size = payload.len() as u32;
    if size == 0 {
        return None;
    }
    let prefix = encode(size);
    let mut buffer = heap.allocate(prefix + size + 1);
    let mut cursor = 0usize;
    buffer[cursor] = tag;
    cursor += 1;
    write_encoded(&mut buffer[cursor..], size);
    cursor += prefix as usize;
    buffer[cursor..cursor + size as usize].copy_from_slice(payload);
    Some(buffer)
}

/// Read a length-prefixed string-like payload: one stream byte, the encoded
/// length, then the payload bytes taken from the stream's remaining data.
/// Returns None when the length is zero.
pub fn read_length_prefixed(
    stream: &mut dyn ReadStream,
    heap: &mut dyn Heap,
    encode: &mut dyn FnMut(u32) -> u32,
    write_encoded: &mut dyn FnMut(&mut [u8], u32),
) -> Option<Vec<u8>> {
    let length = stream.read_length();
    if length == 0 {
        return None;
    }
    let encoded = encode(length);
    let mut buffer = heap.allocate(length + encoded + 1);
    buffer[0] = stream.read_byte();
    write_encoded(&mut buffer[1..], length);
    let start = 1 + encoded as usize;
    let pos = stream.position();
    let data = stream.remaining().to_vec();
    buffer[start..start + length as usize]
        .copy_from_slice(&data[pos..pos + length as usize]);
    stream.advance(length as usize);
    Some(buffer)
}

/// A key/value entry sink seam.
pub trait EntrySink {
    fn store(&mut self, key: u32, value: &[u8]);
    fn store_at(&mut self, entry: &mut Vec<u8>, key: u32, value: &[u8]) {
        let _ = key;
        entry.clear();
        entry.extend_from_slice(value);
    }
}

/// Read a value from the stream; when it produced data, resolve the key
/// (asking the stream when the caller passed zero) and store into the
/// entry at `index` of `entries`.
pub fn store_stream_value(
    entries: &mut [Vec<u8>],
    index: usize,
    stream: &mut dyn ReadStream,
    key: u32,
    read_value: &mut dyn FnMut(&mut dyn ReadStream) -> Option<Vec<u8>>,
    sink: &mut dyn EntrySink,
) {
    let cached = read_value(stream);
    if let Some(value) = cached {
        let key = if key == 0 { stream.get_key() } else { key };
        sink.store_at(&mut entries[index], key, &value);
    }
}

/// A record with a form id and a small inline data block.
pub struct FormRecord {
    pub form: i32,
    pub data: [u8; 9],
    pub kind: u8,
}

/// Write a form record: derive the kind from the form, write the 9 data
/// bytes, forward (form, kind), then run the trailing per-form step.
pub fn write_form_record(
    record: &mut FormRecord,
    write: &mut dyn FnMut(&[u8]),
    size_class: &mut dyn FnMut(i32) -> i32,
    forward: &mut dyn FnMut(i32, i32),
    trailing: &mut dyn FnMut(i32),
) {
    let form = record.form;
    let kind = size_class(form);
    record.kind = (kind & 3) as u8;
    record.data[7] = (record.data[7] & 0x3f) | (((kind as u8) & 3) << 6);
    write(&record.data);
    forward(form, kind);
    trailing(form);
}

/// Two-part value object: a 3-byte part and a 1-byte part, each updated
/// through its own seam, plus a trailing flag byte.
pub struct SplitValue {
    pub word_bytes: [u8; 4],
    pub flag: u8,
}

pub fn update_split_value(
    value: &mut SplitValue,
    a: u32,
    b: u32,
    c: u32,
    d: u8,
    update_first: &mut dyn FnMut(u32),
    update_second: &mut dyn FnMut(u32),
) {
    update_first(a);
    value.word_bytes = b.to_le_bytes();
    update_second(c);
    value.flag = d;
}

/// Conditional file read used by the buffer-stream family: in discard mode
/// a nonzero size reads into nowhere; otherwise a nonzero destination and
/// size read into the destination. Returns the read request, if any.
#[derive(Debug, PartialEq, Eq)]
pub enum ReadRequest {
    Discard(u32),
    Into(u32, u32),
}

pub fn buffer_read_request(discard_mode: bool, destination: u32, size: u32) -> Option<ReadRequest> {
    if discard_mode {
        if size != 0 {
            return Some(ReadRequest::Discard(size));
        }
    } else if destination != 0 && size != 0 {
        return Some(ReadRequest::Into(destination, size));
    }
    None
}

/// Read a 4-byte size from the file first, then apply the same conditional
/// read rule as `buffer_read_request`.
pub fn sized_buffer_read_request(
    read_size: &mut dyn FnMut() -> u32,
    discard_mode: bool,
    destination: u32,
) -> Option<ReadRequest> {
    let size = read_size();
    buffer_read_request(discard_mode, destination, size)
}

/// A packed colour written through a 3-byte colour seam, then forwarded to
/// the stream writer with the owner's length and mode 0.

pub fn write_packed_colour(
    input_value: Option<u32>,
    length: u32,
    colour_apply: &mut dyn FnMut(u32) -> [u8; 3],
    write: &mut dyn FnMut(&[u8], u32, i32),
) {
    let value = input_value.unwrap_or(0);
    let bytes = colour_apply(value);
    write(&bytes, length, 0);
}

/// Forward (first, second) together with this object's buffer, mode 0.
pub fn forward_with_buffer(
    first: u32,
    second: u32,
    buffer: u32,
    forward: &mut dyn FnMut(u32, u32, u32, i32),
) {
    forward(first, second, buffer, 0);
}

/// Build a 16-byte value through its constructor seam, then forward it
/// with mode 0.
pub fn write_constructed_value(
    a: i32,
    buffer: u32,
    construct: &mut dyn FnMut(i32) -> [u8; 16],
    write: &mut dyn FnMut(&[u8], u32, i32),
) {
    let value = construct(a);
    write(&value, buffer, 0);
}

/// A tiny owning value cell: assigning stores the input and returns self id.
pub fn assign_value_cell(cell: &mut Option<u32>, self_id: u32, input: u32) -> u32 {
    *cell = Some(input);
    self_id
}

/// Pointer to the payload after the header: when data exists, skip the
/// width derived from the first byte's top two bits, plus two bytes.
pub fn payload_after_header(
    data: Option<&[u8]>,
    width_of: &mut dyn FnMut(u32) -> u32,
) -> Option<usize> {
    let data = data?;
    let width = width_of((data[0] >> 6) as u32);
    Some(width as usize + 2)
}

/// Decode a payload value: zero when there is no payload; otherwise decode
/// the two data bytes with the shift taken from the flags byte.
pub fn decode_payload_value(
    payload: Option<(u8, [u8; 2])>,
    decode: &mut dyn FnMut(&[u8], &mut u32, u32),
) -> u32 {
    let Some((flags, data)) = payload else {
        return 0;
    };
    let shift = (flags >> 6) as u32;
    let mut value = 0u32;
    decode(&data, &mut value, shift);
    value
}

/// Total record size for a header byte: the size-class of its top two bits
/// plus the fixed 9.
pub fn record_total_size(header: u8, size_class: &mut dyn FnMut(u32) -> u32) -> u32 {
    let kind = (header >> 6) as u32;
    size_class(kind) + 9
}

/// Read a call parameter's flag first, then its computed value, then invoke
/// the follow-up with (a, b, value, flag) in that order.
pub fn forward_computed_parameter(
    a: i32,
    b: i32,
    flag: bool,
    compute: &mut dyn FnMut() -> u32,
    follow: &mut dyn FnMut(i32, i32, u32, bool),
) {
    let result = compute();
    follow(a, b, result, flag);
}