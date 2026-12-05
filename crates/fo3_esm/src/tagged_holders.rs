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

use crate::actor_flags::KARMA_SCALE_TABLE;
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

/// A file owner seen by its open wrapper: a filename string
/// at offset +0x20 and a directory string at offset +0x124.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileOpener {
    /// The filename string.
    pub filename: String,
    /// The directory string.
    pub directory: String,
}

impl FileOpener {
    /// Open the file: the open-file operation runs (a
    /// supplied call — that operation's body is not ported;
    /// the call is carried here) with the directory string,
    /// the filename string, and the two arguments, in that
    /// order, and its result is returned.
    pub fn open_file(
        &self,
        first: u32,
        second: u32,
        open: &mut dyn FnMut(&str, &str, u32, u32) -> bool,
    ) -> bool {
        open(&self.directory, &self.filename, first, second)
    }
}

/// A form a link points at, modelled by the elements the
/// resolution reads: its raw stored value and its type byte
/// at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkTarget {
    /// The raw stored value (the unresolved identifier
    /// before resolution, the form's identity after).
    pub raw: u32,
    /// The type byte.
    pub kind: u8,
}

/// The reference a link is resolved against: the elements
/// the resolution reads from it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkReference {
    /// The file context the reference reports for itself.
    pub file_context: u32,
    /// The reference's name string.
    pub name: String,
    /// The dword at offset +0xc.
    pub field_0c: u32,
}

/// The report a failed link resolution emits, in its three
/// shapes: with the reference's name, with the reference's
/// dword field, or with the identifier alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkReport {
    /// The identifier and the reference's name.
    WithName(u32, String),
    /// The identifier and the reference's dword field.
    WithField(u32, u32),
    /// The identifier alone (no reference).
    Bare(u32),
}

/// A link: a target pointer at offset +4 that starts as an
/// unresolved identifier and is resolved against a
/// reference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Link {
    /// The target, when the link field is set.
    pub target: Option<LinkTarget>,
}

impl Link {
    /// Resolve the link: an unset field returns at once and
    /// the reference is untouched. Otherwise the identifier
    /// is the field's raw value; the id-remap call runs with
    /// the identifier (passed by reference, so the remap is
    /// observable) and the reference's file context; the
    /// lookup call then runs with the remapped identifier
    /// and its result replaces the field. A found target
    /// whose type byte is neither 0x29 nor 0x55 is cleared
    /// back to unset. When the field is unset afterwards,
    /// exactly one report runs: with a reference, its
    /// editor-name-length call runs first (a supplied call;
    /// that operation's body is not ported) — a non-zero
    /// length reports the identifier with the reference's
    /// name, a zero length reports it with the reference's
    /// dword field; with no reference, the identifier alone
    /// is reported. (With the field set and no reference,
    /// the original dereferences the absent reference for
    /// the file context — undefined behaviour, outside the
    /// match scope; the port passes zero as the context.)
    pub fn resolve(
        &mut self,
        reference: Option<&LinkReference>,
        remap: &mut dyn FnMut(&mut u32, u32),
        lookup: &mut dyn FnMut(u32) -> Option<LinkTarget>,
        editor_name_length: &mut dyn FnMut(&LinkReference) -> u32,
        report: &mut dyn FnMut(LinkReport),
    ) {
        let mut target = match self.target {
            None => return,
            Some(target) => target,
        };
        let mut id = target.raw;
        let file_context = reference.map(|r| r.file_context).unwrap_or(0);
        remap(&mut id, file_context);
        target = match lookup(id) {
            None => {
                self.target = None;
                self.report_unresolved(id, reference, editor_name_length, report);
                return;
            }
            Some(found) => found,
        };
        if target.kind != 0x29 && target.kind != 0x55 {
            self.target = None;
            self.report_unresolved(id, reference, editor_name_length, report);
            return;
        }
        self.target = Some(target);
    }

    /// The report tail of the resolution: the field is
    /// unset, and exactly one of the three report shapes
    /// runs, as described on the resolution.
    fn report_unresolved(
        &self,
        id: u32,
        reference: Option<&LinkReference>,
        editor_name_length: &mut dyn FnMut(&LinkReference) -> u32,
        report: &mut dyn FnMut(LinkReport),
    ) {
        match reference {
            Some(reference) => {
                if editor_name_length(reference) != 0 {
                    report(LinkReport::WithName(id, reference.name.clone()));
                } else {
                    report(LinkReport::WithField(id, reference.field_0c));
                }
            }
            None => report(LinkReport::Bare(id)),
        }
    }
}

/// The one-time scale-table state the settings reset
/// initializes: an initialized flag and the five scale
/// slots, held as one explicit state (the original keeps
/// them in globals).
#[derive(Clone, Debug, PartialEq)]
pub struct ScaleTableState {
    /// Whether the one-time initialization has run.
    pub initialized: bool,
    /// The five scale slots.
    pub table: [f32; 5],
}

impl Default for ScaleTableState {
    fn default() -> Self {
        ScaleTableState {
            initialized: false,
            table: [0.0; 5],
        }
    }
}

/// An AI settings block: byte fields at offsets +4..+8, a
/// dword at +0xc, byte fields at +0x10..+0x13, and a dword
/// at +0x14. (The bytes at +9..+0xb belong to no field the
/// reset touches.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AiSettingsBlock {
    /// The byte at +4.
    pub byte_04: u8,
    /// The byte at +5.
    pub byte_05: u8,
    /// The byte at +6.
    pub byte_06: u8,
    /// The byte at +7.
    pub byte_07: u8,
    /// The byte at +8.
    pub byte_08: u8,
    /// The dword at +0xc.
    pub dword_0c: u32,
    /// The byte at +0x10.
    pub byte_10: u8,
    /// The byte at +0x11.
    pub byte_11: u8,
    /// The byte at +0x12.
    pub byte_12: u8,
    /// The byte at +0x13.
    pub byte_13: u8,
    /// The dword at +0x14.
    pub dword_14: u32,
}

impl AiSettingsBlock {
    /// Reset the block: the byte at +5 becomes four and
    /// every other field becomes zero, in field order. Then,
    /// only when the scale-table state has not been
    /// initialized yet: the first scale value is loaded, the
    /// initialized flag is set, the value is stored into the
    /// first slot, and the remaining four values are stored
    /// in order.
    pub fn reset(&mut self, scale: &mut ScaleTableState) {
        let was_initialized = scale.initialized;
        self.byte_04 = 0;
        self.byte_05 = 4;
        self.byte_06 = 0;
        self.byte_07 = 0;
        self.byte_08 = 0;
        self.dword_0c = 0;
        self.byte_10 = 0;
        self.byte_11 = 0;
        self.byte_12 = 0;
        self.byte_13 = 0;
        self.dword_14 = 0;
        if !was_initialized {
            let first = KARMA_SCALE_TABLE[0];
            scale.initialized = true;
            scale.table[0] = first;
            scale.table[1] = KARMA_SCALE_TABLE[1];
            scale.table[2] = KARMA_SCALE_TABLE[2];
            scale.table[3] = KARMA_SCALE_TABLE[3];
            scale.table[4] = KARMA_SCALE_TABLE[4];
        }
    }
}

/// An owner that forwards a call to its member sub-object
/// at offset +0x18, gated by a global flag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemberForwarder;

impl MemberForwarder {
    /// Forward the argument to the member (a supplied call;
    /// the member is the call's own this, fixed by the row):
    /// when the supplied global flag reads set, nothing
    /// runs; when it reads clear, the member call runs with
    /// the argument unchanged.
    pub fn forward(
        &self,
        argument: u32,
        suppressed: bool,
        call: &mut dyn FnMut(u32),
    ) {
        if !suppressed {
            call(argument);
        }
    }
}

/// An object seen by the dispatch rows: an identity value
/// and the raw base value of its based sub-object at offset
/// +0x1c (zero when absent). The sub-object's receiver sits
/// at base + 0x90 + 0x18.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DispatchObject {
    /// The object's identity, passed to the dispatch callee.
    pub identity: u32,
    /// The raw base value of the based sub-object.
    pub base: u32,
}

impl DispatchObject {
    /// The dispatch receiver value: the base plus 0x90, or
    /// nothing when the base is absent or the addition wraps
    /// to zero; the receiver itself is a further +0x18.
    fn receiver(&self) -> Option<u32> {
        if self.base == 0 {
            return None;
        }
        let shifted = self.base.wrapping_add(0x90);
        if shifted == 0 {
            return None;
        }
        Some(shifted.wrapping_add(0x18))
    }
}

/// Query through a based sub-object: an absent object, an
/// absent base, or a base whose +0x90 wraps to zero all
/// read as zero and no call runs. Otherwise the dispatch
/// callee runs (a supplied call) with the receiver value
/// and the object's identity, and its result is returned.
pub fn dispatch_query(
    object: Option<&DispatchObject>,
    callee: &mut dyn FnMut(u32, u32) -> i32,
) -> i32 {
    let mut result = 0;
    if let Some(object) = object {
        if let Some(receiver) = object.receiver() {
            result = callee(receiver, object.identity);
        }
    }
    result
}

/// Notify through a based sub-object: an absent owner, an
/// absent base, or a base whose +0x90 wraps to zero all run
/// nothing. Otherwise the dispatch callee runs (a supplied
/// call) with the receiver value and the arguments (owner
/// identity, key, first float, second float) in order.
pub fn dispatch_notify(
    owner: Option<&DispatchObject>,
    key: i32,
    first: f32,
    second: f32,
    callee: &mut dyn FnMut(u32, u32, i32, f32, f32),
) {
    if let Some(owner) = owner {
        if let Some(receiver) = owner.receiver() {
            callee(receiver, owner.identity, key, first, second);
        }
    }
}

/// An object whose five int fields sit at byte offsets
/// +4..+8, modelled as its twelve bytes: each field read
/// takes a four-byte window at its offset, so the windows
/// overlap exactly as the original's pointers do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntFieldBlock {
    /// The object's bytes.
    pub bytes: [u8; 12],
}

impl IntFieldBlock {
    /// Stream-load the five int fields: only when the flags
    /// byte has bit 8 set, the int-read callee runs (a
    /// supplied call, carrying the count of one) five times
    /// in order, once per field offset +4, +5, +6, +7, +8,
    /// each time on the four-byte window at that offset.
    pub fn load_int_fields(&mut self, flags: u8, read: &mut dyn FnMut(&mut [u8])) {
        if flags & 8 != 0 {
            for offset in 4..=8usize {
                read(&mut self.bytes[offset..offset + 4]);
            }
        }
    }
}

/// An object whose five short fields sit at byte offsets
/// +4..+8, modelled as its ten bytes: each field read takes
/// a two-byte window at its offset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShortFieldBlock {
    /// The object's bytes.
    pub bytes: [u8; 10],
}

impl ShortFieldBlock {
    /// Stream-load the five short fields: only when the
    /// flags value has bit 8 set, the short-read callee runs
    /// (a supplied call, carrying the count of one) five
    /// times in order, once per field offset +4, +5, +6, +7,
    /// +8, each time on the two-byte window at that offset.
    pub fn load_short_fields(&mut self, flags: i32, read: &mut dyn FnMut(&mut [u8])) {
        if flags & 8 != 0 {
            for offset in 4..=8usize {
                read(&mut self.bytes[offset..offset + 2]);
            }
        }
    }
}

/// An owner of a twenty-byte value block at offset +4 that
/// moves to and from a context.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContextBlockOwner {
    /// The value block at +4.
    pub block: [u8; 20],
}

impl ContextBlockOwner {
    /// Save the block to the context: only when the supplied
    /// context flag reads set, the context's write callee
    /// runs (a supplied call) with the block, its length of
    /// twenty (fixed by the row), and the extra argument
    /// zero.
    pub fn save_to_context(
        &self,
        context_flag_set: bool,
        write: &mut dyn FnMut(&[u8; 20], u32),
    ) {
        if context_flag_set {
            write(&self.block, 0);
        }
    }

    /// Load the block from the context: only when the
    /// supplied context flag reads set, the context's read
    /// callee runs (a supplied call) with the block and its
    /// length of twenty (fixed by the row).
    pub fn load_from_context(
        &mut self,
        context_flag_set: bool,
        read: &mut dyn FnMut(&mut [u8; 20]),
    ) {
        if context_flag_set {
            read(&mut self.block);
        }
    }
}

/// A map base holding one heap pointer at offset +8, seen
/// through its scalar-deleting destroy: the held pointer is
/// released first, and the object itself is released only
/// when the destroy flags carry bit zero. (The original
/// also reinstalls its class table pointer first, which the
/// port does not model.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnedMapBase {
    /// The held heap pointer value (zero for none).
    pub held_pointer: u32,
    /// The object's own identity value, returned by the
    /// destroy either way.
    pub identity: u32,
}

impl OwnedMapBase {
    /// Destroy the object: the heap-release call (a supplied
    /// call) runs on the held pointer when it is non-zero;
    /// then, when `flags` bit zero is set, the same call runs
    /// on the object's own identity. The identity is
    /// returned either way.
    pub fn destroy(&self, flags: u32, release: &mut dyn FnMut(u32)) -> u32 {
        if self.held_pointer != 0 {
            release(self.held_pointer);
        }
        if flags & 1 != 0 {
            release(self.identity);
        }
        self.identity
    }
}

/// One item of the deep-copied list: a twelve-byte record of
/// three dwords, copied whole.
pub type DeepCopyItem = [u32; 3];

/// An owner of a list of twelve-byte items that is filled
/// by deep-copying another object's list, reached through a
/// runtime cast of an integer argument.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeepCopyListOwner {
    /// The held items, in list order.
    pub items: Vec<DeepCopyItem>,
}

impl DeepCopyListOwner {
    /// Copy the cast source's list into this one: a failed
    /// cast (a supplied call) leaves this list untouched.
    /// Otherwise this list is cleared first (its own clear
    /// member), then the source list is walked in order — a
    /// null item ends the walk — and each item is copied and
    /// appended at the tail: the first copy fills the empty
    /// head slot, every later copy needs a fresh node from
    /// the node-allocation call (a supplied call), and a
    /// failed node allocation drops that copy, leaving the
    /// list as it was for that item.
    pub fn copy_list_from_argument(
        &mut self,
        argument: i32,
        cast: &mut dyn FnMut(i32) -> Option<Vec<Option<DeepCopyItem>>>,
        node_allocates: &mut dyn FnMut() -> bool,
    ) {
        let source = match cast(argument) {
            None => return,
            Some(source) => source,
        };
        self.items.clear();
        let mut head_slot_free = true;
        for item in source {
            let copy = match item {
                None => break,
                Some(item) => item,
            };
            if head_slot_free {
                head_slot_free = false;
                self.items.push(copy);
            } else if node_allocates() {
                self.items.push(copy);
            }
        }
    }
}

/// One entry of the counted form list: a form identifier at
/// offset +0 and a signed count at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountedFormEntry {
    /// The form identifier.
    pub form: u32,
    /// The held count.
    pub count: i32,
}

/// A list of counted form entries, adjusted one form at a
/// time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountedFormList {
    /// The entries, in list order.
    pub entries: Vec<CountedFormEntry>,
}

impl CountedFormList {
    /// Add `count` of `form`: a null form, or a zero count,
    /// changes nothing (checked in that order). Otherwise
    /// the first entry holding the form gains the count (a
    /// plain wrapping add); a sum of zero removes that
    /// entry. With no matching entry, a new entry holding
    /// the form and the count is appended.
    pub fn add(&mut self, form: u32, count: i32) {
        if form == 0 {
            return;
        }
        if count == 0 {
            return;
        }
        for index in 0..self.entries.len() {
            if self.entries[index].form == form {
                let sum = self.entries[index].count.wrapping_add(count);
                if sum == 0 {
                    self.entries.remove(index);
                } else {
                    self.entries[index].count = sum;
                }
                return;
            }
        }
        self.entries.push(CountedFormEntry { form, count });
    }
}

/// One entry of the keyed value list: a key at offset +0, a
/// zeroed dword at offset +4, and a value at offset +8.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyedValueEntry {
    /// The entry key.
    pub key: i32,
    /// The held value (a raw pointer-sized value).
    pub value: u32,
}

/// A list of keyed values, set one key at a time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyedValueList {
    /// The entries, in list order.
    pub entries: Vec<KeyedValueEntry>,
}

impl KeyedValueList {
    /// Set the value for `key`: a zero key changes nothing.
    /// The first entry holding the key has its value
    /// replaced, whatever the new value is. With no matching
    /// entry, a null value changes nothing; any other value
    /// appends a new entry holding the key and the value.
    pub fn set(&mut self, key: i32, value: u32) {
        if key == 0 {
            return;
        }
        for entry in &mut self.entries {
            if entry.key == key {
                entry.value = value;
                return;
            }
        }
        if value == 0 {
            return;
        }
        self.entries.push(KeyedValueEntry { key, value });
    }
}

/// A list of form entries seen by the remap walk: each slot
/// holds an entry whose first dword is a form identifier,
/// or no entry at all.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemapEntryList {
    /// The entry slots, in list order; `None` is a null
    /// entry pointer.
    pub entries: Vec<Option<u32>>,
}

impl RemapEntryList {
    /// Remap every entry's identifier: unless `flags`
    /// carries bit two, nothing runs. Otherwise the slots
    /// are walked in order — a null entry is skipped — and
    /// each identifier goes through the id-remap call (a
    /// supplied call) and its result is stored back. A
    /// non-zero result keeps the entry and advances the
    /// walk; a zero result removes the entry's slot in
    /// place and the walk re-examines the slot that shifted
    /// into its position — except at the final slot, which
    /// is left behind emptied. The second argument is
    /// unused.
    pub fn remap_all(
        &mut self,
        flags: u32,
        _unused: i32,
        remap: &mut dyn FnMut(u32) -> u32,
    ) {
        if flags & 4 == 0 {
            return;
        }
        let mut index = 0;
        while index < self.entries.len() {
            match self.entries[index] {
                None => index += 1,
                Some(id) => {
                    let resolved = remap(id);
                    if resolved != 0 {
                        self.entries[index] = Some(resolved);
                        index += 1;
                    } else if index + 1 == self.entries.len() {
                        // Removing the final slot leaves the
                        // slot itself behind, emptied.
                        self.entries[index] = None;
                        index += 1;
                    } else {
                        self.entries.remove(index);
                    }
                }
            }
        }
    }
}

/// A list of received records: each record is three dwords,
/// filled by the stream in field order and prepended to
/// the list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordReceiver {
    /// The received records, most recent first.
    pub records: Vec<[u32; 3]>,
}

impl RecordReceiver {
    /// Receive the stream's records: unless the stream's
    /// record-list flag (supplied, as the stream reports it)
    /// is set, nothing runs. Otherwise the held list is
    /// cleared first (its own clear member), the stream's
    /// count call (a supplied call) runs once, and that many
    /// records are read: for each, the stream's record-read
    /// call fills the first dword, then its field-read call
    /// runs on the second and on the third dword in order,
    /// and the finished record is prepended to the list.
    pub fn receive(
        &mut self,
        stream_has_records: bool,
        count: &mut dyn FnMut() -> u32,
        read_record: &mut dyn FnMut(&mut u32),
        read_field: &mut dyn FnMut(&mut u32),
    ) {
        if !stream_has_records {
            return;
        }
        self.records.clear();
        let total = count();
        for _ in 0..total {
            let mut record = [0u32; 3];
            read_record(&mut record[0]);
            read_field(&mut record[1]);
            read_field(&mut record[2]);
            self.records.insert(0, record);
        }
    }
}

/// A list of reference-form entries pruned against a form:
/// each slot holds an entry whose first dword is a form
/// identifier, or no entry at all.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefFormList {
    /// The entry slots, in list order; `None` is a null
    /// entry pointer.
    pub entries: Vec<Option<u32>>,
}

impl RefFormList {
    /// Prune the list: unless the form's flag (supplied, as
    /// read from the form) is set, nothing runs. Otherwise
    /// the slots are walked in order: a null entry in the
    /// final slot ends the walk (the empty tail), and a null
    /// entry anywhere else removes its slot. Each other
    /// entry's identifier goes through the id-remap call (a
    /// supplied call) — a zero identifier skips the call —
    /// and the result is stored back: a non-zero result
    /// keeps the entry and advances the walk, a zero result
    /// removes the entry's slot and the walk re-examines
    /// the slot that shifted into its position — except
    /// when the slot is the only one, which is left behind
    /// emptied.
    pub fn prune(&mut self, form_flag_set: bool, remap: &mut dyn FnMut(u32) -> u32) {
        if !form_flag_set {
            return;
        }
        let mut index = 0;
        while index < self.entries.len() {
            match self.entries[index] {
                None => {
                    if index + 1 == self.entries.len() {
                        break;
                    }
                    self.entries.remove(index);
                }
                Some(id) => {
                    let resolved = if id != 0 { remap(id) } else { 0 };
                    if resolved != 0 {
                        self.entries[index] = Some(resolved);
                        index += 1;
                    } else if index == 0 && self.entries.len() == 1 {
                        // Removing the only slot at the head
                        // leaves the slot itself behind,
                        // emptied.
                        self.entries[index] = None;
                        index += 1;
                    } else {
                        self.entries.remove(index);
                    }
                }
            }
        }
    }
}

/// A texture form as the path query sees it: its string at
/// offset +4, which may itself be absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextureFormView {
    /// The texture's path string, when its string pointer
    /// is set.
    pub path: Option<String>,
}

/// The path of a form: when the form casts to a texture
/// (the cast is a supplied call), the texture's string is
/// the result, an absent string becoming the empty string.
/// Otherwise the path call (a supplied call) runs with the
/// form and the argument, and its result is the path, an
/// absent result likewise becoming the empty string.
pub fn form_path(
    form: u32,
    argument: i32,
    cast: &mut dyn FnMut(u32) -> Option<TextureFormView>,
    path_of: &mut dyn FnMut(u32, i32) -> Option<String>,
) -> String {
    match cast(form) {
        Some(texture) => texture.path.unwrap_or_default(),
        None => path_of(form, argument).unwrap_or_default(),
    }
}

/// Convert a double to an integer the way the original's
/// float-to-int conversion does: truncate toward zero, and
/// when the truncated value falls outside the integer
/// range — as NaN and the infinities do — yield the
/// integer minimum instead of saturating.
fn truncate_value_to_i32(value: f64) -> i32 {
    let truncated = value.trunc();
    if truncated.is_nan() || truncated < i32::MIN as f64 || truncated > i32::MAX as f64 {
        i32::MIN
    } else {
        truncated as i32
    }
}

