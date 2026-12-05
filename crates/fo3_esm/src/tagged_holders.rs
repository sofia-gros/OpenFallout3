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
//!
//! The writer's queued-record stack, its group-record and
//! pending-block writes, the record tracker registration,
//! the attached-list drain, the file-map cleanup, and the
//! file version check live here as well: they are the file
//! writer rows that work through the same stream member,
//! record stack, and counter fields.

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
    /// The stream's current-position field at offset +0x38.
    fn position_field(&self) -> u32;
    /// The stream's length field at offset +0x150.
    fn length_field(&self) -> u32;
}

/// The stream position the writer rows read: the position
/// field, or the length field when the position field holds
/// the all-ones sentinel.
fn stream_position<S: RecordStream>(stream: &S) -> u32 {
    let position = stream.position_field();
    if position == u32::MAX {
        stream.length_field()
    } else {
        position
    }
}

/// Serialize six dwords as twenty-four little-endian bytes.
fn record_bytes(record: &[u32; 6]) -> [u8; 24] {
    let mut bytes = [0u8; 24];
    for (index, word) in record.iter().enumerate() {
        bytes[index * 4..index * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    bytes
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

    /// Begin a group record: the group preparation runs
    /// first (a supplied call, carrying exactly the argument
    /// the original passes it). Then the embedded record is
    /// assembled in store order: the masked flags (the
    /// parameter block's second dword, masked), the type tag
    /// (the first dword of the type table entry for the
    /// parameter block's type byte, the table supplied as its
    /// first dwords), the parameter block's third dword, the
    /// constant word fifteen in the sixth dword, and zeroes
    /// in the fifth and second dwords. The stream's notify
    /// slot is called with zero and the supplied origin
    /// value, the stream position (its position field, or
    /// its length field on the all-ones sentinel) is stored
    /// into the slot argument, the current value is zeroed,
    /// and the record's twenty-four bytes are written through
    /// the counted write above, its result discarded. The
    /// stream member is dereferenced unconditionally, as in
    /// the original.
    pub fn begin_group_record(
        &mut self,
        params: &GroupRecordParams,
        tag_table: &[u32],
        origin: u32,
        prepare: &mut dyn FnMut(),
        report: &mut dyn FnMut(),
    ) {
        prepare();
        self.record[2] = params.flags & 0x3003_2fe0;
        self.record[0] = tag_table[params.kind as usize];
        self.record[3] = params.value;
        self.record[5] = 0x0000_000f;
        self.record[4] = 0;
        self.record[1] = 0;
        self.stream.notify_pair(0, origin);
        let position = stream_position(&self.stream);
        self.slot_argument = position;
        self.current_value = 0;
        let bytes = record_bytes(&self.record);
        let _ = self.write_record(Some(&bytes), report);
    }

    /// Write the pending block: the group preparation runs
    /// first (a supplied call), the stream's notify slot is
    /// called with zero and the supplied origin value, and
    /// the block (the supplied buffer pointer and length,
    /// either of which may be absent/zero in the original's
    /// globals) goes through the counted write above. Only
    /// when the pointer was present and the length non-zero
    /// is the emit counter incremented. The context finish
    /// call runs last, and the counted write's result is
    /// returned.
    pub fn write_pending_block(
        &mut self,
        data: Option<&[u8]>,
        origin: u32,
        prepare: &mut dyn FnMut(),
        finish: &mut dyn FnMut(),
        report: &mut dyn FnMut(),
    ) -> u32 {
        prepare();
        self.stream.notify_pair(0, origin);
        let result = self.write_record(data, report);
        if let Some(data) = data {
            if !data.is_empty() {
                self.emit_count = self.emit_count.wrapping_add(1);
            }
        }
        finish();
        result
    }
}

/// The parameter block a group record is begun from: a type
/// byte at offset +4, a flags dword at offset +8, and a value
/// dword at offset +0xc.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupRecordParams {
    /// The type byte, indexing the type table.
    pub kind: u8,
    /// The flags dword, masked into the record.
    pub flags: u32,
    /// The value dword, copied into the record.
    pub value: u32,
}

/// A queued record on the writer's record stack: the six
/// dwords copied in when the record is queued, plus the
/// start dword at offset +0x18 that the queue-and-stamp
/// operation writes and the flush operation reads. (The
/// stack's list link lives in the stack node, not in the
/// record.)
pub type QueuedRecord = [u32; 7];

/// The writer seen by its queued-record operations: an
/// error dword at offset +0, a stream member at offset
/// +0x10 that these operations branch on being absent, the
/// record stack at offset +0x290 (head first), and the emit
/// counter at offset +0x3e0. The counted write these
/// operations reach is the same one the record writer
/// performs, with the same error-dword behaviour.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueuedRecordWriter<S: RecordStream> {
    /// The error dword: zero after a clean write, ten after
    /// a short write.
    pub error_code: u32,
    /// The stream member, when present.
    pub stream: Option<S>,
    /// The queued records, head first.
    pub records: Vec<QueuedRecord>,
    /// The emit counter.
    pub emit_count: u32,
}

