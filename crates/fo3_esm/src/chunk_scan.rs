//! Plugin-file chunk scanning: the chunk advance that moves a
//! file object to its next record header, the group skip that
//! delegates to it, the full-file seek that repositions through
//! the inner file object, and the form search that walks chunk
//! headers until it finds one form.
//!
//! Collaborator rows (the header read, the header finish, the
//! group check, the per-chunk step, the OS error text) appear
//! as supplied traits or closures, as in the other w01
//! modules: each carries exactly the result the original
//! branches on, the call is declared and made, not
//! re-implemented. The diagnostics reports are seams carrying
//! the report arguments; the report bodies themselves are a
//! separate, undecided family and are not implemented here.

/// One chunk header: the six dwords at the file object's
/// +0x240 (record type, size, flags, form id, and two more).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChunkHeader {
    /// The record type dword.
    pub record_type: u32,
    /// The record size dword.
    pub size: u32,
    /// The flags dword.
    pub flags: u32,
    /// The form id dword.
    pub form_id: u32,
    /// The fifth dword.
    pub field_10: u32,
    /// The sixth dword.
    pub field_14: u32,
}

/// The byte stream behind a file object: its position member
/// and its seek entry point.
pub trait ChunkStream {
    /// The stream's current position member.
    fn position(&self) -> u32;
    /// Seek to `pos` under the given origin value.
    fn seek(&mut self, pos: u32, origin: u32);
}

/// The error side of the chunk advance: the OS error text for
/// the failed seek and the two diagnostics reports.
pub trait ChunkErrorSink {
    /// The operating system's message for the last error.
    fn os_error_message(&self) -> String;
    /// Report the failed seek with the OS error message.
    fn report_seek_failed(&mut self, message: &str);
    /// Report that no record was found: the file name field
    /// and the chunk position.
    fn report_no_record(&mut self, file_name: &str, position: u32);
}

/// A file object's chunk state for the advance: the stream
/// member at +0x10, the name field at +0x20, the header at
/// +0x240, the position pair at +0x258/+0x25c, the data end
/// at +0x260, the chunk position at +0x264, and the reset
/// pair at +0x268/+0x26c.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChunkScanFile<S> {
    /// The stream member.
    pub stream: S,
    /// The file name field, read by the no-record report.
    pub file_name: String,
    /// The current chunk header.
    pub header: ChunkHeader,
    /// The position pair.
    pub position_pair: [u32; 2],
    /// The data end offset.
    pub data_end: u32,
    /// The chunk position.
    pub chunk_position: u32,
    /// The reset pair.
    pub reset_pair: [u32; 2],
}

impl<S: ChunkStream> ChunkScanFile<S> {
    /// Advance to the next chunk: a group header (either of
    /// the two group record types) advances the chunk
    /// position by the header size 0x18 alone, any other
    /// header by its size plus 0x18. At or past the data end
    /// the header is zeroed and the advance fails. The stream
    /// is sought to the chunk position when it is not already
    /// there, and the chunk position follows the stream's
    /// position member; a position of -1 reports the OS error
    /// and fails. The reset pair is zeroed and the header is
    /// cleared; the header read then runs — on success the
    /// position pair is zeroed and the header finish runs —
    /// and a still-empty header type reports the missing
    /// record and fails.
    pub fn advance_chunk(
        &mut self,
        group_type_a: u32,
        group_type_b: u32,
        seek_origin: u32,
        errors: &mut dyn ChunkErrorSink,
        read_header: &mut dyn FnMut(&mut ChunkHeader) -> bool,
        finish_header: &mut dyn FnMut(&mut ChunkHeader),
    ) -> bool {
        if self.header.record_type == group_type_a || self.header.record_type == group_type_b {
            self.chunk_position = self.chunk_position.wrapping_add(0x18);
        } else {
            self.chunk_position = self
                .chunk_position
                .wrapping_add(self.header.size)
                .wrapping_add(0x18);
        }
        if self.chunk_position >= self.data_end {
            self.header = ChunkHeader::default();
            return false;
        }
        if self.stream.position() != self.chunk_position {
            self.stream.seek(self.chunk_position, seek_origin);
            self.chunk_position = self.stream.position();
        }
        if self.chunk_position == u32::MAX {
            let message = errors.os_error_message();
            errors.report_seek_failed(&message);
            return false;
        }
        self.reset_pair = [0, 0];
        self.header = ChunkHeader::default();
        if self.header.record_type == 0 {
            if read_header(&mut self.header) {
                self.position_pair = [0, 0];
                finish_header(&mut self.header);
            }
            if self.header.record_type == 0 {
                errors.report_no_record(&self.file_name, self.chunk_position);
                return false;
            }
        }
        true
    }
}