/// The value of a form: a value form (reached through a
/// supplied cast call) yields its stored value. Else a
/// magic item (a supplied cast call performing the cast
/// and the item's virtual value call, whose result is a
/// double) yields that double converted to an integer by
/// `truncate_value_to_i32` — the original converts through
/// its float-to-int helper, which truncates toward zero and
/// yields the integer minimum when the truncated value
/// falls outside the integer range, NaN included. Else an
/// alchemy item (the same shape
/// of supplied call) yields the same conversion. When no
/// cast matches, the result is -1.
pub fn form_value(
    form: u32,
    value_cast: &mut dyn FnMut(u32) -> Option<i32>,
    magic_cast: &mut dyn FnMut(u32) -> Option<f64>,
    alchemy_cast: &mut dyn FnMut(u32) -> Option<f64>,
) -> i32 {
    if let Some(value) = value_cast(form) {
        return value;
    }
    if let Some(result) = magic_cast(form) {
        return truncate_value_to_i32(result);
    }
    if let Some(result) = alchemy_cast(form) {
        return truncate_value_to_i32(result);
    }
    -1
}


/// Remove one value from the global form registry: the
/// registry object is a global, carried here as the remove
/// call itself (a supplied call), which receives the value.
pub fn registry_remove(value: u32, remove: &mut dyn FnMut(u32)) {
    remove(value);
}

/// Register or remove in the global form registry: a zero
/// second argument runs the registry's remove call (a
/// supplied call) on the first argument; any other second
/// argument runs the paired register call (a supplied call)
/// with both arguments, in order. The registry object is a
/// global, carried as the two calls.
pub fn registry_remove_or_register(
    first: u32,
    second: u32,
    remove: &mut dyn FnMut(u32),
    register: &mut dyn FnMut(u32, u32),
) {
    if second == 0 {
        remove(first);
    } else {
        register(first, second);
    }
}

/// One entry of an entry table: an individually allocated
/// record whose attached object pointer sits partway
/// through it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TableEntry {
    /// The entry's own identity value, released at destroy.
    pub identity: u32,
    /// The attached object's identity value (zero for none).
    pub attached: u32,
}

/// A table of individually allocated entries: a first
/// dword, a flag byte, a second dword, the entry list (its
/// length is the table's count byte), and a tail member
/// pointer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryTable {
    /// The table's own identity value.
    pub identity: u32,
    /// The first stored dword.
    pub first_word: u32,
    /// The stored flag byte.
    pub flag: u8,
    /// The second stored dword.
    pub second_word: u32,
    /// The entries, in table order.
    pub entries: Vec<Option<TableEntry>>,
    /// The tail member's identity value (zero for none).
    pub tail_member: u32,
}

impl EntryTable {
    /// Destroy the table: for each entry in order, a
    /// present entry's attached object is released through
    /// its release call (a supplied call) when the attached
    /// value is non-zero, and the entry itself is then
    /// released through the heap-release call (a supplied
    /// call). The entry list is then dropped (the original
    /// frees its block unconditionally). Finally the tail
    /// member, when non-zero, goes through the check call
    /// (a supplied call): only a zero check result runs the
    /// member's own release call (a supplied call) on it.
    pub fn destroy(
        &mut self,
        release_attached: &mut dyn FnMut(u32),
        release: &mut dyn FnMut(u32),
        tail_check: &mut dyn FnMut(u32) -> bool,
        tail_release: &mut dyn FnMut(u32),
    ) {
        for entry in self.entries.iter().flatten() {
            if entry.attached != 0 {
                release_attached(entry.attached);
            }
            release(entry.identity);
        }
        self.entries.clear();
        if self.tail_member != 0 && !tail_check(self.tail_member) {
            tail_release(self.tail_member);
        }
    }
}

/// An owner whose only member is an entry table pointer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableOwner {
    /// The held table, when present.
    pub table: Option<Box<EntryTable>>,
}

impl TableOwner {
    /// Destroy the owner: a present table is destroyed
    /// through the entry-table destroy (the same seams),
    /// then released through the heap-release call (a
    /// supplied call), and the slot is emptied after the
    /// release. (The original also reinstalls its type
    /// identity, which the port's type system carries.)
    pub fn destroy(
        &mut self,
        release_attached: &mut dyn FnMut(u32),
        release: &mut dyn FnMut(u32),
        tail_check: &mut dyn FnMut(u32) -> bool,
        tail_release: &mut dyn FnMut(u32),
    ) {
        if let Some(mut table) = self.table.take() {
            let identity = table.identity;
            table.destroy(release_attached, release, tail_check, tail_release);
            release(identity);
        }
    }
}

/// A holder of one heap string-like object: the held
/// pointer, two stored words, and the holder's own
/// identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldTextHolder {
    /// The held pointer value (zero for none).
    pub held: u32,
    /// The first stored word.
    pub first_word: u32,
    /// The second stored word.
    pub second_word: u32,
    /// The holder's own identity value, returned by the
    /// destroy either way.
    pub identity: u32,
}

impl HeldTextHolder {
    /// Destroy the holder: when the held pointer is
    /// non-zero, the fixed release callee (a supplied call)
    /// runs on it, and only then are the held pointer, the
    /// second word, and the first word zeroed, in that
    /// order — a zero held pointer skips all three stores.
    /// Then, when `flags` bit zero is set, the heap-release
    /// call (a supplied call) runs on the holder's own
    /// identity. The identity is returned either way. (The
    /// original also reinstalls its type identity, which
    /// the port's type system carries.)
    pub fn destroy(
        &mut self,
        flags: u32,
        release_held: &mut dyn FnMut(u32),
        release: &mut dyn FnMut(u32),
    ) -> u32 {
        if self.held != 0 {
            release_held(self.held);
            self.held = 0;
            self.second_word = 0;
            self.first_word = 0;
        }
        if flags & 1 != 0 {
            release(self.identity);
        }
        self.identity
    }
}

/// A read view of another form's data table, reached
/// through a runtime cast: the table's first word, flag
/// byte, and entries in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormDataView {
    /// The source table's first dword.
    pub first_word: u32,
    /// The source table's flag byte.
    pub flag: u8,
    /// The source table's entries, in order.
    pub entries: Vec<TableEntry>,
}

/// A form holding an optional entry table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormDataHolder {
    /// The held table, when present.
    pub data: Option<Box<EntryTable>>,
}

impl FormDataHolder {
    /// Copy another form's data table into this one. The
    /// runtime cast (a supplied call) yields the source
    /// form's view; a failed cast changes nothing. When the
    /// source has no table, a present own table is
    /// destroyed through the entry-table destroy (the same
    /// seams), released through the heap-release call, and
    /// the slot is emptied. When the source has a table:
    /// an absent own table is created through the create
    /// call (a supplied call — a failed creation is
    /// crash-equivalent in the original, so the call
    /// returns the table), while a present own table is
    /// cleared in place — each present entry's attached
    /// object released (when non-zero) and the entry
    /// released, in order, then the entry list dropped.
    /// The flag byte, the first word, and the count are
    /// then copied in that order; a non-zero count runs
    /// the item-array allocation call (a supplied call)
    /// for that many fresh entries, and the item-copy call
    /// (a supplied call) runs on each pair in order.
    #[allow(clippy::too_many_arguments)]
    pub fn copy_data_from(
        &mut self,
        source: u32,
        cast: &mut dyn FnMut(u32) -> Option<Option<FormDataView>>,
        create_table: &mut dyn FnMut() -> EntryTable,
        allocate_items: &mut dyn FnMut(usize) -> Vec<TableEntry>,
        copy_item: &mut dyn FnMut(&mut TableEntry, &TableEntry),
        release_attached: &mut dyn FnMut(u32),
        release: &mut dyn FnMut(u32),
        tail_check: &mut dyn FnMut(u32) -> bool,
        tail_release: &mut dyn FnMut(u32),
    ) {
        let Some(source_data) = cast(source) else {
            return;
        };
        let Some(view) = source_data else {
            if let Some(mut table) = self.data.take() {
                let identity = table.identity;
                table.destroy(release_attached, release, tail_check, tail_release);
                release(identity);
            }
            return;
        };
        if self.data.is_none() {
            self.data = Some(Box::new(create_table()));
        }
        let table = self.data.as_mut().unwrap();
        if !table.entries.is_empty() {
            for entry in table.entries.iter().flatten() {
                if entry.attached != 0 {
                    release_attached(entry.attached);
                }
                release(entry.identity);
            }
            table.entries.clear();
        }
        table.flag = view.flag;
        table.first_word = view.first_word;
        if !view.entries.is_empty() {
            let mut fresh = allocate_items(view.entries.len());
            for (own, source_entry) in fresh.iter_mut().zip(view.entries.iter()) {
                copy_item(own, source_entry);
            }
            table.entries = fresh.into_iter().map(Some).collect();
        }
    }
}

/// A record whose part sub-object sits one dword in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ForwardRecord {
    /// The part sub-object's identity value.
    pub part: u32,
}

impl ForwardRecord {
    /// Forward to the callee (a supplied call) with this
    /// record's part sub-object and the context argument,
    /// as a tail call: nothing else happens in this row.
    pub fn forward(&self, context: u32, callee: &mut dyn FnMut(u32, u32)) {
        callee(self.part, context);
    }
}

/// A reference-like object whose process pointer is read
/// for the open/close event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventReference {
    /// The process object's identity value (zero for none).
    pub process: u32,
}

/// Handle an open/close event for a reference: a missing
/// reference or a missing event yields false. The event
/// name is compared exactly (terminator included in the
/// original) against the two fixed names; matching either
/// sets the result. Only when the global manager byte —
/// carried here as `manager_suppressed` — is clear and
/// the result is set does anything else happen: the
/// reference's node call (a supplied call) yields the
/// node, and a present node goes to the manager play call
/// (a supplied call) when the sound query (a supplied
/// call) answers true; otherwise the reference's process,
/// when non-zero, goes through the animation-get call (a
/// supplied call), and a present animation receives the
/// play call (a supplied call) with the node. The result
/// is returned either way.
#[allow(clippy::too_many_arguments)]
pub fn open_close_event(
    reference: Option<&EventReference>,
    event_name: Option<&str>,
    manager_suppressed: bool,
    node_of: &mut dyn FnMut() -> Option<u32>,
    sound_enabled: &mut dyn FnMut() -> bool,
    play_on_manager: &mut dyn FnMut(u32),
    animation_of: &mut dyn FnMut(u32) -> Option<u32>,
    play_animation: &mut dyn FnMut(u32, u32),
) -> bool {
    let (Some(reference), Some(name)) = (reference, event_name) else {
        return false;
    };
    let result = name == "Open" || name == "Close";
    if !manager_suppressed && result {
        if let Some(node) = node_of() {
            if sound_enabled() {
                play_on_manager(node);
            } else if reference.process != 0 {
                if let Some(animation) = animation_of(reference.process) {
                    play_animation(animation, node);
                }
            }
        }
    }
    result
}

/// A value with a scale flag, a stored word, and unsigned
/// minimum/maximum clamp words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScaledValue {
    /// The flags dword; bit seven is the scale flag.
    pub flags: u32,
    /// The stored word.
    pub value: u16,
    /// The minimum clamp word (zero disables the clamp).
    pub minimum: u16,
    /// The maximum clamp word (zero disables the clamp).
    pub maximum: u16,
}

impl ScaledValue {
    /// Read the effective value: with the scale flag set,
    /// the scale is this value divided by one thousand,
    /// rounded once to single precision (computed through
    /// a double intermediate, the standing precision
    /// rule), and the linked object's word — reached
    /// through the global chain, carried here as the
    /// linked-value call (a supplied call) — replaces this
    /// value with the product of the two, truncated toward
    /// zero to a word; a missing link keeps this value.
    /// The clamps then apply as unsigned comparisons: a
    /// non-zero minimum raises a smaller value to it, and
    /// a non-zero maximum lowers a larger value to it.
    pub fn effective_value(&self, linked_value: &mut dyn FnMut() -> Option<u16>) -> u16 {
        let mut value = self.value;
        if self.flags >> 7 & 1 != 0 {
            let scale = (f64::from(self.value) / 1000.0) as f32;
            if let Some(linked) = linked_value() {
                value = (f64::from(linked) * f64::from(scale)) as i32 as u16;
            }
        }
        if self.minimum > 0 && value < self.minimum {
            value = self.minimum;
        }
        if self.maximum > 0 && value > self.maximum {
            value = self.maximum;
        }
        value
    }
}

/// Which part a handler-state creation call produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandlerPart {
    /// The first part: a sixteen-byte object whose
    /// constructor takes the argument one.
    First,
    /// The second part: a sixteen-byte object whose
    /// constructor takes the argument one.
    Second,
    /// The auxiliary part: an eight-byte object.
    Aux,
    /// The first global part: a forty-byte object.
    GlobalFirst,
    /// The second global part: a forty-byte object.
    GlobalSecond,
}

/// The state built by the handler construction: two part
/// pointers, an auxiliary part pointer, a small buffer
/// descriptor, a zeroed data block, a shared capacity
/// word, and the flag bytes the construction writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandlerState {
    /// The first part's identity value (zero when its
    /// creation failed).
    pub first_part: u32,
    /// The second part's identity value (zero when its
    /// creation failed).
    pub second_part: u32,
    /// The auxiliary part's identity value (zero when its
    /// creation failed).
    pub aux_part: u32,
    /// The group word, zeroed by the construction.
    pub group_word: u32,
    /// The buffer's capacity word.
    pub buffer_capacity: u32,
    /// The buffer's used word, zeroed by the construction.
    pub buffer_used: u32,
    /// The buffer's extra word, zeroed by the construction.
    pub buffer_extra: u32,
    /// The data block: zeroed by the construction.
    pub data: Vec<u8>,
    /// The shared capacity word.
    pub shared_capacity: u16,
    /// The six flag bytes the construction clears.
    pub flags_before: [bool; 6],
    /// The flag byte the construction sets.
    pub enabled: bool,
    /// The two flag bytes the construction clears after
    /// the set flag.
    pub flags_after: [bool; 2],
    /// The late flag byte, cleared last.
    pub late_flag: bool,
}

impl HandlerState {
    /// Construct the state: every stored field starts
    /// zeroed (the original zero-stores its field range
    /// and constructs its embedded members to their empty
    /// state). In order: the buffer capacity is set to
    /// 2048, the used and extra words stay zero, the six
    /// flags are cleared, the enabled flag is set, the two
    /// later flags are cleared, and the data block is
    /// zeroed (1020 bytes). The create call (a supplied
    /// call) then runs for the first part and the second
    /// part, the group word is zeroed, the shared capacity
    /// word is set to 100, and the create call runs for
    /// the auxiliary part and the two global parts, whose
    /// results are stored into the two globals — carried
    /// here as explicit parameters. The late flag is
    /// cleared last. A failed creation stores zero and
    /// skips that part's construction; nothing in this row
    /// dereferences a failed part.
    pub fn new(
        create: &mut dyn FnMut(HandlerPart) -> u32,
        first_global: &mut u32,
        second_global: &mut u32,
    ) -> Self {
        let mut state = HandlerState {
            first_part: 0,
            second_part: 0,
            aux_part: 0,
            group_word: 0,
            buffer_capacity: 0x800,
            buffer_used: 0,
            buffer_extra: 0,
            data: vec![0; 1020],
            shared_capacity: 0,
            flags_before: [false; 6],
            enabled: true,
            flags_after: [false; 2],
            late_flag: false,
        };
        state.first_part = create(HandlerPart::First);
        state.second_part = create(HandlerPart::Second);
        state.group_word = 0;
        state.shared_capacity = 100;
        state.aux_part = create(HandlerPart::Aux);
        *first_global = create(HandlerPart::GlobalFirst);
        *second_global = create(HandlerPart::GlobalSecond);
        state.late_flag = false;
        state
    }
}


/// A node in a walkable scene tree: a link chain reached
/// through one virtual call, a thirty-six-byte position
/// block, a twelve-byte vector block, and a child list
/// reached through a second virtual call.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WalkNode {
    /// The link identities in walk order: the first is
    /// the head call's result and each following entry is
    /// the previous link's next field; the walk ends at
    /// the end of the list (a null link in the original).
    pub link_chain: Vec<u32>,
    /// The thirty-six-byte block at the node's position
    /// offset, copied whole by the placement call.
    pub position_block: [u32; 9],
    /// The twelve-byte block at the node's vector
    /// offset, copied by one call and pointed to by
    /// another.
    pub vector_block: [u32; 3],
    /// The child nodes, in child-list index order.
    pub children: Vec<WalkNode>,
}

/// The argument object of the placement walk: an
/// identity and the field the placement call reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WalkArg {
    /// The argument object's identity value.
    pub id: u32,
    /// The field at the argument's fixed offset, passed
    /// to the placement call as its fourth argument.
    pub field: u32,
}

/// Walk a node tree for placement: a missing node yields
/// zero. The node's link chain is walked in order; when
/// an entry equals the sentinel identity — carried here
/// as an explicit parameter — the check call (a supplied
/// call) runs with the node and the third argument, and
/// when it answers true the placement call (a supplied
/// call) runs with the first argument, the argument
/// object twice, its field, and copies of the node's
/// position and vector blocks, and the result starts at
/// one. The children are then walked in order with the
/// same arguments and their results added. The result is
/// returned.
#[allow(clippy::too_many_arguments)]
pub fn place_walk_node(
    node: Option<&WalkNode>,
    sentinel: u32,
    first: i32,
    third: i32,
    arg: &WalkArg,
    check: &mut dyn FnMut(&WalkNode, i32) -> bool,
    apply: &mut dyn FnMut(i32, u32, u32, u32, [u32; 9], [u32; 3]),
) -> i32 {
    let Some(node) = node else {
        return 0;
    };
    let mut result = 0i32;
    if node.link_chain.iter().any(|link| *link == sentinel) && check(node, third) {
        apply(first, arg.id, arg.id, arg.field, node.position_block, node.vector_block);
        result = 1;
    }
    for child in &node.children {
        result = result.wrapping_add(place_walk_node(
            Some(child),
            sentinel,
            first,
            third,
            arg,
            check,
            apply,
        ));
    }
    result
}

/// The context object of the manager walk: the field
/// the manager call receives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WalkContext {
    /// The field at the context's fixed offset, passed
    /// to the manager call as its first argument.
    pub field: u32,
}

/// Walk a node tree for the manager: a missing node
/// yields zero. The node's link chain is walked in
/// order; when an entry equals the sentinel identity —
/// carried here as an explicit parameter — the check
/// call (a supplied call) runs with the node and the
/// third argument, and when it answers true the
/// context's field is read first, then the measure call
/// (a supplied call) yields a single-precision value,
/// and the manager call (a supplied call) runs with the
/// manager identity, the field, the node's vector
/// block, the fifth argument, and that value; the sum
/// starts at one. The children are then walked in order
/// with the same arguments and their results added. The
/// sum is returned.
#[allow(clippy::too_many_arguments)]
pub fn manager_walk_node(
    node: Option<&WalkNode>,
    sentinel: u32,
    manager: u32,
    third: u32,
    context: &WalkContext,
    fifth: u32,
    check: &mut dyn FnMut(&WalkNode, u32) -> bool,
    measure: &mut dyn FnMut(&WalkContext) -> f32,
    apply: &mut dyn FnMut(u32, u32, [u32; 3], u32, f32),
) -> i32 {
    let Some(node) = node else {
        return 0;
    };
    let mut sum = 0i32;
    if node.link_chain.iter().any(|link| *link == sentinel) && check(node, third) {
        let field = context.field;
        let measured = measure(context);
        apply(manager, field, node.vector_block, fifth, measured);
        sum = 1;
    }
    for child in &node.children {
        sum = sum.wrapping_add(manager_walk_node(
            Some(child),
            sentinel,
            manager,
            third,
            context,
            fifth,
            check,
            measure,
            apply,
        ));
    }
    sum
}

/// Apply a call over a node tree: a missing node does
/// nothing. When the node's link chain contains the
/// sentinel identity — carried here as an explicit
/// parameter — the apply call (a supplied call) runs
/// with the node and the argument. The children are
/// then visited in order with the same argument.
pub fn apply_to_walk_tree(
    node: Option<&WalkNode>,
    sentinel: u32,
    arg: u32,
    apply: &mut dyn FnMut(&WalkNode, u32),
) {
    let Some(node) = node else {
        return;
    };
    if node.link_chain.iter().any(|link| *link == sentinel) {
        apply(node, arg);
    }
    for child in &node.children {
        apply_to_walk_tree(Some(child), sentinel, arg, apply);
    }
}

/// A reference in the global scale pass: an identity
/// and its flags dword.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScaleReference {
    /// The reference's identity value.
    pub id: u32,
    /// The flags dword; bits eleven and five gate the
    /// entry.
    pub flags: u32,
}

/// One entry of the global scale pass, in map order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScaleEntry {
    /// The entry's reference (absent for none).
    pub reference: Option<ScaleReference>,
    /// The entry's value dword, read unsigned.
    pub value: u32,
}

/// Run the global scale pass over the entries in order:
/// an entry with no reference is skipped, as is one
/// whose reference flags have bit eleven set or bit
/// five set. For the rest, the amount is the entry's
/// value — read unsigned — times the scale — carried
/// here as an explicit parameter — computed in extended
/// precision and rounded once to single precision.
/// When the global mode word — also an explicit
/// parameter —
/// equals one, the query call (a supplied call) runs on
/// the reference: a true answer runs the pair call (a
/// supplied call) with the amount, zero, and zero; a
/// false answer runs the flagged call (a supplied call)
/// with the amount and true. Any other mode runs the
/// manager call (a supplied call) with the reference,
/// the amount, and true.
#[allow(clippy::too_many_arguments)]
pub fn scale_references(
    entries: &[ScaleEntry],
    scale: f32,
    global_mode: u32,
    query: &mut dyn FnMut(&ScaleReference) -> bool,
    apply_pair: &mut dyn FnMut(&ScaleReference, f32, f32, i32),
    apply_flagged: &mut dyn FnMut(&ScaleReference, f32, bool),
    manager_apply: &mut dyn FnMut(&ScaleReference, f32, bool),
) {
    for entry in entries {
        let Some(reference) = &entry.reference else {
            continue;
        };
        if reference.flags >> 11 & 1 != 0 || reference.flags >> 5 & 1 != 0 {
            continue;
        }
        let amount = (f64::from(entry.value) * f64::from(scale)) as f32;
        if global_mode == 1 {
            if query(reference) {
                apply_pair(reference, amount, 0.0, 0);
            } else {
                apply_flagged(reference, amount, true);
            }
        } else {
            manager_apply(reference, amount, true);
        }
    }
}

