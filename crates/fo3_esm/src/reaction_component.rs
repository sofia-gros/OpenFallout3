//! Reaction component rows: the 'MANX' save of the reaction
//! entries, the two keyed lookups over the same list shape, and
//! the reaction list save through a save buffer.
//!
//! The intrusive list is carried as its nodes in order; each
//! node holds an entry or nothing, which is exactly the state
//! the original's walks branch on.

use crate::form_core::RecordSaveBuffer;

/// A form as the reaction rows see it: its form ID (at the form
/// +0x0C) and its flag dword (at the form +0x08).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReactionFormView {
    /// The form's identity token (the pointer value), passed to
    /// the save buffer's form write.
    pub token: usize,
    /// The form ID (at the form +0x0C).
    pub form_id: u32,
    /// The flag dword (at the form +0x08).
    pub flags: u32,
}

/// One reaction entry: the form at +0x00 and the dwords at
/// +0x04 and +0x08.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReactionEntry {
    /// The held form.
    pub form: ReactionFormView,
    /// The dword at +0x04.
    pub first: u32,
    /// The dword at +0x08.
    pub second: u32,
}

/// The reaction list: its nodes in order, the head node first
/// (the list head is at the owner +0x04).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReactionList {
    /// The list nodes; a node holds an entry or nothing.
    pub nodes: Vec<Option<ReactionEntry>>,
}

impl ReactionList {
    /// Save the reaction entries under the 'MANX' tag: the walk
    /// breaks on a node holding nothing; an entry whose form's
    /// flag dword, shifted right by 5, has bit 0 set is skipped.
    /// Each remaining entry is written as the 12-byte record of
    /// the form ID, the entry's first dword and the entry's
    /// second dword, with all three dwords byte-swapped first
    /// when the save buffer's swap mode is on. (The record is a
    /// local; the original swaps it back after the write, which
    /// has no observable effect.)
    pub fn save_reactions(&self, buffer: &mut RecordSaveBuffer) {
        for node in &self.nodes {
            let Some(entry) = node else {
                break;
            };
            if (entry.form.flags >> 5) & 1 != 0 {
                continue;
            }
            let mut record = [entry.form.form_id, entry.first, entry.second];
            if buffer.swap_bytes {
                for value in record.iter_mut() {
                    *value = value.swap_bytes();
                }
            }
            let mut payload = [0u8; 12];
            for (index, value) in record.iter().enumerate() {
                payload[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
            }
            buffer.write_chunk(0x4d41_4e58, &payload);
        }
    }

    /// Save the reaction list through a save buffer: when the
    /// buffer is not saving, nothing happens. Otherwise the
    /// header is opened, each present entry writes its form and
    /// then its two dwords (a node holding nothing is passed
    /// over without breaking the walk), and the buffer is
    /// closed with the count of written entries and the header.
    pub fn save_reactions_to_buffer(&self, buffer: &mut dyn ReactionSaveBuffer) {
        if !buffer.is_saving() {
            return;
        }
        let mut count: i32 = 0;
        let header = buffer.open_header();
        for node in &self.nodes {
            if let Some(entry) = node {
                buffer.write_form(entry.form.token, 0);
                buffer.write_dword(entry.first, 0);
                buffer.write_dword(entry.second, 0);
                count += 1;
            }
        }
        buffer.close_header(count, header);
    }
}

/// A save buffer as the reaction list save sees it.
pub trait ReactionSaveBuffer {
    /// Whether the buffer is saving (the buffer's flag dword,
    /// shifted right by 2, bit 0).
    fn is_saving(&self) -> bool;
    /// Open the list header; the returned token is handed back
    /// to the close call.
    fn open_header(&mut self) -> usize;
    /// Write a form reference (the original passes the form and
    /// a zero argument).
    fn write_form(&mut self, form_token: usize, argument: u32);
    /// Write one dword (the original passes the dword's bytes,
    /// a size of 4 and a zero argument).
    fn write_dword(&mut self, value: u32, argument: u32);
    /// Close the list with the written count and the header
    /// token from the open call.
    fn close_header(&mut self, count: i32, header: usize);
}

/// One keyed entry: the key at +0x00 and the dwords at +0x04
/// and +0x08.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyedEntry {
    /// The key (at +0x00).
    pub key: u32,
    /// The dword at +0x04.
    pub first: u32,
    /// The dword at +0x08.
    pub second: u32,
}

/// A keyed list: its nodes in order, the head node first (the
/// list head is at the owner +0x04).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyedList {
    /// The list nodes; a node holds an entry or nothing.
    pub nodes: Vec<Option<KeyedEntry>>,
}

impl KeyedList {
    /// Look a key up, returning the entry's first dword: a zero
    /// key returns zero at once; the walk returns zero on a
    /// node holding nothing, and the first dword of the first
    /// entry whose key matches.
    pub fn lookup_first(&self, key: u32) -> u32 {
        if key == 0 {
            return 0;
        }
        for node in &self.nodes {
            let Some(entry) = node else {
                return 0;
            };
            if entry.key == key {
                return entry.first;
            }
        }
        0
    }

    /// Look a key up, returning the entry's second dword: the
    /// same walk and gates as the first-dword lookup.
    pub fn lookup_second(&self, key: u32) -> u32 {
        if key == 0 {
            return 0;
        }
        for node in &self.nodes {
            let Some(entry) = node else {
                return 0;
            };
            if entry.key == key {
                return entry.second;
            }
        }
        0
    }
}