/// The group-skip state: the state dword at +0x240 and the
/// count dword at +0x244 of its owner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupSkipState {
    /// The state dword.
    pub state: u32,
    /// The count dword.
    pub count: i32,
}

impl GroupSkipState {
    /// Skip one group: only when the state dword equals the
    /// group record type — the state is cleared, the count
    /// drops by 24, and the chunk advance runs for the
    /// result. Otherwise the result stays zero.
    pub fn skip_group(
        &mut self,
        group_type: u32,
        advance: &mut dyn FnMut() -> i32,
    ) -> i32 {
        let mut result: i32 = 0;
        if self.state == group_type {
            self.state = 0;
            self.count -= 24;
            result = advance();
        }
        result
    }
}

/// The inner file object of a full file: its seek slot and
/// its two position members (+0x38 preferred, +0x150 the
/// fallback).
pub trait InnerFileSeek {
    /// The seek slot, called with the offset and the origin
    /// value.
    fn seek_slot(&mut self, offset: u32, origin: u32);
    /// The position member at +0x38.
    fn position_primary(&self) -> u32;
    /// The position member at +0x150.
    fn position_fallback(&self) -> u32;
}

/// A full file object's seek state: the cached buffer token
/// at +0x420 with its size at +0x424, the header at +0x240,
/// the data end at +0x260, the chunk position at +0x264, the
/// reset pair at +0x268/+0x26c, and the inner file member.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FullFileSeek<F> {
    /// The cached buffer token, freed on seek when present.
    pub cache: Option<u32>,
    /// The cached buffer size.
    pub cache_size: u32,
    /// The current chunk header.
    pub header: ChunkHeader,
    /// The data end offset.
    pub data_end: u32,
    /// The chunk position.
    pub chunk_position: u32,
    /// The reset pair.
    pub reset_pair: [u32; 2],
    /// The inner file member.
    pub inner: F,
}

impl<F: InnerFileSeek> FullFileSeek<F> {
    /// Seek the full file to `offset`: a cached buffer is
    /// freed through the allocator seam and its size cleared
    /// first. The chunk position takes the offset; at or
    /// past the data end the header is zeroed and the seek
    /// fails. The inner file is sought, and the chunk
    /// position follows its primary position member, or its
    /// fallback member when the primary reads -1's sentinel
    /// (0xFFFFFFFF checked before the choice, the chosen
    /// value then compared against -1): a resulting position
    /// of -1 reports the failure with the OS error message
    /// and fails. The reset pair is zeroed, the header is
    /// cleared, and the chunk reset row runs as a tail call.
    pub fn seek_to(
        &mut self,
        offset: u32,
        seek_origin: u32,
        free: &mut dyn FnMut(u32),
        errors: &mut dyn ChunkErrorSink,
        reset_chunk: &mut dyn FnMut(),
    ) -> bool {
        if let Some(cache) = self.cache {
            free(cache);
            self.cache = None;
            self.cache_size = 0;
        }
        self.chunk_position = offset;
        if offset >= self.data_end {
            self.header = ChunkHeader::default();
            return false;
        }
        self.inner.seek_slot(offset, seek_origin);
        self.chunk_position = if self.inner.position_primary() != u32::MAX {
            self.inner.position_primary()
        } else {
            self.inner.position_fallback()
        };
        if self.chunk_position == u32::MAX {
            let message = errors.os_error_message();
            errors.report_seek_failed(&message);
            return false;
        }
        self.reset_pair = [0, 0];
        self.header = ChunkHeader::default();
        reset_chunk();
        true
    }
}

/// The form side of the chunk search: the file test, the
/// type index, and the group test.
pub trait SearchableForm {
    /// The form's type index into the type table.
    fn form_type(&self) -> usize;
    /// The form's id.
    fn form_id(&self) -> u32;
    /// The file test against the searching file's token.
    fn check_file(&self, file: u32) -> bool;
    /// The group test against one chunk header.
    fn check_group(&self, header: &ChunkHeader, flag_a: bool, flag_b: bool) -> bool;
}