impl<S: RecordStream> QueuedRecordWriter<S> {
    /// The counted write, reached only with the stream
    /// present: absent data writes nothing and clears the
    /// error dword; otherwise the write slot runs, the
    /// returned count is added to the stream's position
    /// dword, and a short count sets the error dword to ten,
    /// reports, and returns ten.
    fn write_block(&mut self, data: Option<&[u8]>, report: &mut dyn FnMut()) -> u32 {
        if let Some(data) = data {
            let stream = self.stream.as_mut().expect("stream present");
            let written = stream.write_counted(data);
            let position = stream.position().wrapping_add(written);
            stream.set_position(position);
            if written < data.len() as u32 {
                self.error_code = 10;
                report();
                return 10;
            }
        }
        self.error_code = 0;
        0
    }

    /// The stack pop the flush operations tail into: the
    /// head record is removed (and freed in the original);
    /// the removed record is returned here so its release is
    /// observable.
    fn pop_head(&mut self) -> Option<QueuedRecord> {
        if self.records.is_empty() {
            None
        } else {
            Some(self.records.remove(0))
        }
    }

    /// Queue a record and stamp it: an absent source queues
    /// nothing and does nothing else. Otherwise the source's
    /// six dwords are queued at the head (through the
    /// already-ported queue operation, whose port lives with
    /// the file state rows), and when the stream member is
    /// absent the operation stops there — no notify, no
    /// write, no counter increment. With the stream present:
    /// its notify slot is called with zero and the supplied
    /// origin value, the stream position is stored into the
    /// head record's start dword, the head record's
    /// twenty-four bytes go through the counted write (its
    /// result discarded), and the emit counter is
    /// incremented unconditionally after.
    pub fn queue_and_stamp(
        &mut self,
        source: Option<[u32; 6]>,
        origin: u32,
        report: &mut dyn FnMut(),
    ) {
        let source = match source {
            None => return,
            Some(source) => source,
        };
        let mut record = [0u32; 7];
        record[..6].copy_from_slice(&source);
        self.records.insert(0, record);
        if self.stream.is_none() {
            return;
        }
        self.stream.as_mut().expect("stream present").notify_pair(0, origin);
        let position = stream_position(self.stream.as_ref().expect("stream present"));
        self.records[0][6] = position;
        let mut data = [0u32; 6];
        data.copy_from_slice(&self.records[0][..6]);
        let bytes = record_bytes(&data);
        let _ = self.write_block(Some(&bytes), report);
        self.emit_count = self.emit_count.wrapping_add(1);
    }

    /// Flush the head record: with no head record, nothing
    /// happens at all — not even the pop below. With the
    /// stream absent, only the pop runs. With the stream
    /// present: its notify slot is called with zero and the
    /// supplied origin value, the stream position minus the
    /// head record's start dword is stored into the record's
    /// second dword, the notify slot is called again with
    /// the start dword and the supplied shared value, and
    /// the record's twenty-four bytes go through the counted
    /// write, its result discarded. The tail pop then removes
    /// the head record in every case that reached it; the
    /// removed record is returned.
    pub fn flush_current(
        &mut self,
        origin: u32,
        shared: u32,
        report: &mut dyn FnMut(),
    ) -> Option<QueuedRecord> {
        if self.records.is_empty() {
            return None;
        }
        if self.stream.is_some() {
            self.stream.as_mut().expect("stream present").notify_pair(0, origin);
            let position = stream_position(self.stream.as_ref().expect("stream present"));
            let start = self.records[0][6];
            self.records[0][1] = position.wrapping_sub(start);
            self.stream
                .as_mut()
                .expect("stream present")
                .notify_pair(start, shared);
            let mut data = [0u32; 6];
            data.copy_from_slice(&self.records[0][..6]);
            let bytes = record_bytes(&data);
            let _ = self.write_block(Some(&bytes), report);
        }
        self.pop_head()
    }

