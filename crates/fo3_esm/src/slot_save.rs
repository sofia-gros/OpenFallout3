//! Animation slot-state saving: the two writers of one slot
//! state — the block writer that frames its fields in a BLOK
//! block on the global save stream, and the bookmark writer
//! that writes the same state through a bookmark stream with
//! its reference list and the active package.
//!
//! The streams, the descriptor table, the per-object saves,
//! the sequence save, the actor chain, and the diagnostics
//! reports appear as supplied traits or closures, as in the
//! other w01 modules: each carries exactly the result the
//! original branches on, the call is declared and made, not
//! re-implemented.

/// The block save stream of the block writer: byte writes,
/// the position member, the block-mode test, the version
/// byte, the stream info, and the backpatch write into the
/// stream buffer.
pub trait BlockSaveStream {
    /// Write bytes at the current position.
    fn write(&mut self, bytes: &[u8]);
    /// The stream's position member.
    fn position(&self) -> u32;
    /// Whether the stream frames records in blocks.
    fn block_mode(&self) -> bool;
    /// The stream version byte.
    fn version(&self) -> u8;
    /// Write a word into the stream buffer at `position`
    /// (the header backpatch).
    fn write_word_at(&mut self, position: u32, value: u16);
    /// The stream info (form id and flags), when present.
    fn info(&self) -> Option<(u32, u32)>;
    /// The name of the form with the given id.
    fn form_name(&self, form_id: u32) -> String;
    /// Emit one diagnostics report built by the writer.
    fn report(&mut self, message: &str);
    /// Emit the save debug log entry.
    fn debug_log(&mut self, entry: &SaveDebugLog);
}

/// One save debug log entry: the byte count, the form id,
/// the form name, the flags dword, and the call-site line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveDebugLog {
    /// The bytes written for the block.
    pub size: u32,
    /// The form id from the stream info.
    pub form_id: u32,
    /// The looked-up form name.
    pub name: String,
    /// The flags dword from the stream info.
    pub flags: u32,
    /// The line number constant of the call site.
    pub line: u32,
}

/// The form argument of the block writer: its token, name,
/// id, the actor test, and the actor's optional float value
/// (the +0x84 sub-object's +0x10 field).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveFormInfo {
    /// The form token; the actor token when it is an actor.
    pub token: usize,
    /// The form name.
    pub name: String,
    /// The form id.
    pub form_id: u32,
    /// Whether the form passes its actor test.
    pub is_actor: bool,
    /// The actor float value, when its sub-object exists.
    pub actor_value: Option<f32>,
}

/// The collaborators of the block writer.
pub struct BlockSaveEnv<'a> {
    /// Whether the debug log output is enabled.
    pub debug_enabled: bool,
    /// The descriptor table: for a key and slot object, the
    /// descriptor's index of the object, when the table has
    /// the key.
    pub descriptor_index: &'a dyn Fn(u16, Option<usize>) -> Option<u8>,
    /// The per-object save (object token, scale).
    pub save_object: &'a mut dyn FnMut(usize, f32),
    /// The sequence save (actor token, record token, scale).
    pub save_sequence: &'a mut dyn FnMut(Option<usize>, usize, f32),
    /// The actor chain: the object found through the actor's
    /// process gate and model chain, when every gate passes.
    pub actor_chain_object: &'a dyn Fn(usize) -> Option<usize>,
}

/// A base or override record of the slot state: its token
/// and its +0x18 object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotRecord {
    /// The record token.
    pub token: usize,
    /// The record's object, by token.
    pub object: Option<usize>,
}

/// One reference-list item: its reference token and its
/// value dword.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReferenceItem {
    /// The reference token.
    pub reference: usize,
    /// The value dword.
    pub value: u32,
}