/// Search the chunk walk for one form: nothing runs unless
/// the form is present, the file has groups, and the search
/// thread is present and active. A form that passes its file
/// test is found at once. Otherwise the chunk step runs,
/// group-leader chunks are stepped over, and the walk
/// continues while the header type is nonzero: a group
/// header runs the group test — a pass steps the chunk, a
/// failure runs the group skip; a header matching the form's
/// type-table record type and form id ends the walk as
/// found; anything else steps the chunk. The type table
/// maps a form type index to the record type to match.
pub fn find_form_in_chunks<S: ChunkStream>(
    file: &mut ChunkScanFile<S>,
    file_token: u32,
    has_groups: bool,
    thread_active: bool,
    form: Option<&dyn SearchableForm>,
    type_table: &[u32],
    group_leader_type: u32,
    group_type: u32,
    step_chunk: &mut dyn FnMut(&mut ChunkScanFile<S>, bool),
    skip_group: &mut dyn FnMut(&mut ChunkScanFile<S>),
) -> bool {
    let mut result = false;
    if let (Some(form), true, true) = (form, has_groups, thread_active) {
        if form.check_file(file_token) {
            return true;
        }
        step_chunk(file, true);
        while file.header.record_type == group_leader_type {
            step_chunk(file, true);
        }
        let record_type = type_table[form.form_type()];
        let form_id = form.form_id();
        let mut keep_looking = true;
        while file.header.record_type != 0 && keep_looking {
            if file.header.record_type == group_type {
                if form.check_group(&file.header, true, false) {
                    step_chunk(file, true);
                } else {
                    skip_group(file);
                }
            } else if file.header.record_type == record_type && file.header.form_id == form_id {
                keep_looking = false;
                result = true;
            } else {
                step_chunk(file, true);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct MockStream {
        position: u32,
        seeks: Vec<(u32, u32)>,
    }
    impl ChunkStream for MockStream {
        fn position(&self) -> u32 {
            self.position
        }
        fn seek(&mut self, pos: u32, origin: u32) {
            self.seeks.push((pos, origin));
            self.position = pos;
        }
    }

    #[derive(Default)]
    struct MockErrors {
        reports: Vec<String>,
    }
    impl ChunkErrorSink for MockErrors {
        fn os_error_message(&self) -> String {
            "os error 5".to_string()
        }
        fn report_seek_failed(&mut self, message: &str) {
            self.reports.push(format!("seek:{message}"));
        }
        fn report_no_record(&mut self, file_name: &str, position: u32) {
            self.reports.push(format!("none:{file_name}:{position}"));
        }
    }

    fn scan_file(header_type: u32, size: u32, pos: u32, end: u32) -> ChunkScanFile<MockStream> {
        ChunkScanFile {
            stream: MockStream::default(),
            file_name: "test.esp".to_string(),
            header: ChunkHeader {
                record_type: header_type,
                size,
                ..Default::default()
            },
            position_pair: [9, 9],
            data_end: end,
            chunk_position: pos,
            reset_pair: [7, 7],
        }
    }

    #[test]
    fn advance_group_header_skips_header_only() {
        let mut file = scan_file(0x1111, 500, 100, 1000);
        let mut errors = MockErrors::default();
        let ok = file.advance_chunk(
            0x1111,
            0x2222,
            0,
            &mut errors,
            &mut |header| {
                header.record_type = 0x3333;
                true
            },
            &mut |_| {},
        );
        assert!(ok);
        assert_eq!(file.chunk_position, 100 + 0x18);
        assert_eq!(file.stream.seeks, vec![(100 + 0x18, 0)]);
        assert_eq!(file.position_pair, [0, 0]);
        assert_eq!(file.reset_pair, [0, 0]);
        assert_eq!(file.header.record_type, 0x3333);
    }

    #[test]
    fn advance_record_adds_size_and_fails_at_end() {
        let mut file = scan_file(0x3333, 40, 900, 1000);
        let mut errors = MockErrors::default();
        let ok = file.advance_chunk(
            0x1111,
            0x2222,
            0,
            &mut errors,
            &mut |_| true,
            &mut |_| {},
        );
        assert!(!ok);
        assert_eq!(file.header, ChunkHeader::default());
    }

    #[test]
    fn advance_reports_missing_record() {
        let mut file = scan_file(0x3333, 40, 100, 1000);
        let mut errors = MockErrors::default();
        let ok = file.advance_chunk(
            0x1111,
            0x2222,
            0,
            &mut errors,
            &mut |_| false,
            &mut |_| {},
        );
        assert!(!ok);
        assert_eq!(errors.reports, vec!["none:test.esp:164".to_string()]);
    }

    #[test]
    fn skip_group_only_on_group_state() {
        let mut state = GroupSkipState {
            state: 0x1111,
            count: 100,
        };
        let calls = RefCell::new(0);
        let result = state.skip_group(0x1111, &mut || {
            *calls.borrow_mut() += 1;
            42
        });
        assert_eq!(result, 42);
        assert_eq!(state.state, 0);
        assert_eq!(state.count, 76);
        let result = state.skip_group(0x1111, &mut || 7);
        assert_eq!(result, 0);
        assert_eq!(*calls.borrow(), 1);
    }

    #[derive(Default)]
    struct MockInner {
        primary: u32,
        fallback: u32,
        seeks: Vec<(u32, u32)>,
    }
    impl InnerFileSeek for MockInner {
        fn seek_slot(&mut self, offset: u32, origin: u32) {
            self.seeks.push((offset, origin));
        }
        fn position_primary(&self) -> u32 {
            self.primary
        }
        fn position_fallback(&self) -> u32 {
            self.fallback
        }
    }

    #[test]
    fn full_seek_frees_cache_and_uses_fallback() {
        let mut file = FullFileSeek {
            cache: Some(77),
            cache_size: 12,
            header: ChunkHeader {
                record_type: 5,
                ..Default::default()
            },
            data_end: 1000,
            chunk_position: 0,
            reset_pair: [3, 3],
            inner: MockInner {
                primary: u32::MAX,
                fallback: 250,
                seeks: vec![],
            },
        };
        let freed = RefCell::new(Vec::new());
        let resets = RefCell::new(0);
        let mut errors = MockErrors::default();
        let ok = file.seek_to(
            200,
            0,
            &mut |token| freed.borrow_mut().push(token),
            &mut errors,
            &mut || *resets.borrow_mut() += 1,
        );
        assert!(ok);
        assert_eq!(*freed.borrow(), vec![77]);
        assert_eq!(file.cache, None);
        assert_eq!(file.cache_size, 0);
        assert_eq!(file.chunk_position, 250);
        assert_eq!(file.reset_pair, [0, 0]);
        assert_eq!(file.header, ChunkHeader::default());
        assert_eq!(*resets.borrow(), 1);
    }

    #[test]
    fn full_seek_past_end_fails_after_freeing() {
        let mut file = FullFileSeek {
            cache: Some(1),
            cache_size: 1,
            header: ChunkHeader::default(),
            data_end: 100,
            chunk_position: 0,
            reset_pair: [0, 0],
            inner: MockInner::default(),
        };
        let mut errors = MockErrors::default();
        let ok = file.seek_to(100, 0, &mut |_| {}, &mut errors, &mut || {});
        assert!(!ok);
        assert_eq!(file.cache, None);
    }

    struct MockForm {
        file_ok: bool,
        group_ok: bool,
    }
    impl SearchableForm for MockForm {
        fn form_type(&self) -> usize {
            1
        }
        fn form_id(&self) -> u32 {
            0x99
        }
        fn check_file(&self, _file: u32) -> bool {
            self.file_ok
        }
        fn check_group(&self, _header: &ChunkHeader, _a: bool, _b: bool) -> bool {
            self.group_ok
        }
    }

    #[test]
    fn find_form_walks_to_matching_header() {
        let mut file = scan_file(0x5555, 0, 0, 1000);
        let form = MockForm {
            file_ok: false,
            group_ok: false,
        };
        let headers = RefCell::new(vec![
            ChunkHeader {
                record_type: 0x5555,
                ..Default::default()
            },
            ChunkHeader {
                record_type: 0x4242,
                form_id: 0x99,
                ..Default::default()
            },
        ]);
        let found = find_form_in_chunks(
            &mut file,
            0,
            true,
            true,
            Some(&form),
            &[0, 0x4242],
            0x5555,
            0x1111,
            &mut |file, _| {
                let next = headers.borrow_mut().remove(0);
                file.header = next;
            },
            &mut |_| {},
        );
        assert!(found);
    }

    #[test]
    fn find_form_gates() {
        let mut file = scan_file(0x5555, 0, 0, 1000);
        let form = MockForm {
            file_ok: true,
            group_ok: false,
        };
        assert!(find_form_in_chunks(
            &mut file,
            0,
            true,
            true,
            Some(&form),
            &[0],
            0x5555,
            0x1111,
            &mut |_, _| {},
            &mut |_| {},
        ));
        assert!(!find_form_in_chunks(
            &mut file,
            0,
            false,
            true,
            Some(&form),
            &[0],
            0x5555,
            0x1111,
            &mut |_, _| {},
            &mut |_| {},
        ));
        assert!(!find_form_in_chunks(
            &mut file,
            0,
            true,
            true,
            None,
            &[0],
            0x5555,
            0x1111,
            &mut |_, _| {},
            &mut |_| {},
        ));
    }
}
