//! The global scratch text family: the shared description
//! text and its scratch buffer — writing the description
//! under a caller tag, comparing it against a looked-up
//! record, clearing the buffer, loading the text from a
//! source, fetching it from a form's file, and reading it
//! back with a fallback.
//!
//! The globals (the scratch buffer, the shared text, the
//! current description owner, the manager's block flag)
//! are modelled as a supplied state struct, and the
//! collaborators (the field writer, the record lookup, the
//! runtime casts, the form's file) appear as supplied
//! traits or closures, as in the other w01 modules.

/// The shared scratch text: a possibly-null string.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScratchText {
    /// The text, when the pointer is non-null.
    pub text: Option<String>,
}

impl ScratchText {
    /// The text length in bytes (zero when null).
    pub fn length(&self) -> usize {
        self.text.as_ref().map_or(0, |text| text.len())
    }

    /// Assign the text (the string-assign call of the
    /// family).
    pub fn set(&mut self, value: Option<String>) {
        self.text = value;
    }
}

/// An object that answers text for a tag (the description
/// object's get entry point).
pub trait TextObject {
    /// Read the text for `(0, tag)`.
    fn get(&self, zero: i32, tag: u32) -> String;
}

/// Write a description under `tag` through the field
/// writer: nothing is written without an object. When the
/// shared text has nonzero length, the object's text for
/// the description tag is written with the shared length
/// plus one bytes (the original reads that many bytes from
/// the returned buffer; the port pads with NUL bytes or
/// truncates to exactly that count). Otherwise a single
/// zero byte is written.
pub fn write_description(
    object: Option<&dyn TextObject>,
    tag: u32,
    shared_text_length: usize,
    write_chunk: &mut dyn FnMut(u32, &[u8]),
) {
    if let Some(object) = object {
        if shared_text_length != 0 {
            let text = object.get(0, 0x4353_4544);
            let mut bytes = text.into_bytes();
            bytes.resize(shared_text_length + 1, 0);
            write_chunk(tag, &bytes);
        } else {
            write_chunk(tag, &[0]);
        }
    }
}

/// The description-write owner row: its whole body is
/// the call into the description writer with the owner
/// itself as the object and the description tag as the
/// writer tag.
pub fn write_own_description(
    object: &dyn TextObject,
    shared_text_length: usize,
    write_chunk: &mut dyn FnMut(u32, &[u8]),
) {
    write_description(Some(object), 0x4353_4544, shared_text_length, write_chunk);
}

/// The compare row's globals: the text pointer and its
/// stored length (0xffff means: measure the text).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompareText {
    /// The text, when non-null.
    pub text: Option<String>,
    /// The stored length word.
    pub stored_length: u16,
}

impl CompareText {
    /// The length the row measures: the stored length, or
    /// the text's byte length when the stored length is
    /// 0xffff (a null text measures zero in the port; the
    /// original measures through the pointer).
    pub fn length(&self) -> usize {
        if self.stored_length == 0xffff {
            self.text.as_ref().map_or(0, |text| text.len())
        } else {
            self.stored_length as usize
        }
    }
}

/// A looked-up record that answers a field for a tag.
pub trait LookupRecord {
    /// Find the field text for `(0, tag)`, when present.
    fn find(&self, zero: i32, tag: u32) -> Option<String>;
}

/// The description compare callback: the record is looked
/// up first; a missing record reports "differs" (true).
/// When the measured length is nonzero, the record's
/// description field is compared against the global text
/// with C string comparison: both missing compares equal;
/// a lone field sorts before a lone text (result -1
/// against 1). Any nonzero comparison reports true; equal
/// reports false. (Both length calls in the original read
/// the same global length, so its length-inequality check
/// can never fire and is not reproduced as a branch.)
pub fn description_differs(
    record: Option<&dyn LookupRecord>,
    text: &CompareText,
) -> bool {
    let Some(record) = record else { return true };
    if text.length() != 0 {
        let found = record.find(0, 0x4353_4544);
        let result: i32 = match (&found, &text.text) {
            (Some(found), Some(text)) => c_strcmp(text, found),
            (None, None) => 0,
            (Some(_), None) => -1,
            (None, Some(_)) => 1,
        };
        if result != 0 {
            return true;
        }
    }
    false
}