/// The animation slot state both writers save: the point at
/// +0x10, the value at +0x48, the eight keys at +0x4c with
/// their four value arrays, the descriptor table token at
/// +0xdc, the eight slot objects at +0xe0, the scale at
/// +0xd0, the flag bytes at +0xcc and +0x114, the base and
/// override records at +0x118/+0x11c, the saved values at
/// +0xd4/+0x116 and +0x10c/+0x110, and the reference list
/// at +0x128.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotSaveState {
    /// The point at +0x10 (12 bytes).
    pub point: [u8; 12],
    /// The value dword at +0x48.
    pub value_48: u32,
    /// The eight key words at +0x4c.
    pub keys: [u16; 8],
    /// The value array at +0x5c.
    pub values_5c: [u32; 8],
    /// The value array at +0x7c.
    pub values_7c: [u32; 8],
    /// The value array at +0x9c.
    pub values_9c: [u16; 8],
    /// The value array at +0xac.
    pub values_ac: [u32; 8],
    /// The scale at +0xd0.
    pub scale: f32,
    /// The eight slot objects at +0xe0, by token.
    pub objects: [Option<usize>; 8],
    /// The flag byte at +0xcc.
    pub flag_cc: u8,
    /// The value dword at +0xd4.
    pub value_d4: u32,
    /// The saved dword at +0x10c.
    pub value_10c: u32,
    /// The saved dword at +0x110.
    pub value_110: u32,
    /// The flag byte at +0x114.
    pub flag_114: u8,
    /// The saved word at +0x116.
    pub value_116: u16,
    /// The base record at +0x118.
    pub base_record: Option<SlotRecord>,
    /// The override record at +0x11c.
    pub override_record: Option<SlotRecord>,
    /// The reference list at +0x128: each node's item, in
    /// list order.
    pub references: Vec<Option<ReferenceItem>>,
}

impl SlotSaveState {
    fn key_active(&self, index: usize) -> bool {
        self.keys[index] != 0xff && self.keys[index] != 0xffff
    }

    /// Save the state as a block on the global save stream.
    /// In block mode a BLOK tag and a zero header word open
    /// the block and the header position is remembered. The
    /// fixed fields follow, then the slot mask byte (one bit
    /// per slot whose key is neither sentinel), then each
    /// active slot's key and values, its descriptor index
    /// (0xff when the table has no key, 0xfe — with a report —
    /// when the slot has no object), and the object's own
    /// save. The sequence save runs with the override record
    /// when present, else the base record; the actor is the
    /// form when it passes its actor test. The flag byte
    /// follows, then the actor chain: when it finds an
    /// object, the found byte is written in version 0x40 and
    /// later streams, the object saves, and the actor float
    /// value (zero without its sub-object) is written; a
    /// version 0x40 stream without a found object writes the
    /// zero found byte after the chain. With the debug log
    /// enabled and stream info present, the debug entry is
    /// logged. In block mode an over-long block is reported
    /// and the header word is backpatched with the block
    /// length.
    pub fn save_block<S: BlockSaveStream>(
        &self,
        stream: &mut S,
        form: &SaveFormInfo,
        env: &mut BlockSaveEnv<'_>,
    ) {
        let header_count: u16 = 0;
        let mut header_position: u32 = 0;
        let start = stream.position();
        let start = if env.debug_enabled {
            stream.position()
        } else {
            start
        };
        if stream.block_mode() {
            let tag: u32 = 0x424c_4f4b;
            stream.write(&tag.to_le_bytes());
            header_position = stream.position();
            stream.write(&header_count.to_le_bytes());
        }
        stream.write(&self.value_10c.to_le_bytes());
        stream.write(&self.value_110.to_le_bytes());
        stream.write(&self.point);
        stream.write(&self.value_48.to_le_bytes());
        stream.write(&[self.flag_cc]);
        let mut mask: u8 = 0;
        for index in 0..8 {
            if self.key_active(index) {
                mask |= 1 << index;
            }
        }
        stream.write(&[mask]);
        for index in 0..8 {
            if self.key_active(index) {
                stream.write(&self.keys[index].to_le_bytes());
                stream.write(&self.values_5c[index].to_le_bytes());
                stream.write(&self.values_7c[index].to_le_bytes());
                stream.write(&self.values_9c[index].to_le_bytes());
                stream.write(&self.values_ac[index].to_le_bytes());
                let mut descriptor_index: u8 = 0xff;
                if let Some(found) =
                    (env.descriptor_index)(self.keys[index], self.objects[index])
                {
                    descriptor_index = found;
                }
                if self.objects[index].is_none() {
                    stream.report(&format!(
                        "SAVELOAD: {} {:08X} has a sequence in slot {} with group {} and action {}, but the sequence is NULL.",
                        form.name, form.form_id, index, self.keys[index], self.values_5c[index]
                    ));
                    descriptor_index = 0xfe;
                }
                stream.write(&[descriptor_index]);
                if let Some(object) = self.objects[index] {
                    (env.save_object)(object, self.scale);
                }
            }
        }
        let actor = if form.is_actor {
            Some(form.token)
        } else {
            None
        };
        let record = self
            .override_record
            .or(self.base_record)
            .unwrap_or_default();
        (env.save_sequence)(actor, record.token, self.scale);
        stream.write(&[self.flag_114]);
        let mut found: u8 = 0;
        let actor_token = actor.expect("save actor");
        if let Some(object) = (env.actor_chain_object)(actor_token) {
            found = 1;
            if stream.version() >= 0x40 {
                stream.write(&[found]);
            }
            (env.save_object)(object, self.scale);
            let value = form.actor_value.unwrap_or(0.0);
            stream.write(&value.to_le_bytes());
        }
        if stream.version() >= 0x40 && found == 0 {
            stream.write(&[found]);
        }
        if env.debug_enabled {
            if let Some((form_id, flags)) = stream.info() {
                let end = stream.position();
                let name = stream.form_name(form_id);
                stream.debug_log(&SaveDebugLog {
                    size: end.wrapping_sub(start),
                    form_id,
                    name,
                    flags,
                    line: 0x15cf,
                });
            }
        }
        if stream.block_mode() {
            let end = stream.position();
            if end > header_position.wrapping_add(0xffff) {
                stream.report(
                    "SAVELOAD: Save Game Block in file c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout Shared\\Animation.cpp on line 5599 is greater than maximum short size",
                );
            }
            stream.write_word_at(
                header_position,
                end.wrapping_sub(header_position) as u16,
            );
        }
    }