/// The object an attach owner can hold: an identity and
/// the value read through its inner pointer (absent
/// when the inner pointer is null).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttachObject {
    /// The object's identity value.
    pub id: u32,
    /// The word read at the inner pointer's fixed
    /// offset (absent when there is no inner pointer).
    pub inner_value: Option<u32>,
}

/// The data an attach owner points to: the held object
/// slot and the use count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttachData {
    /// The held object (absent for an empty slot).
    pub object: Option<AttachObject>,
    /// The use count, incremented at the end of the
    /// ensure call while an object is held.
    pub use_count: u32,
}

/// An owner holding an optional data block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttachOwner {
    /// The data block (absent for none).
    pub data: Option<AttachData>,
}

impl AttachOwner {
    /// Ensure the held object exists: no data block ends
    /// the call at once. When the object slot is empty,
    /// the create call (a supplied call) runs — it builds
    /// a forty-byte object with the fixed kind word five
    /// and yields nothing when its allocation fails —
    /// and its result is stored into the slot; the
    /// register call (a supplied call) then runs with
    /// the argument, the same kind word five, and the
    /// stored object's identity — unconditionally, so a
    /// failed creation registers too, with identity zero
    /// for the empty stored object. The stored object is
    /// then checked: an absent inner value, or an inner
    /// value of zero, runs the release call (a supplied
    /// call) on it and empties the slot. At the end,
    /// while an object is held, the use count is
    /// incremented (wrapping, as the original's
    /// interlocked increment wraps).
    pub fn ensure_object(
        &mut self,
        arg: i32,
        create: &mut dyn FnMut() -> Option<AttachObject>,
        register: &mut dyn FnMut(i32, u32, u32),
        release: &mut dyn FnMut(u32),
    ) {
        let Some(data) = &mut self.data else {
            return;
        };
        if data.object.is_none() {
            data.object = create();
            register(arg, 5, data.object.map_or(0, |object| object.id));
            let clear = match data.object {
                Some(object) => matches!(object.inner_value, None | Some(0)),
                None => false,
            };
            if clear {
                let object = data.object.unwrap();
                release(object.id);
                data.object = None;
            }
        }
        if data.object.is_some() {
            data.use_count = data.use_count.wrapping_add(1);
        }
    }
}

/// An object the classification reads a form word from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClassObject {
    /// The object's form word.
    pub form: u32,
}

/// Classify an object: a missing object, or a failed
/// form check (a supplied call) on its form word,
/// yields zero. The flag call (a supplied call) then
/// sets the result to one when it answers true and
/// three when it answers false. The value call (a
/// supplied call) yields the looked-up id — the value's
/// stored word, or zero when there is no value — and
/// the record call (a supplied call) looks that id up
/// in the fixed global table: no record keeps the
/// result. Two keyed lookups (a supplied call) then run
/// on the record in order, with the two global key
/// words — carried here as explicit parameters: when
/// both are found, a first state of one yields two and
/// otherwise a second state of one yields four. The
/// result is returned.
#[allow(clippy::too_many_arguments)]
pub fn classify_object(
    object: Option<&ClassObject>,
    key_first: u32,
    key_second: u32,
    form_check: &mut dyn FnMut(u32) -> bool,
    flag_check: &mut dyn FnMut(&ClassObject) -> bool,
    value_id: &mut dyn FnMut(&ClassObject) -> Option<u32>,
    record_of: &mut dyn FnMut(u32) -> Option<u32>,
    map_lookup: &mut dyn FnMut(u32, u32) -> Option<u32>,
) -> i32 {
    let Some(object) = object else {
        return 0;
    };
    if !form_check(object.form) {
        return 0;
    }
    let mut result = if flag_check(object) { 1 } else { 3 };
    let id = value_id(object).unwrap_or(0);
    let Some(record) = record_of(id) else {
        return result;
    };
    let first = map_lookup(record, key_first);
    let second = map_lookup(record, key_second);
    if let (Some(first_state), Some(second_state)) = (first, second) {
        if first_state == 1 {
            result = 2;
        } else if second_state == 1 {
            result = 4;
        }
    }
    result
}

/// The parameter block the selected-object play call
/// receives: a time and five flag bytes, all zeroed by
/// the run.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimParams {
    /// The time field, zero.
    pub time: f32,
    /// The five flag bytes, all false.
    pub flags: [bool; 5],
}

/// Run the selected object of an owner: the object call
/// (a supplied call) yields the selected object, and no
/// object ends the run. The record call (a supplied
/// call) yields the record's flags word for the object;
/// association is needed when a record exists whose
/// flags have bit five set and bit six clear. When
/// needed, the association call (a supplied call) runs
/// with false and the object before the play call, and
/// with true and the object after it. The play call (a
/// supplied call) always runs while an object is
/// selected, with a zeroed parameter block. The owner's
/// own identity is only used by the object call, which
/// the caller binds to it.
pub fn run_selected_object(
    get_object: &mut dyn FnMut() -> Option<u32>,
    record_flags: &mut dyn FnMut(u32) -> Option<u16>,
    set_association: &mut dyn FnMut(bool, u32),
    play: &mut dyn FnMut(u32, AnimParams),
) {
    let Some(selected) = get_object() else {
        return;
    };
    let need_association = match record_flags(selected) {
        Some(flags) => flags & 0x20 != 0 && (flags >> 6) & 1 == 0,
        None => false,
    };
    if need_association {
        set_association(false, selected);
    }
    play(selected, AnimParams { time: 0.0, flags: [false; 5] });
    if need_association {
        set_association(true, selected);
    }
}

/// A reference in the door open/close event: its base
/// form word and that form's type byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoorRef {
    /// The reference's identity value.
    pub id: u32,
    /// The base form word, handed to the handler call.
    pub base_form: u32,
    /// The base form's type byte.
    pub base_form_type: u8,
}

/// The player fields the door event resets: a float
/// field and a byte field.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoorPlayerState {
    /// The float field, set to zero on a player door
    /// open.
    pub float_field: f32,
    /// The byte field, set to zero on a player door
    /// open.
    pub byte_field: u8,
}

/// Handle a door open/close event beyond the sibling
/// open/close handling: a missing reference or a
/// missing event name ends the call. The inner call (a
/// supplied call) — the sibling open/close row bound to
/// the same reference and event — runs first. An exact
/// "Open" name then runs the acquire call (a supplied
/// call) with the lock flag 0x10000; the lock value call
/// (a supplied call) yielding a non-zero value runs the
/// handler call (a supplied call) on the base form, a
/// present handler receives the open call (a supplied
/// call) with the reference and the value, and the lock
/// clear call (a supplied call) runs; when the value
/// also equals the player identity — carried here as an
/// explicit parameter — and the handler is a door (the
/// door call, a supplied call), the player state's
/// float and byte fields are zeroed. An exact "Close"
/// name does the same with the lock flag 0x20000 and
/// the close call, without the player part. In either
/// branch, regardless of the lock value, when the
/// global byte — carried here as `global_enabled` — is
/// set and the base form's type byte is 0x1c, the mode
/// call (a supplied call) chooses the notify target:
/// the manager notify call (a supplied call) on true,
/// the fallback notify call (a supplied call) on
/// false; both receive the reference and which of open
/// or close is being notified.
#[allow(clippy::too_many_arguments)]
pub fn door_event(
    reference: Option<&DoorRef>,
    event_name: Option<&str>,
    global_enabled: bool,
    player_id: u32,
    player_state: &mut DoorPlayerState,
    inner: &mut dyn FnMut(),
    acquire: &mut dyn FnMut(&DoorRef, u32),
    lock_value: &mut dyn FnMut(&DoorRef) -> u32,
    handler_of: &mut dyn FnMut(u32) -> Option<u32>,
    on_open: &mut dyn FnMut(u32, &DoorRef, u32),
    on_close: &mut dyn FnMut(u32, &DoorRef, u32),
    clear_lock: &mut dyn FnMut(&DoorRef),
    is_door: &mut dyn FnMut(u32) -> bool,
    use_manager: &mut dyn FnMut() -> bool,
    notify_manager: &mut dyn FnMut(&DoorRef, bool),
    notify_fallback: &mut dyn FnMut(&DoorRef, bool),
) {
    let (Some(reference), Some(name)) = (reference, event_name) else {
        return;
    };
    inner();
    let open = if name == "Open" {
        true
    } else if name == "Close" {
        false
    } else {
        return;
    };
    acquire(reference, if open { 0x10000 } else { 0x20000 });
    let value = lock_value(reference);
    if value != 0 {
        let handler = handler_of(reference.base_form);
        if let Some(handler) = handler {
            if open {
                on_open(handler, reference, value);
            } else {
                on_close(handler, reference, value);
            }
        }
        clear_lock(reference);
        if open && value == player_id {
            if let Some(handler) = handler {
                if is_door(handler) {
                    player_state.float_field = 0.0;
                    player_state.byte_field = 0;
                }
            }
        }
    }
    if global_enabled && reference.base_form_type == 0x1c {
        if use_manager() {
            notify_manager(reference, open);
        } else {
            notify_fallback(reference, open);
        }
    }
}

/// A description the object creation reads a type byte
/// from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreateDesc {
    /// The type byte, handed to the create call.
    pub type_byte: u8,
}

/// Create an object from a description: the
/// thread-local flag word — carried here as an explicit
/// parameter — is read first: whether its low byte's
/// bit zero was clear is remembered, and the bit is set
/// before anything else happens. The create call (a
/// supplied call) then runs with the description's type
/// byte and yields the object; the init call (a
/// supplied call) runs on it with the description; the
/// set call (a supplied call) runs on it with the value
/// argument. At the end the flag bit is restored: set
/// again when it was set at entry, cleared when it was
/// clear. The object is returned. The description is
/// dereferenced unconditionally by the original, so it
/// is taken by reference here.
pub fn create_object_from_desc(
    desc: &CreateDesc,
    value: i32,
    tls_word: &mut u32,
    create: &mut dyn FnMut(u8) -> u32,
    init: &mut dyn FnMut(u32, &CreateDesc),
    set_value: &mut dyn FnMut(u32, i32),
) -> u32 {
    let was_clear = (*tls_word as u8) & 1 == 0;
    *tls_word |= 1;
    let object = create(desc.type_byte);
    init(object, desc);
    set_value(object, value);
    if was_clear {
        *tls_word &= !1;
    } else {
        *tls_word |= 1;
    }
    object
}

/// An item in the mode pass: the reference it acts on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModeItem {
    /// The item's reference identity.
    pub reference: u32,
}

/// One entry of the player cell's list in the mode
/// pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellEntry {
    /// The entry's object identity.
    pub object: u32,
    /// The entry's flags word; bit three excludes the
    /// entry from matching.
    pub flags: u32,
    /// The entry's signed state byte.
    pub state: i8,
}

/// An owner with an embedded item list for the mode
/// pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModeOwner {
    /// The list entries in walk order; an absent item
    /// ends the whole pass when reached.
    pub items: Vec<Option<ModeItem>>,
}

impl ModeOwner {
    /// Apply a mode over the items in order: an absent
    /// item ends the whole pass at once. Each item's
    /// state is found in the player cell's entries —
    /// carried here as an explicit parameter, absent
    /// when there is no cell: the first entry whose
    /// object equals the item's reference with flag bit
    /// three clear gives its state byte, and no match
    /// leaves the state at minus one, which skips the
    /// item. Otherwise the mode selects the flag word —
    /// zero gives 0x40, one gives 0x20, two gives 0x10,
    /// any other mode gives no call — and the apply call
    /// (a supplied call) runs with the reference, the
    /// flag word, and one.
    pub fn apply_mode(
        &self,
        mode: i32,
        cell_entries: Option<&[CellEntry]>,
        apply: &mut dyn FnMut(u32, u32, u32),
    ) {
        for item in &self.items {
            let Some(item) = item else {
                return;
            };
            let state = cell_entries
                .and_then(|entries| {
                    entries
                        .iter()
                        .find(|entry| entry.flags >> 3 & 1 == 0 && entry.object == item.reference)
                })
                .map(|entry| entry.state)
                .unwrap_or(-1);
            if state == -1 {
                continue;
            }
            let flag = match mode {
                0 => 0x40,
                1 => 0x20,
                2 => 0x10,
                _ => continue,
            };
            apply(item.reference, flag, 1);
        }
    }
}

/// Ensure the fourteen equip-icon entries exist: for
/// each index the entry id is the index plus 0x258, and
/// the lookup call (a supplied call) yields the existing
/// entry for that id. A missing entry is created (the
/// create call, a supplied call), given the form id with
/// the set-id call (id, 1), an editor id built as the
/// fixed prefix followed by the index's suffix — the
/// suffix table is carried here as an explicit
/// parameter — a texture path built as the fixed folder
/// prefix, the suffix, and the extension through the
/// texture call, and passed to the register call. The
/// entry, found or created, is stored into the table
/// slot — the global table carried here as an explicit
/// parameter — on every iteration.
#[allow(clippy::too_many_arguments)]
pub fn ensure_equip_icon_entries(
    table: &mut [u32; 14],
    suffixes: &[&str; 14],
    lookup: &mut dyn FnMut(u32) -> Option<u32>,
    create: &mut dyn FnMut() -> u32,
    set_form_id: &mut dyn FnMut(u32, u32, u32),
    set_editor_id: &mut dyn FnMut(u32, &str),
    set_texture: &mut dyn FnMut(u32, &str),
    register: &mut dyn FnMut(u32),
) {
    for (index, slot) in table.iter_mut().enumerate() {
        let id = index as u32 + 0x258;
        let entry = match lookup(id) {
            Some(entry) => entry,
            None => {
                let entry = create();
                set_form_id(entry, id, 1);
                let editor_id = format!("MenuIconEquipType{}", suffixes[index]);
                set_editor_id(entry, &editor_id);
                let texture_path =
                    format!("TypeIcons\\hot_keys_icon_{}.dds", suffixes[index]);
                set_texture(entry, &texture_path);
                register(entry);
                entry
            }
        };
        *slot = entry;
    }
}

/// A reference in the door animation run: its identity,
/// its base form word, and that form's type byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoorAnimRef {
    /// The reference's identity value.
    pub id: u32,
    /// The base form word, handed to the handler call.
    pub base_form: u32,
    /// The base form's type byte.
    pub base_form_type: u8,
}

/// One animation sequence in the door animation run:
/// its identity and its state word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoorAnimSeq {
    /// The sequence's identity value.
    pub id: u32,
    /// The sequence's state word; one keeps the run
    /// from playing it.
    pub state: i32,
}

/// The player fields the door animation run sets on a
/// player door: a float field and a byte field.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerAnimState {
    /// The float field, set to five on a player door
    /// animation.
    pub float_field: f32,
    /// The byte field, set to one on a player door
    /// animation.
    pub byte_field: u8,
}

