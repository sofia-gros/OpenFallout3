//! Chunk loaders whose file tag getter is the lazy cached
//! getter family (blocker at 0x004487d0, already landed by the
//! A2 lane as a seam). Canon: f3blk_00540000 unit, community
//! match verified. All tag constants are the multichar literals
//! exactly as written in canon.

/// File host for the loaders in this module. `read_chunk`
/// returns the bytes the canon read call filled; the size
/// argument is passed through exactly as canon passes it.
pub trait ChunkFileA {
    /// Next chunk tag (canon tag getter call).
    fn next_tag(&mut self) -> u32;
    /// Current chunk size word (canon offset +0x25C).
    fn chunk_size(&self) -> u32;
    /// Big-endian / swapped flag (canon byte at +0x299).
    fn big_endian(&self) -> bool;
    /// Canon data read: fills and returns the chunk bytes.
    fn read_chunk(&mut self, size_arg: u32) -> Vec<u8>;
    /// Canon advance call; false stops the loop.
    fn advance(&mut self) -> bool;
    /// Canon id read (the 0x00448800 seam) into a word.
    fn read_id(&mut self) -> u32;
}

/// Assemble a little-endian u32 from the first 4 bytes
/// (missing bytes read as zero, matching zero-initialised
/// canon targets).
pub fn le_u32(bytes: &[u8]) -> u32 {
    let mut v = 0u32;
    for (i, b) in bytes.iter().take(4).enumerate() {
        v |= (*b as u32) << (8 * i);
    }
    v
}

// ----------------------------------------------------------------
// 0x00546190 — perk form chunk loop
// ----------------------------------------------------------------

/// Owner state: the 8-byte record at +0x08 (two words).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PerkForm {
    pub value: u32,
    pub extra: u32,
}

/// Trace: loop over tags; DATA tag requires chunk size 8 and
/// reads 8 bytes, byte-swapping only `value` when the file is
/// big-endian; PERK-end tag returns true at once; a failed
/// advance returns true; tag 0 ends with true.
pub fn load_perk_form<F: ChunkFileA>(owner: &mut PerkForm, file: &mut F) -> bool {
    let mut tag = file.next_tag();
    while tag != 0 {
        match tag {
            0x4154_4144 => {
                if file.chunk_size() != 8 {
                    return false;
                }
                let data = file.read_chunk(8);
                owner.value = le_u32(&data);
                owner.extra = le_u32(data.get(4..).unwrap_or(&[]));
                if file.big_endian() {
                    owner.value = owner.value.swap_bytes();
                }
            }
            0x464B_5250 => return true,
            _ => {}
        }
        if !file.advance() {
            return true;
        }
        tag = file.next_tag();
    }
    true
}

// ----------------------------------------------------------------
// 0x005463d0 — single-value chunk loop
// ----------------------------------------------------------------

/// Owner state: one word at +0x08.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SingleValueForm {
    pub value: u32,
}

/// Trace: DATA tag requires chunk size 4; the data word starts
/// zeroed, is read with size argument 0, and is byte-swapped
/// when the file flag is set; PERK-end returns true; a failed
/// advance breaks to the final true.
pub fn load_single_value<F: ChunkFileA>(owner: &mut SingleValueForm, file: &mut F) -> bool {
    let mut tag = file.next_tag();
    while tag != 0 {
        match tag {
            0x4154_4144 => {
                if file.chunk_size() != 4 {
                    return false;
                }
                let bytes = file.read_chunk(0);
                let mut data = le_u32(&bytes);
                if file.big_endian() {
                    data = data.swap_bytes();
                }
                owner.value = data;
            }
            0x464B_5250 => return true,
            _ => {}
        }
        if !file.advance() {
            break;
        }
        tag = file.next_tag();
    }
    true
}

// ----------------------------------------------------------------
// 0x00546920 — perk entry chunk loop
// ----------------------------------------------------------------

/// Extra host operations of the perk entry loader.
pub trait PerkEntryHost: ChunkFileA {
    /// Allocate the condition set (canon array new seam).
    fn alloc_conditions(&mut self, count: u8);
    /// Load one condition entry (canon 0x005AE230 seam).
    fn load_condition(&mut self, index: u8);
    /// Create function data from a type byte (canon
    /// 0x005441B0 seam); false means the result was null.
    fn create_function(&mut self, type_byte: u8) -> bool;
    /// Load through the function data (virtual load seam).
    fn load_function(&mut self);
    /// Error log seam (canon variadic log call).
    fn log_error(&mut self);
}