    /// Save the state through a bookmark stream. The fixed
    /// fields come first (including the +0xd4 dword and the
    /// +0x116 word the block writer omits), then the
    /// reference list under a count bookmark, then the active
    /// package's reference and — when the package and its
    /// form are present — its three values under a size
    /// bookmark. The slot mask excludes the base record's
    /// object when both records are present. Each active,
    /// non-excluded slot writes its key and values (the
    /// +0x9c word before the +0x7c dword, unlike the block
    /// writer), its descriptor index (0xfe without a report
    /// when the slot has no object), and the object's own
    /// save; slots holding the current object or the package
    /// object record their indices. The flag byte, the
    /// current key, and the two indices close the state.
    pub fn save_bookmark<S: BookmarkSaveStream>(
        &self,
        stream: &mut S,
        env: &mut BookmarkSaveEnv<'_, S>,
    ) {
        let _owner = stream.owner();
        stream.write(&self.value_10c.to_le_bytes());
        stream.write(&self.value_110.to_le_bytes());
        stream.write(&self.point);
        stream.write(&self.value_48.to_le_bytes());
        stream.write(&[self.flag_cc]);
        stream.write(&self.value_d4.to_le_bytes());
        stream.write(&self.value_116.to_le_bytes());
        let mut count: u32 = 0;
        let list_bookmark = stream.bookmark();
        for node in &self.references {
            if let Some(item) = node {
                stream.write_reference(item.reference);
                stream.write(&item.value.to_le_bytes());
                count += 1;
            }
        }
        stream.backpatch(count, list_bookmark);
        let package = (env.active_package)();
        stream.write_reference(package.map(|p| p.form_reference).unwrap_or(0));
        if let Some(package) = package {
            if package.form_reference != 0 {
                let package_bookmark = stream.bookmark();
                let start = stream.position();
                stream.write(&package.value_08.to_le_bytes());
                stream.write(&package.value_0c.to_le_bytes());
                stream.write(&package.value_14.to_le_bytes());
                stream.backpatch(
                    stream.position().wrapping_sub(start),
                    package_bookmark,
                );
            }
        }
        let excluded = match (self.override_record, self.base_record) {
            (Some(_), Some(base)) => base.object,
            _ => None,
        };
        let mut mask: u8 = 0;
        for index in 0..8 {
            if (excluded.is_none() || self.objects[index] != excluded)
                && self.key_active(index)
            {
                mask |= 1 << index;
            }
        }
        stream.write(&[mask]);
        let mut current_index: u8 = 0xff;
        let current_key = stream.current_key();
        let current_object = stream.current_object();
        let mut package_index: u8 = 0xff;
        let package_object = package.and_then(|p| p.object);
        for index in 0..8 {
            if (excluded.is_none() || self.objects[index] != excluded)
                && self.key_active(index)
            {
                stream.write(&self.keys[index].to_le_bytes());
                stream.write(&self.values_5c[index].to_le_bytes());
                stream.write(&self.values_9c[index].to_le_bytes());
                stream.write(&self.values_7c[index].to_le_bytes());
                stream.write(&self.values_ac[index].to_le_bytes());
                let mut descriptor_index: u8 = 0xff;
                if let Some(found) =
                    (env.descriptor_index)(self.keys[index], self.objects[index])
                {
                    descriptor_index = found;
                }
                if self.objects[index].is_none() {
                    descriptor_index = 0xfe;
                }
                stream.write(&[descriptor_index]);
                if let Some(object) = self.objects[index] {
                    (env.save_object)(object, stream, self.scale);
                }
                if self.objects[index] == current_object {
                    current_index = index as u8;
                }
                if self.objects[index] == package_object {
                    package_index = index as u8;
                }
            }
        }
        stream.write(&[self.flag_114]);
        stream.write(&current_key.to_le_bytes());
        stream.write(&[current_index]);
        stream.write(&[package_index]);
    }
}