    /// Flush the whole stack: while a head record remains,
    /// the supplied blocked flag is re-read; while it reads
    /// set, the head record is flushed by the operation
    /// above; while it reads clear, the head record is
    /// popped directly and freed. The records freed by the
    /// direct pops are returned in release order.
    pub fn flush_all(
        &mut self,
        origin: u32,
        shared: u32,
        blocked: &mut dyn FnMut() -> bool,
        report: &mut dyn FnMut(),
    ) -> Vec<QueuedRecord> {
        let mut freed = Vec::new();
        while !self.records.is_empty() {
            if blocked() {
                let _ = self.flush_current(origin, shared, report);
            } else if let Some(record) = self.pop_head() {
                freed.push(record);
            }
        }
        freed
    }
}

/// The record tracker and its marked counter, held as one
/// explicit state: the tracker is created lazily on first
/// use, and the counter counts the records that have been
/// marked through registration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordTracker {
    /// The construction argument the tracker was created
    /// with, once created.
    pub created_with: Option<u32>,
    /// How many records have been marked.
    pub marked_count: u32,
    /// The inserted (key, record identity) pairs, in order.
    pub inserted: Vec<(u32, u32)>,
}

/// A record the tracker registers: an identity, and the
/// flags dword at offset +0x3e8 whose bit 0x20 is the
/// marked bit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrackedRecord {
    /// The record's identity, passed to the tracker.
    pub identity: u32,
    /// The flags dword carrying the marked bit.
    pub flags: u32,
}

/// Register a record with the tracker: when the tracker has
/// not been created yet it is created first, with the
/// construction argument 1001. The (key, record) pair is
/// inserted next. Then, only when the record's marked bit
/// is clear, the bit is set and the marked counter is
/// incremented.
pub fn register_tracked_record(tracker: &mut RecordTracker, key: u32, record: &mut TrackedRecord) {
    if tracker.created_with.is_none() {
        tracker.created_with = Some(1001);
    }
    tracker.inserted.push((key, record.identity));
    if record.flags & 0x20 == 0 {
        record.flags |= 0x20;
        tracker.marked_count = tracker.marked_count.wrapping_add(1);
    }
}

/// Drain an attached-item list: when the list queries
/// empty, nothing happens. Otherwise, in list order, each
/// item's destroy operation runs (a supplied call — the
/// item destructor itself is not ported; the call is
/// carried here) and the item is freed, the list advancing
/// through its following nodes until it queries empty. The
/// freed items are returned in release order.
pub fn drain_attached_items(
    items: &mut Vec<u32>,
    destroy: &mut dyn FnMut(u32),
) -> Vec<u32> {
    let mut freed = Vec::new();
    if items.is_empty() {
        return freed;
    }
    while !items.is_empty() {
        let item = items.remove(0);
        destroy(item);
        freed.push(item);
    }
    freed
}

/// An owner of a file map at offset +8: the map's file
/// identities in iteration order, when the map exists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileMapOwner {
    /// The file identities, when the map exists.
    pub files: Option<Vec<u32>>,
}

impl FileMapOwner {
    /// Destroy every file in the map: with no map, nothing
    /// happens. Otherwise each file's destroy operation runs
    /// (a supplied call, as in the drain above) and the file
    /// is freed, in iteration order; then the map itself is
    /// cleaned up and the field cleared. The freed files are
    /// returned in release order.
    pub fn destroy_all_files(&mut self, destroy: &mut dyn FnMut(u32)) -> Vec<u32> {
        let mut freed = Vec::new();
        if let Some(files) = self.files.take() {
            for file in files {
                destroy(file);
                freed.push(file);
            }
        }
        freed
    }
}

/// A file carrying a name string at offset +0x20 and a
/// version float at offset +0x3dc.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VersionedFile {
    /// The file's name string.
    pub name: String,
    /// The file's version float.
    pub version: f32,
}