/// Owner state of the perk entry loader.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PerkEntry {
    pub data0: u8,
    pub data1: u8,
    pub condition_count: u8,
    pub condition_index: u8,
    pub has_conditions: bool,
    pub has_function: bool,
}

/// Trace per MAPPING.md: DATA (size must be 3) reads the
/// 3-byte header and allocates the condition set; the count
/// tag reads the current condition index; the condition-data
/// tag requires the set; the function-type tag (size must be
/// 1) creates function data; the seven function-data tags
/// require it and log + fail when it is missing; PERK-end
/// returns true; a failed advance breaks to true.
pub fn load_perk_entry<H: PerkEntryHost>(owner: &mut PerkEntry, file: &mut H) -> bool {
    loop {
        let chunk = file.next_tag();
        if chunk == 0 {
            break;
        }
        match chunk {
            0x4154_4144 => {
                let size = file.chunk_size();
                if size != 3 {
                    return false;
                }
                let data = file.read_chunk(size);
                owner.data0 = data.first().copied().unwrap_or(0);
                owner.data1 = data.get(1).copied().unwrap_or(0);
                owner.condition_count = data.get(2).copied().unwrap_or(0);
                file.alloc_conditions(owner.condition_count);
                owner.has_conditions = true;
            }
            0x434B_5250 => {
                let data = file.read_chunk(1);
                owner.condition_index = data.first().copied().unwrap_or(0);
            }
            0x4144_5443 => {
                if !owner.has_conditions {
                    return false;
                }
                file.load_condition(owner.condition_index);
            }
            0x5446_5045 => {
                let size = file.chunk_size();
                if size != 1 {
                    return false;
                }
                let data = file.read_chunk(0);
                let type_byte = data.first().copied().unwrap_or(0);
                if !file.create_function(type_byte) {
                    return false;
                }
                owner.has_function = true;
            }
            0x4446_5045 | 0x3246_5045 | 0x5248_4353 | 0x4144_4353 | 0x5854_4353
            | 0x4F52_4353 | 0x5652_4353 => {
                if !owner.has_function {
                    file.log_error();
                    return false;
                }
                file.load_function();
            }
            0x464B_5250 => return true,
            _ => {}
        }
        if !file.advance() {
            break;
        }
    }
    true
}

// ----------------------------------------------------------------
// 0x00547920 — void chunk loop with inner string state
// ----------------------------------------------------------------

/// Extra host operations of the void loader.
pub trait NameHost: ChunkFileA {
    /// Set the inner string from a buffer (canon string-set
    /// seam, size argument 0 as in canon).
    fn set_inner(&mut self, buffer: &[u8]);
    /// Free the inner pointer (heap seam).
    fn free_inner(&mut self);
}

/// Owner state: the stored id word (+0x04) and inner fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameOwner {
    pub stored_id: u32,
    pub inner_present: bool,
    pub inner_w04: u16,
    pub inner_w06: u16,
}

/// Trace: tag 0 at entry returns at once. The object tag
/// reads an id into the owner word. The name tag reads the
/// chunk-size count: nonzero reads a buffer, sets the inner
/// string and returns; zero frees and clears the inner state
/// and returns. Other tags fall through to the advance /
/// next-tag tail, which returns when advance fails or the
/// next tag is 0.
pub fn load_name_chunks<H: NameHost>(owner: &mut NameOwner, file: &mut H) {
    let mut tag = file.next_tag();
    if tag == 0 {
        return;
    }
    loop {
        if tag == 0x4D41_4E4E {
            let count = file.chunk_size();
            if count != 0 {
                let buffer = file.read_chunk(0);
                file.set_inner(&buffer);
                owner.inner_present = true;
                return;
            }
            if owner.inner_present {
                file.free_inner();
            }
            owner.inner_present = false;
            owner.inner_w06 = 0;
            owner.inner_w04 = 0;
            return;
        } else if tag == 0x4A42_4F51 {
            owner.stored_id = file.read_id();
        }
        if !file.advance() {
            return;
        }
        tag = file.next_tag();
        if tag == 0 {
            return;
        }
    }
}