/// C `strcmp` on two byte strings: the sign of the first
/// differing byte, with a proper prefix sorting first.
fn c_strcmp(a: &str, b: &str) -> i32 {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let shared = a.len().min(b.len());
    for index in 0..shared {
        if a[index] != b[index] {
            return a[index] as i32 - b[index] as i32;
        }
    }
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// The scratch buffer global: a count, a data token, and
/// the length and capacity words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScratchBuffer {
    /// The count dword (first field).
    pub count: u32,
    /// The data token, when allocated.
    pub data: Option<usize>,
    /// The length word.
    pub length: u16,
    /// The capacity word.
    pub capacity: u16,
}

/// An owner with a count field (the scratch family's
/// owners all carry one at +0x04).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScratchOwner {
    /// The count field.
    pub count: u32,
}

/// Clear the scratch buffer: its data is freed through
/// the allocator seam when present; the data, capacity,
/// length, and count fields are zeroed in that order, and
/// the owner's own count is zeroed last.
pub fn clear_scratch(
    owner: &mut ScratchOwner,
    buffer: &mut ScratchBuffer,
    free: &mut dyn FnMut(usize),
) {
    if let Some(data) = buffer.data {
        free(data);
    }
    buffer.data = None;
    buffer.capacity = 0;
    buffer.length = 0;
    buffer.count = 0;
    owner.count = 0;
}

/// A cast source object: its description text (its read
/// for the description tag) and its count field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextSource {
    /// The description text.
    pub description: String,
    /// The count field at +0x04.
    pub count: u32,
}

/// Load the shared text from a cast source: when the
/// input casts to a source, the shared text takes the
/// source's description and the owner's count takes the
/// source's count. A failed cast changes nothing.
pub fn load_text_from(
    owner: &mut ScratchOwner,
    input: usize,
    cast: &dyn Fn(usize) -> Option<TextSource>,
    shared: &mut ScratchText,
) {
    if let Some(source) = cast(input) {
        shared.set(Some(source.description));
        owner.count = source.count;
    }
}

/// The globals of the fetch/read rows: the current
/// description owner and the shared text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DescriptionGlobals {
    /// The current description owner's identity.
    pub current_owner: Option<usize>,
    /// The shared text.
    pub text: ScratchText,
}

/// A form as the fetch row reads it: its source-file
/// token and its type index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DescriptionFormData {
    /// The source-file token, from the form's file call.
    pub source_file: Option<usize>,
    /// The form's type index into the type table.
    pub form_type: usize,
}

/// The description owner: its identity and its file
/// offset field at +0x04.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DescriptionOwner {
    /// The owner's identity token.
    pub identity: usize,
    /// The file offset field.
    pub file_offset: u32,
}

/// A form's file as the fetch row uses it: the seek (the
/// full-file seek row), the header type read, the record
/// scan, and the buffered read.
pub trait DescriptionFile {
    /// Seek to the offset; false stops the fetch.
    fn seek_to(&mut self, offset: u32) -> bool;
    /// The current header type value.
    fn header_type(&mut self) -> u32;
    /// Scan to the next record and return its id value.
    fn scan_record(&mut self) -> u32;
    /// The data size field used for the read buffer.
    fn data_size(&self) -> usize;
    /// Read the record data into the buffer.
    fn read_into(&mut self, buffer: &mut [u8]);
    /// Advance the scan; false ends the loop.
    fn advance(&mut self) -> bool;
}