/// The bookmark save stream: byte writes, reference writes,
/// bookmarks with their count/size backpatches, the
/// position member, and the owner state reads.
pub trait BookmarkSaveStream {
    /// Write bytes.
    fn write(&mut self, bytes: &[u8]);
    /// Write one reference.
    fn write_reference(&mut self, reference: usize);
    /// Take a bookmark at the current position.
    fn bookmark(&mut self) -> u32;
    /// Backpatch a bookmark with a count or size value.
    fn backpatch(&mut self, value: u32, bookmark: u32);
    /// The stream's position member.
    fn position(&self) -> u32;
    /// The stream's owner token.
    fn owner(&self) -> usize;
    /// The owner state's current key.
    fn current_key(&self) -> u16;
    /// The owner state's current object, by token.
    fn current_object(&self) -> Option<usize>;
}

/// The active package: its form reference, its three saved
/// values, and its +0x18 object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActivePackage {
    /// The package's form reference token.
    pub form_reference: usize,
    /// The value at +0x08.
    pub value_08: u32,
    /// The value at +0x0c.
    pub value_0c: u32,
    /// The value at +0x14.
    pub value_14: u32,
    /// The package's object, by token.
    pub object: Option<usize>,
}

/// The collaborators of the bookmark writer.
pub struct BookmarkSaveEnv<'a, S> {
    /// The active package lookup.
    pub active_package: &'a dyn Fn() -> Option<ActivePackage>,
    /// The descriptor table, as in the block writer.
    pub descriptor_index: &'a dyn Fn(u16, Option<usize>) -> Option<u8>,
    /// The per-object save (object token, stream, scale).
    pub save_object: &'a mut dyn FnMut(usize, &mut S, f32),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct MockBlock {
        bytes: Vec<u8>,
        block: bool,
        version: u8,
        info: Option<(u32, u32)>,
        reports: Vec<String>,
        logs: Vec<SaveDebugLog>,
        patches: Vec<(u32, u16)>,
    }
    impl BlockSaveStream for MockBlock {
        fn write(&mut self, bytes: &[u8]) {
            self.bytes.extend_from_slice(bytes);
        }
        fn position(&self) -> u32 {
            self.bytes.len() as u32
        }
        fn block_mode(&self) -> bool {
            self.block
        }
        fn version(&self) -> u8 {
            self.version
        }
        fn write_word_at(&mut self, position: u32, value: u16) {
            self.patches.push((position, value));
        }
        fn info(&self) -> Option<(u32, u32)> {
            self.info
        }
        fn form_name(&self, form_id: u32) -> String {
            format!("form{form_id}")
        }
        fn report(&mut self, message: &str) {
            self.reports.push(message.to_string());
        }
        fn debug_log(&mut self, entry: &SaveDebugLog) {
            self.logs.push(entry.clone());
        }
    }

    fn base_state() -> SlotSaveState {
        let mut state = SlotSaveState::default();
        state.value_10c = 1;
        state.value_110 = 2;
        state.value_48 = 3;
        state.flag_cc = 4;
        state.keys = [0xffff; 8];
        state
    }

    #[test]
    fn block_writer_layout_and_block_frame() {
        let mut state = base_state();
        state.keys[0] = 7;
        state.values_5c[0] = 10;
        state.values_7c[0] = 11;
        state.values_9c[0] = 12;
        state.values_ac[0] = 13;
        state.objects[0] = Some(55);
        let mut stream = MockBlock {
            block: true,
            version: 0x40,
            ..Default::default()
        };
        let saved = RefCell::new(Vec::new());
        let form = SaveFormInfo {
            token: 9,
            name: "actor".to_string(),
            form_id: 0x1234,
            is_actor: true,
            actor_value: Some(2.5),
        };
        let mut env = BlockSaveEnv {
            debug_enabled: false,
            descriptor_index: &|key, _| if key == 7 { Some(3) } else { None },
            save_object: &mut |token, _scale| saved.borrow_mut().push(token),
            save_sequence: &mut |_, _, _| {},
            actor_chain_object: &|_| Some(88),
        };
        state.save_block(&mut stream, &form, &mut env);
        // BLOK tag + header word placeholder.
        assert_eq!(&stream.bytes[0..4], &[0x4b, 0x4f, 0x4c, 0x42]);
        // After the frame: value_10c, value_110, point(12), value_48, flag_cc.
        assert_eq!(&stream.bytes[6..10], &1u32.to_le_bytes());
        assert_eq!(&stream.bytes[10..14], &2u32.to_le_bytes());
        assert_eq!(&stream.bytes[26..30], &3u32.to_le_bytes());
        assert_eq!(stream.bytes[30], 4);
        // Mask: only slot 0.
        assert_eq!(stream.bytes[31], 1);
        // Descriptor index from the table.
        let slot_bytes = &stream.bytes[32..32 + 17];
        assert_eq!(&slot_bytes[0..2], &7u16.to_le_bytes());
        assert_eq!(slot_bytes[16], 3);
        // found byte then actor value.
        let tail = &stream.bytes[32 + 17 + 1..];
        assert_eq!(tail[0], 1);
        assert_eq!(&tail[1..5], &2.5f32.to_le_bytes());
        assert_eq!(*saved.borrow(), vec![55, 88]);
        // Backpatch: total length minus header position (4).
        assert_eq!(stream.patches.len(), 1);
        assert_eq!(stream.patches[0].0, 4);
        assert_eq!(stream.patches[0].1 as u32, stream.bytes.len() as u32 - 4);
    }

    #[test]
    fn block_writer_null_object_reports_and_marks_fe() {
        let mut state = base_state();
        state.keys[2] = 9;
        let mut stream = MockBlock {
            version: 0,
            ..Default::default()
        };
        let form = SaveFormInfo {
            token: 9,
            name: "actor".to_string(),
            form_id: 0xabcd,
            is_actor: true,
            actor_value: None,
        };
        let mut env = BlockSaveEnv {
            debug_enabled: false,
            descriptor_index: &|_, _| None,
            save_object: &mut |_, _| {},
            save_sequence: &mut |_, _, _| {},
            actor_chain_object: &|_| None,
        };
        state.save_block(&mut stream, &form, &mut env);
        assert_eq!(stream.reports.len(), 1);
        assert!(stream.reports[0].contains("slot 2"));
        // No version-0x40 found byte is written: fixed
        // fields (25) + mask (1) + slot (17) + flag (1).
        assert_eq!(stream.bytes.len(), 25 + 1 + 17 + 1);
        assert_eq!(stream.bytes[25 + 1 + 16], 0xfe);
    }

    #[derive(Default)]
    struct MockBookmark {
        bytes: Vec<u8>,
        refs: Vec<usize>,
        patches: Vec<(u32, u32)>,
        bookmarks: u32,
    }
    impl BookmarkSaveStream for MockBookmark {
        fn write(&mut self, bytes: &[u8]) {
            self.bytes.extend_from_slice(bytes);
        }
        fn write_reference(&mut self, reference: usize) {
            self.refs.push(reference);
        }
        fn bookmark(&mut self) -> u32 {
            self.bookmarks += 1;
            100 + self.bookmarks
        }
        fn backpatch(&mut self, value: u32, bookmark: u32) {
            self.patches.push((value, bookmark));
        }
        fn position(&self) -> u32 {
            self.bytes.len() as u32
        }
        fn owner(&self) -> usize {
            1
        }
        fn current_key(&self) -> u16 {
            0x2222
        }
        fn current_object(&self) -> Option<usize> {
            Some(55)
        }
    }

    #[test]
    fn bookmark_writer_order_and_indices() {
        let mut state = base_state();
        state.value_d4 = 0xdd;
        state.value_116 = 0x116;
        state.references = vec![
            Some(ReferenceItem {
                reference: 500,
                value: 6,
            }),
            None,
            Some(ReferenceItem {
                reference: 501,
                value: 7,
            }),
        ];
        state.keys[1] = 8;
        state.objects[1] = Some(55);
        state.values_9c[1] = 0x9c;
        state.values_7c[1] = 0x7c;
        let mut stream = MockBookmark::default();
        let mut env = BookmarkSaveEnv {
            active_package: &|| {
                Some(ActivePackage {
                    form_reference: 700,
                    value_08: 1,
                    value_0c: 2,
                    value_14: 3,
                    object: Some(55),
                })
            },
            descriptor_index: &|_, _| Some(4),
            save_object: &mut |_, _, _| {},
        };
        state.save_bookmark(&mut stream, &mut env);
        // Fixed fields: 4+4+12+4+1+4+2 = 31 bytes before the list.
        assert_eq!(&stream.bytes[0..4], &1u32.to_le_bytes());
        assert_eq!(&stream.bytes[25..29], &0xddu32.to_le_bytes());
        assert_eq!(&stream.bytes[29..31], &0x116u16.to_le_bytes());
        // Reference writes: two list items, then the package reference.
        assert_eq!(stream.refs, vec![500, 501, 700]);
        // Backpatches: list count 2, then package size 12.
        assert_eq!(stream.patches, vec![(2, 101), (12, 102)]);
        // Mask byte sits after the package values (31 + 8 list + 12 pkg).
        let mask_at = 31 + 8 + 12;
        assert_eq!(stream.bytes[mask_at], 0b10);
        // Slot field order: key, 5c, 9c, 7c, ac, index.
        let slot = &stream.bytes[mask_at + 1..mask_at + 1 + 17];
        assert_eq!(&slot[0..2], &8u16.to_le_bytes());
        assert_eq!(&slot[6..8], &0x9cu16.to_le_bytes());
        assert_eq!(&slot[8..12], &0x7cu32.to_le_bytes());
        assert_eq!(slot[16], 4);
        // Tail: flag, current key, current index 1, package index 1.
        let tail = &stream.bytes[stream.bytes.len() - 5..];
        assert_eq!(tail[0], 0);
        assert_eq!(&tail[1..3], &0x2222u16.to_le_bytes());
        assert_eq!(tail[3], 1);
        assert_eq!(tail[4], 1);
    }
}