/// Drive a door reference's open/close animation: a
/// missing reference ends the call. When the node call
/// (a supplied call) yields a node and the controllers
/// call (a supplied call) yields a controllers name,
/// the manager call (a supplied call) may yield a
/// manager; its open and close sequences come from the
/// sequence call (a supplied call) with the two global
/// sequence keys — carried here as explicit parameters.
/// When both sequences exist the run has animations:
/// when neither sequence's state is one, the flag test
/// call (a supplied call) with flag four picks the open
/// sequence and the set call, or the close sequence and
/// the clear call. Then, when the global byte — carried
/// here as `cell_clear` — is clear, an actor is present,
/// the actor check call (a supplied call) passes, the
/// actor is not the player — the player identity is
/// carried here as an explicit parameter — and the node
/// call still yields a node, the node is detached: for
/// a base form type other than 0x1c, or when the door
/// check call (a supplied call) fails, the mode call (a
/// supplied call) picks the manager detach call or the
/// pair of legacy detach calls. The manager flag call
/// (a supplied call) then adds eight to the manager's
/// flags, the play call (a supplied call) runs with the
/// sequence, zero, zero, 1.0, 0.0, zero, the sequence
/// time call (a supplied call) stores the negative
/// largest float, the lock call (a supplied call) takes
/// the actor, and the flag word call (a supplied call)
/// runs with 0x80000000. When the chosen sequence is the
/// open sequence and the actor is the player, the
/// handler call (a supplied call) on the base form
/// yielding a door — the door handler call, a supplied
/// call — sets the player state's float field to five
/// and its byte field to one. Without animations, the
/// classify call (a supplied call, the classification
/// row bound by the caller) decides: one or two run the
/// clear call and close, anything else runs the set
/// call and opens; a present handler then receives the
/// open or close call with the reference and the actor.
#[allow(clippy::too_many_arguments)]
pub fn drive_door_animation(
    reference: Option<&DoorAnimRef>,
    actor: Option<u32>,
    player_id: u32,
    cell_clear: bool,
    open_key: u32,
    close_key: u32,
    player_state: &mut PlayerAnimState,
    node_of: &mut dyn FnMut(&DoorAnimRef) -> Option<u32>,
    controllers_of: &mut dyn FnMut(u32) -> Option<u32>,
    manager_of: &mut dyn FnMut(u32) -> Option<u32>,
    sequence_of: &mut dyn FnMut(u32, u32) -> Option<DoorAnimSeq>,
    test_flag: &mut dyn FnMut(&DoorAnimRef, u32) -> bool,
    set_flag: &mut dyn FnMut(&DoorAnimRef, u32),
    clear_flag: &mut dyn FnMut(&DoorAnimRef, u32),
    actor_check: &mut dyn FnMut(u32) -> bool,
    door_check: &mut dyn FnMut(&DoorAnimRef) -> bool,
    use_manager_detach: &mut dyn FnMut() -> bool,
    detach_manager: &mut dyn FnMut(u32),
    detach_first: &mut dyn FnMut(u32, u32, u32, u32),
    detach_second: &mut dyn FnMut(u32, u32, u32),
    add_manager_flags: &mut dyn FnMut(u32, u32),
    play: &mut dyn FnMut(u32, u32, u32, u32, f32, f32, u32),
    set_seq_time: &mut dyn FnMut(u32, f32),
    set_lock: &mut dyn FnMut(&DoorAnimRef, u32),
    call_flag_word: &mut dyn FnMut(&DoorAnimRef, u32),
    handler_of: &mut dyn FnMut(u32) -> Option<u32>,
    is_door: &mut dyn FnMut(u32) -> bool,
    on_open: &mut dyn FnMut(u32, &DoorAnimRef, u32),
    on_close: &mut dyn FnMut(u32, &DoorAnimRef, u32),
    classify: &mut dyn FnMut(&DoorAnimRef) -> i32,
) {
    let Some(reference) = reference else {
        return;
    };
    let mut has_anims = false;
    if let Some(node) = node_of(reference) {
        if let Some(name) = controllers_of(node) {
            if let Some(manager) = manager_of(name) {
                let open_seq = sequence_of(manager, open_key);
                let close_seq = sequence_of(manager, close_key);
                if let (Some(open_seq), Some(close_seq)) = (open_seq, close_seq) {
                    has_anims = true;
                    if open_seq.state != 1 && close_seq.state != 1 {
                        let seq = if !test_flag(reference, 4) {
                            set_flag(reference, 4);
                            open_seq
                        } else {
                            clear_flag(reference, 4);
                            close_seq
                        };
                        if cell_clear {
                            if let Some(actor) = actor {
                                if actor_check(actor)
                                    && actor != player_id
                                    && node_of(reference).is_some()
                                {
                                    let mut remove = true;
                                    if reference.base_form_type == 0x1c && door_check(reference)
                                    {
                                        remove = false;
                                    }
                                    if remove {
                                        let node = node_of(reference).unwrap();
                                        if use_manager_detach() {
                                            detach_manager(node);
                                        } else {
                                            detach_first(node, 1, 1, 0);
                                            detach_second(node, 1, 1);
                                        }
                                    }
                                }
                            }
                        }
                        add_manager_flags(manager, 8);
                        play(manager, seq.id, 0, 0, 1.0, 0.0, 0);
                        set_seq_time(seq.id, -f32::MAX);
                        set_lock(reference, actor.unwrap_or(0));
                        call_flag_word(reference, 0x8000_0000);
                        if seq.id == open_seq.id {
                            if let Some(actor) = actor {
                                if actor == player_id {
                                    if let Some(handler) = handler_of(reference.base_form) {
                                        if is_door(handler) {
                                            player_state.float_field = 5.0;
                                            player_state.byte_field = 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if !has_anims {
        let mut open = false;
        match classify(reference) {
            1 | 2 => clear_flag(reference, 4),
            _ => {
                open = true;
                set_flag(reference, 4);
            }
        }
        if let Some(handler) = handler_of(reference.base_form) {
            if open {
                on_open(handler, reference, actor.unwrap_or(0));
            } else {
                on_close(handler, reference, actor.unwrap_or(0));
            }
        }
    }
}

/// A thing in the group membership adjustment: its
/// identity and the identity of its subgroup holder,
/// when it has one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupThing {
    /// The thing's identity value.
    pub id: u32,
    /// The subgroup holder's identity, when present.
    pub subgroup: Option<u32>,
}

/// An entry in the group membership adjustment: its
/// identity and the value it contributes when removed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupEntry {
    /// The entry's identity value.
    pub id: u32,
    /// The entry's stored value.
    pub value: i32,
}

/// Adjust an owner's group membership for a thing: the
/// owner's group — a field of the owner carried here —
/// is created (the create call, a supplied call, with
/// no parent) when absent and cleared (the clear call,
/// a supplied call) when present. The group call (a
/// supplied call) yields the thing's group, and the add
/// call (a supplied call) adds the thing to the owner's
/// group through it. The parent call (a supplied call)
/// may yield a parent: its group call result receives
/// the remove call (a supplied call) with the parent,
/// or a group is created for the parent, and the add
/// call adds the parent to the owner's group. Without a
/// subgroup holder the call ends. The fill call (a
/// supplied call) runs with the holder, the thing, and
/// the group; the flag call (a supplied call) failing
/// ends the call. The item walk then reads the group's
/// items (the items call, a supplied call): an absent
/// item ends the whole call, and the first item whose
/// form — the form call, a supplied call, yielding the
/// form identity and its type byte — has type 0x29 and
/// whose linked form matches: the linked call (a
/// supplied call) runs once for the presence check and
/// again for the value, whose stored target must equal
/// the form. For that item the entry walk (the entries
/// call, a supplied call) breaks on an absent entry and
/// on the first entry whose owner call (a supplied
/// call, run once for presence and again for the
/// comparison) yields the thing: the entry's value is
/// remembered and the entry is removed (the remove
/// entry call, a supplied call). The item's count is
/// set (the set count call, a supplied call) to its
/// count call (a supplied call) result minus the
/// remembered value; when the count call then reads
/// zero or below, the list state call (a supplied call)
/// reports no list or an empty list, or the item check
/// call (a supplied call) passes, the item is removed
/// from the group (the remove item call, a supplied
/// call). The call returns after that item either way.
#[allow(clippy::too_many_arguments)]
pub fn adjust_group_membership(
    owner_group: &mut Option<u32>,
    thing: &GroupThing,
    create_group: &mut dyn FnMut(Option<u32>) -> u32,
    clear_group: &mut dyn FnMut(u32),
    group_of: &mut dyn FnMut(u32) -> u32,
    add_to_group: &mut dyn FnMut(u32, u32, u32, u32),
    parent_of: &mut dyn FnMut(u32) -> Option<u32>,
    remove_from_group: &mut dyn FnMut(u32, u32),
    fill: &mut dyn FnMut(u32, u32, u32),
    flag_check: &mut dyn FnMut(u32) -> bool,
    group_items: &mut dyn FnMut(u32) -> Vec<Option<u32>>,
    form_of: &mut dyn FnMut(u32) -> (u32, u8),
    linked_form: &mut dyn FnMut(u32) -> Option<u32>,
    item_entries: &mut dyn FnMut(u32) -> Vec<Option<GroupEntry>>,
    entry_owner: &mut dyn FnMut(u32) -> Option<u32>,
    remove_entry: &mut dyn FnMut(u32, u32),
    item_count: &mut dyn FnMut(u32) -> i32,
    set_item_count: &mut dyn FnMut(u32, i32),
    item_list_empty: &mut dyn FnMut(u32) -> bool,
    item_check: &mut dyn FnMut(u32) -> bool,
) {
    let group = match *owner_group {
        None => {
            let created = create_group(None);
            *owner_group = Some(created);
            created
        }
        Some(existing) => {
            clear_group(existing);
            existing
        }
    };
    let thing_group = group_of(thing.id);
    add_to_group(thing_group, group, thing.id, 0);
    if let Some(parent) = parent_of(thing.id) {
        let parent_group = group_of(parent);
        let parent_group = if parent_group != 0 {
            remove_from_group(parent_group, parent);
            parent_group
        } else {
            create_group(Some(parent))
        };
        add_to_group(parent_group, group, parent, 0);
    }
    let Some(subgroup) = thing.subgroup else {
        return;
    };
    fill(subgroup, thing.id, group);
    if !flag_check(thing.id) {
        return;
    }
    for item in group_items(group) {
        let Some(item) = item else {
            return;
        };
        let (form, form_type) = form_of(item);
        if form_type == 0x29
            && linked_form(thing.id).is_some()
            && linked_form(thing.id) == Some(form)
        {
            let mut removed = 0;
            for entry in item_entries(item) {
                let Some(entry) = entry else {
                    break;
                };
                if entry_owner(entry.id).is_some() && entry_owner(entry.id) == Some(thing.id) {
                    removed = entry.value;
                    remove_entry(item, entry.id);
                    break;
                }
            }
            set_item_count(item, item_count(item) - removed);
            if item_count(item) <= 0 || item_list_empty(item) || item_check(item) {
                remove_from_group(group, item);
            }
            return;
        }
    }
}

/// An actor in the owner setup run: its identity, its
/// extra field, and its stored base value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SetupActor {
    /// The actor's identity value.
    pub id: u32,
    /// The actor's extra field; nonzero allows the
    /// first virtual call.
    pub extra: u32,
    /// The actor's stored base value, handed to the
    /// create and set calls.
    pub base_value: u32,
}

/// An owner in the setup run: whether its member is
/// present, whether the member passes its type check,
/// and its base form's type byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SetupOwner {
    /// Whether the owner's member is present.
    pub has_member: bool,
    /// Whether the member passes its type check call.
    pub member_is_type: bool,
    /// The base form's type byte: 0x2d and 0x2c select
    /// the sub-object kind.
    pub base_form_type: u8,
}

/// Set up an actor from its owner: the actor must be
/// present, the owner must hold a member passing its
/// type check (a supplied call), and the actor flag
/// call (a supplied call) must fail. The base form type
/// selects the sub-object: 0x2d or 0x2c; any other type
/// ends the call. The fill call (a supplied call) then
/// yields the value read from the built list's head —
/// the original reads the head word unconditionally, so
/// the call yields the value itself. When the world
/// gate call (a supplied call) reports the gate open —
/// the world object absent, or present with its
/// readiness check failing — the first virtual call (a
/// supplied call) runs when the first check call (a
/// supplied call) passes and the
/// actor's extra field is nonzero, and the second
/// virtual call (a supplied call) runs with zero and
/// one. When the singleton field call (a supplied call)
/// yields a nonzero field, the singleton notify call (a
/// supplied call) runs with the actor's group — the
/// group call, a supplied call; the singleton itself is
/// bound inside those two calls by the caller. The
/// first reset call (a supplied call) and the second
/// reset call (a supplied call) run on the actor's
/// sub-object; the second check call (a supplied call)
/// passing runs its call. The create call (a supplied
/// call, the create-from-description row bound by the
/// caller) runs with the base value and the value; the
/// set value call and the set object call (supplied
/// calls) take them, and the finish call (a supplied
/// call) runs. The process call (a supplied call) yields
/// the process, whose three step calls (supplied calls)
/// run in order; when its pair call (a supplied call)
/// yields two zero words, the first reset call runs
/// again.
#[allow(clippy::too_many_arguments)]
pub fn setup_actor_from_owner(
    owner: &SetupOwner,
    actor: Option<&SetupActor>,
    member_is_type: &mut dyn FnMut() -> bool,
    actor_flagged: &mut dyn FnMut(u32) -> bool,
    fill_value: &mut dyn FnMut(u32, u8) -> i32,
    world_gate_open: &mut dyn FnMut() -> bool,
    actor_is_first: &mut dyn FnMut(u32) -> bool,
    call_first: &mut dyn FnMut(u32),
    call_second: &mut dyn FnMut(u32, u32, u32),
    singleton_field: &mut dyn FnMut() -> u32,
    singleton_notify: &mut dyn FnMut(u32),
    group_of: &mut dyn FnMut(u32) -> u32,
    reset_first: &mut dyn FnMut(u32),
    reset_second: &mut dyn FnMut(u32),
    actor_is_second: &mut dyn FnMut(u32) -> bool,
    call_second_check: &mut dyn FnMut(u32),
    create: &mut dyn FnMut(u32, i32) -> u32,
    set_value: &mut dyn FnMut(u32, u32, i32),
    set_object: &mut dyn FnMut(u32, u32),
    finish: &mut dyn FnMut(u32),
    process_of: &mut dyn FnMut(u32) -> u32,
    process_step: &mut dyn FnMut(u32, u8),
    process_pair: &mut dyn FnMut(u32) -> (u32, u32),
) {
    let Some(actor) = actor else {
        return;
    };
    if !owner.has_member || !member_is_type() || actor_flagged(actor.id) {
        return;
    }
    if owner.base_form_type != 0x2d && owner.base_form_type != 0x2c {
        return;
    }
    let value = fill_value(actor.id, owner.base_form_type);
    if world_gate_open() {
        if actor_is_first(actor.id) && actor.extra != 0 {
            call_first(actor.id);
        }
        call_second(actor.id, 0, 1);
    }
    if singleton_field() != 0 {
        singleton_notify(group_of(actor.id));
    }
    reset_first(actor.id);
    reset_second(actor.id);
    if actor_is_second(actor.id) {
        call_second_check(actor.id);
    }
    let created = create(actor.base_value, value);
    set_value(actor.id, actor.base_value, value);
    set_object(actor.id, created);
    finish(actor.id);
    let process = process_of(actor.id);
    process_step(process, 0);
    process_step(process, 1);
    process_step(process, 2);
    let pair = process_pair(process);
    if pair.0 == 0 && pair.1 == 0 {
        reset_first(actor.id);
    }
}

/// One row of the animation group table: whether it
/// allows multiple sequences, its action code, and its
/// name token.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimGroupTableEntry {
    /// Whether the row allows multiple sequences.
    pub multiple: bool,
    /// The row's action code.
    pub action: i32,
    /// The row's name token, handed to the report call.
    pub name: u32,
}

/// One target of a sequence in the movement check: the
/// target identity and its interpolator identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeqTarget {
    /// The target's identity value.
    pub target: u32,
    /// The interpolator's identity value.
    pub interp: u32,
}

/// A sampled orientation in the movement check: whether
/// it is valid and its translation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SampledPose {
    /// Whether the sample is valid.
    pub valid: bool,
    /// The sample's translation.
    pub translate: [f32; 3],
}

/// Apply an animation group's movement: the key call
/// and the kind call (supplied calls) read the group's
/// key and kind. Without a manager — carried here as
/// `manager_present` — or without a sequence from the
/// map call (a supplied call) the call ends; kinds one
/// and two end it too. The root call (a supplied call)
/// yielding nothing runs the missing report call (a
/// supplied call) and ends the call. When the play call
/// (a supplied call) yields a sequence and the table
/// row for the kind — the table is carried here as an
/// explicit parameter, indexed directly as the original
/// indexes it — forbids multiple sequences, its action
/// code sets the movement check for codes 0, 1, 2, 5, 6,
/// 7, 8, and 9. The check walks the playing sequence's
/// targets (the targets call, a supplied call; the play
/// call runs again for the walk, as in the original)
/// for the accum root (the root-of call, a supplied
/// call): the interpolator update call (a supplied
/// call) samples the begin and end times (the time
/// calls, supplied calls), and when both samples are
/// valid the delta is the end translation minus the
/// start translation component by component, the scale
/// call (a supplied call) scales it by the end time
/// minus the begin time, and the apply call (a supplied
/// call) hands it to the group; the walk breaks after
/// the root target either way. Finally, a check type
/// (the check call, a supplied call) between three and
/// fourteen with a zero group value (the value call, a
/// supplied call) runs the report call (a supplied
/// call) with the group's two index calls' results and
/// the table row's name.
#[allow(clippy::too_many_arguments)]
pub fn apply_group_movement(
    group: u32,
    table: &[AnimGroupTableEntry],
    manager_present: bool,
    key_of: &mut dyn FnMut(u32) -> u16,
    kind_of: &mut dyn FnMut(u32) -> i32,
    sequence_for_key: &mut dyn FnMut(u16) -> Option<u32>,
    root_object: &mut dyn FnMut() -> Option<u32>,
    report_missing_root: &mut dyn FnMut(),
    sequence_to_play: &mut dyn FnMut(u32) -> Option<u32>,
    targets_of: &mut dyn FnMut(u32) -> Vec<SeqTarget>,
    accum_root_of: &mut dyn FnMut(u32) -> u32,
    begin_time_of: &mut dyn FnMut(u32) -> f32,
    end_time_of: &mut dyn FnMut(u32) -> f32,
    sample_at: &mut dyn FnMut(u32, f32) -> SampledPose,
    scale_delta: &mut dyn FnMut(&mut [f32; 3], f32),
    apply_delta: &mut dyn FnMut(u32, &[f32; 3]),
    check_type_of: &mut dyn FnMut(u16) -> i32,
    group_value: &mut dyn FnMut(u32) -> f32,
    index_first: &mut dyn FnMut(u32) -> u32,
    index_second: &mut dyn FnMut(u32) -> u32,
    report: &mut dyn FnMut(u32, u32, u32),
) {
    let key = key_of(group);
    let kind = kind_of(group);
    if !manager_present {
        return;
    }
    let Some(sequence) = sequence_for_key(key) else {
        return;
    };
    if kind == 1 || kind == 2 {
        return;
    }
    if root_object().is_none() {
        report_missing_root();
        return;
    }
    let mut check_movement = false;
    if sequence_to_play(sequence).is_some() && !table[kind as usize].multiple {
        check_movement = matches!(table[kind as usize].action, 0 | 1 | 2 | 5 | 6 | 7 | 8 | 9);
    }
    if check_movement {
        let playing = sequence_to_play(sequence).unwrap();
        let root = accum_root_of(playing);
        for target in targets_of(playing) {
            if target.target == root {
                let begin = begin_time_of(playing);
                let end = end_time_of(playing);
                let start = sample_at(target.interp, begin);
                let stop = sample_at(target.interp, end);
                if start.valid && stop.valid {
                    let mut delta = [
                        stop.translate[0] - start.translate[0],
                        stop.translate[1] - start.translate[1],
                        stop.translate[2] - start.translate[2],
                    ];
                    scale_delta(&mut delta, end - begin);
                    apply_delta(group, &delta);
                }
                break;
            }
        }
    }
    let check_type = check_type_of(key);
    if (3..=14).contains(&check_type) && group_value(group) == 0.0 {
        report(index_first(group), index_second(group), table[kind as usize].name);
    }
}

/// A record in the animation save block: whether it
/// holds a form, that form's id, and its type's size
/// call result when it has a type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimSaveRecord {
    /// Whether the record holds a form.
    pub has_form: bool,
    /// The form's id, written when nonzero.
    pub form_id: u32,
    /// The type's size call result, when the record has
    /// a type.
    pub type_size: Option<u32>,
}

/// Save one animation block through the writer: the
/// position call (a supplied call) reads the start
/// position. In header mode — the header call, a
/// supplied call — the block tag is written (the write
/// call, a supplied call) as the four tag bytes, the
/// position call reads the header position, and a zero
/// size is written. The form id — the record's form id
/// when a record with a form is present, else zero — is
/// written through the id write call (a supplied call).
/// A nonzero id writes the size — thirteen, or the
/// record's type size plus fourteen, truncated to
/// sixteen bits as the original's short store does —
/// and runs the record save call (a supplied call) with
/// the time and the context token. With the debug flag
/// — carried here as an explicit parameter — the info
/// call (a supplied call) yielding a form id and flags
/// word runs the report call (a supplied call) with the
/// end position minus the start, the id, the name call
/// (a supplied call) result, and the flags. In header
/// mode again, an end position past the header position
/// plus 0xffff runs the oversize report call (a
/// supplied call), and the patch call (a supplied call)
/// stores the end minus the header position, truncated
/// to sixteen bits, at the header position.
#[allow(clippy::too_many_arguments)]
pub fn save_animation_block(
    record: Option<&AnimSaveRecord>,
    context: u32,
    time: f32,
    debug_enabled: bool,
    position: &mut dyn FnMut() -> u32,
    headers_enabled: &mut dyn FnMut() -> bool,
    write_bytes: &mut dyn FnMut(&[u8]),
    write_id: &mut dyn FnMut(u32),
    patch_u16: &mut dyn FnMut(u32, u16),
    save_record: &mut dyn FnMut(u32, f32),
    info: &mut dyn FnMut() -> Option<(u32, u32)>,
    form_name: &mut dyn FnMut(u32) -> u32,
    report: &mut dyn FnMut(u32, u32, u32, u32),
    report_oversize: &mut dyn FnMut(),
) {
    let start = position();
    let mut header_position = 0;
    if headers_enabled() {
        write_bytes(&0x424c_4f4bu32.to_le_bytes());
        header_position = position();
        write_bytes(&0u16.to_le_bytes());
    }
    let form_id = match record {
        Some(record) if record.has_form => record.form_id,
        _ => 0,
    };
    write_id(form_id);
    if form_id != 0 {
        let record = record.unwrap();
        let size = match record.type_size {
            Some(type_size) => (type_size + 14) as u16,
            None => 13,
        };
        write_bytes(&size.to_le_bytes());
        save_record(context, time);
    }
    if debug_enabled {
        let info_value = info();
        let end = position();
        if let Some((info_form, info_flags)) = info_value {
            report(end - start, info_form, form_name(info_form), info_flags);
        }
    }
    if headers_enabled() {
        let end = position();
        if end > header_position + 0xffff {
            report_oversize();
        }
        patch_u16(header_position, (end - header_position) as u16);
    }
}

/// One sequence in the animation reload: its identity,
/// its priority, and the first word of its name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReloadSequence {
    /// The sequence's identity value.
    pub id: u32,
    /// The sequence's priority.
    pub priority: u32,
    /// The first word of the sequence's name; 0x5f5f
    /// marks the sequences the reload attach skips.
    pub name_word: u16,
}

/// Reload an animation's sequences: without a manager
/// — carried here as `manager_present` — the call ends.
/// The palette — carried here as an explicit parameter
/// — yields a definition through the definition call (a
/// supplied call), and a present definition receives
/// the reset call (a supplied call). The find call (a
/// supplied call) then runs with each of the two global
/// controller keys — carried here as explicit
/// parameters — and each found controller receives the
/// remove call (a supplied call), first key's result
/// first. The time reset call (a supplied call) runs
/// with zero. The maximum priority over the sequences
/// is computed in order, skipping absent ones. Each
/// present sequence then: in reload mode, when the find
/// call with the first key yields nothing and the
/// maximum priority is nonzero, the priority attach
/// call (a supplied call) runs with the sequence and
/// the maximum, and when the name's first word is not
/// 0x5f5f the attach call (a supplied call) runs; in
/// plain mode the detach call (a supplied call) and
/// then the priority attach call run. Finally each of
/// the eight slot entries — carried here as an explicit
/// parameter — that is present receives the slot reset
/// call (a supplied call).
#[allow(clippy::too_many_arguments)]
pub fn reload_animation(
    manager_present: bool,
    palette: Option<u32>,
    key_first: u32,
    key_second: u32,
    sequences: &[Option<ReloadSequence>],
    slots: &[Option<u32>; 8],
    reload: bool,
    definition_of: &mut dyn FnMut(u32) -> Option<u32>,
    reset_definition: &mut dyn FnMut(u32),
    find_controller: &mut dyn FnMut(u32) -> Option<u32>,
    remove_controller: &mut dyn FnMut(u32),
    reset_time: &mut dyn FnMut(f32),
    attach_with_priority: &mut dyn FnMut(u32, u32),
    attach: &mut dyn FnMut(u32),
    detach: &mut dyn FnMut(u32),
    reset_slot: &mut dyn FnMut(u32),
) {
    if !manager_present {
        return;
    }
    if let Some(palette) = palette {
        if let Some(definition) = definition_of(palette) {
            reset_definition(definition);
        }
    }
    let first = find_controller(key_first);
    let second = find_controller(key_second);
    if let Some(first) = first {
        remove_controller(first);
    }
    if let Some(second) = second {
        remove_controller(second);
    }
    reset_time(0.0);
    let mut max_priority = 0u32;
    for sequence in sequences {
        if let Some(sequence) = sequence {
            if sequence.priority > max_priority {
                max_priority = sequence.priority;
            }
        }
    }
    for sequence in sequences {
        if let Some(sequence) = sequence {
            if reload {
                if find_controller(key_first).is_none() && max_priority != 0 {
                    attach_with_priority(sequence.id, max_priority);
                }
                if sequence.name_word != 0x5f5f {
                    attach(sequence.id);
                }
            } else {
                detach(sequence.id);
                attach_with_priority(sequence.id, max_priority);
            }
        }
    }
    for slot in slots {
        if let Some(slot) = slot {
            reset_slot(*slot);
        }
    }
}

/// One sequence in the slot factor application: its two
/// data bytes and its kind token.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotSequence {
    /// The sequence's first data byte.
    pub data_first: u8,
    /// The sequence's second data byte.
    pub data_second: u8,
    /// The sequence's kind token, read by the kind call
    /// on the slot-four path.
    pub kind_token: u32,
}

/// An animation with slot sequences in the factor
/// application: its identity, its position fields, its
/// blocked byte, and its sequences by slot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotAnimation {
    /// The animation's identity value, handed to the
    /// owner apply call.
    pub id: u32,
    /// The position fields, overwritten from the global
    /// position when slot one is applied.
    pub position: [f32; 3],
    /// The blocked byte; set keeps the factor at zero.
    pub blocked: bool,
    /// The sequences by slot index, indexed directly as
    /// the original indexes its array.
    pub sequences: Vec<Option<SlotSequence>>,
}

