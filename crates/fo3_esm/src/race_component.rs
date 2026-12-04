//! Produce and race component rows: the pair clear, the
//! produce save, the race component's construction, save, copy
//! and difference test, and the small stored-state
//! constructions.
//!
//! Casts appear as optional views, as in the other w01 modules:
//! each carries exactly the result the original branches on.

use crate::form_core::RecordSaveBuffer;

/// A state holding two dwords, at +0x04 and +0x08.
pub struct StoredPair {
    /// The dword at +0x04.
    pub first: u32,
    /// The dword at +0x08.
    pub second: u32,
}

impl StoredPair {
    /// Construct the pair with both dwords zero. (The original
    /// also installs its vtable pointer, which the port does
    /// not model.)
    pub fn new_zeroed() -> Self {
        StoredPair {
            first: 0,
            second: 0,
        }
    }

    /// Clear the pair: both dwords are zeroed.
    pub fn clear_pair(&mut self) {
        self.first = 0;
        self.second = 0;
    }
}

impl Default for StoredPair {
    fn default() -> Self {
        Self::new_zeroed()
    }
}

/// A produce form component: the held form and the value dword.
pub struct ProduceForm {
    /// The held form's ID (the form at +0x04, its ID read from
    /// it on save), when a form is held.
    pub form_id: Option<u32>,
    /// The value dword at +0x08.
    pub value: u32,
}

impl ProduceForm {
    /// Save the produce form: when a form is held, its ID is
    /// written through the chunk-value writer under the 'PGIF'
    /// tag; the value dword is then written through the chunk
    /// writer under the 'PFOC' tag with size 4.
    pub fn save_produce(&self, buffer: &mut RecordSaveBuffer) {
        if let Some(form_id) = self.form_id {
            buffer.write_chunk_value(0x4749_4650, form_id);
        }
        buffer.write_chunk(0x4350_4650, &self.value.to_le_bytes());
    }
}

/// A race viewed for the race component rows: its identity
/// token and its form ID.
pub struct RaceView {
    /// The race's identity token (the pointer value).
    pub token: usize,
    /// The race's form ID (at the race +0x0C).
    pub form_id: u32,
}

/// A race form component: the held race.
pub struct RaceForm {
    /// The held race (at +0x04), when one is held.
    pub race: Option<RaceView>,
}

impl RaceForm {
    /// Save the race: when a race is held, its form ID is
    /// written through the chunk-value writer under the 'RNAM'
    /// tag.
    pub fn save_race(&self, buffer: &mut RecordSaveBuffer) {
        if let Some(race) = &self.race {
            buffer.write_chunk_value(0x4d41_4e52, race.form_id);
        }
    }

    /// Copy the race from a source component: a failed cast
    /// does nothing; on success the race at +0x04 is copied.
    pub fn copy_race_from(&mut self, source: Option<&RaceForm>) {
        if let Some(source) = source {
            self.race = source.race.as_ref().map(|race| RaceView {
                token: race.token,
                form_id: race.form_id,
            });
        }
    }

    /// The race difference test: a failed cast differs;
    /// otherwise the two race tokens at +0x04 decide.
    pub fn differs_from_race(&self, other: Option<&RaceForm>) -> bool {
        let Some(other) = other else {
            return true;
        };
        self.race.as_ref().map(|race| race.token)
            != other.race.as_ref().map(|race| race.token)
    }
}

/// A state holding one dword, at +0x04.
pub struct StoredDword {
    /// The dword at +0x04.
    pub value: u32,
}

impl StoredDword {
    /// Construct the state with the dword zero. (The original
    /// also installs its vtable pointer, which the port does
    /// not model.)
    pub fn new_zeroed() -> Self {
        StoredDword { value: 0 }
    }
}

impl Default for StoredDword {
    fn default() -> Self {
        Self::new_zeroed()
    }
}

/// A state holding two dwords and a byte: the dwords at +0x04
/// and +0x08 and the byte at +0x0C.
pub struct StoredStateWithByte {
    /// The dword at +0x04.
    pub first: u32,
    /// The dword at +0x08.
    pub second: u32,
    /// The byte at +0x0C.
    pub byte_c: u8,
}

impl StoredStateWithByte {
    /// Construct the state: both dwords are zeroed and the byte
    /// at +0x0C is set to 8. (The original also installs its
    /// vtable pointer, which the port does not model.)
    pub fn new() -> Self {
        StoredStateWithByte {
            first: 0,
            second: 0,
            byte_c: 8,
        }
    }

    /// Set the byte at +0x0C to 8.
    pub fn set_byte_to_eight(&mut self) {
        self.byte_c = 8;
    }
}

impl Default for StoredStateWithByte {
    fn default() -> Self {
        Self::new()
    }
}
