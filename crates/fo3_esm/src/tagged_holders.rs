//! Tagged chunk holders, cast dword holders, and the
//! counted record writer: two holders that save one chunk
//! whose tag is fixed per holder type and whose value comes
//! from a member sub-object, two holder classes that copy or
//! compare a dword field through a runtime cast, and a
//! writer that pushes counted byte blocks through a stream
//! member and emits its embedded record through that stream.
//!
//! Runtime casts, virtual slots, and the diagnostics report
//! appear as supplied values, traits, or closures, as in the
//! other w01 modules: each carries exactly the result the
//! original branches on, the call is declared and made, not
//! re-implemented.

use crate::form_core::RecordSaveBuffer;

/// A member sub-object whose stored value sits at offset
/// +0x0c.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChunkValueMember {
    /// The stored value read for the chunk.
    pub value: u32,
}

/// A holder whose member pointer sits at offset +4 and
/// whose saved chunk carries the first fixed tag. (The
/// original constructor also installs its type identity,
/// which the port's own type system carries; the member
/// starts empty.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NameChunkHolder {
    /// The member sub-object, when present.
    pub member: Option<ChunkValueMember>,
}

impl NameChunkHolder {
    /// A new holder with an empty member slot.
    pub fn new() -> Self {
        NameChunkHolder { member: None }
    }

    /// Save the member's value as one four-byte chunk under
    /// this holder's fixed tag, through the already-ported
    /// chunk value writer. No member, no write.
    pub fn write_name_chunk(&self, buffer: &mut RecordSaveBuffer) {
        if let Some(member) = &self.member {
            buffer.write_chunk_value(0x304d_414e, member.value);
        }
    }
}

/// A holder whose member pointer sits at offset +4 and
/// whose saved chunk carries the second fixed tag. (The
/// original constructor also installs its type identity,
/// which the port's own type system carries; the member
/// starts empty.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BipedChunkHolder {
    /// The member sub-object, when present.
    pub member: Option<ChunkValueMember>,
}

impl BipedChunkHolder {
    /// A new holder with an empty member slot.
    pub fn new() -> Self {
        BipedChunkHolder { member: None }
    }

    /// Save the member's value as one four-byte chunk under
    /// this holder's fixed tag, through the already-ported
    /// chunk value writer. No member, no write.
    pub fn write_biped_chunk(&self, buffer: &mut RecordSaveBuffer) {
        if let Some(member) = &self.member {
            buffer.write_chunk_value(0x4c50_4942, member.value);
        }
    }
}

/// A cast target carrying a dword field at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DwordFieldTarget {
    /// The dword field read through the cast.
    pub field: u32,
}

/// A holder of the first cast family, carrying a dword
/// field at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastDwordHolderA {
    /// The held dword field.
    pub field: u32,
}

impl CastDwordHolderA {
    /// Copy the dword field of a runtime-cast target into
    /// this holder's field. A failed cast (no target) leaves
    /// the field untouched.
    pub fn copy_field_from(&mut self, target: Option<&DwordFieldTarget>) {
        if let Some(target) = target {
            self.field = target.field;
        }
    }

    /// Whether this holder's field differs from a cast
    /// target's field: a failed cast counts as differing.
    pub fn field_differs_from(&self, target: Option<&DwordFieldTarget>) -> bool {
        match target {
            None => true,
            Some(target) => self.field != target.field,
        }
    }
}

/// A holder of the second cast family, carrying a dword
/// field at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastDwordHolderB {
    /// The held dword field.
    pub field: u32,
}

impl CastDwordHolderB {
    /// Copy the dword field of a runtime-cast target into
    /// this holder's field. A failed cast (no target) leaves
    /// the field untouched.
    pub fn copy_field_from(&mut self, target: Option<&DwordFieldTarget>) {
        if let Some(target) = target {
            self.field = target.field;
        }
    }

    /// Whether this holder's field differs from a cast
    /// target's field: a failed cast counts as differing.
    pub fn field_differs_from(&self, target: Option<&DwordFieldTarget>) -> bool {
        match target {
            None => true,
            Some(target) => self.field != target.field,
        }
    }
}