impl SlotAnimation {
    /// Apply one slot with its computed factor: the
    /// slot is the type, remapped from 0x14 to one and
    /// 0x15 to four. Slot one copies the global position
    /// — carried here as an explicit parameter — into
    /// the position fields. The factor starts at zero;
    /// with a sequence at the slot and the blocked byte
    /// clear it starts from the base global — carried
    /// here as an explicit parameter — the larger of the
    /// sequence's two data bytes (unsigned comparison)
    /// replaces it, when nonzero, with the signed byte
    /// divided by thirty — computed in double precision
    /// and rounded once to single, as the original's
    /// extended-precision divide with a single-precision
    /// store does — and the factor is then divided by
    /// the divisor global, carried here as an explicit
    /// parameter, in single precision either way. With
    /// an owner — carried here as an explicit parameter —
    /// when the slot is four or the type is 0x14, the
    /// actor call (a supplied call) passes, and the
    /// manager byte — carried here as an explicit
    /// parameter — is clear: the reference path is taken
    /// when the flag argument is set, the owner's kind
    /// call (a supplied call) reads two, and the current
    /// call (a supplied call) yields a reference;
    /// otherwise the default path is taken. On slot four
    /// in that gate, a kind call reading nine, an owner
    /// other than the player — the player identity is
    /// carried here as an explicit parameter — and a
    /// factor below one half raise the factor to one
    /// half: for sequence kind one (the sequence kind
    /// call, a supplied call, on the sequence, which the
    /// original dereferences unconditionally here) when
    /// the flag call (a supplied call) fails, and for
    /// any other kind when it passes. The play call (a
    /// supplied call) then runs for slots five and six
    /// with the factor, and the single play call is
    /// skipped. Outside that, the play call runs with
    /// the original type and the factor. The tail runs
    /// the owner apply call (a supplied call): on the
    /// reference path with the current reference's kind
    /// call (a supplied call) result, minus three when
    /// the special call (a supplied call) accepts it; on
    /// the default path with 0x11.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_slot(
        &mut self,
        kind: i32,
        flag: bool,
        global_position: [f32; 3],
        base_factor: f32,
        divisor: f32,
        owner: Option<u32>,
        player_id: u32,
        manager_busy: bool,
        is_actor: &mut dyn FnMut(u32) -> bool,
        owner_kind: &mut dyn FnMut(u32) -> i32,
        current_ref: &mut dyn FnMut(u32) -> Option<u32>,
        sequence_kind: &mut dyn FnMut(u32) -> i32,
        owner_flag: &mut dyn FnMut(u32) -> bool,
        play_slot: &mut dyn FnMut(i32, f32),
        ref_kind: &mut dyn FnMut(u32) -> i32,
        is_special: &mut dyn FnMut(i32) -> bool,
        apply_to_owner: &mut dyn FnMut(u32, i32, u32),
    ) {
        let mut slot = kind;
        match slot {
            0x14 => slot = 1,
            0x15 => slot = 4,
            _ => {}
        }
        if slot == 1 {
            self.position = global_position;
        }
        let mut factor = 0.0f32;
        let sequence = self.sequences[slot as usize];
        if let Some(sequence) = sequence {
            if !self.blocked {
                factor = base_factor;
                let largest = sequence.data_second.max(sequence.data_first);
                if largest != 0 {
                    factor = ((largest as i8) as f64 / 30.0) as f32;
                }
                factor /= divisor;
            }
        }
        let mut use_ref = false;
        let mut use_default = false;
        let mut played_pair = false;
        if let Some(owner) = owner {
            if (slot == 4 || kind == 0x14) && is_actor(owner) && !manager_busy {
                if flag && owner_kind(owner) == 2 && current_ref(owner).is_some() {
                    use_ref = true;
                } else {
                    use_default = true;
                }
                if slot == 4 {
                    if owner_kind(owner) == 9 && owner != player_id && factor < 0.5 {
                        let sequence = sequence.unwrap();
                        match sequence_kind(sequence.kind_token) {
                            1 => {
                                if !owner_flag(owner) {
                                    factor = 0.5;
                                }
                            }
                            _ => {
                                if owner_flag(owner) {
                                    factor = 0.5;
                                }
                            }
                        }
                    }
                    play_slot(5, factor);
                    play_slot(6, factor);
                    played_pair = true;
                }
            }
        }
        if !played_pair {
            play_slot(kind, factor);
        }
        if use_ref {
            let owner = owner.unwrap();
            let reference = current_ref(owner).unwrap();
            let mut value = ref_kind(reference);
            if is_special(value) {
                value -= 3;
            }
            apply_to_owner(owner, value, self.id);
        } else if use_default {
            let owner = owner.unwrap();
            apply_to_owner(owner, 0x11, self.id);
        }
    }
}

/// A held reference in the pair teardown: its identity
/// and its reference count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldRef {
    /// The reference's identity value.
    pub id: u32,
    /// The reference count, decremented in the
    /// teardown; reaching zero deletes the reference.
    pub refcount: i32,
}

/// A node view in the pair teardown: the value read
/// from it and its sub-object, when present.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairNode {
    /// The value handed to the apply call.
    pub value: u32,
    /// The sub-object receiving the notify call, when
    /// present.
    pub sub: Option<u32>,
}

/// An object holding a pair of references for the
/// teardown: its identity, the two held references, the
/// two companion identities, its link, its group, and
/// its count word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairHolder {
    /// The object's identity value.
    pub id: u32,
    /// The two held references, in teardown order.
    pub ptrs: [Option<HeldRef>; 2],
    /// The two companion identities, whose value call
    /// results go to the manager apply call.
    pub others: [u32; 2],
    /// The link identity, when present.
    pub link: Option<u32>,
    /// The group identity, when present; cleared at the
    /// end of the teardown.
    pub group: Option<u32>,
    /// The count word; zero runs the manager remove
    /// call.
    pub count: u32,
}

/// Tear down a held pair of references: a missing
/// object ends the call. For each held reference in
/// order, when the group is present the mode call (a
/// supplied call) picks the remove call: the renderer
/// remove call (a supplied call) with zero, or the
/// legacy remove call (a supplied call); the node call
/// (a supplied call) yields the node's value for the
/// apply value call (a supplied call), and the node
/// call runs again — as in the original — whose
/// sub-object, when present, receives the notify call
/// (a supplied call) with the reference. The mode call
/// picks the detach call next: the renderer detach call
/// or the legacy detach call (supplied calls). The
/// value call (a supplied call) on the companion yields
/// the value for the manager apply call (a supplied
/// call) with one and one. The reference count is then
/// decremented with wrapping, as the original's atomic
/// decrement does; reaching zero runs the delete call
/// (a supplied call), and the slot is cleared either
/// way. A present link receives the link call (a
/// supplied call). After both, a zero count word runs
/// the manager remove call (a supplied call) with the
/// object. When the save call (a supplied call) reports
/// not busy, the group is present, and its kind call (a
/// supplied call) reads 0xd, the peer call (a supplied
/// call) result equalling the link runs the group reset
/// call (a supplied call) with minus one and zero. The
/// group field is cleared unconditionally at the end.
#[allow(clippy::too_many_arguments)]
pub fn release_held_pair(
    object: Option<&mut PairHolder>,
    use_renderer: &mut dyn FnMut() -> bool,
    renderer_remove: &mut dyn FnMut(u32, u32),
    legacy_remove: &mut dyn FnMut(u32),
    node_of: &mut dyn FnMut(u32) -> PairNode,
    apply_value: &mut dyn FnMut(u32, u32),
    notify_sub: &mut dyn FnMut(u32, u32),
    renderer_detach: &mut dyn FnMut(u32),
    legacy_detach: &mut dyn FnMut(u32),
    other_value: &mut dyn FnMut(u32) -> i32,
    manager_apply: &mut dyn FnMut(i32, u32, u32),
    delete_ref: &mut dyn FnMut(u32),
    call_link: &mut dyn FnMut(u32),
    manager_remove: &mut dyn FnMut(u32),
    save_busy: &mut dyn FnMut() -> bool,
    group_kind: &mut dyn FnMut(u32) -> i32,
    group_peer: &mut dyn FnMut(u32) -> Option<u32>,
    group_reset: &mut dyn FnMut(u32, i32, u32),
) {
    let Some(object) = object else {
        return;
    };
    for index in 0..2 {
        if let Some(mut held) = object.ptrs[index] {
            if let Some(group) = object.group {
                if use_renderer() {
                    renderer_remove(held.id, 0);
                } else {
                    legacy_remove(held.id);
                }
                let node = node_of(group);
                apply_value(held.id, node.value);
                let node = node_of(group);
                if let Some(sub) = node.sub {
                    notify_sub(sub, held.id);
                }
            }
            if use_renderer() {
                renderer_detach(held.id);
            } else {
                legacy_detach(held.id);
            }
            let value = other_value(object.others[index]);
            manager_apply(value, 1, 1);
            held.refcount = held.refcount.wrapping_sub(1);
            if held.refcount == 0 {
                delete_ref(held.id);
            }
            object.ptrs[index] = None;
            if let Some(link) = object.link {
                call_link(link);
            }
        }
    }
    if object.count == 0 {
        manager_remove(object.id);
    }
    if !save_busy() {
        if let Some(group) = object.group {
            if group_kind(group) == 0xd && group_peer(group) == object.link {
                group_reset(group, -1, 0);
            }
        }
    }
    object.group = None;
}

/// An entry in the owner release: the reference it
/// holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReleaseEntry {
    /// The entry's held reference identity.
    pub held_ref: u32,
}

/// The object released by the owner release: its base
/// identity through the sub-object chain, its held
/// reference, its slot index, and its held pair for the
/// teardown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReleasedObject {
    /// The base identity, when the sub-object chain
    /// yields one.
    pub base: Option<u32>,
    /// The held reference identity; zero is none.
    pub held: u32,
    /// The slot index, indexing the owner's slot array
    /// directly as the original indexes it.
    pub index: u32,
    /// The held pair the teardown call works on.
    pub pair: PairHolder,
}

/// An owner in the object release: its slot array, its
/// blocked byte, and its current reference field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReleaseOwner {
    /// The slot array, indexed by the object's index.
    pub slots: Vec<u32>,
    /// The blocked byte; set skips the sink calls.
    pub blocked: bool,
    /// The current reference field; zero is none.
    pub current: u32,
}

