//! Second group of chunk loaders (canon f3blk_00540000).
//! The file tag getter is the same seam family as group A.

use crate::adep_chunk_loaders_a::{le_u32, ChunkFileA};

// ----------------------------------------------------------------
// 0x0054A620 — creature sound load
// ----------------------------------------------------------------

/// Creature info used only by the missing-sound log seam.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreatureInfo {
    pub name: String,
    pub form_id: u32,
}

/// Host operations of the creature sound loader.
pub trait SoundHost: ChunkFileA {
    /// Form load seam before the id lookup (canon 0x00454A40).
    fn load_form(&mut self, id: u32);
    /// Sound lookup by id with cast (canon 0x00455190 seam);
    /// None models a null / failed cast.
    fn lookup_sound(&mut self, id: u32) -> Option<u32>;
    /// Sound lookup by file name (canon 0x00541990 seam).
    fn sound_by_name(&mut self, name: &str) -> u32;
    /// Missing-sound log seam.
    fn log_missing(&mut self, id: u32, creature: &CreatureInfo);
    /// Add the finished entry (canon 0x0054A590 seam).
    fn add_entry(&mut self, asset: Option<u32>, sort_order: u8, kind: i32);
    /// Delete an unfinished entry (canon operator delete).
    fn delete_entry(&mut self, asset: Option<u32>);
}

/// Trace: with no file, false. The id tag branch reads an id,
/// loads and looks the sound up (logging when the lookup
/// fails); the file tag branch reads a 260-byte name. Canon
/// calls the tag getter again for the second branch and again
/// for the sort tag; the advance results in the first two
/// branches are ignored. The sort tag reads one byte, adds
/// the entry and yields true; otherwise the entry is deleted.
pub fn load_creature_sound<H: SoundHost>(
    file: Option<&mut H>,
    kind: i32,
    creature: &CreatureInfo,
) -> bool {
    let mut result = false;
    if let Some(file) = file {
        let mut entry: Option<Option<u32>> = None;
        if file.next_tag() == 0x4944_5343 {
            let id = file.read_id();
            let mut asset = None;
            if id != 0 {
                file.load_form(id);
                asset = file.lookup_sound(id);
                if asset.is_none() {
                    file.log_missing(id, creature);
                }
            }
            entry = Some(asset);
            let _ = file.advance();
        } else if file.next_tag() == 0x4644_5343 {
            let bytes = file.read_chunk(260);
            let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
            let name = String::from_utf8_lossy(&bytes[..end]).into_owned();
            let asset = file.sound_by_name(&name);
            entry = Some(Some(asset));
            let _ = file.advance();
        }
        if let Some(asset) = entry {
            if file.next_tag() == 0x4344_5343 {
                let data = file.read_chunk(1);
                let sort_order = data.first().copied().unwrap_or(0);
                file.add_entry(asset, sort_order, kind);
                result = true;
            } else {
                file.delete_entry(asset);
            }
        }
    }
    result
}

// ----------------------------------------------------------------
// 0x0055E470 — indexed-target reader
// ----------------------------------------------------------------

/// Owner bytes b0 (+0x00) and b1 (+0x01).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndxTarget {
    pub b0: u8,
    pub b1: u8,
}

/// Trace: only for a present reader whose tag is the index
/// tag. Chunk size 8 reads 8 bytes and stores byte 1 then
/// byte 0; any other size reads 2 bytes at the owner start
/// (byte 0 into b0, byte 1 into b1).
pub fn load_indx<F: ChunkFileA>(owner: &mut IndxTarget, reader: Option<&mut F>) {
    if let Some(reader) = reader {
        if reader.next_tag() == 0x5844_4E49 {
            if reader.chunk_size() == 8 {
                let data = reader.read_chunk(8);
                owner.b1 = data.get(1).copied().unwrap_or(0);
                owner.b0 = data.first().copied().unwrap_or(0);
            } else {
                let data = reader.read_chunk(2);
                owner.b0 = data.first().copied().unwrap_or(0);
                owner.b1 = data.get(1).copied().unwrap_or(0);
            }
        }
    }
}

