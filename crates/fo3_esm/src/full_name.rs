//! The full-name form component: a form's display name, stored
//! as a length-prefixed string object, together with its save,
//! load, copy, compare and free operations.
//!
//! The string object is embedded in the component and holds its
//! character pointer, a length word and a capacity word. The
//! length is the stored word, except that the word 0xffff means
//! the length is taken from the characters themselves (the count
//! up to the terminating zero). A missing character pointer reads
//! as the empty string. The string set operation the copy and
//! load rows call is a collaborator outside this family; the port
//! carries its observable result here (the new characters and the
//! new length word), and the capacity word is only ever observed
//! by the free operation, which zeroes it.

use crate::form_core::RecordSaveBuffer;

/// A full-name component: the name string's characters and its
/// two stored words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FullName {
    /// The name's characters (without the terminating zero). An
    /// empty value stands for a missing character pointer, which
    /// the original reads as the empty string.
    pub characters: Vec<u8>,
    /// The stored length word; 0xffff means the length is
    /// computed from the characters.
    pub stored_length: u16,
    /// The stored capacity word.
    pub capacity: u16,
}

/// Compare two character strings the way the C string compare
/// does: byte by byte until a difference or the terminating zero
/// of either string. Returns true when the strings differ.
fn c_strings_differ(left: &[u8], right: &[u8]) -> bool {
    let mut index = 0;
    loop {
        let left_byte = left.get(index).copied().unwrap_or(0);
        let right_byte = right.get(index).copied().unwrap_or(0);
        if left_byte != right_byte {
            return true;
        }
        if left_byte == 0 {
            return false;
        }
        index += 1;
    }
}

impl FullName {
    /// The name's length: the stored length word, or, when that
    /// word is 0xffff, the count of characters up to the
    /// terminating zero.
    pub fn length(&self) -> usize {
        if self.stored_length == 0xffff {
            self.characters
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(self.characters.len())
        } else {
            self.stored_length as usize
        }
    }

    /// Set the name from a character string (the string set
    /// collaborator's observable result): the characters become
    /// the source's characters up to its terminating zero, the
    /// length word becomes their count, and the capacity word
    /// grows when the new content does not fit.
    pub fn set_from_characters(&mut self, source: &[u8]) {
        let end = source
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(source.len());
        self.characters = source[..end].to_vec();
        self.stored_length = end as u16;
        if self.capacity as usize <= end {
            self.capacity = (end + 1) as u16;
        }
    }

    /// Free the name string: the character pointer is released
    /// and set to nothing, the capacity word is zeroed, and the
    /// length word is zeroed, in that order.
    pub fn free_name(&mut self) {
        self.characters = Vec::new();
        self.capacity = 0;
        self.stored_length = 0;
    }

    /// Save the name: when its length is non-zero, the characters
    /// (the stored length's worth, followed by the terminating
    /// zero) are written as a 'FULL' chunk in the global record
    /// save buffer. The chunk writer the original calls for this
    /// is the record-save buffer's general chunk write itself.
    pub fn save_name(&self, buffer: &mut RecordSaveBuffer) {
        let length = self.length();
        if length != 0 {
            let mut payload = Vec::with_capacity(length + 1);
            for index in 0..length {
                payload.push(self.characters.get(index).copied().unwrap_or(0));
            }
            payload.push(0);
            buffer.write_chunk(0x4c4c_5546, &payload);
        }
    }

    /// Compare against another name component: a failed cast
    /// differs. When either name has a length, unequal lengths
    /// differ, and equal lengths are decided by the character
    /// compare. Two empty names are the same.
    pub fn differs_from_name_component(&self, other: Option<&FullName>) -> bool {
        let Some(other) = other else {
            return true;
        };
        if self.length() != 0 || other.length() != 0 {
            if self.length() != other.length() {
                return true;
            }
            if c_strings_differ(&self.characters, &other.characters) {
                return true;
            }
        }
        false
    }

    /// Copy the name from another name component: a failed cast
    /// changes nothing; on success this name is set from the
    /// other's characters (a missing character pointer reads as
    /// the empty string).
    pub fn copy_name_from_component(&mut self, source: Option<&FullName>) {
        if let Some(source) = source {
            let characters = source.characters.clone();
            self.set_from_characters(&characters);
        }
    }
}

/// A chunk reader as the full-name load sees it: the current
/// chunk's tag, the current chunk's length, and the chunk data
/// read entry point.
pub trait FullNameChunkReader {
    /// The reader's current chunk tag.
    fn current_chunk_tag(&mut self) -> u32;
    /// The reader's current chunk length.
    fn chunk_length(&self) -> u32;
    /// Read the current chunk's data into the given buffer (the
    /// original calls this entry point with the buffer and a zero
    /// size argument).
    fn read_chunk_data(&mut self, buffer: &mut [u8]);
}

/// Load a full name from a chunk reader into an output component:
/// nothing happens unless both the output and the reader are
/// present and the reader's current chunk tag is 'FULL'. When
/// the chunk length is non-zero, a buffer of that length is
/// filled through the reader's data entry point and the output's
/// name is set from it; when the length is zero, the output's
/// name string is freed instead.
pub fn load_full_name(output: Option<&mut FullName>, reader: Option<&mut dyn FullNameChunkReader>) {
    let (Some(output), Some(reader)) = (output, reader) else {
        return;
    };
    if reader.current_chunk_tag() != 0x4c4c_5546 {
        return;
    }
    let length = reader.chunk_length();
    if length != 0 {
        let mut buffer = vec![0u8; length as usize];
        reader.read_chunk_data(&mut buffer);
        output.set_from_characters(&buffer);
    } else {
        output.free_name();
    }
}