impl ReleaseOwner {
    /// Release an object: with a base from the object's
    /// chain, the key call (a supplied call) yields the
    /// key — it starts at 0xff — and the find call (a
    /// supplied call) yields the entry. An entry whose
    /// held reference differs from the object's is
    /// dropped; otherwise — including when there is no
    /// entry — a slot equal to the object's held
    /// reference runs the slot call (a supplied call)
    /// with the index and zero. Without an entry the
    /// held reference is taken as the release reference.
    /// Unless the owner is blocked, the sink call (a
    /// supplied call) runs with the entry's held
    /// reference, or with the release reference when
    /// there is no entry and it is nonzero; a value
    /// equal to the owner's current field clears that
    /// field first. The teardown call (a supplied call,
    /// the held-pair teardown bound by the caller) then
    /// runs on the object, and the caller's pointer is
    /// cleared. A surviving entry runs the remove call
    /// (a supplied call) with the key and the delete
    /// call (a supplied call). With no release reference
    /// and no entry left, the remove call runs with the
    /// key — a second time when an entry was just
    /// deleted and no reference was taken, as in the
    /// original.
    #[allow(clippy::too_many_arguments)]
    pub fn release_object(
        &mut self,
        object: &mut Option<ReleasedObject>,
        key_of: &mut dyn FnMut(u32) -> u32,
        find_entry: &mut dyn FnMut(u32) -> Option<ReleaseEntry>,
        play_slot: &mut dyn FnMut(u32, f32),
        sink_call: &mut dyn FnMut(u32),
        teardown: &mut dyn FnMut(&mut PairHolder),
        remove_key: &mut dyn FnMut(u32),
        delete_entry: &mut dyn FnMut(ReleaseEntry),
    ) {
        let object_ref = object.as_ref().unwrap();
        let mut entry: Option<ReleaseEntry> = None;
        let mut key = 0xffu32;
        if let Some(base) = object_ref.base {
            key = key_of(base);
            entry = find_entry(key);
            let mismatched = match entry {
                Some(found) => found.held_ref != object_ref.held,
                None => false,
            };
            if mismatched {
                entry = None;
            } else if self.slots[object_ref.index as usize] == object_ref.held {
                play_slot(object_ref.index, 0.0);
            }
        }
        let mut released_ref = 0u32;
        if entry.is_none() {
            released_ref = object_ref.held;
        }
        if !self.blocked {
            if let Some(found) = entry {
                if found.held_ref == self.current {
                    self.current = 0;
                }
                sink_call(found.held_ref);
            } else if released_ref != 0 {
                if released_ref == self.current {
                    self.current = 0;
                }
                sink_call(released_ref);
            }
        }
        let mut taken = object.take().unwrap();
        teardown(&mut taken.pair);
        if let Some(found) = entry {
            remove_key(key);
            delete_entry(found);
            entry = None;
        }
        if released_ref == 0 && entry.is_none() {
            remove_key(key);
        }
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
    #[test]
    fn open_file_passes_directory_filename_and_args_in_order() {
        let opener = FileOpener {
            filename: "plugin.esp".to_string(),
            directory: "Data\\".to_string(),
        };
        let seen = std::cell::RefCell::new(Vec::new());
        let result = opener.open_file(3, 1, &mut |path, name, first, second| {
            seen.borrow_mut()
                .push((path.to_string(), name.to_string(), first, second));
            true
        });
        assert!(result);
        assert_eq!(
            *seen.borrow(),
            [("Data\\".to_string(), "plugin.esp".to_string(), 3, 1)]
        );
        // The callee's result is returned untouched.
        let result = opener.open_file(0, 0, &mut |_, _, _, _| false);
        assert!(!result);
    }

    #[test]
    fn resolve_link_keeps_only_the_two_accepted_kinds() {
        let reference = LinkReference {
            file_context: 77,
            name: "TargetName".to_string(),
            field_0c: 0x0c0c,
        };
        // Unset field: nothing runs at all.
        let mut link = Link { target: None };
        link.resolve(
            Some(&reference),
            &mut |_, _| panic!("no remap expected"),
            &mut |_| panic!("no lookup expected"),
            &mut |_| panic!("no name-length call expected"),
            &mut |_| panic!("no report expected"),
        );
        assert_eq!(link.target, None);
        // Accepted kind 0x29: remapped id is looked up, target kept.
        let mut link = Link {
            target: Some(LinkTarget { raw: 10, kind: 0 }),
        };
        let reports = std::cell::RefCell::new(Vec::new());
        link.resolve(
            Some(&reference),
            &mut |id, context| {
                assert_eq!(context, 77);
                *id += 5;
            },
            &mut |id| {
                assert_eq!(id, 15);
                Some(LinkTarget { raw: 900, kind: 0x29 })
            },
            &mut |_| panic!("no name-length call expected"),
            &mut |report| reports.borrow_mut().push(report),
        );
        assert_eq!(link.target, Some(LinkTarget { raw: 900, kind: 0x29 }));
        assert!(reports.borrow().is_empty());
        // Accepted kind 0x55 also kept.
        let mut link = Link {
            target: Some(LinkTarget { raw: 1, kind: 0 }),
        };
        link.resolve(
            Some(&reference),
            &mut |_, _| {},
            &mut |_| Some(LinkTarget { raw: 901, kind: 0x55 }),
            &mut |_| panic!("no name-length call expected"),
            &mut |_| panic!("no report expected"),
        );
        assert_eq!(link.target, Some(LinkTarget { raw: 901, kind: 0x55 }));
    }

    #[test]
    fn resolve_link_reports_each_unresolved_shape() {
        let reference = LinkReference {
            file_context: 3,
            name: "NamedRef".to_string(),
            field_0c: 0x0c0c,
        };
        // Wrong kind, reference with an editor name: name report.
        let mut link = Link {
            target: Some(LinkTarget { raw: 20, kind: 0 }),
        };
        let reports = std::cell::RefCell::new(Vec::new());
        link.resolve(
            Some(&reference),
            &mut |_, _| {},
            &mut |_| Some(LinkTarget { raw: 902, kind: 0x10 }),
            &mut |_| 4,
            &mut |report| reports.borrow_mut().push(report),
        );
        assert_eq!(link.target, None);
        assert_eq!(
            *reports.borrow(),
            [LinkReport::WithName(20, "NamedRef".to_string())]
        );
        // Lookup misses, zero name length: field report.
        let mut link = Link {
            target: Some(LinkTarget { raw: 21, kind: 0 }),
        };
        let reports = std::cell::RefCell::new(Vec::new());
        link.resolve(
            Some(&reference),
            &mut |_, _| {},
            &mut |_| None,
            &mut |_| 0,
            &mut |report| reports.borrow_mut().push(report),
        );
        assert_eq!(link.target, None);
        assert_eq!(*reports.borrow(), [LinkReport::WithField(21, 0x0c0c)]);
        // No reference: bare report, no name-length call.
        let mut link = Link {
            target: Some(LinkTarget { raw: 22, kind: 0 }),
        };
        let reports = std::cell::RefCell::new(Vec::new());
        link.resolve(
            None,
            &mut |_, _| {},
            &mut |_| None,
            &mut |_| panic!("no name-length call expected"),
            &mut |report| reports.borrow_mut().push(report),
        );
        assert_eq!(link.target, None);
        assert_eq!(*reports.borrow(), [LinkReport::Bare(22)]);
    }

    #[test]
    fn settings_reset_zeroes_and_initializes_the_scale_table_once() {
        let mut block = AiSettingsBlock {
            byte_04: 9,
            byte_05: 9,
            byte_06: 9,
            byte_07: 9,
            byte_08: 9,
            dword_0c: 9,
            byte_10: 9,
            byte_11: 9,
            byte_12: 9,
            byte_13: 9,
            dword_14: 9,
        };
        let mut scale = ScaleTableState::default();
        block.reset(&mut scale);
        assert_eq!(
            block,
            AiSettingsBlock {
                byte_05: 4,
                ..Default::default()
            }
        );
        assert!(scale.initialized);
        assert_eq!(scale.table, [1000.0, 2.0, 1.0, 0.5, 0.0]);
        // Second reset: fields reset again, table untouched.
        scale.table = [7.0; 5];
        block.byte_05 = 1;
        block.reset(&mut scale);
        assert_eq!(block.byte_05, 4);
        assert_eq!(scale.table, [7.0; 5]);
    }

    #[test]
    fn member_forward_runs_only_when_not_suppressed() {
        let forwarder = MemberForwarder;
        let calls = Cell::new(0);
        forwarder.forward(42, true, &mut |_| calls.set(calls.get() + 1));
        assert_eq!(calls.get(), 0);
        forwarder.forward(42, false, &mut |argument| {
            assert_eq!(argument, 42);
            calls.set(calls.get() + 1);
        });
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn dispatch_query_gates_on_object_base_and_wrap() {
        // Absent object.
        assert_eq!(
            dispatch_query(None, &mut |_, _| panic!("no call expected")),
            0
        );
        // Absent base.
        let object = DispatchObject { identity: 5, base: 0 };
        assert_eq!(
            dispatch_query(Some(&object), &mut |_, _| panic!("no call expected")),
            0
        );
        // Base whose +0x90 wraps to zero.
        let object = DispatchObject {
            identity: 5,
            base: 0xffff_ff70,
        };
        assert_eq!(
            dispatch_query(Some(&object), &mut |_, _| panic!("no call expected")),
            0
        );
        // Live base: receiver is base + 0x90 + 0x18, result returned.
        let object = DispatchObject {
            identity: 5,
            base: 0x2000,
        };
        let result = dispatch_query(Some(&object), &mut |receiver, identity| {
            assert_eq!(receiver, 0x20a8);
            assert_eq!(identity, 5);
            -7
        });
        assert_eq!(result, -7);
    }

    #[test]
    fn dispatch_notify_gates_and_passes_arguments_in_order() {
        let calls = std::cell::RefCell::new(Vec::new());
        dispatch_notify(None, 1, 2.0, 3.0, &mut |_, _, _, _, _| {
            panic!("no call expected")
        });
        let owner = DispatchObject { identity: 6, base: 0 };
        dispatch_notify(Some(&owner), 1, 2.0, 3.0, &mut |_, _, _, _, _| {
            panic!("no call expected")
        });
        let owner = DispatchObject {
            identity: 6,
            base: 0x3000,
        };
        dispatch_notify(Some(&owner), -2, 1.5, -0.5, &mut |receiver, identity, key, a, b| {
            calls.borrow_mut().push((receiver, identity, key, a, b));
        });
        assert_eq!(*calls.borrow(), [(0x30a8, 6, -2, 1.5, -0.5)]);
    }

    #[test]
    fn load_int_fields_reads_five_overlapping_windows_only_with_bit_eight() {
        let mut block = IntFieldBlock { bytes: [0; 12] };
        // Bit 8 clear: nothing runs.
        block.load_int_fields(0xf7, &mut |_| panic!("no read expected"));
        assert_eq!(block.bytes, [0; 12]);
        // Bit 8 set: five reads at offsets 4..8; each read fills
        // its window with its own offset, so later windows
        // overwrite the earlier ones byte by byte.
        let order = std::cell::RefCell::new(Vec::new());
        block.load_int_fields(8, &mut |window| {
            order.borrow_mut().push(window.len());
            let marker = window.as_ptr() as usize;
            for byte in window.iter_mut() {
                *byte = marker as u8;
            }
        });
        assert_eq!(*order.borrow(), [4, 4, 4, 4, 4]);
        // The last window (offset 8) wins the final byte run.
        let base = block.bytes.as_ptr() as usize as u8;
        assert_eq!(block.bytes[8], base.wrapping_add(8));
        assert_eq!(block.bytes[11], base.wrapping_add(8));
    }

    #[test]
    fn load_short_fields_reads_five_windows_only_with_bit_eight() {
        let mut block = ShortFieldBlock { bytes: [0; 10] };
        block.load_short_fields(0, &mut |_| panic!("no read expected"));
        let count = Cell::new(0);
        block.load_short_fields(8, &mut |window| {
            assert_eq!(window.len(), 2);
            count.set(count.get() + 1);
            window.copy_from_slice(&[0xab, 0xcd]);
        });
        assert_eq!(count.get(), 5);
        assert_eq!(block.bytes[4..10], [0xab, 0xab, 0xab, 0xab, 0xab, 0xcd]);
        // Other bits with bit 8 set still run; bit 8 alone decides.
        let count = Cell::new(0);
        block.load_short_fields(-1, &mut |_| count.set(count.get() + 1));
        assert_eq!(count.get(), 5);
    }

    #[test]
    fn context_block_moves_only_when_the_flag_is_set() {
        let mut owner = ContextBlockOwner { block: [3; 20] };
        // Flag clear: neither direction runs.
        owner.save_to_context(false, &mut |_, _| panic!("no write expected"));
        owner.load_from_context(false, &mut |_| panic!("no read expected"));
        assert_eq!(owner.block, [3; 20]);
        // Save: the block and the extra argument zero are passed.
        let saved = std::cell::RefCell::new(Vec::new());
        owner.save_to_context(true, &mut |block, extra| {
            assert_eq!(extra, 0);
            saved.borrow_mut().push(*block);
        });
        assert_eq!(*saved.borrow(), [[3; 20]]);
        // Load: the block is filled through the seam.
        owner.load_from_context(true, &mut |block| {
            *block = [9; 20];
        });
        assert_eq!(owner.block, [9; 20]);
    }


    #[test]
    fn map_base_destroy_releases_held_then_self_under_flag() {
        let base = OwnedMapBase {
            held_pointer: 0x1111,
            identity: 0x2222,
        };
        let released = std::cell::RefCell::new(Vec::new());
        let mut release = |value: u32| released.borrow_mut().push(value);
        assert_eq!(base.destroy(0, &mut release), 0x2222);
        assert_eq!(*released.borrow(), vec![0x1111]);
        released.borrow_mut().clear();
        assert_eq!(base.destroy(1, &mut release), 0x2222);
        assert_eq!(*released.borrow(), vec![0x1111, 0x2222]);
        let empty = OwnedMapBase {
            held_pointer: 0,
            identity: 0x3333,
        };
        released.borrow_mut().clear();
        assert_eq!(empty.destroy(0, &mut release), 0x3333);
        assert!(released.borrow().is_empty());
    }

    #[test]
    fn deep_copy_list_needs_cast_and_drops_failed_node_copies() {
        let mut owner = DeepCopyListOwner {
            items: vec![[9, 9, 9]],
        };
        let mut no_cast = |_: i32| -> Option<Vec<Option<DeepCopyItem>>> { None };
        let mut always = || true;
        owner.copy_list_from_argument(3, &mut no_cast, &mut always);
        assert_eq!(owner.items, vec![[9, 9, 9]]);

        let mut cast = |argument: i32| -> Option<Vec<Option<DeepCopyItem>>> {
            assert_eq!(argument, 3);
            Some(vec![Some([1, 2, 3]), Some([4, 5, 6]), Some([7, 8, 9])])
        };
        let calls = std::cell::Cell::new(0);
        let mut second_node_fails = || {
            calls.set(calls.get() + 1);
            calls.get() < 2
        };
        owner.copy_list_from_argument(3, &mut cast, &mut second_node_fails);
        assert_eq!(owner.items, vec![[1, 2, 3], [4, 5, 6]]);
        assert_eq!(calls.get(), 2);

        let mut cast_null_item = |_: i32| -> Option<Vec<Option<DeepCopyItem>>> {
            Some(vec![Some([1, 1, 1]), None, Some([2, 2, 2])])
        };
        owner.copy_list_from_argument(0, &mut cast_null_item, &mut always);
        assert_eq!(owner.items, vec![[1, 1, 1]]);
    }

    #[test]
    fn counted_form_list_adds_removes_and_appends() {
        let mut list = CountedFormList::default();
        list.add(0, 5);
        list.add(7, 0);
        assert!(list.entries.is_empty());
        list.add(7, 3);
        list.add(8, 2);
        list.add(7, 4);
        assert_eq!(
            list.entries,
            vec![
                CountedFormEntry { form: 7, count: 7 },
                CountedFormEntry { form: 8, count: 2 },
            ]
        );
        list.add(7, -7);
        assert_eq!(
            list.entries,
            vec![CountedFormEntry { form: 8, count: 2 }]
        );
        list.add(8, -1);
        assert_eq!(
            list.entries,
            vec![CountedFormEntry { form: 8, count: 1 }]
        );
    }

    #[test]
    fn keyed_value_list_sets_replaces_and_skips_null_appends() {
        let mut list = KeyedValueList::default();
        list.set(0, 55);
        list.set(3, 0);
        assert!(list.entries.is_empty());
        list.set(3, 10);
        list.set(4, 20);
        list.set(3, 0);
        assert_eq!(
            list.entries,
            vec![
                KeyedValueEntry { key: 3, value: 0 },
                KeyedValueEntry { key: 4, value: 20 },
            ]
        );
        list.set(4, 99);
        assert_eq!(list.entries[1].value, 99);
    }

    #[test]
    fn remap_entry_list_walks_only_under_flag_bit_two() {
        let mut list = RemapEntryList {
            entries: vec![Some(10), None, Some(20), Some(30)],
        };
        let seen = std::cell::RefCell::new(Vec::new());
        let mut remap = |id: u32| {
            seen.borrow_mut().push(id);
            match id {
                10 => 11,
                20 => 0,
                _ => 31,
            }
        };
        list.remap_all(0, 0, &mut remap);
        assert!(seen.borrow().is_empty());
        assert_eq!(list.entries, vec![Some(10), None, Some(20), Some(30)]);
        list.remap_all(4, 123, &mut remap);
        assert_eq!(*seen.borrow(), vec![10, 20, 30]);
        assert_eq!(list.entries, vec![Some(11), None, Some(31)]);

        let mut tail = RemapEntryList {
            entries: vec![Some(20)],
        };
        let mut zero = |_: u32| 0;
        tail.remap_all(4, 0, &mut zero);
        assert_eq!(tail.entries, vec![None]);
    }

    #[test]
    fn record_receiver_prepends_stream_records_in_order() {
        let mut receiver = RecordReceiver {
            records: vec![[9, 9, 9]],
        };
        let mut count = || 2u32;
        let mut read_record = |field: &mut u32| *field = 100;
        let mut read_field = |field: &mut u32| *field += 1;
        receiver.receive(false, &mut count, &mut read_record, &mut read_field);
        assert_eq!(receiver.records, vec![[9, 9, 9]]);

        let order = std::cell::RefCell::new(Vec::new());
        let mut read_record = |field: &mut u32| {
            order.borrow_mut().push('r');
            *field = 7;
        };
        let mut read_field = |field: &mut u32| {
            order.borrow_mut().push('f');
            *field = 8;
        };
        receiver.receive(true, &mut count, &mut read_record, &mut read_field);
        assert_eq!(*order.borrow(), vec!['r', 'f', 'f', 'r', 'f', 'f']);
        assert_eq!(receiver.records, vec![[7, 8, 8], [7, 8, 8]]);
    }

    #[test]
    fn ref_form_list_prunes_only_under_the_form_flag() {
        let mut list = RefFormList {
            entries: vec![Some(10), Some(0), None, Some(20), Some(30)],
        };
        let seen = std::cell::RefCell::new(Vec::new());
        let mut remap = |id: u32| {
            seen.borrow_mut().push(id);
            if id == 20 { 0 } else { id + 1 }
        };
        list.prune(false, &mut remap);
        assert!(seen.borrow().is_empty());
        list.prune(true, &mut remap);
        assert_eq!(*seen.borrow(), vec![10, 20, 30]);
        assert_eq!(list.entries, vec![Some(11), Some(31)]);

        let mut sentinel = RefFormList {
            entries: vec![Some(5), None],
        };
        let mut keep = |id: u32| id;
        sentinel.prune(true, &mut keep);
        assert_eq!(sentinel.entries, vec![Some(5), None]);

        let mut only = RefFormList {
            entries: vec![Some(20)],
        };
        let mut zero = |_: u32| 0;
        only.prune(true, &mut zero);
        assert_eq!(only.entries, vec![None]);
    }

    #[test]
    fn form_path_prefers_the_texture_string() {
        let mut cast_hit = |_: u32| {
            Some(TextureFormView {
                path: Some("textures/a.dds".to_string()),
            })
        };
        let mut path_of = |_: u32, _: i32| -> Option<String> {
            panic!("path call must not run on a cast hit")
        };
        assert_eq!(form_path(5, 2, &mut cast_hit, &mut path_of), "textures/a.dds");

        let mut cast_no_string = |_: u32| Some(TextureFormView { path: None });
        assert_eq!(form_path(5, 2, &mut cast_no_string, &mut path_of), "");

        let mut cast_miss = |_: u32| -> Option<TextureFormView> { None };
        let mut path_some = |form: u32, argument: i32| {
            assert_eq!((form, argument), (5, 2));
            Some("meshes/b.nif".to_string())
        };
        assert_eq!(form_path(5, 2, &mut cast_miss, &mut path_some), "meshes/b.nif");
        let mut path_none = |_: u32, _: i32| -> Option<String> { None };
        assert_eq!(form_path(5, 2, &mut cast_miss, &mut path_none), "");
    }

    #[test]
    fn form_value_follows_the_cast_chain() {
        let mut value_hit = |_: u32| Some(42i32);
        let mut unused_a = |_: u32| -> Option<f64> { panic!("later casts must not run") };
        let mut unused_b = |_: u32| -> Option<f64> { panic!("later casts must not run") };
        assert_eq!(form_value(1, &mut value_hit, &mut unused_a, &mut unused_b), 42);

        let mut value_miss = |_: u32| -> Option<i32> { None };
        let mut magic_hit = |_: u32| Some(17.75f64);
        assert_eq!(form_value(1, &mut value_miss, &mut magic_hit, &mut unused_a), 17);

        let mut magic_miss = |_: u32| -> Option<f64> { None };
        let mut alchemy_hit = |_: u32| Some(-3.5f64);
        assert_eq!(
            form_value(1, &mut value_miss, &mut magic_miss, &mut alchemy_hit),
            -3
        );
        let mut magic_miss_b = |_: u32| -> Option<f64> { None };
        assert_eq!(
            form_value(1, &mut value_miss, &mut magic_miss, &mut magic_miss_b),
            -1
        );
    }

    #[test]
    fn form_value_conversion_matches_the_original_edges() {
        let mut value_miss = |_: u32| -> Option<i32> { None };
        let mut unused = |_: u32| -> Option<f64> { panic!("later casts must not run") };
        let cases: [(f64, i32); 12] = [
            (0.0, 0),
            (-0.9, 0),
            (2147483647.0, i32::MAX),
            (2147483647.5, i32::MAX),
            (2147483648.0, i32::MIN),
            (3.0e9, i32::MIN),
            (-2147483648.0, i32::MIN),
            (-2147483648.5, i32::MIN),
            (-2147483649.0, i32::MIN),
            (f64::NAN, i32::MIN),
            (f64::INFINITY, i32::MIN),
            (f64::NEG_INFINITY, i32::MIN),
        ];
        for (input, expected) in cases {
            let mut magic_hit = |_: u32| Some(input);
            assert_eq!(
                form_value(1, &mut value_miss, &mut magic_hit, &mut unused),
                expected,
                "magic path for {input}"
            );
        }
        // The alchemy path shares the same conversion.
        let mut magic_miss = |_: u32| -> Option<f64> { None };
        let mut alchemy_hit = |_: u32| Some(f64::NAN);
        assert_eq!(
            form_value(1, &mut value_miss, &mut magic_miss, &mut alchemy_hit),
            i32::MIN
        );
    }

    #[test]
    fn registry_remove_calls_the_registry_once() {
        let seen = std::cell::RefCell::new(Vec::new());
        let mut remove = |value: u32| seen.borrow_mut().push(value);
        registry_remove(77, &mut remove);
        assert_eq!(*seen.borrow(), vec![77]);
    }

    #[test]
    fn registry_remove_or_register_branches_on_the_second_argument() {
        let log = std::cell::RefCell::new(Vec::new());
        let mut remove = |value: u32| log.borrow_mut().push((0, value, 0));
        let mut register = |a: u32, b: u32| log.borrow_mut().push((1, a, b));
        registry_remove_or_register(10, 0, &mut remove, &mut register);
        registry_remove_or_register(10, 20, &mut remove, &mut register);
        assert_eq!(*log.borrow(), vec![(0, 10, 0), (1, 10, 20)]);
    }

    #[test]
    fn entry_table_destroy_releases_entries_then_the_tail_member() {
        let mut table = EntryTable {
            identity: 900,
            entries: vec![
                Some(TableEntry { identity: 1, attached: 11 }),
                None,
                Some(TableEntry { identity: 2, attached: 0 }),
            ],
            tail_member: 55,
            ..Default::default()
        };
        let log = std::cell::RefCell::new(Vec::new());
        let mut release_attached = |v: u32| log.borrow_mut().push(('a', v));
        let mut release = |v: u32| log.borrow_mut().push(('r', v));
        let mut tail_check = |v: u32| {
            log.borrow_mut().push(('c', v));
            false
        };
        let mut tail_release = |v: u32| log.borrow_mut().push(('t', v));
        table.destroy(&mut release_attached, &mut release, &mut tail_check, &mut tail_release);
        assert_eq!(
            *log.borrow(),
            vec![('a', 11), ('r', 1), ('r', 2), ('c', 55), ('t', 55)]
        );
        assert!(table.entries.is_empty());

        let mut kept = EntryTable {
            tail_member: 56,
            ..Default::default()
        };
        let mut check_true = |_: u32| true;
        let mut tail_release = |_: u32| panic!("tail must not release on a true check");
        kept.destroy(&mut release_attached, &mut release, &mut check_true, &mut tail_release);
        assert_eq!(kept.tail_member, 56);
    }

    #[test]
    fn table_owner_destroy_runs_the_table_destroy_then_releases_it() {
        let mut owner = TableOwner {
            table: Some(Box::new(EntryTable {
                identity: 900,
                entries: vec![Some(TableEntry { identity: 1, attached: 0 })],
                ..Default::default()
            })),
        };
        let log = std::cell::RefCell::new(Vec::new());
        let mut release_attached = |_: u32| panic!("no attached object exists");
        let mut release = |v: u32| log.borrow_mut().push(v);
        let mut tail_check = |_: u32| panic!("no tail member exists");
        let mut tail_release = |_: u32| panic!("no tail member exists");
        owner.destroy(&mut release_attached, &mut release, &mut tail_check, &mut tail_release);
        assert_eq!(*log.borrow(), vec![1, 900]);
        assert!(owner.table.is_none());
        owner.destroy(&mut release_attached, &mut release, &mut tail_check, &mut tail_release);
        assert_eq!(*log.borrow(), vec![1, 900]);
    }

    #[test]
    fn held_text_holder_destroy_zeroes_only_after_a_held_release() {
        let mut holder = HeldTextHolder {
            held: 10,
            first_word: 20,
            second_word: 30,
            identity: 40,
        };
        let log = std::cell::RefCell::new(Vec::new());
        let mut release_held = |v: u32| log.borrow_mut().push(('h', v));
        let mut release = |v: u32| log.borrow_mut().push(('r', v));
        assert_eq!(holder.destroy(0, &mut release_held, &mut release), 40);
        assert_eq!(*log.borrow(), vec![('h', 10)]);
        assert_eq!((holder.held, holder.first_word, holder.second_word), (0, 0, 0));

        let mut empty = HeldTextHolder {
            held: 0,
            first_word: 20,
            second_word: 30,
            identity: 41,
        };
        assert_eq!(empty.destroy(1, &mut release_held, &mut release), 41);
        assert_eq!(*log.borrow(), vec![('h', 10), ('r', 41)]);
        assert_eq!((empty.first_word, empty.second_word), (20, 30));
    }

    #[test]
    fn form_data_copy_creates_clears_and_destroys_by_the_source() {
        let mut create = || EntryTable { identity: 500, ..Default::default() };
        let mut allocate = |count: usize| {
            (0..count)
                .map(|i| TableEntry { identity: 600 + i as u32, attached: 0 })
                .collect::<Vec<_>>()
        };
        let mut copy_item = |own: &mut TableEntry, source: &TableEntry| {
            own.attached = source.attached;
        };
        let log = std::cell::RefCell::new(Vec::new());
        let mut release_attached = |v: u32| log.borrow_mut().push(('a', v));
        let mut release = |v: u32| log.borrow_mut().push(('r', v));
        let mut tail_check = |_: u32| true;
        let mut tail_release = |_: u32| panic!("tail check holds the member");

        let mut holder = FormDataHolder::default();
        let mut cast_miss = |_: u32| -> Option<Option<FormDataView>> { None };
        holder.copy_data_from(1, &mut cast_miss, &mut create, &mut allocate, &mut copy_item, &mut release_attached, &mut release, &mut tail_check, &mut tail_release);
        assert!(holder.data.is_none());

        let view = FormDataView {
            first_word: 7,
            flag: 3,
            entries: vec![
                TableEntry { identity: 1, attached: 11 },
                TableEntry { identity: 2, attached: 0 },
            ],
        };
        let mut cast_view = |_: u32| Some(Some(FormDataView {
            first_word: view.first_word,
            flag: view.flag,
            entries: view.entries.clone(),
        }));
        holder.copy_data_from(1, &mut cast_view, &mut create, &mut allocate, &mut copy_item, &mut release_attached, &mut release, &mut tail_check, &mut tail_release);
        let table = holder.data.as_ref().unwrap();
        assert_eq!((table.first_word, table.flag), (7, 3));
        assert_eq!(
            table.entries,
            vec![
                Some(TableEntry { identity: 600, attached: 11 }),
                Some(TableEntry { identity: 601, attached: 0 }),
            ]
        );
        assert!(log.borrow().is_empty());

        holder.copy_data_from(1, &mut cast_view, &mut create, &mut allocate, &mut copy_item, &mut release_attached, &mut release, &mut tail_check, &mut tail_release);
        assert_eq!(*log.borrow(), vec![('a', 11), ('r', 600), ('r', 601)]);

        let mut cast_none = |_: u32| Some(None);
        holder.copy_data_from(1, &mut cast_none, &mut create, &mut allocate, &mut copy_item, &mut release_attached, &mut release, &mut tail_check, &mut tail_release);
        assert!(holder.data.is_none());
        assert_eq!(
            *log.borrow(),
            vec![('a', 11), ('r', 600), ('r', 601), ('a', 11), ('r', 600), ('r', 601), ('r', 500)]
        );
    }

    #[test]
    fn forward_record_passes_the_part_and_context() {
        let record = ForwardRecord { part: 12 };
        let seen = std::cell::RefCell::new(Vec::new());
        let mut callee = |part: u32, context: u32| seen.borrow_mut().push((part, context));
        record.forward(34, &mut callee);
        assert_eq!(*seen.borrow(), vec![(12, 34)]);
    }

    #[test]
    fn open_close_event_matches_names_and_routes_the_node() {
        let reference = EventReference { process: 21 };
        let mut no_node = || -> Option<u32> { None };
        let mut sound = || true;
        let played = std::cell::RefCell::new(Vec::new());
        let mut play_manager = |node: u32| played.borrow_mut().push(('m', node));
        let mut animation_of = |_: u32| -> Option<u32> { panic!("sound path runs first") };
        let mut play_animation = |_: u32, _: u32| panic!("sound path runs first");
        assert!(open_close_event(Some(&reference), Some("Open"), false, &mut no_node, &mut sound, &mut play_manager, &mut animation_of, &mut play_animation));
        assert!(played.borrow().is_empty());
        assert!(!open_close_event(Some(&reference), Some("Open "), false, &mut no_node, &mut sound, &mut play_manager, &mut animation_of, &mut play_animation));
        assert!(!open_close_event(None, Some("Open"), false, &mut no_node, &mut sound, &mut play_manager, &mut animation_of, &mut play_animation));
        assert!(!open_close_event(Some(&reference), None, false, &mut no_node, &mut sound, &mut play_manager, &mut animation_of, &mut play_animation));

        let mut node = || Some(31u32);
        assert!(open_close_event(Some(&reference), Some("Close"), true, &mut node, &mut sound, &mut play_manager, &mut animation_of, &mut play_animation));
        assert!(played.borrow().is_empty());
        assert!(open_close_event(Some(&reference), Some("Close"), false, &mut node, &mut sound, &mut play_manager, &mut animation_of, &mut play_animation));
        assert_eq!(*played.borrow(), vec![('m', 31)]);

        let mut quiet = || false;
        let animated = std::cell::RefCell::new(Vec::new());
        let mut animation_of = |process: u32| {
            assert_eq!(process, 21);
            Some(41u32)
        };
        let mut play_animation = |animation: u32, node: u32| animated.borrow_mut().push((animation, node));
        assert!(open_close_event(Some(&reference), Some("Open"), false, &mut node, &mut quiet, &mut play_manager, &mut animation_of, &mut play_animation));
        assert_eq!(*animated.borrow(), vec![(41, 31)]);
    }

    #[test]
    fn scaled_value_scales_truncates_and_clamps_unsigned() {
        let plain = ScaledValue { flags: 0, value: 500, minimum: 0, maximum: 0 };
        let mut linked = || -> Option<u16> { panic!("no scale flag, no link read") };
        assert_eq!(plain.effective_value(&mut linked), 500);

        let scaled = ScaledValue { flags: 0x80, value: 1500, minimum: 0, maximum: 0 };
        let mut linked = || Some(333u16);
        assert_eq!(scaled.effective_value(&mut linked), 499);
        let mut missing = || -> Option<u16> { None };
        assert_eq!(scaled.effective_value(&mut missing), 1500);

        let clamped = ScaledValue { flags: 0, value: 50, minimum: 100, maximum: 40 };
        assert_eq!(clamped.effective_value(&mut missing), 40);
        let floor_only = ScaledValue { flags: 0, value: 50, minimum: 100, maximum: 0 };
        assert_eq!(floor_only.effective_value(&mut missing), 100);
    }

    #[test]
    fn handler_state_construction_orders_its_creations() {
        let order = std::cell::RefCell::new(Vec::new());
        let mut create = |part: HandlerPart| {
            order.borrow_mut().push(part);
            match part {
                HandlerPart::First => 101,
                HandlerPart::Second => 102,
                HandlerPart::Aux => 0,
                HandlerPart::GlobalFirst => 201,
                HandlerPart::GlobalSecond => 202,
            }
        };
        let (mut first_global, mut second_global) = (0u32, 0u32);
        let state = HandlerState::new(&mut create, &mut first_global, &mut second_global);
        assert_eq!(
            *order.borrow(),
            vec![
                HandlerPart::First,
                HandlerPart::Second,
                HandlerPart::Aux,
                HandlerPart::GlobalFirst,
                HandlerPart::GlobalSecond,
            ]
        );
        assert_eq!((state.first_part, state.second_part, state.aux_part), (101, 102, 0));
        assert_eq!((first_global, second_global), (201, 202));
        assert_eq!(state.buffer_capacity, 0x800);
        assert_eq!((state.buffer_used, state.buffer_extra, state.group_word), (0, 0, 0));
        assert_eq!(state.data.len(), 1020);
        assert!(state.data.iter().all(|byte| *byte == 0));
        assert_eq!(state.shared_capacity, 100);
        assert_eq!(state.flags_before, [false; 6]);
        assert!(state.enabled);
        assert_eq!(state.flags_after, [false; 2]);
        assert!(!state.late_flag);
    }


    #[test]
    fn place_walk_node_sums_matching_children() {
        let arg = WalkArg { id: 77, field: 0x33 };
        let mut node = WalkNode {
            link_chain: vec![5, 9],
            position_block: [1; 9],
            vector_block: [2; 3],
            children: vec![
                WalkNode { link_chain: vec![9], ..Default::default() },
                WalkNode { link_chain: vec![1], ..Default::default() },
            ],
        };
        node.children[0].children.push(WalkNode { link_chain: vec![9], ..Default::default() });
        let applied = std::cell::RefCell::new(Vec::new());
        let mut check = |_: &WalkNode, third: i32| {
            assert_eq!(third, 3);
            true
        };
        let mut apply = |first: i32, a: u32, b: u32, field: u32, pos: [u32; 9], vec3: [u32; 3]| {
            applied.borrow_mut().push((first, a, b, field, pos, vec3));
        };
        // Root matches and applies, first child matches, its child
        // matches, second child does not: 1 + 1 + 1 + 0 = 3.
        assert_eq!(place_walk_node(Some(&node), 9, 2, 3, &arg, &mut check, &mut apply), 3);
        assert_eq!(applied.borrow().len(), 3);
        assert_eq!(applied.borrow()[0], (2, 77, 77, 0x33, [1; 9], [2; 3]));
        // A failed check suppresses only that node's own application.
        let mut deny = |_: &WalkNode, _: i32| false;
        assert_eq!(place_walk_node(Some(&node), 9, 2, 3, &arg, &mut deny, &mut apply), 0);
        assert_eq!(place_walk_node(None, 9, 2, 3, &arg, &mut check, &mut apply), 0);
    }

    #[test]
    fn manager_walk_node_applies_with_the_measured_value() {
        let context = WalkContext { field: 0x44 };
        let node = WalkNode {
            link_chain: vec![7],
            vector_block: [8, 9, 10],
            children: vec![WalkNode { link_chain: vec![3], ..Default::default() }],
            ..Default::default()
        };
        let calls = std::cell::RefCell::new(Vec::new());
        let mut check = |_: &WalkNode, third: u32| {
            assert_eq!(third, 0xaaaa);
            true
        };
        let mut measure = |ctx: &WalkContext| {
            assert_eq!(ctx.field, 0x44);
            2.5f32
        };
        let mut apply = |manager: u32, field: u32, vec3: [u32; 3], fifth: u32, value: f32| {
            calls.borrow_mut().push((manager, field, vec3, fifth, value));
        };
        assert_eq!(
            manager_walk_node(Some(&node), 7, 0x5151, 0xaaaa, &context, 0xbbbb, &mut check, &mut measure, &mut apply),
            1
        );
        assert_eq!(*calls.borrow(), vec![(0x5151, 0x44, [8, 9, 10], 0xbbbb, 2.5)]);
        assert_eq!(
            manager_walk_node(None, 7, 0x5151, 0xaaaa, &context, 0xbbbb, &mut check, &mut measure, &mut apply),
            0
        );
    }

    #[test]
    fn apply_to_walk_tree_visits_matching_nodes_in_order() {
        let mut root = WalkNode {
            link_chain: vec![4],
            children: vec![
                WalkNode { link_chain: vec![1], ..Default::default() },
                WalkNode { link_chain: vec![4], ..Default::default() },
            ],
            ..Default::default()
        };
        root.children[1].children.push(WalkNode { link_chain: vec![4], ..Default::default() });
        let seen = std::cell::RefCell::new(Vec::new());
        let mut apply = |node: &WalkNode, arg: u32| {
            seen.borrow_mut().push((node.link_chain.clone(), arg));
        };
        apply_to_walk_tree(Some(&root), 4, 0x99, &mut apply);
        // Root, second child, then its child: three applications.
        assert_eq!(seen.borrow().len(), 3);
        assert!(seen.borrow().iter().all(|(_, arg)| *arg == 0x99));
        apply_to_walk_tree(None, 4, 0x99, &mut apply);
        assert_eq!(seen.borrow().len(), 3);
    }

    #[test]
    fn scale_references_routes_by_mode_and_flags() {
        let entries = vec![
            ScaleEntry { reference: Some(ScaleReference { id: 1, flags: 0 }), value: 3 },
            ScaleEntry { reference: Some(ScaleReference { id: 2, flags: 1 << 11 }), value: 5 },
            ScaleEntry { reference: Some(ScaleReference { id: 3, flags: 1 << 5 }), value: 7 },
            ScaleEntry { reference: None, value: 11 },
            ScaleEntry { reference: Some(ScaleReference { id: 4, flags: 0 }), value: 4_294_967_294 },
        ];
        let log = std::cell::RefCell::new(Vec::new());
        let mut query = |reference: &ScaleReference| reference.id == 1;
        let mut apply_pair = |reference: &ScaleReference, amount: f32, zero: f32, flag: i32| {
            log.borrow_mut().push(("pair", reference.id, amount, zero, flag));
        };
        let mut apply_flagged = |reference: &ScaleReference, amount: f32, on: bool| {
            log.borrow_mut().push(("flagged", reference.id, amount, 0.0, on as i32));
        };
        let mut manager_apply = |reference: &ScaleReference, amount: f32, on: bool| {
            log.borrow_mut().push(("manager", reference.id, amount, 0.0, on as i32));
        };
        scale_references(&entries, 0.5, 1, &mut query, &mut apply_pair, &mut apply_flagged, &mut manager_apply);
        assert_eq!(
            *log.borrow(),
            vec![("pair", 1, 1.5, 0.0, 0), ("flagged", 4, 2_147_483_648.0, 0.0, 1)]
        );
        log.borrow_mut().clear();
        scale_references(&entries, 0.5, 2, &mut query, &mut apply_pair, &mut apply_flagged, &mut manager_apply);
        assert_eq!(
            *log.borrow(),
            vec![("manager", 1, 1.5, 0.0, 1), ("manager", 4, 2_147_483_648.0, 0.0, 1)]
        );
        // The product rounds once: the exact product of
        // 16777217 and 3.0 rounds up, where rounding the
        // value to single precision first would lose it.
        let entries = vec![ScaleEntry { reference: Some(ScaleReference { id: 5, flags: 0 }), value: 16_777_217 }];
        log.borrow_mut().clear();
        scale_references(&entries, 3.0, 2, &mut query, &mut apply_pair, &mut apply_flagged, &mut manager_apply);
        assert_eq!(
            *log.borrow(),
            vec![("manager", 5, 50_331_652.0, 0.0, 1)]
        );
    }

    #[test]
    fn attach_owner_ensure_object_creates_registers_and_counts() {
        // No data: nothing happens.
        let mut owner = AttachOwner { data: None };
        let mut create = || -> Option<AttachObject> { panic!("must not create") };
        let mut register = |_: i32, _: u32, _: u32| panic!("must not register");
        let mut release = |_: u32| panic!("must not release");
        owner.ensure_object(9, &mut create, &mut register, &mut release);

        // Empty slot: create, register with the kind word, count.
        let mut owner = AttachOwner { data: Some(AttachData { object: None, use_count: 41 }) };
        let mut create = || Some(AttachObject { id: 500, inner_value: Some(3) });
        let registered = std::cell::Cell::new((0, 0, 0));
        let mut register = |arg: i32, kind: u32, id: u32| registered.set((arg, kind, id));
        let mut release = |_: u32| panic!("must not release");
        owner.ensure_object(9, &mut create, &mut register, &mut release);
        assert_eq!(registered.get(), (9, 5, 500));
        assert_eq!(owner.data.unwrap().use_count, 42);
        // A held object skips creation and still counts.
        owner.ensure_object(9, &mut create, &mut register, &mut release);
        assert_eq!(owner.data.unwrap().use_count, 43);

        // An inner value of zero clears the slot through the
        // release call, and no count follows.
        let mut owner = AttachOwner { data: Some(AttachData { object: None, use_count: 7 }) };
        let mut create = || Some(AttachObject { id: 600, inner_value: Some(0) });
        let released = std::cell::Cell::new(0u32);
        let mut register = |_: i32, _: u32, _: u32| {};
        let mut release = |id: u32| released.set(id);
        owner.ensure_object(1, &mut create, &mut register, &mut release);
        assert_eq!(released.get(), 600);
        assert_eq!(owner.data.unwrap().object, None);
        assert_eq!(owner.data.unwrap().use_count, 7);

        // A failed creation still registers — with identity
        // zero for the empty stored object — stores nothing,
        // and counts nothing.
        let mut owner = AttachOwner { data: Some(AttachData { object: None, use_count: 0 }) };
        let mut create = || -> Option<AttachObject> { None };
        let registered = std::cell::Cell::new((0, 0, 0));
        let mut register = |arg: i32, kind: u32, id: u32| registered.set((arg, kind, id));
        owner.ensure_object(1, &mut create, &mut register, &mut release);
        assert_eq!(registered.get(), (1, 5, 0));
        assert_eq!(owner.data.unwrap().object, None);
        assert_eq!(owner.data.unwrap().use_count, 0);
    }

    #[test]
    fn classify_object_walks_its_lookup_chain() {
        let object = ClassObject { form: 12 };
        let mut form_check = |form: u32| form == 12;
        let mut flag_true = |_: &ClassObject| true;
        let mut flag_false = |_: &ClassObject| false;
        let mut value_id = |_: &ClassObject| Some(0x1234);
        let mut no_value = |_: &ClassObject| -> Option<u32> { None };
        let mut record_of = |id: u32| {
            assert_eq!(id, 0x1234);
            Some(900)
        };
        let mut lookups = |_: u32, key: u32| -> Option<u32> {
            if key == 10 { Some(1) } else { Some(0) }
        };
        assert_eq!(
            classify_object(Some(&object), 10, 20, &mut form_check, &mut flag_true, &mut value_id, &mut record_of, &mut lookups),
            2
        );
        // Second state of one yields four when the first is not.
        let mut lookups = |_: u32, key: u32| -> Option<u32> {
            if key == 10 { Some(7) } else { Some(1) }
        };
        assert_eq!(
            classify_object(Some(&object), 10, 20, &mut form_check, &mut flag_false, &mut value_id, &mut record_of, &mut lookups),
            4
        );
        // A missing lookup keeps the flag result (three here).
        let mut lookups = |_: u32, _: u32| -> Option<u32> { None };
        assert_eq!(
            classify_object(Some(&object), 10, 20, &mut form_check, &mut flag_false, &mut value_id, &mut record_of, &mut lookups),
            3
        );
        // No value still looks the record up with id zero.
        let mut record_of = |id: u32| {
            assert_eq!(id, 0);
            None::<u32>
        };
        assert_eq!(
            classify_object(Some(&object), 10, 20, &mut form_check, &mut flag_true, &mut no_value, &mut record_of, &mut lookups),
            1
        );
        // Failed form check and missing object yield zero.
        let mut bad_form = |_: u32| false;
        assert_eq!(
            classify_object(Some(&object), 10, 20, &mut bad_form, &mut flag_true, &mut value_id, &mut record_of, &mut lookups),
            0
        );
        assert_eq!(
            classify_object(None, 10, 20, &mut form_check, &mut flag_true, &mut value_id, &mut record_of, &mut lookups),
            0
        );
    }

    #[test]
    fn run_selected_object_wraps_the_play_call_when_needed() {
        let log = std::cell::RefCell::new(Vec::new());
        let mut get_object = || Some(4242u32);
        let mut record_flags = |_: u32| Some(0x20u16);
        let mut set_association = |on: bool, object: u32| {
            log.borrow_mut().push(("assoc", on, object));
        };
        let mut play = |object: u32, params: AnimParams| {
            assert_eq!(params.time, 0.0);
            assert_eq!(params.flags, [false; 5]);
            log.borrow_mut().push(("play", false, object));
        };
        run_selected_object(&mut get_object, &mut record_flags, &mut set_association, &mut play);
        assert_eq!(
            *log.borrow(),
            vec![("assoc", false, 4242), ("play", false, 4242), ("assoc", true, 4242)]
        );
        // Bit six set: no association wrapping, play still runs.
        log.borrow_mut().clear();
        let mut record_flags = |_: u32| Some(0x60u16);
        run_selected_object(&mut get_object, &mut record_flags, &mut set_association, &mut play);
        assert_eq!(*log.borrow(), vec![("play", false, 4242)]);
        // No record: same. No object: nothing at all.
        let mut record_flags = |_: u32| -> Option<u16> { None };
        run_selected_object(&mut get_object, &mut record_flags, &mut set_association, &mut play);
        assert_eq!(log.borrow().len(), 2);
        let mut get_none = || -> Option<u32> { None };
        run_selected_object(&mut get_none, &mut record_flags, &mut set_association, &mut play);
        assert_eq!(log.borrow().len(), 2);
    }

    #[test]
    fn door_event_opens_closes_and_notifies() {
        let reference = DoorRef { id: 31, base_form: 77, base_form_type: 0x1c };
        let mut state = DoorPlayerState { float_field: 3.5, byte_field: 9 };
        let log = std::cell::RefCell::new(Vec::new());
        let mut inner = || log.borrow_mut().push("inner");
        let mut acquire = |_: &DoorRef, flag: u32| {
            log.borrow_mut().push(if flag == 0x10000 { "acquire-open" } else { "acquire-close" });
        };
        let mut lock_value = |_: &DoorRef| 0x107u32;
        let mut handler_of = |form: u32| {
            assert_eq!(form, 77);
            Some(600u32)
        };
        let mut on_open = |handler: u32, _: &DoorRef, value: u32| {
            assert_eq!((handler, value), (600, 0x107));
            log.borrow_mut().push("on-open");
        };
        let mut on_close = |_: u32, _: &DoorRef, _: u32| log.borrow_mut().push("on-close");
        let mut clear_lock = |_: &DoorRef| log.borrow_mut().push("clear");
        let mut is_door = |handler: u32| handler == 600;
        let mut use_manager = || true;
        let mut notify_manager = |_: &DoorRef, open: bool| {
            log.borrow_mut().push(if open { "notify-manager-open" } else { "notify-manager-close" });
        };
        let mut notify_fallback = |_: &DoorRef, _: bool| log.borrow_mut().push("notify-fallback");
        // Open for the player (value 0x107 == player id): the
        // player fields are reset, then the manager notify runs.
        door_event(
            Some(&reference), Some("Open"), true, 0x107, &mut state,
            &mut inner, &mut acquire, &mut lock_value, &mut handler_of, &mut on_open,
            &mut on_close, &mut clear_lock, &mut is_door, &mut use_manager,
            &mut notify_manager, &mut notify_fallback,
        );
        assert_eq!(
            *log.borrow(),
            vec!["inner", "acquire-open", "on-open", "clear", "notify-manager-open"]
        );
        assert_eq!((state.float_field, state.byte_field), (0.0, 0));
        // Close: no player part; the fallback notify runs when the
        // mode call answers false.
        log.borrow_mut().clear();
        state.float_field = 3.5;
        let mut use_manager = || false;
        door_event(
            Some(&reference), Some("Close"), true, 0x107, &mut state,
            &mut inner, &mut acquire, &mut lock_value, &mut handler_of, &mut on_open,
            &mut on_close, &mut clear_lock, &mut is_door, &mut use_manager,
            &mut notify_manager, &mut notify_fallback,
        );
        assert_eq!(
            *log.borrow(),
            vec!["inner", "acquire-close", "on-close", "clear", "notify-fallback"]
        );
        assert_eq!(state.float_field, 3.5);
        // A zero lock value skips the handler and the clear but
        // still notifies; an unknown name stops after the inner call.
        log.borrow_mut().clear();
        let mut lock_none = |_: &DoorRef| 0u32;
        let mut use_manager = || true;
        door_event(
            Some(&reference), Some("Open"), true, 0x107, &mut state,
            &mut inner, &mut acquire, &mut lock_none, &mut handler_of, &mut on_open,
            &mut on_close, &mut clear_lock, &mut is_door, &mut use_manager,
            &mut notify_manager, &mut notify_fallback,
        );
        assert_eq!(*log.borrow(), vec!["inner", "acquire-open", "notify-manager-open"]);
        log.borrow_mut().clear();
        door_event(
            Some(&reference), Some("Knock"), true, 0x107, &mut state,
            &mut inner, &mut acquire, &mut lock_value, &mut handler_of, &mut on_open,
            &mut on_close, &mut clear_lock, &mut is_door, &mut use_manager,
            &mut notify_manager, &mut notify_fallback,
        );
        assert_eq!(*log.borrow(), vec!["inner"]);
        door_event(
            None, Some("Open"), true, 0x107, &mut state,
            &mut inner, &mut acquire, &mut lock_value, &mut handler_of, &mut on_open,
            &mut on_close, &mut clear_lock, &mut is_door, &mut use_manager,
            &mut notify_manager, &mut notify_fallback,
        );
        assert_eq!(*log.borrow(), vec!["inner"]);
    }

    #[test]
    fn create_object_from_desc_restores_the_flag_bit() {
        let desc = CreateDesc { type_byte: 0x2a };
        let log = std::cell::RefCell::new(Vec::new());
        let mut create = |kind: u8| {
            assert_eq!(kind, 0x2a);
            log.borrow_mut().push("create");
            800u32
        };
        let mut init = |object: u32, given: &CreateDesc| {
            assert_eq!((object, given.type_byte), (800, 0x2a));
            log.borrow_mut().push("init");
        };
        let mut set_value = |object: u32, value: i32| {
            assert_eq!((object, value), (800, -7));
            log.borrow_mut().push("set");
        };
        // Bit clear at entry: clear again after the calls.
        let mut tls = 0u32;
        let mut create_plain = |kind: u8| create(kind);
        assert_eq!(create_object_from_desc(&desc, -7, &mut tls, &mut create_plain, &mut init, &mut set_value), 800);
        assert_eq!(tls, 0);
        assert_eq!(*log.borrow(), vec!["create", "init", "set"]);
        // Bit set at entry: still set after, other bits untouched.
        let mut tls = 0b101u32;
        assert_eq!(create_object_from_desc(&desc, -7, &mut tls, &mut create_plain, &mut init, &mut set_value), 800);
        assert_eq!(tls, 0b101);
    }

    #[test]
    fn mode_owner_apply_mode_matches_cell_states() {
        let owner = ModeOwner {
            items: vec![
                Some(ModeItem { reference: 10 }),
                Some(ModeItem { reference: 20 }),
                Some(ModeItem { reference: 30 }),
                None,
                Some(ModeItem { reference: 40 }),
            ],
        };
        let entries = vec![
            CellEntry { object: 10, flags: 1 << 3, state: 0 },
            CellEntry { object: 10, flags: 0, state: 2 },
            CellEntry { object: 20, flags: 0, state: -1 },
            CellEntry { object: 30, flags: 0, state: 1 },
        ];
        let calls = std::cell::RefCell::new(Vec::new());
        let mut apply = |reference: u32, flag: u32, one: u32| {
            calls.borrow_mut().push((reference, flag, one));
        };
        // Item 10 matches its second entry (the first is flag-
        // excluded), 20 is at state minus one, 30 applies, and
        // the absent item ends the pass before item 40.
        owner.apply_mode(1, Some(&entries), &mut apply);
        assert_eq!(*calls.borrow(), vec![(10, 0x20, 1), (30, 0x20, 1)]);
        calls.borrow_mut().clear();
        owner.apply_mode(0, Some(&entries), &mut apply);
        assert_eq!(*calls.borrow(), vec![(10, 0x40, 1), (30, 0x40, 1)]);
        calls.borrow_mut().clear();
        owner.apply_mode(2, Some(&entries), &mut apply);
        assert_eq!(*calls.borrow(), vec![(10, 0x10, 1), (30, 0x10, 1)]);
        // No cell and an unknown mode both apply nothing.
        calls.borrow_mut().clear();
        owner.apply_mode(1, None, &mut apply);
        owner.apply_mode(9, Some(&entries), &mut apply);
        assert!(calls.borrow().is_empty());
    }

    #[test]
    fn equip_icon_entries_create_missing_and_store_all() {
        let suffixes: [&str; 14] = [
            "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
            "Eleven", "Twelve", "Thirteen", "Fourteen",
        ];
        let mut table = [0u32; 14];
        let log = std::cell::RefCell::new(Vec::new());
        let mut lookup = |id: u32| {
            log.borrow_mut().push(format!("lookup {id}"));
            if id == 0x25a { Some(900) } else { None }
        };
        let mut create = || {
            log.borrow_mut().push("create".to_string());
            700
        };
        let mut set_form_id = |entry: u32, id: u32, flag: u32| {
            log.borrow_mut().push(format!("formid {entry} {id} {flag}"));
        };
        let mut set_editor_id = |entry: u32, text: &str| {
            log.borrow_mut().push(format!("editor {entry} {text}"));
        };
        let mut set_texture = |entry: u32, text: &str| {
            log.borrow_mut().push(format!("texture {entry} {text}"));
        };
        let mut register = |entry: u32| {
            log.borrow_mut().push(format!("register {entry}"));
        };
        ensure_equip_icon_entries(
            &mut table,
            &suffixes,
            &mut lookup,
            &mut create,
            &mut set_form_id,
            &mut set_editor_id,
            &mut set_texture,
            &mut register,
        );
        // Index 2 (id 0x25a) is found; the rest are created.
        assert_eq!(table[2], 900);
        assert_eq!(table[0], 700);
        assert_eq!(table[13], 700);
        let log = log.borrow();
        assert_eq!(log.iter().filter(|line| line.as_str() == "create").count(), 13);
        assert!(log.contains(&"lookup 600".to_string()));
        assert!(log.contains(&"formid 700 600 1".to_string()));
        assert!(log.contains(&"editor 700 MenuIconEquipTypeOne".to_string()));
        assert!(
            log.contains(&"texture 700 TypeIcons\\hot_keys_icon_One.dds".to_string())
        );
        assert!(log.contains(&"register 700".to_string()));
        // The found entry produces no creation calls after its lookup.
        let found_at = log.iter().position(|line| line == "lookup 602").unwrap();
        assert_eq!(log[found_at + 1], "lookup 603");
    }

    #[test]
    fn door_animation_plays_and_falls_back() {
        let reference = DoorAnimRef { id: 5, base_form: 50, base_form_type: 0x1c };
        let mut state = PlayerAnimState::default();
        let log = std::cell::RefCell::new(Vec::new());
        // Animated path: open sequence chosen, player opens it.
        {
            let mut node_of = |_: &DoorAnimRef| Some(60);
            let mut controllers_of = |_| Some(61);
            let mut manager_of = |_| Some(62);
            let mut sequence_of = |_: u32, key: u32| {
                if key == 1 {
                    Some(DoorAnimSeq { id: 70, state: 0 })
                } else {
                    Some(DoorAnimSeq { id: 71, state: 0 })
                }
            };
            let mut test_flag = |_: &DoorAnimRef, _: u32| false;
            let mut set_flag = |_: &DoorAnimRef, flag: u32| {
                log.borrow_mut().push(format!("set {flag}"));
            };
            let mut clear_flag = |_: &DoorAnimRef, flag: u32| {
                log.borrow_mut().push(format!("clear {flag}"));
            };
            let mut actor_check = |_| true;
            let mut door_check = |_: &DoorAnimRef| true;
            let mut use_manager_detach = || true;
            let mut detach_manager = |node: u32| {
                log.borrow_mut().push(format!("detach {node}"));
            };
            let mut detach_first = |_: u32, _: u32, _: u32, _: u32| {
                log.borrow_mut().push("detach1".to_string());
            };
            let mut detach_second = |_: u32, _: u32, _: u32| {
                log.borrow_mut().push("detach2".to_string());
            };
            let mut add_flags = |_: u32, flags: u32| {
                log.borrow_mut().push(format!("flags {flags}"));
            };
            let mut play = |_: u32, seq: u32, _: u32, _: u32, a: f32, b: f32, _: u32| {
                log.borrow_mut().push(format!("play {seq} {a} {b}"));
            };
            let mut set_time = |seq: u32, time: f32| {
                log.borrow_mut()
                    .push(format!("time {seq} {}", time == -f32::MAX));
            };
            let mut set_lock = |_: &DoorAnimRef, actor: u32| {
                log.borrow_mut().push(format!("lock {actor}"));
            };
            let mut flag_word = |_: &DoorAnimRef, word: u32| {
                log.borrow_mut().push(format!("word {word:x}"));
            };
            let mut handler_of = |_| Some(80);
            let mut is_door = |_| true;
            let mut on_open = |_: u32, _: &DoorAnimRef, _: u32| {
                log.borrow_mut().push("onopen".to_string());
            };
            let mut on_close = |_: u32, _: &DoorAnimRef, _: u32| {
                log.borrow_mut().push("onclose".to_string());
            };
            let mut classify = |_: &DoorAnimRef| 3;
            drive_door_animation(
                Some(&reference),
                Some(99),
                99,
                true,
                1,
                2,
                &mut state,
                &mut node_of,
                &mut controllers_of,
                &mut manager_of,
                &mut sequence_of,
                &mut test_flag,
                &mut set_flag,
                &mut clear_flag,
                &mut actor_check,
                &mut door_check,
                &mut use_manager_detach,
                &mut detach_manager,
                &mut detach_first,
                &mut detach_second,
                &mut add_flags,
                &mut play,
                &mut set_time,
                &mut set_lock,
                &mut flag_word,
                &mut handler_of,
                &mut is_door,
                &mut on_open,
                &mut on_close,
                &mut classify,
            );
        }
        // The door check kept the node attached; the player
        // fields were set by the open sequence tail.
        assert_eq!(
            *log.borrow(),
            vec!["set 4", "flags 8", "play 70 1 0", "time 70 true", "lock 99", "word 80000000"]
        );
        assert_eq!(state.float_field, 5.0);
        assert_eq!(state.byte_field, 1);
        // Fallback path: no node, classify 2 closes.
        log.borrow_mut().clear();
        let mut state = PlayerAnimState::default();
        drive_door_animation(
            Some(&reference),
            None,
            99,
            false,
            1,
            2,
            &mut state,
            &mut |_: &DoorAnimRef| None,
            &mut |_| None,
            &mut |_| None,
            &mut |_: u32, _: u32| None,
            &mut |_: &DoorAnimRef, _: u32| false,
            &mut |_: &DoorAnimRef, flag: u32| {
                log.borrow_mut().push(format!("set {flag}"));
            },
            &mut |_: &DoorAnimRef, flag: u32| {
                log.borrow_mut().push(format!("clear {flag}"));
            },
            &mut |_| false,
            &mut |_: &DoorAnimRef| false,
            &mut || false,
            &mut |_| {},
            &mut |_: u32, _: u32, _: u32, _: u32| {},
            &mut |_: u32, _: u32, _: u32| {},
            &mut |_: u32, _: u32| {},
            &mut |_: u32, _: u32, _: u32, _: u32, _: f32, _: f32, _: u32| {},
            &mut |_: u32, _: f32| {},
            &mut |_: &DoorAnimRef, _: u32| {},
            &mut |_: &DoorAnimRef, _: u32| {},
            &mut |_| Some(80),
            &mut |_| false,
            &mut |_: u32, _: &DoorAnimRef, _: u32| {
                log.borrow_mut().push("onopen".to_string());
            },
            &mut |_: u32, _: &DoorAnimRef, _: u32| {
                log.borrow_mut().push("onclose".to_string());
            },
            &mut |_: &DoorAnimRef| 2,
        );
        assert_eq!(*log.borrow(), vec!["clear 4", "onclose"]);
    }

    #[test]
    fn group_membership_handles_parent_and_matching_item() {
        let mut owner_group = None;
        let thing = GroupThing { id: 10, subgroup: Some(11) };
        let log = std::cell::RefCell::new(Vec::new());
        let mut create_group = |parent: Option<u32>| {
            log.borrow_mut().push(format!("create {parent:?}"));
            match parent {
                None => 100,
                Some(_) => 101,
            }
        };
        let mut clear_group = |group: u32| {
            log.borrow_mut().push(format!("clear {group}"));
        };
        let mut group_of = |id: u32| {
            if id == 20 { 0 } else { 200 }
        };
        let mut add = |group: u32, target: u32, thing: u32, zero: u32| {
            log.borrow_mut().push(format!("add {group} {target} {thing} {zero}"));
        };
        let mut parent_of = |_| Some(20);
        let mut remove = |group: u32, item: u32| {
            log.borrow_mut().push(format!("remove {group} {item}"));
        };
        let mut fill = |sub: u32, thing: u32, group: u32| {
            log.borrow_mut().push(format!("fill {sub} {thing} {group}"));
        };
        let mut flag_check = |_| true;
        let mut items = |_| vec![Some(30), Some(31)];
        let mut form_of = |item: u32| {
            if item == 30 { (40, 0x29) } else { (41, 0x10) }
        };
        let mut linked = |_| Some(40);
        let mut entries = |_| vec![Some(GroupEntry { id: 50, value: 3 }), None];
        let mut entry_owner = |_| Some(10);
        let mut remove_entry = |item: u32, entry: u32| {
            log.borrow_mut().push(format!("removeentry {item} {entry}"));
        };
        let counts = std::cell::Cell::new(5);
        let mut item_count = |_| counts.get();
        let mut set_count = |item: u32, value: i32| {
            counts.set(value);
            log.borrow_mut().push(format!("setcount {item} {value}"));
        };
        let mut list_empty = |_| false;
        let mut item_check = |_| false;
        adjust_group_membership(
            &mut owner_group,
            &thing,
            &mut create_group,
            &mut clear_group,
            &mut group_of,
            &mut add,
            &mut parent_of,
            &mut remove,
            &mut fill,
            &mut flag_check,
            &mut items,
            &mut form_of,
            &mut linked,
            &mut entries,
            &mut entry_owner,
            &mut remove_entry,
            &mut item_count,
            &mut set_count,
            &mut list_empty,
            &mut item_check,
        );
        assert_eq!(owner_group, Some(100));
        // Parent had no group, so one was created for it and
        // no remove ran; the matching item lost its entry,
        // dropped to two, and stayed in the group.
        assert_eq!(
            *log.borrow(),
            vec![
                "create None",
                "add 200 100 10 0",
                "create Some(20)",
                "add 101 100 20 0",
                "fill 11 10 100",
                "removeentry 30 50",
                "setcount 30 2",
            ]
        );
        assert_eq!(counts.get(), 2);
    }

    #[test]
    fn actor_setup_runs_the_full_sequence() {
        let owner = SetupOwner { has_member: true, member_is_type: true, base_form_type: 0x2d };
        let actor = SetupActor { id: 7, extra: 3, base_value: 8 };
        let log = std::cell::RefCell::new(Vec::new());
        setup_actor_from_owner(
            &owner,
            Some(&actor),
            &mut || true,
            &mut |_| false,
            &mut |actor: u32, kind: u8| {
                log.borrow_mut().push(format!("fill {actor} {kind:x}"));
                42
            },
            // The world gate is open — the world object
            // absent or its readiness check failing — so
            // the virtual-call block runs.
            &mut || true,
            &mut |_| true,
            &mut |actor: u32| log.borrow_mut().push(format!("first {actor}")),
            &mut |actor: u32, a: u32, b: u32| {
                log.borrow_mut().push(format!("second {actor} {a} {b}"));
            },
            &mut || 9,
            &mut |group: u32| log.borrow_mut().push(format!("notify {group}")),
            &mut |_| 55,
            &mut |actor: u32| log.borrow_mut().push(format!("reset1 {actor}")),
            &mut |actor: u32| log.borrow_mut().push(format!("reset2 {actor}")),
            &mut |_| true,
            &mut |actor: u32| log.borrow_mut().push(format!("check2 {actor}")),
            &mut |base: u32, value: i32| {
                log.borrow_mut().push(format!("create {base} {value}"));
                77
            },
            &mut |actor: u32, base: u32, value: i32| {
                log.borrow_mut().push(format!("setvalue {actor} {base} {value}"));
            },
            &mut |actor: u32, object: u32| {
                log.borrow_mut().push(format!("setobject {actor} {object}"));
            },
            &mut |actor: u32| log.borrow_mut().push(format!("finish {actor}")),
            &mut |_| 88,
            &mut |process: u32, step: u8| {
                log.borrow_mut().push(format!("step {process} {step}"));
            },
            &mut |_| (0, 0),
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "fill 7 2d", "first 7", "second 7 0 1", "notify 55", "reset1 7",
                "reset2 7", "check2 7", "create 8 42", "setvalue 7 8 42",
                "setobject 7 77", "finish 7", "step 88 0", "step 88 1",
                "step 88 2", "reset1 7",
            ]
        );
        // A wrong form type ends the run before the fill.
        let owner = SetupOwner { base_form_type: 0x10, ..owner };
        log.borrow_mut().clear();
        setup_actor_from_owner(
            &owner,
            Some(&actor),
            &mut || true,
            &mut |_| false,
            &mut |_: u32, _: u8| 0,
            &mut || true,
            &mut |_| false,
            &mut |_| {},
            &mut |_: u32, _: u32, _: u32| {},
            &mut || 0,
            &mut |_| {},
            &mut |_| 0,
            &mut |_| {},
            &mut |_| {},
            &mut |_| false,
            &mut |_| {},
            &mut |_: u32, _: i32| 0,
            &mut |_: u32, _: u32, _: i32| {},
            &mut |_: u32, _: u32| {},
            &mut |_| {},
            &mut |_| 0,
            &mut |_: u32, _: u8| {},
            &mut |_| (1, 1),
        );
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn group_movement_scales_the_root_delta() {
        let table = vec![
            AnimGroupTableEntry { multiple: false, action: 2, name: 900 },
            AnimGroupTableEntry { multiple: false, action: 0, name: 901 },
            AnimGroupTableEntry { multiple: true, action: 0, name: 902 },
            AnimGroupTableEntry { multiple: false, action: 5, name: 903 },
        ];
        let log = std::cell::RefCell::new(Vec::new());
        apply_group_movement(
            10,
            &table,
            true,
            &mut |_| 3,
            &mut |_| 0,
            &mut |_| Some(20),
            &mut || Some(30),
            &mut || log.borrow_mut().push("missing".to_string()),
            &mut |_| Some(21),
            &mut |_| {
                vec![
                    SeqTarget { target: 40, interp: 50 },
                    SeqTarget { target: 41, interp: 51 },
                ]
            },
            &mut |_| 41,
            &mut |_| 1.0,
            &mut |_| 3.0,
            &mut |interp: u32, time: f32| {
                if time == 1.0 {
                    SampledPose { valid: true, translate: [1.0, 2.0, 3.0] }
                } else {
                    let _ = interp;
                    SampledPose { valid: true, translate: [4.0, 6.0, 3.5] }
                }
            },
            &mut |delta: &mut [f32; 3], scale: f32| {
                for part in delta.iter_mut() {
                    *part *= scale;
                }
                log.borrow_mut().push(format!("scale {scale}"));
            },
            &mut |group: u32, delta: &[f32; 3]| {
                log.borrow_mut().push(format!("apply {group} {delta:?}"));
            },
            &mut |_| 5,
            &mut |_| 0.0,
            &mut |_| 61,
            &mut |_| 62,
            &mut |a: u32, b: u32, name: u32| {
                log.borrow_mut().push(format!("report {a} {b} {name}"));
            },
        );
        assert_eq!(
            *log.borrow(),
            vec!["scale 2", "apply 10 [6.0, 8.0, 1.0]", "report 61 62 900"]
        );
    }

    #[test]
    fn animation_save_block_writes_and_backpatches() {
        let record = AnimSaveRecord { has_form: true, form_id: 0x1234, type_size: Some(10) };
        let log = std::cell::RefCell::new(Vec::new());
        let positions = std::cell::RefCell::new(vec![100u32, 104, 140, 150].into_iter());
        save_animation_block(
            Some(&record),
            9,
            2.5,
            true,
            &mut || positions.borrow_mut().next().unwrap(),
            &mut || true,
            &mut |bytes: &[u8]| log.borrow_mut().push(format!("write {bytes:?}")),
            &mut |id: u32| log.borrow_mut().push(format!("writeid {id:x}")),
            &mut |at: u32, value: u16| {
                log.borrow_mut().push(format!("patch {at} {value}"));
            },
            &mut |context: u32, time: f32| {
                log.borrow_mut().push(format!("save {context} {time}"));
            },
            &mut || Some((0x77, 3)),
            &mut |_| 55,
            &mut |len: u32, form: u32, name: u32, flags: u32| {
                log.borrow_mut().push(format!("report {len} {form:x} {name} {flags}"));
            },
            &mut || log.borrow_mut().push("oversize".to_string()),
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "write [75, 79, 76, 66]",
                "write [0, 0]",
                "writeid 1234",
                "write [24, 0]",
                "save 9 2.5",
                "report 40 77 55 3",
                "patch 104 46",
            ]
        );
    }

    #[test]
    fn animation_reload_scans_and_attaches() {
        let sequences = vec![
            Some(ReloadSequence { id: 1, priority: 3, name_word: 0x4141 }),
            None,
            Some(ReloadSequence { id: 2, priority: 7, name_word: 0x5f5f }),
        ];
        let slots: [Option<u32>; 8] = [Some(9), None, None, None, None, None, None, Some(10)];
        let log = std::cell::RefCell::new(Vec::new());
        let finds = std::cell::Cell::new(0);
        reload_animation(
            true,
            Some(20),
            100,
            200,
            &sequences,
            &slots,
            true,
            &mut |_| Some(21),
            &mut |def: u32| log.borrow_mut().push(format!("defreset {def}")),
            &mut |key: u32| {
                finds.set(finds.get() + 1);
                if key == 100 && finds.get() > 2 {
                    None
                } else if key == 100 {
                    Some(30)
                } else {
                    None
                }
            },
            &mut |controller: u32| {
                log.borrow_mut().push(format!("remove {controller}"));
            },
            &mut |time: f32| log.borrow_mut().push(format!("time {time}")),
            &mut |seq: u32, priority: u32| {
                log.borrow_mut().push(format!("attachp {seq} {priority}"));
            },
            &mut |seq: u32| log.borrow_mut().push(format!("attach {seq}")),
            &mut |seq: u32| log.borrow_mut().push(format!("detach {seq}")),
            &mut |slot: u32| log.borrow_mut().push(format!("slot {slot}")),
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "defreset 21", "remove 30", "time 0", "attachp 1 7", "attach 1",
                "attachp 2 7", "slot 9", "slot 10",
            ]
        );
    }