/// Fetch a form's description into the shared text: a
/// missing form returns at once. When this owner is
/// already the current owner and the shared text is
/// non-empty, nothing runs. The owner becomes current
/// and the text is cleared; the form's source file is
/// opened (a missing source, or a zero file offset,
/// stops the fetch); the file is sought to the owner's
/// offset and its header type must match the type
/// table's entry for the form's type. The record scan
/// then runs until the wanted id is found — its data is
/// read into a fresh buffer and becomes the shared
/// text — or the scan ends.
pub fn fetch_description(
    owner: &DescriptionOwner,
    form: Option<DescriptionFormData>,
    wanted_id: u32,
    globals: &mut DescriptionGlobals,
    open_file: &dyn Fn(usize) -> Option<Box<dyn DescriptionFile>>,
    expected_type: &dyn Fn(usize) -> u32,
) {
    let Some(form) = form else { return };
    if globals.current_owner == Some(owner.identity) && globals.text.length() != 0 {
        return;
    }
    globals.current_owner = Some(owner.identity);
    globals.text.set(None);
    let Some(source) = form.source_file else { return };
    if owner.file_offset == 0 {
        return;
    }
    let Some(mut file) = open_file(source) else { return };
    if !file.seek_to(owner.file_offset) {
        return;
    }
    if file.header_type() != expected_type(form.form_type) {
        return;
    }
    loop {
        if file.scan_record() == wanted_id {
            let mut buffer = vec![0u8; file.data_size()];
            file.read_into(&mut buffer);
            let end = buffer.iter().position(|byte| *byte == 0).unwrap_or(buffer.len());
            globals
                .text
                .set(Some(String::from_utf8_lossy(&buffer[..end]).into_owned()));
            return;
        }
        if !file.advance() {
            break;
        }
    }
}