impl VersionedFile {
    /// Whether the file's version exceeds the supported
    /// version: the version float, widened exactly, is
    /// compared against the supported-version constant.
    /// Only when it exceeds it: the supplied guard counter
    /// is decremented as an interlocked operation and
    /// clamped back to zero if it went negative, the format
    /// call runs with the file's name (a supplied call; the
    /// text it formats is a discarded local in the original,
    /// so the seam carries the name argument only), the
    /// counter is incremented the same way and clamped the
    /// same way, and the result is true. Otherwise nothing
    /// runs and the result is false.
    pub fn exceeds_supported_version(
        &self,
        guard_counter: &mut i32,
        format: &mut dyn FnMut(&str),
    ) -> bool {
        if (self.version as f64) > 0.9399999976158142 {
            *guard_counter = guard_counter.wrapping_sub(1);
            if *guard_counter < 0 {
                *guard_counter = 0;
            }
            format(&self.name);
            *guard_counter = guard_counter.wrapping_add(1);
            if *guard_counter < 0 {
                *guard_counter = 0;
            }
            true
        } else {
            false
        }
    }
}

/// The priority for a flags byte: five when its bit 8 is
/// set, zero otherwise.
pub fn priority_for_flags(flags: u8) -> u32 {
    if flags & 8 != 0 {
        5
    } else {
        0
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
        position_field: u32,
        length_field: u32,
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
        fn position_field(&self) -> u32 {
            self.position_field
        }
        fn length_field(&self) -> u32 {
            self.length_field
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

    fn queued(limit: usize, position_field: u32, length_field: u32) -> QueuedRecordWriter<FakeStream> {
        QueuedRecordWriter {
            stream: Some(FakeStream {
                limit,
                position_field,
                length_field,
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn queue_and_stamp_writes_the_stamped_head_and_counts() {
        let mut w = queued(usize::MAX, 500, 900);
        // Absent source: nothing at all.
        w.queue_and_stamp(None, 2, &mut || {});
        assert!(w.records.is_empty());
        assert_eq!(w.emit_count, 0);
        // Present source: queued, notified, stamped, written, counted.
        w.queue_and_stamp(Some([10, 11, 12, 13, 14, 15]), 2, &mut || {});
        assert_eq!(w.records, [[10, 11, 12, 13, 14, 15, 500]]);
        assert_eq!(w.emit_count, 1);
        let stream = w.stream.as_ref().unwrap();
        assert_eq!(stream.notified, [(0, 2)]);
        assert_eq!(stream.writes.len(), 1);
        assert_eq!(stream.writes[0].len(), 24);
        assert_eq!(&stream.writes[0][0..4], &10u32.to_le_bytes());
        assert_eq!(&stream.writes[0][20..24], &15u32.to_le_bytes());
        assert_eq!(w.error_code, 0);
        // Sentinel position field: the length field is used instead.
        let mut w2 = queued(usize::MAX, u32::MAX, 900);
        w2.queue_and_stamp(Some([1, 2, 3, 4, 5, 6]), 2, &mut || {});
        assert_eq!(w2.records[0][6], 900);
        // Absent stream: the record queues and nothing else happens.
        let mut w3: QueuedRecordWriter<FakeStream> = QueuedRecordWriter {
            stream: None,
            ..Default::default()
        };
        w3.queue_and_stamp(Some([7, 8, 9, 10, 11, 12]), 2, &mut || {});
        assert_eq!(w3.records, [[7, 8, 9, 10, 11, 12, 0]]);
        assert_eq!(w3.emit_count, 0);
    }

    #[test]
    fn flush_current_sizes_notifies_writes_and_pops() {
        let mut w = queued(usize::MAX, 700, 900);
        // No head record: nothing, no pop.
        assert_eq!(w.flush_current(2, 0, &mut || {}), None);
        w.records = vec![[10, 0, 12, 13, 14, 15, 650], [1, 2, 3, 4, 5, 6, 7]];
        let popped = w.flush_current(2, 0, &mut || {});
        assert_eq!(popped, Some([10, 50, 12, 13, 14, 15, 650]));
        assert_eq!(w.records, [[1, 2, 3, 4, 5, 6, 7]]);
        let stream = w.stream.as_ref().unwrap();
        assert_eq!(stream.notified, [(0, 2), (650, 0)]);
        assert_eq!(stream.writes.len(), 1);
        assert_eq!(&stream.writes[0][4..8], &50u32.to_le_bytes());
        // Absent stream: only the pop runs.
        let mut w2: QueuedRecordWriter<FakeStream> = QueuedRecordWriter {
            stream: None,
            ..Default::default()
        };
        w2.records = vec![[3, 0, 0, 0, 0, 0, 44]];
        assert_eq!(w2.flush_current(2, 0, &mut || {}), Some([3, 0, 0, 0, 0, 0, 44]));
        assert!(w2.records.is_empty());
    }

    #[test]
    fn flush_all_honours_the_flag_per_iteration() {
        let mut w = queued(usize::MAX, 100, 900);
        w.records = vec![
            [1, 0, 0, 0, 0, 0, 10],
            [2, 0, 0, 0, 0, 0, 20],
            [3, 0, 0, 0, 0, 0, 30],
        ];
        // Flag reads: clear, set, clear — one read per iteration.
        let reads = Cell::new(0);
        let freed = w.flush_all(2, 0, &mut || {
            let n = reads.get();
            reads.set(n + 1);
            n == 1
        }, &mut || {});
        assert!(w.records.is_empty());
        assert_eq!(reads.get(), 3);
        // The middle record went through the flush (size stored,
        // written); the other two were freed by the direct pops.
        assert_eq!(freed, [[1, 0, 0, 0, 0, 0, 10], [3, 0, 0, 0, 0, 0, 30]]);
        let stream = w.stream.as_ref().unwrap();
        assert_eq!(stream.writes.len(), 1);
        assert_eq!(&stream.writes[0][4..8], &80u32.to_le_bytes());
        assert_eq!(stream.notified, [(0, 2), (20, 0)]);
    }

    #[test]
    fn begin_group_record_assembles_notifies_and_writes() {
        let mut w = writer(usize::MAX);
        w.stream.position_field = 321;
        w.record = [9; 6];
        w.slot_argument = 55;
        w.current_value = 66;
        let prepared = Cell::new(0);
        let params = GroupRecordParams {
            kind: 1,
            flags: 0xffff_ffff,
            value: 0x1234,
        };
        w.begin_group_record(&params, &[0xaaaa, 0xbbbb], 2, &mut || {
            prepared.set(prepared.get() + 1);
        }, &mut || {});
        assert_eq!(prepared.get(), 1);
        assert_eq!(
            w.record,
            [0xbbbb, 0, 0x3003_2fe0, 0x1234, 0, 0x0000_000f]
        );
        assert_eq!(w.slot_argument, 321);
        assert_eq!(w.current_value, 0);
        assert_eq!(w.stream.notified, [(0, 2)]);
        assert_eq!(w.stream.writes.len(), 1);
        assert_eq!(w.stream.writes[0].len(), 24);
        assert_eq!(&w.stream.writes[0][8..12], &0x3003_2fe0u32.to_le_bytes());
        assert_eq!(&w.stream.writes[0][20..24], &0x0000_000fu32.to_le_bytes());
        assert_eq!(w.error_code, 0);
    }

    #[test]
    fn write_pending_block_counts_only_a_present_nonempty_block() {
        let mut w = writer(usize::MAX);
        let order = Cell::new(0);
        let result = w.write_pending_block(
            Some(&[1, 2, 3]),
            2,
            &mut || order.set(1),
            &mut || assert_eq!(order.get(), 1),
            &mut || {},
        );
        assert_eq!(result, 0);
        assert_eq!(w.emit_count, 1);
        assert_eq!(w.stream.notified, [(0, 2)]);
        assert_eq!(w.stream.writes, [vec![1, 2, 3]]);
        // Absent block: no count, write result still returned.
        let result = w.write_pending_block(None, 2, &mut || {}, &mut || {}, &mut || {});
        assert_eq!(result, 0);
        assert_eq!(w.emit_count, 1);
        // Empty block: written (count zero) but not counted.
        let result = w.write_pending_block(Some(&[]), 2, &mut || {}, &mut || {}, &mut || {});
        assert_eq!(result, 0);
        assert_eq!(w.emit_count, 1);
        assert_eq!(w.stream.writes.len(), 2);
        // Short write: the result is ten and the counter still counts.
        let mut w2 = writer(1);
        let result = w2.write_pending_block(Some(&[9, 9, 9]), 2, &mut || {}, &mut || {}, &mut || {});
        assert_eq!(result, 10);
        assert_eq!(w2.error_code, 10);
        assert_eq!(w2.emit_count, 1);
    }

    #[test]
    fn register_creates_the_tracker_once_and_marks_once() {
        let mut tracker = RecordTracker::default();
        let mut record = TrackedRecord {
            identity: 42,
            flags: 0,
        };
        register_tracked_record(&mut tracker, 7, &mut record);
        assert_eq!(tracker.created_with, Some(1001));
        assert_eq!(tracker.inserted, [(7, 42)]);
        assert_eq!(record.flags, 0x20);
        assert_eq!(tracker.marked_count, 1);
        // Second registration: no re-creation, insert still runs,
        // the already-marked record does not count again.
        register_tracked_record(&mut tracker, 8, &mut record);
        assert_eq!(tracker.created_with, Some(1001));
        assert_eq!(tracker.inserted, [(7, 42), (8, 42)]);
        assert_eq!(tracker.marked_count, 1);
        // A record whose other flag bits are set keeps them.
        let mut other = TrackedRecord {
            identity: 43,
            flags: 0x100,
        };
        register_tracked_record(&mut tracker, 9, &mut other);
        assert_eq!(other.flags, 0x120);
        assert_eq!(tracker.marked_count, 2);
    }

    #[test]
    fn drain_attached_items_destroys_then_frees_in_order() {
        let mut items = vec![5, 6, 7];
        let destroyed = std::cell::RefCell::new(Vec::new());
        let freed = drain_attached_items(&mut items, &mut |item| {
            destroyed.borrow_mut().push(item);
        });
        assert_eq!(freed, [5, 6, 7]);
        assert_eq!(*destroyed.borrow(), [5, 6, 7]);
        assert!(items.is_empty());
        // Empty list: nothing runs.
        let mut empty: Vec<u32> = Vec::new();
        let freed = drain_attached_items(&mut empty, &mut |_| panic!("no destroy expected"));
        assert!(freed.is_empty());
    }

    #[test]
    fn destroy_all_files_empties_and_clears_the_map() {
        let mut owner = FileMapOwner {
            files: Some(vec![11, 12]),
        };
        let destroyed = std::cell::RefCell::new(Vec::new());
        let freed = owner.destroy_all_files(&mut |file| {
            destroyed.borrow_mut().push(file);
        });
        assert_eq!(freed, [11, 12]);
        assert_eq!(*destroyed.borrow(), [11, 12]);
        assert_eq!(owner.files, None);
        // No map: nothing runs.
        let freed = owner.destroy_all_files(&mut |_| panic!("no destroy expected"));
        assert!(freed.is_empty());
    }

    #[test]
    fn version_check_formats_only_above_the_supported_version() {
        let file = VersionedFile {
            name: "plugin.esm".to_string(),
            version: 1.0,
        };
        let mut counter: i32 = 3;
        let formatted = std::cell::RefCell::new(Vec::new());
        let result = file.exceeds_supported_version(&mut counter, &mut |name| {
            formatted.borrow_mut().push(name.to_string());
        });
        assert!(result);
        assert_eq!(*formatted.borrow(), ["plugin.esm"]);
        // Decrement then increment: a healthy counter is unchanged.
        assert_eq!(counter, 3);
        // A zero counter is clamped after the decrement, so it
        // ends at one.
        let mut zero: i32 = 0;
        assert!(file.exceeds_supported_version(&mut zero, &mut |_| {}));
        assert_eq!(zero, 1);
        // At and below the supported version: nothing runs.
        for version in [0.94f32, 0.5, 0.0] {
            let file = VersionedFile {
                name: "old.esm".to_string(),
                version,
            };
            let mut counter: i32 = 7;
            let result = file.exceeds_supported_version(&mut counter, &mut |_| {
                panic!("no format expected")
            });
            assert!(!result);
            assert_eq!(counter, 7);
        }
    }

    #[test]
    fn priority_for_flags_reads_only_bit_eight() {
        assert_eq!(priority_for_flags(0), 0);
        assert_eq!(priority_for_flags(8), 5);
        assert_eq!(priority_for_flags(0xff), 5);
        assert_eq!(priority_for_flags(0xf7), 0);
    }
}