    #[test]
    fn slot_factor_uses_double_precision_byte_divide() {
        // Byte 0xff reads as -1 signed: factor = (-1/30) then /2.
        let mut animation = SlotAnimation {
            id: 3,
            position: [0.0; 3],
            blocked: false,
            sequences: vec![None, None, None, None, Some(SlotSequence {
                data_first: 0xff,
                data_second: 10,
                kind_token: 44,
            })],
        };
        let log = std::cell::RefCell::new(Vec::new());
        animation.apply_slot(
            0x15,
            false,
            [1.0, 2.0, 3.0],
            9.0,
            2.0,
            Some(8),
            99,
            false,
            &mut |_| true,
            &mut |_| 9,
            &mut |_| Some(12),
            &mut |_| 2,
            &mut |_| false,
            &mut |slot: i32, factor: f32| {
                log.borrow_mut().push(format!("play {slot} {factor}"));
            },
            &mut |_| 0,
            &mut |_| false,
            &mut |owner: u32, value: i32, anim: u32| {
                log.borrow_mut().push(format!("apply {owner} {value} {anim}"));
            },
        );
        let expected = ((-1.0f64 / 30.0) as f32) / 2.0;
        assert_eq!(
            *log.borrow(),
            vec![
                format!("play 5 {expected}"),
                format!("play 6 {expected}"),
                "apply 8 17 3".to_string(),
            ]
        );
        // Slot one copies the global position and plays the
        // original type with a zero factor (no sequence).
        let mut animation = SlotAnimation {
            id: 3,
            position: [0.0; 3],
            blocked: false,
            sequences: vec![None, None],
        };
        log.borrow_mut().clear();
        animation.apply_slot(
            0x14,
            false,
            [4.0, 5.0, 6.0],
            9.0,
            2.0,
            None,
            99,
            false,
            &mut |_| false,
            &mut |_| 0,
            &mut |_| None,
            &mut |_| 0,
            &mut |_| false,
            &mut |slot: i32, factor: f32| {
                log.borrow_mut().push(format!("play {slot} {factor}"));
            },
            &mut |_| 0,
            &mut |_| false,
            &mut |_: u32, _: i32, _: u32| {},
        );
        assert_eq!(animation.position, [4.0, 5.0, 6.0]);
        assert_eq!(*log.borrow(), vec!["play 20 0"]);
    }