/// Read the shared description text back: unless the
/// manager's block flag is set, the form (or, when
/// absent, this owner cast to a form) goes through the
/// fetch row with the flags as the wanted id. The
/// result is the shared text, or the empty string when
/// it is null.
#[allow(clippy::too_many_arguments)]
pub fn get_description(
    owner: &DescriptionOwner,
    form: Option<usize>,
    flags: u32,
    blocked: bool,
    globals: &mut DescriptionGlobals,
    cast_owner: &dyn Fn(usize) -> Option<usize>,
    form_data: &dyn Fn(usize) -> Option<DescriptionFormData>,
    open_file: &dyn Fn(usize) -> Option<Box<dyn DescriptionFile>>,
    expected_type: &dyn Fn(usize) -> u32,
) -> String {
    if !blocked {
        let form_token = match form {
            Some(form) => Some(form),
            None => cast_owner(owner.identity),
        };
        let data = form_token.and_then(form_data);
        fetch_description(owner, data, flags, globals, open_file, expected_type);
    }
    globals.text.text.clone().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct MockObject;
    impl TextObject for MockObject {
        fn get(&self, _zero: i32, _tag: u32) -> String {
            "abc".to_string()
        }
    }

    #[test]
    fn write_description_paths() {
        let written = RefCell::new(Vec::new());
        write_description(
            Some(&MockObject),
            0x1111,
            3,
            &mut |tag, bytes| written.borrow_mut().push((tag, bytes.to_vec())),
        );
        write_description(Some(&MockObject), 0x2222, 0, &mut |tag, bytes| {
            written.borrow_mut().push((tag, bytes.to_vec()))
        });
        write_description(None, 0x3333, 5, &mut |tag, bytes| {
            written.borrow_mut().push((tag, bytes.to_vec()))
        });
        let written = written.borrow();
        assert_eq!(written.len(), 2);
        assert_eq!(written[0], (0x1111, vec![b'a', b'b', b'c', 0]));
        assert_eq!(written[1], (0x2222, vec![0]));
    }

    struct MockRecord;
    impl LookupRecord for MockRecord {
        fn find(&self, _zero: i32, _tag: u32) -> Option<String> {
            Some("same".to_string())
        }
    }

    #[test]
    fn write_own_description_uses_desc_tag() {
        let written = RefCell::new(Vec::new());
        write_own_description(&MockObject, 3, &mut |tag, bytes| {
            written.borrow_mut().push((tag, bytes.to_vec()))
        });
        assert_eq!(
            *written.borrow(),
            vec![(0x4353_4544, vec![b'a', b'b', b'c', 0])]
        );
    }

    #[test]
    fn description_differs_cases() {
        let text = CompareText {
            text: Some("same".to_string()),
            stored_length: 4,
        };
        assert!(!description_differs(Some(&MockRecord), &text));
        assert!(description_differs(None, &text));
        let empty = CompareText {
            text: None,
            stored_length: 0,
        };
        assert!(!description_differs(Some(&MockRecord), &empty));
        let other = CompareText {
            text: Some("different".to_string()),
            stored_length: 9,
        };
        assert!(description_differs(Some(&MockRecord), &other));
    }

    #[test]
    fn clear_scratch_zeroes_in_order() {
        let mut owner = ScratchOwner { count: 9 };
        let mut buffer = ScratchBuffer {
            count: 3,
            data: Some(55),
            length: 7,
            capacity: 8,
        };
        let freed = RefCell::new(Vec::new());
        clear_scratch(&mut owner, &mut buffer, &mut |token| {
            freed.borrow_mut().push(token)
        });
        assert_eq!(*freed.borrow(), vec![55]);
        assert_eq!(
            buffer,
            ScratchBuffer {
                count: 0,
                data: None,
                length: 0,
                capacity: 0
            }
        );
        assert_eq!(owner.count, 0);
    }

    #[test]
    fn load_text_from_cast() {
        let mut owner = ScratchOwner::default();
        let mut shared = ScratchText::default();
        load_text_from(
            &mut owner,
            1,
            &|_| {
                Some(TextSource {
                    description: "desc".to_string(),
                    count: 4,
                })
            },
            &mut shared,
        );
        assert_eq!(shared.text.as_deref(), Some("desc"));
        assert_eq!(owner.count, 4);
        load_text_from(&mut owner, 2, &|_| None, &mut shared);
        assert_eq!(owner.count, 4);
    }

    struct MockFile {
        ids: Vec<u32>,
        index: usize,
    }
    impl DescriptionFile for MockFile {
        fn seek_to(&mut self, _offset: u32) -> bool {
            true
        }
        fn header_type(&mut self) -> u32 {
            0x777
        }
        fn scan_record(&mut self) -> u32 {
            self.ids[self.index]
        }
        fn data_size(&self) -> usize {
            6
        }
        fn read_into(&mut self, buffer: &mut [u8]) {
            buffer.copy_from_slice(b"found\0");
        }
        fn advance(&mut self) -> bool {
            self.index += 1;
            self.index < self.ids.len()
        }
    }

    #[test]
    fn fetch_and_get_description() {
        let owner = DescriptionOwner {
            identity: 5,
            file_offset: 100,
        };
        let mut globals = DescriptionGlobals::default();
        let open = |_| -> Option<Box<dyn DescriptionFile>> {
            Some(Box::new(MockFile {
                ids: vec![1, 2, 3],
                index: 0,
            }))
        };
        fetch_description(
            &owner,
            Some(DescriptionFormData {
                source_file: Some(9),
                form_type: 0,
            }),
            3,
            &mut globals,
            &open,
            &|_| 0x777,
        );
        assert_eq!(globals.text.text.as_deref(), Some("found"));
        assert_eq!(globals.current_owner, Some(5));
        // Cached: same owner with non-empty text does not refetch.
        globals.text.set(Some("kept".to_string()));
        fetch_description(
            &owner,
            Some(DescriptionFormData {
                source_file: Some(9),
                form_type: 0,
            }),
            3,
            &mut globals,
            &open,
            &|_| 0x777,
        );
        assert_eq!(globals.text.text.as_deref(), Some("kept"));
        // get_description returns the text; blocked returns it too.
        let result = get_description(
            &owner,
            Some(1),
            3,
            true,
            &mut globals,
            &|_| None,
            &|_| None,
            &open,
            &|_| 0x777,
        );
        assert_eq!(result, "kept");
    }
}