// ----------------------------------------------------------------
// 0x0055EAD0 — script chunk load (single switch, not a loop)
// ----------------------------------------------------------------

/// Host operations of the script loader beyond the file.
pub trait ScriptHost: ChunkFileA {
    /// File word at +0x264.
    fn word_264(&self) -> u32;
    /// Add a reference entry; `field` is 8 or 0x0C.
    fn add_ref(&mut self, field: u32, id: u32);
    /// Set the script text (canon blob seam).
    fn set_text(&mut self, size: u32, buffer: &[u8]);
    /// Header read follow-up: byte-swap seam, run only when
    /// the file swapped flag is set.
    fn swap_header(&mut self);
    /// Read the owner prefix (canon self read, size arg 1).
    fn read_self(&mut self);
    /// Whether the current variable slot is occupied.
    fn has_current_var(&self) -> bool;
    /// Create + load a new variable (canon seams) and make it
    /// current, then add it to the variable list.
    fn create_var(&mut self);
    /// Set the current variable name (canon string seam).
    fn set_var_name(&mut self, buffer: &[u8]);
}

/// Owner words written by the script loader.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScriptOwner {
    pub word60: u32,
    pub word70: u32,
}

/// Trace per MAPPING.md: null file fails. One switch on the
/// first tag (reference / text / header / quest / variable
/// cases), then a failed advance fails the load; the name tag
/// then reads an id into word70 and needs one more successful
/// advance. Otherwise true.
pub fn load_script<H: ScriptHost>(owner: &mut ScriptOwner, file: Option<&mut H>) -> bool {
    let Some(file) = file else {
        return false;
    };
    match file.next_tag() {
        0x4F52_4353 => {
            let id = file.read_id();
            file.add_ref(8, id);
        }
        0x4144_4353 => {
            let size = file.chunk_size();
            let buffer = file.read_chunk(0);
            file.set_text(size, &buffer);
        }
        0x5248_4353 => {
            let _ = file.read_chunk(0);
            if file.big_endian() {
                file.swap_header();
            }
        }
        0x5652_4353 => {
            let id = file.read_id();
            file.add_ref(0x0C, id);
        }
        0x5444_5351 => {
            owner.word60 = file.word_264();
            file.read_self();
        }
        0x4453_4C53 | 0x5256_4353 => {
            if file.next_tag() == 0x4453_4C53 {
                file.create_var();
            } else if file.has_current_var() {
                let buffer = file.read_chunk(0x200);
                file.set_var_name(&buffer);
            }
        }
        _ => {}
    }
    if !file.advance() {
        return false;
    }
    if file.next_tag() == 0x304D_414E {
        let v = file.read_id();
        owner.word70 = v;
        if !file.advance() {
            return false;
        }
    }
    true
}

// ----------------------------------------------------------------
// 0x0055EFA0 — quest-stage reader
// ----------------------------------------------------------------

/// Owner state: value word (+0x0C) and flag byte (+0x00).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StageOwner {
    pub value: u32,
    pub flag: u8,
}

/// Trace: only for a present file whose tag matches. The
/// 8-byte record starts zeroed; its first word is byte-swapped
/// when the file flag is set; value and the byte at +0x04 are
/// stored in that order.
pub fn load_stage<F: ChunkFileA>(owner: &mut StageOwner, file: Option<&mut F>) {
    if let Some(file) = file {
        if file.next_tag() == 0x4154_5351 {
            let data = file.read_chunk(0);
            let mut number = le_u32(&data);
            if file.big_endian() {
                number = number.swap_bytes();
            }
            owner.value = number;
            owner.flag = data.get(4).copied().unwrap_or(0);
        }
    }
}