    #[test]
    fn held_pair_teardown_releases_in_order() {
        let mut holder = PairHolder {
            id: 1,
            ptrs: [
                Some(HeldRef { id: 10, refcount: 1 }),
                Some(HeldRef { id: 11, refcount: 2 }),
            ],
            others: [20, 21],
            link: Some(30),
            group: Some(40),
            count: 0,
        };
        let log = std::cell::RefCell::new(Vec::new());
        release_held_pair(
            Some(&mut holder),
            &mut || true,
            &mut |id: u32, zero: u32| {
                log.borrow_mut().push(format!("rremove {id} {zero}"));
            },
            &mut |id: u32| log.borrow_mut().push(format!("lremove {id}")),
            &mut |_| PairNode { value: 77, sub: Some(50) },
            &mut |id: u32, value: u32| {
                log.borrow_mut().push(format!("applyvalue {id} {value}"));
            },
            &mut |sub: u32, id: u32| {
                log.borrow_mut().push(format!("notify {sub} {id}"));
            },
            &mut |id: u32| log.borrow_mut().push(format!("rdetach {id}")),
            &mut |id: u32| log.borrow_mut().push(format!("ldetach {id}")),
            &mut |other: u32| other as i32 + 100,
            &mut |value: i32, a: u32, b: u32| {
                log.borrow_mut().push(format!("mapply {value} {a} {b}"));
            },
            &mut |id: u32| log.borrow_mut().push(format!("delete {id}")),
            &mut |link: u32| log.borrow_mut().push(format!("link {link}")),
            &mut |id: u32| log.borrow_mut().push(format!("mremove {id}")),
            &mut || false,
            &mut |_| 0xd,
            &mut |_| Some(30),
            &mut |group: u32, a: i32, b: u32| {
                log.borrow_mut().push(format!("greset {group} {a} {b}"));
            },
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "rremove 10 0", "applyvalue 10 77", "notify 50 10", "rdetach 10",
                "mapply 120 1 1", "delete 10", "link 30", "rremove 11 0",
                "applyvalue 11 77", "notify 50 11", "rdetach 11", "mapply 121 1 1",
                "link 30", "mremove 1", "greset 40 -1 0",
            ]
        );
        assert_eq!(holder.ptrs, [None, None]);
        assert_eq!(holder.group, None);
    }

    #[test]
    fn owner_release_matches_entry_and_double_removes() {
        // Entry present and matching: sink runs, teardown
        // runs, and the key is removed twice (delete path
        // plus the no-reference tail), as in the original.
        let mut owner = ReleaseOwner { slots: vec![0, 0, 55], blocked: false, current: 55 };
        let mut object = Some(ReleasedObject {
            base: Some(9),
            held: 55,
            index: 2,
            pair: PairHolder::default(),
        });
        let log = std::cell::RefCell::new(Vec::new());
        owner.release_object(
            &mut object,
            &mut |_| 0x42,
            &mut |_| Some(ReleaseEntry { held_ref: 55 }),
            &mut |index: u32, value: f32| {
                log.borrow_mut().push(format!("slot {index} {value}"));
            },
            &mut |value: u32| log.borrow_mut().push(format!("sink {value}")),
            &mut |_| log.borrow_mut().push("teardown".to_string()),
            &mut |key: u32| log.borrow_mut().push(format!("remove {key:x}")),
            &mut |entry: ReleaseEntry| {
                log.borrow_mut().push(format!("deleteentry {}", entry.held_ref));
            },
        );
        assert!(object.is_none());
        assert_eq!(owner.current, 0);
        assert_eq!(
            *log.borrow(),
            vec!["slot 2 0", "sink 55", "teardown", "remove 42", "deleteentry 55", "remove 42"]
        );
        // No entry and no held reference: one remove at the
        // tail with the default key, no sink call.
        let mut owner = ReleaseOwner { slots: vec![0], blocked: false, current: 0 };
        let mut object = Some(ReleasedObject {
            base: None,
            held: 0,
            index: 0,
            pair: PairHolder::default(),
        });
        log.borrow_mut().clear();
        owner.release_object(
            &mut object,
            &mut |_| 0x42,
            &mut |_| None,
            &mut |_: u32, _: f32| {},
            &mut |value: u32| log.borrow_mut().push(format!("sink {value}")),
            &mut |_| log.borrow_mut().push("teardown".to_string()),
            &mut |key: u32| log.borrow_mut().push(format!("remove {key:x}")),
            &mut |_| {},
        );
        assert_eq!(*log.borrow(), vec!["teardown", "remove ff"]);
    }
}