/// The stream member a record writer pushes bytes through:
/// a counted write slot and a two-argument notify slot,
/// plus the stream's own position dword at offset +4.
pub trait RecordStream {
    /// Write counted bytes (the data, its count, an element
    /// size of one, and an out-flag the caller sets to one
    /// and never reads back); returns the count written.
    fn write_counted(&mut self, data: &[u8]) -> u32;
    /// The two-argument notify slot.
    fn notify_pair(&mut self, first: u32, second: u32);
    /// The stream's position dword.
    fn position(&self) -> u32;
    /// Store the stream's position dword.
    fn set_position(&mut self, position: u32);
}

/// A record writer: an error dword at offset +0, the stream
/// member at offset +0x10, an embedded six-dword record at
/// offset +0x270, the notify slot's first argument at
/// offset +0x288, the current value at offset +0x28c, and
/// the emit counter at offset +0x3e0. The stream is held
/// directly because the original dereferences the member
/// unconditionally in both operations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordWriter<S: RecordStream> {
    /// The error dword: zero after a clean write, ten after
    /// a short write.
    pub error_code: u32,
    /// The stream member.
    pub stream: S,
    /// The embedded record, six dwords.
    pub record: [u32; 6],
    /// The notify slot's first argument.
    pub slot_argument: u32,
    /// The current value, snapshotted into the record on
    /// emit.
    pub current_value: u32,
    /// The emit counter.
    pub emit_count: u32,
}

impl<S: RecordStream> RecordWriter<S> {
    /// Write one counted byte block through the stream.
    /// Absent data writes nothing and clears the error
    /// dword. Otherwise the stream's write slot runs, the
    /// returned count is added to the stream's position
    /// dword, and a count below the block length sets the
    /// error dword to ten, reports through the diagnostics
    /// seam, and returns ten; a full count clears the error
    /// dword and returns zero.
    pub fn write_record(&mut self, data: Option<&[u8]>, report: &mut dyn FnMut()) -> u32 {
        if let Some(data) = data {
            let written = self.stream.write_counted(data);
            let position = self.stream.position().wrapping_add(written);
            self.stream.set_position(position);
            if written < data.len() as u32 {
                self.error_code = 10;
                report();
                return 10;
            }
        }
        self.error_code = 0;
        0
    }

    /// Emit the embedded record: the current value is read,
    /// the emit counter is incremented, the value is stored
    /// into the record's second dword, the stream's notify
    /// slot is called with the stored slot argument and the
    /// shared global value (an explicit parameter, as the
    /// original loads it from a global), and the record's
    /// twenty-four bytes are written through the counted
    /// write above, its result discarded.
    pub fn emit_record(&mut self, shared_value: u32, report: &mut dyn FnMut()) {
        let value = self.current_value;
        self.emit_count = self.emit_count.wrapping_add(1);
        self.record[1] = value;
        self.stream.notify_pair(self.slot_argument, shared_value);
        let mut bytes = [0u8; 24];
        for (index, word) in self.record.iter().enumerate() {
            bytes[index * 4..index * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        let _ = self.write_record(Some(&bytes), report);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn name_chunk_writes_only_with_a_member() {
        let mut buffer = RecordSaveBuffer::default();
        let mut holder = NameChunkHolder::new();
        assert_eq!(holder.member, None);
        holder.write_name_chunk(&mut buffer);
        assert_eq!(buffer.size, 0);
        holder.member = Some(ChunkValueMember { value: 0x1122_3344 });
        holder.write_name_chunk(&mut buffer);
        assert_eq!(buffer.size, 10);
        assert_eq!(&buffer.data[0..4], &0x304d_414eu32.to_le_bytes());
        assert_eq!(&buffer.data[6..10], &0x1122_3344u32.to_le_bytes());
    }

    #[test]
    fn biped_chunk_writes_only_with_a_member() {
        let mut buffer = RecordSaveBuffer::default();
        let mut holder = BipedChunkHolder::new();
        assert_eq!(holder.member, None);
        holder.write_biped_chunk(&mut buffer);
        assert_eq!(buffer.size, 0);
        holder.member = Some(ChunkValueMember { value: 7 });
        holder.write_biped_chunk(&mut buffer);
        assert_eq!(buffer.size, 10);
        assert_eq!(&buffer.data[0..4], &0x4c50_4942u32.to_le_bytes());
        assert_eq!(&buffer.data[6..10], &7u32.to_le_bytes());
    }

    #[test]
    fn cast_copy_needs_a_target() {
        let mut a = CastDwordHolderA { field: 5 };
        a.copy_field_from(None);
        assert_eq!(a.field, 5);
        a.copy_field_from(Some(&DwordFieldTarget { field: 42 }));
        assert_eq!(a.field, 42);

        let mut b = CastDwordHolderB { field: 6 };
        b.copy_field_from(None);
        assert_eq!(b.field, 6);
        b.copy_field_from(Some(&DwordFieldTarget { field: 43 }));
        assert_eq!(b.field, 43);
    }

    #[test]
    fn cast_compare_treats_a_failed_cast_as_differing() {
        let a = CastDwordHolderA { field: 9 };
        assert!(a.field_differs_from(None));
        assert!(!a.field_differs_from(Some(&DwordFieldTarget { field: 9 })));
        assert!(a.field_differs_from(Some(&DwordFieldTarget { field: 8 })));

        let b = CastDwordHolderB { field: 9 };
        assert!(b.field_differs_from(None));
        assert!(!b.field_differs_from(Some(&DwordFieldTarget { field: 9 })));
        assert!(b.field_differs_from(Some(&DwordFieldTarget { field: 10 })));
    }

    #[derive(Default)]
    struct FakeStream {
        position: u32,
        limit: usize,
        writes: Vec<Vec<u8>>,
        notified: Vec<(u32, u32)>,
    }

    impl RecordStream for FakeStream {
        fn write_counted(&mut self, data: &[u8]) -> u32 {
            self.writes.push(data.to_vec());
            data.len().min(self.limit) as u32
        }
        fn notify_pair(&mut self, first: u32, second: u32) {
            self.notified.push((first, second));
        }
        fn position(&self) -> u32 {
            self.position
        }
        fn set_position(&mut self, position: u32) {
            self.position = position;
        }
    }

    fn writer(limit: usize) -> RecordWriter<FakeStream> {
        RecordWriter {
            stream: FakeStream {
                limit,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn absent_data_clears_the_error_and_writes_nothing() {
        let mut w = writer(usize::MAX);
        w.error_code = 10;
        let reports = Cell::new(0);
        let result = w.write_record(None, &mut || reports.set(reports.get() + 1));
        assert_eq!(result, 0);
        assert_eq!(w.error_code, 0);
        assert!(w.stream.writes.is_empty());
        assert_eq!(reports.get(), 0);
    }

    #[test]
    fn full_write_advances_the_stream_position() {
        let mut w = writer(usize::MAX);
        w.stream.position = 100;
        let result = w.write_record(Some(&[1, 2, 3, 4, 5]), &mut || {});
        assert_eq!(result, 0);
        assert_eq!(w.error_code, 0);
        assert_eq!(w.stream.position, 105);
        assert_eq!(w.stream.writes, [vec![1, 2, 3, 4, 5]]);
    }

    #[test]
    fn short_write_reports_and_returns_ten() {
        let mut w = writer(3);
        let reports = Cell::new(0);
        let result = w.write_record(Some(&[9; 8]), &mut || reports.set(reports.get() + 1));
        assert_eq!(result, 10);
        assert_eq!(w.error_code, 10);
        assert_eq!(w.stream.position, 3);
        assert_eq!(reports.get(), 1);
    }

    #[test]
    fn emit_snapshots_notifies_and_writes_the_record() {
        let mut w = writer(usize::MAX);
        w.record = [1, 0, 3, 4, 5, 6];
        w.slot_argument = 77;
        w.current_value = 0xcafe;
        w.emit_record(555, &mut || {});
        assert_eq!(w.emit_count, 1);
        assert_eq!(w.record, [1, 0xcafe, 3, 4, 5, 6]);
        assert_eq!(w.stream.notified, [(77, 555)]);
        assert_eq!(w.stream.writes.len(), 1);
        let written = &w.stream.writes[0];
        assert_eq!(written.len(), 24);
        assert_eq!(&written[4..8], &0xcafeu32.to_le_bytes());
        assert_eq!(w.error_code, 0);
        w.emit_record(555, &mut || {});
        assert_eq!(w.emit_count, 2);
    }
}
