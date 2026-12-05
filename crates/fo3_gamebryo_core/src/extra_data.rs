//! # Extra data system (BSExtraData / ExtraDataList)
//!
//! Runtime per-reference data attached to forms: a singly linked list of
//! typed entries, a presence bitset over type bytes, and per-type data
//! classes. Generated from the canon element traces for this system; the
//! list runtime below follows the canon bodies operation by operation
//! (insertion order, presence-bit maintenance, cache invalidation).
//!
//! Form and object references are represented as `FormRef` handles
//! (0 = none), matching how the rest of the port refers to forms before
//! the form runtime exists.

/// Handle to a form or object reference; 0 means none.
pub type FormRef = u32;

/// Fallback returned by the float getters for type bytes 0x25, 0x54 and
/// 0x56 when the entry is absent: canon returns one shared global float.
/// Its value was resolved from the original executable's data section;
/// evidence is recorded in the step-2 audit records.
pub const SHARED_FLOAT_DEFAULT: f32 = -1.0;

/// Lock data held by the lock extra entry. The comparator checks the
/// fields in this order: field_08, field_04, the key's level category,
/// field_0c, field_10.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LockData {
    /// Key form handle (compared through `lock_level_category`).
    pub key: FormRef,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
}

/// Upper limits of the five lock level categories, resolved from the
/// original executable's data section; evidence is recorded in the
/// step-2 audit records. No code in the original executable writes to
/// this table, so the limits are baked in as constants.
pub const LOCK_LEVEL_LIMITS: [i32; 5] = [0, 25, 50, 75, 100];

/// Level category of a lock key value: 0..=5 by the five ascending
/// limits in `LOCK_LEVEL_LIMITS`.
pub fn lock_level_category(value: i32) -> i32 {
    for (i, t) in LOCK_LEVEL_LIMITS.iter().enumerate() {
        if value <= *t {
            return i as i32;
        }
    }
    5
}

impl LockData {
    /// Comparator with the canon field order, using raw key comparison.
    pub fn is_not_equal(&self, other: &LockData) -> bool {
        if self.field_08 != other.field_08 {
            return true;
        }
        if self.field_04 != other.field_04 {
            return true;
        }
        if self.key != other.key {
            return true;
        }
        if self.field_0c != other.field_0c {
            return true;
        }
        if self.field_10 != other.field_10 {
            return true;
        }
        false
    }

    /// Comparator variant where the key is compared by level category
    /// (the canon behaviour) instead of by raw value.
    pub fn is_not_equal_categorized(&self, other: &LockData) -> bool {
        if self.field_08 != other.field_08 {
            return true;
        }
        if self.field_04 != other.field_04 {
            return true;
        }
        if lock_level_category(self.key as i32)
            != lock_level_category(other.key as i32)
        {
            return true;
        }
        if self.field_0c != other.field_0c {
            return true;
        }
        if self.field_10 != other.field_10 {
            return true;
        }
        false
    }
}

/// Teleport data held by the teleport extra entry.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TeleportData {
    pub door: FormRef,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    /// Serialized length reported by the teleport data's own size routine
    /// (defined in its own canon unit); used by the list save-size walk.
    pub serialized_len: u16,
}

/// Timed value payload held by the timed-value extra entry. The canon
/// apply operation writes this structure inline after the entry's 0x0C
/// header, so the list getter's entry-relative offset 0x0C is this
/// payload's first word (`words[0]`). Offsets into the payload itself
/// are payload-relative: the payload word at offset 0x0C (`words[3]`,
/// see `field_at_0c`) sits at entry offset 0x18, a different word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimedValueData {
    pub words: [u32; 4],
}

impl TimedValueData {
    /// The word at offset 0x0C of the payload.
    pub fn field_at_0c(&self) -> u32 {
        self.words[3]
    }

    /// Byte-swap all four words in place (the canon swap applied to
    /// this payload when a byte-swapped file is read).
    pub fn swap_words(&mut self) {
        for w in self.words.iter_mut() {
            *w = w.swap_bytes();
        }
    }
}

/// Whether an entry of this type is "copyable" for the copy/compare
/// walks: canon returns false for type bytes 1, 2, 4, 12, 15, 16, 17,
/// 21, 41, 52, 64, 75, 82, 84, 85 and 88, and true for everything else
/// (including a missing entry).
pub fn is_copyable(entry: Option<&ExtraData>) -> bool {
    match entry {
        None => true,
        Some(e) => !matches!(
            e.type_id(),
            1 | 2 | 4 | 12 | 15 | 16 | 17 | 21 | 41 | 52 | 64 | 75 | 82 | 84 | 85 | 88
        ),
    }
}

/// Context the list save-size walk reads from the game state.
pub struct SaveSizeContext<'a> {
    /// Whether the extended save header is in use (adds 6 to the base).
    pub extended_header: bool,
    /// Save format version, compared against 0x40 for the package case.
    pub save_version: u32,
    /// Whether the owning reference reports the actor flag used by the
    /// type 0x0C save case.
    pub owner_is_actor: bool,
    /// Whether a form id exists in the data handler (package case).
    pub form_id_exists: &'a dyn Fn(FormRef) -> bool,
}

/// A list of extra-data entries with a presence bitset over type
/// bytes (bit index = type byte) and a per-type lookup cache
/// invalidated on every mutation. The canon list object carries 21
/// presence bytes, but every canon body that reads or writes them
/// bounds the flag-byte index below 18, so the bytes for type bytes
/// 144 and above are unobservable; this model stores the 18 bytes
/// that canon bodies can touch.
/// The lookup cache is never populated: every mutator invalidates it
/// and no path stores an index into it, so lookups always resolve by
/// the head-to-tail scan below.
#[derive(Clone, Debug)]
pub struct ExtraDataList {
    entries: Vec<ExtraData>,
    presence: [u8; 0x12],
    cache: [Option<usize>; 0x8D],
}

impl Default for ExtraDataList {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            presence: [0; 0x12],
            cache: std::array::from_fn(|_| None),
        }
    }
}

impl ExtraDataList {
    pub fn new() -> Self {
        Self::default()
    }

    /// All entries in list order (head first).
    pub fn entries(&self) -> &[ExtraData] {
        &self.entries
    }

    /// Number of entries in the list (canon count walk).
    pub fn count(&self) -> i32 {
        self.entries.len() as i32
    }

    fn invalidate_cache(&mut self) {
        self.cache = [None; 0x8D];
    }

    fn mark_type(&mut self, type_id: u8, present: bool) {
        let index = (type_id >> 3) as usize;
        if index < 0x12 {
            let bit = 1u8 << (type_id % 8);
            if present {
                self.presence[index] |= bit;
            } else {
                self.presence[index] &= !bit;
            }
        }
    }

    /// Presence-bit test used by every typed getter.
    pub fn has_type(&self, type_id: u8) -> bool {
        let index = (type_id >> 3) as usize;
        if index >= 0x12 {
            return false;
        }
        self.presence[index] & (1u8 << (type_id % 8)) != 0
    }

    /// Clear the list. With `destroy`, entries are dropped; without it the
    /// canon body only detaches the head and zeroes the presence bytes  E    /// in this owned representation both paths end with an empty list.
    pub fn clear(&mut self, _destroy: bool) {
        self.invalidate_cache();
        self.entries.clear();
        self.presence = [0; 0x12];
    }

    /// Add an entry. Type bytes 0x0C, 0x0D, 0x0E, 0x15 and 0x2B are
    /// prepended at the head; all other types are appended at the tail.
    /// The presence bit for the type is set.
    pub fn add(&mut self, extra: ExtraData) {
        let type_id = extra.type_id();
        self.invalidate_cache();
        match type_id {
            0x0C | 0x0D | 0x0E | 0x15 | 0x2B => self.entries.insert(0, extra),
            _ => self.entries.push(extra),
        }
        self.mark_type(type_id, true);
    }

    /// Remove the first entry of the given type, if any. Canon clears the
    /// presence bit afterwards even if a duplicate of the type remains.
    pub fn remove_by_type(&mut self, type_id: u8) {
        self.invalidate_cache();
        if let Some(pos) = self.entries.iter().position(|e| e.type_id() == type_id) {
            self.entries.remove(pos);
        }
        self.mark_type(type_id, false);
    }

    /// Find the entry of the given type: presence bit first, then the
    /// cache (never populated, so it always misses), then a
    /// head-to-tail scan; the first match wins.
    pub fn get_by_type(&self, type_id: u8) -> Option<&ExtraData> {
        if !self.has_type(type_id) {
            return None;
        }
        if let Some(idx) = self.cache.get(type_id as usize).copied().flatten() {
            if let Some(e) = self.entries.get(idx) {
                if e.type_id() == type_id {
                    return Some(e);
                }
            }
        }
        self.entries.iter().find(|e| e.type_id() == type_id)
    }

    pub fn get_by_type_mut(&mut self, type_id: u8) -> Option<&mut ExtraData> {
        if !self.has_type(type_id) {
            return None;
        }
        let pos = self.entries.iter().position(|e| e.type_id() == type_id)?;
        Some(&mut self.entries[pos])
    }

    /// Index of the entry before the first entry of the given type
    /// (canon returns the previous node; None when the first match is the
    /// head or when the type is not present).
    pub fn find_previous_index(&self, type_id: u8) -> Option<usize> {
        if !self.has_type(type_id) {
            return None;
        }
        let mut previous = None;
        for (i, e) in self.entries.iter().enumerate() {
            if e.type_id() == type_id {
                break;
            }
            previous = Some(i);
        }
        previous
    }

    /// Remove one specific entry (identified by index). The presence bit
    /// for its type is cleared, as in the canon remove-entry body.
    pub fn remove_entry(&mut self, index: usize) -> Option<ExtraData> {
        if index >= self.entries.len() {
            return None;
        }
        self.invalidate_cache();
        let removed = self.entries.remove(index);
        self.mark_type(removed.type_id(), false);
        Some(removed)
    }

    /// Remove every copyable entry (canon RemoveAllCopyableExtra).
    pub fn remove_all_copyable(&mut self) {
        self.invalidate_cache();
        let mut kept = Vec::with_capacity(self.entries.len());
        for e in std::mem::take(&mut self.entries) {
            if !is_copyable(Some(&e)) {
                kept.push(e);
            }
        }
        self.entries = kept;
    }

    /// Remove non-persistent cell data: type 4 always survives; types 1
    /// and 2 survive only when `keep_transient` (a canon global flag bit)
    /// is set; every other type is removed.
    pub fn remove_non_persistent_cell_data(&mut self, keep_transient: bool) {
        self.invalidate_cache();
        let mut kept = Vec::with_capacity(self.entries.len());
        for e in std::mem::take(&mut self.entries) {
            let keep = match e.type_id() {
                4 => true,
                1 | 2 => keep_transient,
                _ => false,
            };
            if keep {
                kept.push(e);
            } else {
                self.mark_type(e.type_id(), false);
            }
        }
        self.entries = kept;
    }

    /// Whether the list holds a worn entry: with `worn_left`, only the
    /// worn-left type counts; otherwise either worn type counts.
    pub fn is_worn(&self, worn_left: bool) -> bool {
        if worn_left {
            self.has_type(0x17)
        } else {
            self.has_type(0x16) || self.has_type(0x17)
        }
    }

    /// Set or clear the worn marker: the persistent form uses the
    /// worn-left type, the plain form the worn type.
    pub fn set_worn(&mut self, add: bool, persistent: bool) {
        let (type_id, entry) = if persistent {
            (0x17, ExtraData::ExtraWornLeft(ExtraWornLeft))
        } else {
            (0x16, ExtraData::ExtraWorn(ExtraWorn))
        };
        if add {
            if !self.has_type(type_id) {
                self.add(entry);
            }
        } else if self.has_type(type_id) {
            self.remove_by_type(type_id);
        }
    }

    /// Compare against another list (canon CompareListForContainer):
    /// returns true when the lists differ. When `compare_script_and_owner`
    /// is false, script (0x0D) and ownership (0x21) entries in the other
    /// list force a difference; types 0x24 and 0x4A are skipped.
    pub fn differs_from(&self, other: &ExtraDataList, compare_script_and_owner: bool) -> bool {
        for work in other.entries.iter() {
            if !compare_script_and_owner {
                if work.type_id() == 0x0D || work.type_id() == 0x21 {
                    return true;
                }
            }
            if work.type_id() != 0x24 && work.type_id() != 0x4A {
                let extra = self.get_by_type(work.type_id());
                match extra {
                    None => return true,
                    Some(e) => {
                        if e.is_not_equal(Some(work)) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// Full two-direction list comparison (canon CompareList): copyable
    /// entries are compared both ways, then, when the entry counts
    /// differ, a third pass checks presence of this list's copyable
    /// types in the other list.
    pub fn compare_list(&self, other: &ExtraDataList) -> bool {
        let mut different = false;
        for work in other.entries.iter() {
            if is_copyable(Some(work)) {
                let e = self.get_by_type(work.type_id());
                if e.is_none() || e.unwrap().is_not_equal(Some(work)) {
                    different = true;
                    break;
                }
            }
        }
        if !different {
            for work in self.entries.iter() {
                if is_copyable(Some(work)) {
                    let e = other.get_by_type(work.type_id());
                    if e.is_none() || e.unwrap().is_not_equal(Some(work)) {
                        different = true;
                        break;
                    }
                }
            }
        }
        if self.count() != other.count() {
            for work in self.entries.iter() {
                if is_copyable(Some(work)) && other.get_by_type(work.type_id()).is_none() {
                    different = true;
                    break;
                }
            }
        }
        different
    }

    /// Save-allowed check: every entry's type must be in the canon
    /// allowed set {0x0D, 0x1C, 0x20, 0x21, 0x24, 0x27, 0x2F, 0x30,
    /// 0x4A}, plus 0x16 when `include_worn` is set.
    pub fn all_entries_save_allowed(&self, include_worn: bool) -> bool {
        for e in self.entries.iter() {
            let ok = match e.type_id() {
                0x0D | 0x1C | 0x20 | 0x21 | 0x24 | 0x27 | 0x2F | 0x30 | 0x4A => true,
                0x16 => include_worn,
                _ => false,
            };
            if !ok {
                return false;
            }
        }
        true
    }

    /// Ownership scan with the canon quirk: allowed types {0x0D, 0x1C,
    /// 0x20, 0x24, 0x27, 0x2F, 0x30, 0x4A} are skipped, type 0x21 sets
    /// the result, and any other type clears a set result and returns
    /// immediately.
    pub fn only_allowed_extras_with_ownership(&self) -> bool {
        let mut result = false;
        for e in self.entries.iter() {
            match e.type_id() {
                0x0D | 0x1C | 0x20 | 0x24 | 0x27 | 0x2F | 0x30 | 0x4A => {}
                0x21 => result = true,
                _ => {
                    if result {
                        result = false;
                    }
                    return result;
                }
            }
        }
        result
    }

    /// Serialized size of the list in a save (canon save-size walk):
    /// base 2, plus 6 with the extended header; then per entry a payload
    /// size by type, plus 1 for the type byte whenever the payload size
    /// is non-zero or the type is 0x1F.
    pub fn save_size(&self, flags: u32, ctx: &SaveSizeContext) -> u16 {
        let mut size: u32 = 0;
        if ctx.extended_header {
            size = 6;
        }
        size += 2;
        for extra in self.entries.iter() {
            let prev_size = size;
            match extra {
                ExtraData::ExtraLock(_) => {
                    if flags & 0x1000 != 0 {
                        size += 6;
                    }
                }
                ExtraData::ExtraPackage(p) => {
                    size += 0xE;
                    if ctx.save_version >= 0x40
                        && p.package_data != 0
                        && (ctx.form_id_exists)(p.package_data)
                    {
                        size += p.package_data_serialized_len as u32 + 1;
                    }
                }
                ExtraData::ExtraRunOncePacks(p) => {
                    let count = p.packs.iter().filter(|f| f.0 != 0).count() as u32;
                    size += 2 + count + count * 4;
                }
                ExtraData::ExtraPackageStartLocation(_) => {
                    size += 0x20;
                }
                ExtraData::ExtraFollower(p) => {
                    let count = p.followers.iter().filter(|f| **f != 0).count() as u32;
                    size += count * 4 + 2;
                }
                ExtraData::ExtraTeleport(t) => {
                    if flags & 0x20000 != 0 {
                        size += t.data.serialized_len as u32;
                    }
                }
                ExtraData::ExtraLastFinishedSequence(s) => {
                    if flags & 0x10000000 != 0 {
                        size += s.sequence.len() as u32 + 1;
                    }
                }
                ExtraData::ExtraIntValue0C(_) => {
                    if ctx.owner_is_actor {
                        size += 4;
                    }
                }
                ExtraData::ExtraMultiBoundData(_) | ExtraData::ExtraHeadingTarget(_) => {
                    size += 4;
                }
                ExtraData::ExtraInfoGeneralTopic(t) => {
                    if t.data_serialized_len > 0 {
                        size += t.data_serialized_len as u32;
                    }
                }
                ExtraData::ExtraByteData(_) => {
                    size += 1;
                }
                _ => {}
            }
            if prev_size != size || extra.type_id() == 0x1F {
                size += 1;
            }
        }
        size as u16
    }
}

/// Per-type extra data class for type byte 0x0C.
/// value getter defaults to 0; the save-size walk adds 4 only when the owning reference reports its actor flag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraIntValue0C {
    pub value: i32,
}
impl ExtraIntValue0C {
    pub fn new(value: i32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x0D.
/// ctor installs the supplied script id in the first field and zeroes the second; the list setter writes the first field, the clear helper zeroes the second.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraScript {
    pub script: FormRef,
    pub script_data: u32,
}
impl ExtraScript {
    pub fn new(script: FormRef, script_data: u32) -> Self { Self { script, script_data } }
}

/// Per-type extra data class for type byte 0x0E.
/// get-or-create accessor returns the entry; value getter defaults to 1 in one accessor and to 0 in another, so both getters are generated on the list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraIntValue0E {
    pub value: u32,
    /// Second field of the action entry, at offset 0x10; the action
    /// setter removes the entry for value 1 only while this is zero.
    pub field_10: u32,
}
impl ExtraIntValue0E {
    pub fn new(value: u32) -> Self { Self { value, field_10: 0 } }
}

/// Per-type extra data class for type byte 0x0F.
/// ctor copies the reference's rotation (at +0x0C) and position (at +0x18).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraStartingPosition {
    pub rotation: [f32; 3],
    pub position: [f32; 3],
}
impl ExtraStartingPosition {
    pub fn new(rotation: [f32; 3], position: [f32; 3]) -> Self { Self { rotation, position } }
}

/// Per-type extra data class for type byte 0x15.
/// setter only writes when the value is non-zero; getter defaults to 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraIntValue15 {
    pub value: i32,
}
impl ExtraIntValue15 {
    pub fn new(value: i32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x16.
/// payload-less worn marker.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraWorn;

/// Per-type extra data class for type byte 0x17.
/// payload-less worn-left marker.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraWornLeft;

/// Per-type extra data class for type byte 0x18.
/// ctor stores cell if non-null else worldspace as location; comparator memcmps the 0x14 bytes from +0x0C (all three fields).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPackageStartLocation {
    pub location: FormRef,
    pub position: [f32; 3],
    pub z_angle: f32,
}
impl ExtraPackageStartLocation {
    pub fn new(location: FormRef, position: [f32; 3], z_angle: f32) -> Self { Self { location, position, z_angle } }
}

/// Per-type extra data class for type byte 0x19.
/// ctor defaults: data 0, field_10 -1, field_14 0, three flag bytes false. Accessors read/write field_10, field_14 and each flag byte.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPackage {
    pub package_data: u32,
    pub package_data_serialized_len: u16,
    pub field_10: i32,
    pub field_14: i32,
    pub flag_18: bool,
    pub flag_19: bool,
    pub flag_1a: bool,
}
impl ExtraPackage {
    pub fn new(package_data: u32, package_data_serialized_len: u16, field_10: i32, field_14: i32, flag_18: bool, flag_19: bool, flag_1a: bool) -> Self { Self { package_data, package_data_serialized_len, field_10, field_14, flag_18, flag_19, flag_1a } }
}

/// Per-type extra data class for type byte 0x1A.
/// ctor installs the supplied int; value getter defaults to 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraValue {
    pub value: i32,
}
impl ExtraValue {
    pub fn new(value: i32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x1B.
/// ctor allocates the pack list; save-size counts non-null items.
/// Each element pairs a pack handle with the byte stored for it,
/// most recently recorded first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraRunOncePacks {
    pub packs: Vec<(FormRef, u8)>,
}
impl ExtraRunOncePacks {
    pub fn new(packs: Vec<(FormRef, u8)>) -> Self { Self { packs } }
}

/// Per-type extra data class for type byte 0x1C.
/// set-or-create accessor (its guard conditions live in another system).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue1C {
    pub value: u32,
}
impl ExtraDataValue1C {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x1D.
/// ctor allocates the follower list; save-size counts non-null items.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraFollower {
    pub followers: Vec<FormRef>,
}
impl ExtraFollower {
    pub fn new(followers: Vec<FormRef>) -> Self { Self { followers } }
}

/// Per-type extra data class for type byte 0x1E.
/// setter: value 4 removes the entry, any other value sets or creates it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue1E {
    pub data: i32,
}
impl ExtraDataValue1E {
    pub fn new(data: i32) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x1F.
/// payload-less marker toggled by an enable/disable setter pair; the save-size routine counts its type byte even though it has no payload.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraEnableParent;

/// Per-type extra data class for type byte 0x20.
/// canon add accessor first writes an existing entry, then still appends a new entry and returns it; reproduced in the list method add_value_20.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue20 {
    pub value: i32,
}
impl ExtraDataValue20 {
    pub fn new(value: i32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x21.
/// comparator compares only the owner field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraOwnership {
    pub owner: FormRef,
}
impl ExtraOwnership {
    pub fn new(owner: FormRef) -> Self { Self { owner } }
}

/// Per-type extra data class for type byte 0x22.
/// comparator compares only the global field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraGlobal {
    pub global: FormRef,
}
impl ExtraGlobal {
    pub fn new(global: FormRef) -> Self { Self { global } }
}

/// Per-type extra data class for type byte 0x23.
/// value getter defaults to -1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraIntValue23 {
    pub value: i32,
}
impl ExtraIntValue23 {
    pub fn new(value: i32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x24.
/// comparator compares the count; the list getter returns the count as short and defaults to 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraCount {
    pub count: i16,
}
impl ExtraCount {
    pub fn new(count: i16) -> Self { Self { count } }
}

/// Per-type extra data class for type byte 0x25.
/// float setter creates the entry when absent; getter falls back to a shared canon global float (see SHARED_FLOAT_DEFAULT note). Comparator compares health.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraHealthPercentage {
    pub health: f32,
}
impl ExtraHealthPercentage {
    pub fn new(health: f32) -> Self { Self { health } }
}

/// Per-type extra data class for type byte 0x26.
/// byte setter creates the entry when absent; getter defaults to 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraByteValue26 {
    pub value: u8,
}
impl ExtraByteValue26 {
    pub fn new(value: u8) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x27.
/// float setter creates the entry when absent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraFloatValue27 {
    pub value: f32,
}
impl ExtraFloatValue27 {
    pub fn new(value: f32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x2A.
/// the lock-data setter replaces the held LockData; comparator compares the LockData fields in order 08, 04, key category, 0C, 10 (see LockData).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraLock {
    pub data: LockData,
}
impl ExtraLock {
    pub fn new(data: LockData) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x2B.
/// data getter returns the held teleport data; comparator delegates to the teleport data comparison in its own canon unit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraTeleport {
    pub data: TeleportData,
}
impl ExtraTeleport {
    pub fn new(data: TeleportData) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x2E.
/// ctor zeroes both fields; separate getters read each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPair2E {
    pub first: i32,
    pub second: i32,
}
impl ExtraPair2E {
    pub fn new(first: i32, second: i32) -> Self { Self { first, second } }
}

/// Per-type extra data class for type byte 0x2F.
/// setter writes the value and clears the flag byte.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraIntValue2F {
    pub value: i32,
    pub flag: u8,
}
impl ExtraIntValue2F {
    pub fn new(value: i32, flag: u8) -> Self { Self { value, flag } }
}

/// Per-type extra data class for type byte 0x30.
/// float getter defaults to 1.0; comparator compares health.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraHealth {
    pub health: f32,
}
impl ExtraHealth {
    pub fn new(health: f32) -> Self { Self { health } }
}

/// Per-type extra data class for type byte 0x39.
/// pointer setter removes the entry when passed null; save-size adds 4.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraMultiBoundData {
    pub data: u32,
}
impl ExtraMultiBoundData {
    pub fn new(data: u32) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x38.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue38 {
    pub value: u32,
}
impl ExtraDataValue38 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x3B.
/// pointer setter removes the entry when passed null.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue3B {
    pub value: u32,
}
impl ExtraDataValue3B {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x3C.
/// setter removes the entry when passed 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue3C {
    pub value: i32,
}
impl ExtraDataValue3C {
    pub fn new(value: i32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x3D.
/// consume accessors read the data, clear it, remove the entry, return true.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraSavedHavokData {
    pub data: u32,
}
impl ExtraSavedHavokData {
    pub fn new(data: u32) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x41.
/// ctor copies the supplied text; comparator is a string compare; save-size adds strlen + 1 when the save flag 0x10000000 is set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraLastFinishedSequence {
    pub sequence: String,
}
impl ExtraLastFinishedSequence {
    pub fn new(sequence: String) -> Self { Self { sequence } }
}

/// Per-type extra data class for type byte 0x42.
/// consume accessor reads the data, clears it, removes the entry, returns true.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraSavedAnimation {
    pub data: u32,
}
impl ExtraSavedAnimation {
    pub fn new(data: u32) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x43.
/// ctor stores the float 0.0; the float setter writes the held value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraFloatValue43 {
    pub value: f32,
}
impl ExtraFloatValue43 {
    pub fn new(value: f32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x44.
/// pointer setter creates the entry when absent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue44 {
    pub value: u32,
}
impl ExtraDataValue44 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x45.
/// Holds the timestamps of recent friendly hits as a dynamic array
/// of floats; the record-hit row prunes entries older than its
/// window and appends the current time when the newest entry is at
/// least its minimum interval behind it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraFriendHits {
    pub hits: Vec<f32>,
}
impl ExtraFriendHits {
    pub fn new(hits: Vec<f32>) -> Self { Self { hits } }
}

/// Per-type extra data class for type byte 0x46.
/// ctor installs the target reference; save-size adds 4.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraHeadingTarget {
    pub target: FormRef,
}
impl ExtraHeadingTarget {
    pub fn new(target: FormRef) -> Self { Self { target } }
}

/// Per-type extra data class for type byte 0x48.
/// ctor installs the supplied float.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraFloatValue48 {
    pub value: f32,
}
impl ExtraFloatValue48 {
    pub fn new(value: f32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x4A.
/// setter stores the low byte of the supplied int; getter defaults to 0xFF.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraByteValue4A {
    pub value: u8,
}
impl ExtraByteValue4A {
    pub fn new(value: u8) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x4C.
/// ctor, when the reference is non-null, copies its position and start position into all three fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraEditorRefMoveData {
    pub reference_position: [f32; 3],
    pub start_position: [f32; 3],
    pub current_position: [f32; 3],
}
impl ExtraEditorRefMoveData {
    pub fn new(reference_position: [f32; 3], start_position: [f32; 3], current_position: [f32; 3]) -> Self { Self { reference_position, start_position, current_position } }
}

/// Per-type extra data class for type byte 0x4D.
/// set-or-create accessor writes the value; save-size adds the held data's serialized length when present.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraInfoGeneralTopic {
    pub value: i32,
    pub data_serialized_len: u16,
}
impl ExtraInfoGeneralTopic {
    pub fn new(value: i32, data_serialized_len: u16) -> Self { Self { value, data_serialized_len } }
}

/// Per-type extra data class for type byte 0x4E.
/// ctor installs the supplied byte; save-size adds 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraByteData {
    pub value: u8,
}
impl ExtraByteData {
    pub fn new(value: u8) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x4F.
/// ctor installs (value, flag, extra); the out-param getter defaults to (-1, 0, 0).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraTriple4F {
    pub value: i32,
    pub flag: u8,
    pub extra: i32,
}
impl ExtraTriple4F {
    pub fn new(value: i32, flag: u8, extra: i32) -> Self { Self { value, flag, extra } }
}

/// Per-type extra data class for type byte 0x7D (creature awake sound).
/// ctor installs (value, flag, extra); the out-param getter defaults to (-1, 0, 0).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraTriple7D {
    pub value: i32,
    pub flag: u8,
    pub extra: i32,
}
impl ExtraTriple7D {
    pub fn new(value: i32, flag: u8, extra: i32) -> Self { Self { value, flag, extra } }
}

/// Per-type extra data class for type byte 0x8A (creature movement sound).
/// ctor installs (value, flag, extra); the out-param getter defaults to (-1, 0, 0).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraTriple8A {
    pub value: i32,
    pub flag: u8,
    pub extra: i32,
}
impl ExtraTriple8A {
    pub fn new(value: i32, flag: u8, extra: i32) -> Self { Self { value, flag, extra } }
}

/// The three-element payload (dword, byte, dword) held by the sound
/// entry classes at +0xC, +0x10 and +0x14, shared by the read, set
/// and construct families for those types. The first element is the
/// sentinel-bearing word: -1 means removal (when an entry is present)
/// or no action (when absent) in the set family.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExtraDataTriple {
    /// First element (the dword at +0xC), signed; -1 is the sentinel.
    pub id: i32,
    /// Byte element (the single byte at +0x10).
    pub flag: u8,
    /// Last element (the dword at +0x14).
    pub value: u32,
}

/// Per-type extra data class for type byte 0x50.
/// The byte at +0x0C is the value written by the value setter; the
/// byte at +0x0D is the flag read by the getter (defaulting to 0xFF)
/// and consulted by the value setter's clear path. Canon creation
/// zeroes the +0x0C byte and installs 0xFF at +0x0D; `new` installs
/// the supplied +0x0D byte and zeroes +0x0C.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue50 {
    pub field_0c: u8,
    pub field_0d: u8,
}
impl ExtraDataValue50 {
    pub fn new(field_0d: u8) -> Self { Self { field_0c: 0, field_0d } }
}

/// Per-type extra data class for type byte 0x52.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue52 {
    pub value: u32,
}
impl ExtraDataValue52 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x51.
/// pointer setter removes the entry when passed null.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue51 {
    pub data: u32,
}
impl ExtraDataValue51 {
    pub fn new(data: u32) -> Self { Self { data } }
}

/// One recorded activation reference of the type 0x53 entry: the
/// reference handle plus its recorded time, which the timed
/// registration row overwrites on every call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActivateRefEntry {
    pub form: FormRef,
    pub time: f32,
}
impl ActivateRefEntry {
    pub fn new(form: FormRef, time: f32) -> Self { Self { form, time } }
}

/// Per-type extra data class for type byte 0x53.
/// The payload is the list of recorded activation references plus
/// a flag byte; the constructor starts with an empty list and a
/// clear flag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraActivateRef {
    pub entries: Vec<ActivateRefEntry>,
    pub flag_14: bool,
}
impl ExtraActivateRef {
    pub fn new() -> Self { Self { entries: Vec::new(), flag_14: false } }
}

/// Per-type extra data class for type byte 0x54.
/// The float at +0x14 is the held value the getter reads (falling
/// back to the shared canon global float); the list at +0x0C holds
/// (key, float) pairs appended by the key-registration row, each
/// created with a zero float.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraFloatValue54 {
    pub value: f32,
    pub entries: Vec<(u32, f32)>,
}
impl ExtraFloatValue54 {
    pub fn new(value: f32) -> Self { Self { value, entries: Vec::new() } }
}

/// Per-type extra data class for type byte 0x55.
/// ctor zeroes an actor field; plain getter returns the entry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraObject55;

/// Per-type extra data class for type byte 0x56.
/// float setter creates the entry when absent; getter falls back to the shared canon global float.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraFloatValue56 {
    pub value: f32,
}
impl ExtraFloatValue56 {
    pub fn new(value: f32) -> Self { Self { value } }
}

/// One decal reference record of the type 0x57 entry: a key plus
/// the two three-dword value arrays the registration row stores
/// for that key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DecalRefRecord {
    pub key: u32,
    pub first: [u32; 3],
    pub second: [u32; 3],
}
impl DecalRefRecord {
    pub fn new(key: u32, first: [u32; 3], second: [u32; 3]) -> Self {
        Self { key, first, second }
    }
}

/// Per-type extra data class for type byte 0x57.
/// The payload is the record list the registration row upserts
/// into by key; the constructor starts with an empty list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDecalRefs {
    pub records: Vec<DecalRefRecord>,
}
impl ExtraDecalRefs {
    pub fn new() -> Self { Self { records: Vec::new() } }
}

/// Per-type extra data class for type byte 0x5A.
/// The add accessor only creates the entry when absent, copying the
/// dword at the source's +0x0C into `portal` and the word at the
/// source's +0x10 into `field_10`. `new` installs a zero `field_10`;
/// creators that hold the source word pass it through the add
/// accessor instead.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraNavMeshPortal {
    pub portal: u32,
    pub field_10: u16,
}
impl ExtraNavMeshPortal {
    pub fn new(portal: u32) -> Self { Self { portal, field_10: 0 } }
}

/// Per-type extra data class for type byte 0x5B.
/// set-or-create accessor writes both fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPair5B {
    pub first: i32,
    pub second: i32,
}
impl ExtraPair5B {
    pub fn new(first: i32, second: i32) -> Self { Self { first, second } }
}

/// Per-type extra data class for type byte 0x5C.
/// setter removes the entry when passed 0.0; getter defaults to 0.0; comparator compares radius.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraRadius {
    pub radius: f32,
}
impl ExtraRadius {
    pub fn new(radius: f32) -> Self { Self { radius } }
}

/// Per-type extra data class for type byte 0x5D.
/// setter removes the entry when passed 0.0; getter defaults to 0.0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraRadiation {
    pub radiation: f32,
}
impl ExtraRadiation {
    pub fn new(radiation: f32) -> Self { Self { radiation } }
}

/// Per-type extra data class for type byte 0x5F.
/// get-or-create accessor returns the entry object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraObject5F;

/// Per-type extra data class for type byte 0x62.
/// setter frees and replaces the held data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue62 {
    pub data: u32,
}
impl ExtraDataValue62 {
    pub fn new(data: u32) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x63.
/// setter removes the entry when passed 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue63 {
    pub value: i32,
}
impl ExtraDataValue63 {
    pub fn new(value: i32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x65.
/// value getter defaults to 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue65 {
    pub value: u32,
}
impl ExtraDataValue65 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x66.
/// value getter defaults to 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue66 {
    pub value: u32,
}
impl ExtraDataValue66 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x67.
/// pointer setter removes the entry when passed null.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue67 {
    pub value: u32,
}
impl ExtraDataValue67 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x68.
/// setter applies the supplied timed value to the held data, creating the entry when absent; a null value removes the entry. The apply operation itself lives in the neighbouring canon unit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraTimedValue {
    pub timed: TimedValueData,
}
impl ExtraTimedValue {
    pub fn new(timed: TimedValueData) -> Self { Self { timed } }
}

/// Per-type extra data class for type byte 0x69.
/// pointer setter removes the entry when passed null.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue69 {
    pub data: u32,
}
impl ExtraDataValue69 {
    pub fn new(data: u32) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x6E.
/// setter only writes when both ammo and count are non-zero.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraAmmo {
    pub ammo: FormRef,
    pub count: i32,
}
impl ExtraAmmo {
    pub fn new(ammo: FormRef, count: i32) -> Self { Self { ammo, count } }
}

/// Per-type extra data class for type byte 0x70.
/// setter creates the entry with the value when absent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue70 {
    pub data: i32,
}
impl ExtraDataValue70 {
    pub fn new(data: i32) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x73.
/// ctor allocates the pair list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraSayTopicInfoOnceADay {
    pub pairs: Vec<(FormRef, u32)>,
}
impl ExtraSayTopicInfoOnceADay {
    pub fn new(pairs: Vec<(FormRef, u32)>) -> Self { Self { pairs } }
}

/// Per-type extra data class for type byte 0x74.
/// pointer setter removes the entry when passed null.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue74 {
    pub data: u32,
}
impl ExtraDataValue74 {
    pub fn new(data: u32) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x75.
/// The dword at +0x0C is the topic handle the value getters read
/// (defaulting to 0); the dword at +0x10 is the second topic
/// reference stored by the topic setter; the byte at +0x14 is a
/// flag the constructor zeroes whose writer belongs to another row,
/// held here as storage only.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue75 {
    pub value: i32,
    pub topic_ref: u32,
    pub flag_14: u8,
}
impl ExtraDataValue75 {
    pub fn new(value: i32) -> Self { Self { value, topic_ref: 0, flag_14: 0 } }
}

/// Per-type extra data class for type byte 0x79.
/// ctor zeroes the room field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraRoom {
    pub room: FormRef,
}
impl ExtraRoom {
    pub fn new(room: FormRef) -> Self { Self { room } }
}

/// Per-type extra data class for type byte 0x80.
/// payload-less marker.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraIgnoredBySandbox;

/// Per-type extra data class for type byte 0x81.
/// value getter defaults to 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue81 {
    pub value: u32,
}
impl ExtraDataValue81 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x83.
/// ctor installs the supplied sound handle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraWeaponIdleSound {
    pub sound_handle: u32,
}
impl ExtraWeaponIdleSound {
    pub fn new(sound_handle: u32) -> Self { Self { sound_handle } }
}

/// Per-type extra data class for type byte 0x84.
/// Holds the entry's list of item values; the list update row
/// appends a value that is not already present and removes a value
/// on request.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraItemList84 {
    pub items: Vec<u32>,
}
impl ExtraItemList84 {
    pub fn new(items: Vec<u32>) -> Self { Self { items } }
}

/// Per-type extra data class for type byte 0x86.
/// the out-param getter defaults to (-1, 0, 0).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraTriple86 {
    pub value: i32,
    pub flag: u8,
    pub extra: i32,
}
impl ExtraTriple86 {
    pub fn new(value: i32, flag: u8, extra: i32) -> Self { Self { value, flag, extra } }
}

/// Per-type extra data class for type byte 0x87.
/// ctor installs (value, flag, extra).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraTriple87 {
    pub value: i32,
    pub flag: u8,
    pub extra: i32,
}
impl ExtraTriple87 {
    pub fn new(value: i32, flag: u8, extra: i32) -> Self { Self { value, flag, extra } }
}

/// Per-type extra data class for type byte 0x88.
/// ctor copies the source entry's value field, or 0 when the source is null.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue88 {
    pub value: u32,
}
impl ExtraDataValue88 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x89.
/// value getter defaults to 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue89 {
    pub value: u32,
}
impl ExtraDataValue89 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x8B.
/// get-or-create accessor returns the entry object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraObject8B;

/// Per-type extra data class for type byte 0x8C.
/// value getter defaults to 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue8C {
    pub value: u32,
}
impl ExtraDataValue8C {
    pub fn new(value: u32) -> Self { Self { value } }
}


/// Per-type extra data class for type byte 0x03.
/// the value setter writes or creates the entry for a non-null value
/// and removes the entry for null; the comparator compares the held
/// handle at +0x0C.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue03 {
    pub value: u32,
}
impl ExtraDataValue03 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x04.
/// holds a handle to a region-list object; the setter replaces the
/// held list (or removes the entry when passed none).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraRegionList {
    pub region_list: u32,
}
impl ExtraRegionList {
    pub fn new(region_list: u32) -> Self { Self { region_list } }
}

/// Per-type extra data class for type byte 0x07 (cell music type).
/// the comparator compares the held integer at +0x0C after the base
/// comparison; the value setter removes the entry for 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraCellMusicType {
    pub value: i32,
}
impl ExtraCellMusicType {
    pub fn new(value: i32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x08 (cell climate).
/// the comparator compares the held climate form handle at +0x0C
/// after the base comparison.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraCellClimate {
    pub climate: FormRef,
}
impl ExtraCellClimate {
    pub fn new(climate: FormRef) -> Self { Self { climate } }
}

/// Per-type extra data class for type byte 0x13.
/// the position setter creates the entry when absent and writes the
/// position triple at +0x0C.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue13 {
    pub position: [f32; 3],
}
impl ExtraDataValue13 {
    pub fn new(position: [f32; 3]) -> Self { Self { position } }
}

/// Per-type extra data class for type byte 0x14 (ragdoll data).
/// the payload is a handle to the ragdoll data object held at +0x0C.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraRagDollData {
    pub data: u32,
}
impl ExtraRagDollData {
    pub fn new(data: u32) -> Self { Self { data } }

    /// Comparator with the canon branch shape: a null held handle
    /// compares by handle inequality; a non-null handle delegates to
    /// the owning system's deep comparison of the two ragdoll data
    /// objects, supplied here as `deep_differs`.
    pub fn is_not_equal_with(
        &self,
        other: &ExtraRagDollData,
        deep_differs: &dyn Fn(u32, u32) -> bool,
    ) -> bool {
        if self.data == 0 {
            return other.data != self.data;
        }
        deep_differs(self.data, other.data)
    }
}

/// Per-type extra data class for type byte 0x28 (charge).
/// the comparator compares the held float at +0x0C after the base
/// comparison; the charge setter writes or creates the entry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraCharge {
    pub charge: f32,
}
impl ExtraCharge {
    pub fn new(charge: f32) -> Self { Self { charge } }
}

/// Per-type extra data class for type byte 0x2C (map marker data).
/// the payload is a handle to the marker data object at +0x0C; the
/// list getter returns it, defaulting to 0 when absent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraMapMarkerData {
    pub value: u32,
}
impl ExtraMapMarkerData {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x31.
/// the byte setter writes or creates the entry, and removes the
/// entry for the sentinel value 255.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraByteValue31 {
    pub value: u8,
}
impl ExtraByteValue31 {
    pub fn new(value: u8) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x37 (enable-parent data).
/// holds a reference at +0x0C and a flags byte at +0x10, written by
/// two separate canon setters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraEnableParentRef {
    pub reference: FormRef,
    pub flags: u8,
}
impl ExtraEnableParentRef {
    pub fn new(reference: FormRef) -> Self { Self { reference, flags: 0 } }
}

/// Per-type extra data class for type byte 0x3F (poison).
/// the comparator compares only the held poison form handle at
/// +0x0C (the canon body performs no base comparison call); the
/// poison setter writes or creates the entry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPoison {
    pub poison: FormRef,
}
impl ExtraPoison {
    pub fn new(poison: FormRef) -> Self { Self { poison } }
}

/// Per-type extra data class for type byte 0x59 (cell image space).
/// the comparator compares the held image-space form handle at
/// +0x0C after the base comparison.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraCellImageSpace {
    pub image_space: FormRef,
}
impl ExtraCellImageSpace {
    pub fn new(image_space: FormRef) -> Self { Self { image_space } }
}

/// Per-type extra data class for type byte 0x6B (primitive).
/// the primitive setter appends a new entry for every non-null
/// primitive, without a presence check.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPrimitive {
    pub primitive: u32,
}
impl ExtraPrimitive {
    pub fn new(primitive: u32) -> Self { Self { primitive } }
}

/// Per-type extra data class for type byte 0x6F (patrol reference data).
/// the setter removes any existing entry, then appends a new one
/// when the supplied data handle is non-null.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPatrolRefData {
    pub data: u32,
}
impl ExtraPatrolRefData {
    pub fn new(data: u32) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x71 (occlusion plane).
/// the plane setter writes or creates the entry for a non-null
/// plane handle and removes the entry for null.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraOcclusionPlane {
    pub plane: u32,
}
impl ExtraOcclusionPlane {
    pub fn new(plane: u32) -> Self { Self { plane } }
}

/// Per-type extra data class for type byte 0x72.
/// the setter removes any existing entry, then appends a new one
/// when the supplied data handle is non-null.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue72 {
    pub data: u32,
}
impl ExtraDataValue72 {
    pub fn new(data: u32) -> Self { Self { data } }
}

/// Room data object held by the type 0x7B entry: a flags byte plus
/// two lists of member reference handles, in list order. `refs`
/// is the list at the head of the room block; `refs_at_8` is the
/// second list, stored after it. `field_10` is the block's
/// trailing dword, held as storage only: no row implemented so
/// far reads or writes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomData {
    pub flags: u8,
    pub refs: Vec<FormRef>,
    pub refs_at_8: Vec<FormRef>,
    pub field_10: u32,
}

/// Per-type extra data class for type byte 0x7B (room data).
/// the setter removes any existing entry, then appends a new one
/// when the supplied room data is present.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraRoomData {
    pub data: RoomData,
}
impl ExtraRoomData {
    pub fn new(data: RoomData) -> Self { Self { data } }
}

/// Per-type extra data class for type byte 0x76.
/// The payload word is the handle of a separately held dword
/// array, held inline here as the array itself; an empty array
/// is the null handle. The install setter removes any existing
/// entry, then appends a new one when the supplied array is
/// non-empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue76 {
    pub slots: Vec<u32>,
}
impl ExtraDataValue76 {
    pub fn new(slots: Vec<u32>) -> Self { Self { slots } }
}

/// Per-type extra data class for type byte 0x77 (portal reference data).
/// The payload word is the handle of a separately held dword
/// array, held inline here as the array itself; an empty array
/// is the null handle. The install setter removes any existing
/// entry, then appends a new one when the supplied array is
/// non-empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPortalRefData {
    pub slots: Vec<u32>,
}
impl ExtraPortalRefData {
    pub fn new(slots: Vec<u32>) -> Self { Self { slots } }
}

/// Per-type extra data class for type byte 0x7A (health percentage,
/// second class). The comparator compares the held float at +0x0C
/// after the base comparison; the setter removes the entry when the
/// value equals 1.0 and otherwise writes or creates it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraHealthPerc {
    pub health_perc: f32,
}
impl ExtraHealthPerc {
    pub fn new(health_perc: f32) -> Self { Self { health_perc } }
}

/// Per-type extra data class for type byte 0x85 (lit water references).
/// the comparator first compares the reference counts, then requires
/// every reference of the other entry to be present in this entry's
/// list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraLitWaterRefs {
    pub refs: Vec<FormRef>,
}
impl ExtraLitWaterRefs {
    pub fn new(refs: Vec<FormRef>) -> Self { Self { refs } }
}

/// Per-type extra data class for type byte 0x05.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue05 {
    pub value: u32,
}
impl ExtraDataValue05 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x06.
/// Holds the entry's editor identifier text; the string sub-object
/// sits at +0x0C in canon, so the payload word there is the text's
/// data pointer and no dword projection is exposed for this type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraEditorID {
    pub editor_id: String,
}
impl ExtraEditorID {
    pub fn new(editor_id: String) -> Self { Self { editor_id } }
}

/// Per-type extra data class for type byte 0x0B.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue0B {
    pub value: u32,
}
impl ExtraDataValue0B {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x10.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue10 {
    pub value: u32,
}
impl ExtraDataValue10 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x7C (guarded reference
/// list). The payload is a single dynamic array object held inline:
/// a buffer of handle values with a count and a capacity. The
/// registration row appends one handle value (the dword stored at
/// the argument object's first payload word) when it is not
/// already recorded; the entry is created empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraGuardedRefData {
    pub entries: Vec<u32>,
}
impl ExtraGuardedRefData {
    pub fn new(entries: Vec<u32>) -> Self { Self { entries } }
}

/// Per-type extra data class for type byte 0x02 (cell 3D node).
/// The payload is a single reference-counted object handle at the
/// first payload word, zero when the entry is created. The port
/// stores the handle value itself; releasing the previously held
/// object when the value is replaced is modelled as the value
/// replacement itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraCell3D {
    pub cell_node: u32,
}
impl ExtraCell3D {
    pub fn new(cell_node: u32) -> Self { Self { cell_node } }
}

/// Per-type extra data class for type byte 0x01 (Havok data). The
/// payload is two reference-counted object handles: the first at
/// the first payload word (seeded from the entry constructor's
/// argument), the second at the second payload word (zero at
/// creation). The port stores the handle values themselves;
/// releasing a previously held object when a value is replaced is
/// modelled as the value replacement itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraHavok {
    pub first_ref: u32,
    pub second_ref: u32,
}
impl ExtraHavok {
    pub fn new(first_ref: u32, second_ref: u32) -> Self { Self { first_ref, second_ref } }
}

/// Per-type extra data class for type byte 0x0A (cell canopy
/// shadow mask). The payload is a plain state dword at the first
/// payload word, a reference-counted texture handle at the second
/// (the port stores the handle value itself; releasing the
/// previously held object on replacement is modelled as the value
/// replacement itself), and an eight-byte rectangle region at the
/// third and fourth payload words, which the registration row
/// hands out by address. The constructor stores zero into the
/// rectangle's second word; it never stores the first word, whose
/// creation value is therefore not defined by the original code
/// -- the zero held here for it is a modelling choice, not a
/// proven default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraCellCanopyShadowMask {
    pub state: i32,
    pub texture: u32,
    pub rect: [u32; 2],
}
impl ExtraCellCanopyShadowMask {
    pub fn new(state: i32, texture: u32, rect: [u32; 2]) -> Self {
        Self { state, texture, rect }
    }
}

/// Per-type extra data class for type byte 0x29.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue29 {
    pub value: u32,
}
impl ExtraDataValue29 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x35 (player crime list).
/// The payload word points to a separately held list-head block;
/// the list itself is held inline here, in list order. The
/// registration row's constructor seeds the list with its first
/// item; the plain entry constructor builds it empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPlayerCrimeList {
    pub items: Vec<u32>,
}
impl ExtraPlayerCrimeList {
    pub fn new(items: Vec<u32>) -> Self { Self { items } }
}

/// Per-type extra data class for type byte 0x40.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue40 {
    pub value: u32,
}
impl ExtraDataValue40 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x49.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue49 {
    pub value: u32,
}
impl ExtraDataValue49 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x61.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue61 {
    pub value: u32,
}
impl ExtraDataValue61 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x6C.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type field accessors read for this type; the
/// class's full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue6C {
    pub value: u32,
}
impl ExtraDataValue6C {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x78.
/// The payload word is the handle of a separately held dword
/// array, held inline here as the array itself; an empty array
/// is the null handle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue78 {
    pub slots: Vec<u32>,
}
impl ExtraDataValue78 {
    pub fn new(slots: Vec<u32>) -> Self { Self { slots } }
}

/// Per-type extra data class for type byte 0x09.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type entry lookups, removals and constructors
/// use for this type; the class's full payload belongs to separate
/// rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue09 {
    pub value: u32,
}
impl ExtraDataValue09 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x12.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type entry lookups, removals and constructors
/// use for this type; the class's full payload belongs to separate
/// rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue12 {
    pub value: u32,
}
impl ExtraDataValue12 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x2D.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type entry lookups, removals and constructors
/// use for this type; the class's full payload belongs to separate
/// rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue2D {
    pub value: u32,
}
impl ExtraDataValue2D {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x3E.
/// Payload-less marker: the canon entry is the header alone (its
/// allocation is exactly the header size), so there is no payload
/// word at +0x0C and no dword projection for this type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraCannotWear;

/// Per-type extra data class for type byte 0x5E.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type entry lookups, removals and constructors
/// use for this type; the class's full payload belongs to separate
/// rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue5E {
    pub value: u32,
}
impl ExtraDataValue5E {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x60.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type entry lookups, removals and constructors
/// use for this type; the class's full payload belongs to separate
/// rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue60 {
    pub value: u32,
}
impl ExtraDataValue60 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x82.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type entry lookups, removals and constructors
/// use for this type; the class's full payload belongs to separate
/// rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue82 {
    pub value: u32,
}
impl ExtraDataValue82 {
    pub fn new(value: u32) -> Self { Self { value } }
}


/// Per-type extra data class for type byte 0x3A.
/// Partial model: only the payload dword at +0x0C is held, which is
/// the one word the by-type accessors use for this type; the class's
/// full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue3A {
    pub value: u32,
}
impl ExtraDataValue3A {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x43.
/// Partial model: only the payload dword at +0x0C is held, read as a
/// single-precision float by the by-type float getter; the class's
/// full payload belongs to separate rows of the same system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue43 {
    pub value: u32,
}
impl ExtraDataValue43 {
    pub fn new(value: u32) -> Self { Self { value } }
}

/// Per-type extra data class for type byte 0x7E (water zone map).
/// The payload is a key-to-count map plus the current-item
/// handle the update row maintains (zero when there is none).
/// The original storage is a fixed-bucket hash map; the bucket
/// layout is an internal storage detail, so the map is held
/// here as insertion-ordered key/count pairs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraWaterZoneMap {
    pub entries: Vec<(u32, u32)>,
    pub current: u32,
}
impl ExtraWaterZoneMap {
    pub fn new() -> Self { Self { entries: Vec::new(), current: 0 } }
}

/// One extra-data entry: a type byte plus its per-type payload.
#[derive(Clone, Debug, PartialEq)]
pub enum ExtraData {
    ExtraIntValue0C(ExtraIntValue0C),
    ExtraScript(ExtraScript),
    ExtraIntValue0E(ExtraIntValue0E),
    ExtraStartingPosition(ExtraStartingPosition),
    ExtraIntValue15(ExtraIntValue15),
    ExtraWorn(ExtraWorn),
    ExtraWornLeft(ExtraWornLeft),
    ExtraPackageStartLocation(ExtraPackageStartLocation),
    ExtraPackage(ExtraPackage),
    ExtraValue(ExtraValue),
    ExtraRunOncePacks(ExtraRunOncePacks),
    ExtraDataValue1C(ExtraDataValue1C),
    ExtraFollower(ExtraFollower),
    ExtraDataValue1E(ExtraDataValue1E),
    ExtraEnableParent(ExtraEnableParent),
    ExtraDataValue20(ExtraDataValue20),
    ExtraOwnership(ExtraOwnership),
    ExtraGlobal(ExtraGlobal),
    ExtraIntValue23(ExtraIntValue23),
    ExtraCount(ExtraCount),
    ExtraHealthPercentage(ExtraHealthPercentage),
    ExtraByteValue26(ExtraByteValue26),
    ExtraFloatValue27(ExtraFloatValue27),
    ExtraLock(ExtraLock),
    ExtraTeleport(ExtraTeleport),
    ExtraPair2E(ExtraPair2E),
    ExtraIntValue2F(ExtraIntValue2F),
    ExtraHealth(ExtraHealth),
    ExtraMultiBoundData(ExtraMultiBoundData),
    ExtraDataValue38(ExtraDataValue38),
    ExtraDataValue3B(ExtraDataValue3B),
    ExtraDataValue3C(ExtraDataValue3C),
    ExtraSavedHavokData(ExtraSavedHavokData),
    ExtraLastFinishedSequence(ExtraLastFinishedSequence),
    ExtraSavedAnimation(ExtraSavedAnimation),
    ExtraFloatValue43(ExtraFloatValue43),
    ExtraDataValue44(ExtraDataValue44),
    ExtraFriendHits(ExtraFriendHits),
    ExtraHeadingTarget(ExtraHeadingTarget),
    ExtraFloatValue48(ExtraFloatValue48),
    ExtraByteValue4A(ExtraByteValue4A),
    ExtraEditorRefMoveData(ExtraEditorRefMoveData),
    ExtraInfoGeneralTopic(ExtraInfoGeneralTopic),
    ExtraByteData(ExtraByteData),
    ExtraTriple4F(ExtraTriple4F),
    ExtraTriple7D(ExtraTriple7D),
    ExtraDataValue50(ExtraDataValue50),
    ExtraDataValue52(ExtraDataValue52),
    ExtraDataValue51(ExtraDataValue51),
    ExtraActivateRef(ExtraActivateRef),
    ExtraFloatValue54(ExtraFloatValue54),
    ExtraObject55(ExtraObject55),
    ExtraFloatValue56(ExtraFloatValue56),
    ExtraDecalRefs(ExtraDecalRefs),
    ExtraNavMeshPortal(ExtraNavMeshPortal),
    ExtraPair5B(ExtraPair5B),
    ExtraRadius(ExtraRadius),
    ExtraRadiation(ExtraRadiation),
    ExtraObject5F(ExtraObject5F),
    ExtraDataValue62(ExtraDataValue62),
    ExtraDataValue63(ExtraDataValue63),
    ExtraDataValue65(ExtraDataValue65),
    ExtraDataValue66(ExtraDataValue66),
    ExtraDataValue67(ExtraDataValue67),
    ExtraTimedValue(ExtraTimedValue),
    ExtraDataValue69(ExtraDataValue69),
    ExtraAmmo(ExtraAmmo),
    ExtraDataValue70(ExtraDataValue70),
    ExtraSayTopicInfoOnceADay(ExtraSayTopicInfoOnceADay),
    ExtraDataValue74(ExtraDataValue74),
    ExtraDataValue75(ExtraDataValue75),
    ExtraRoom(ExtraRoom),
    ExtraIgnoredBySandbox(ExtraIgnoredBySandbox),
    ExtraDataValue81(ExtraDataValue81),
    ExtraWeaponIdleSound(ExtraWeaponIdleSound),
    ExtraItemList84(ExtraItemList84),
    ExtraTriple86(ExtraTriple86),
    ExtraTriple87(ExtraTriple87),
    ExtraTriple8A(ExtraTriple8A),
    ExtraDataValue88(ExtraDataValue88),
    ExtraDataValue89(ExtraDataValue89),
    ExtraObject8B(ExtraObject8B),
    ExtraDataValue8C(ExtraDataValue8C),
    ExtraDataValue03(ExtraDataValue03),
    ExtraRegionList(ExtraRegionList),
    ExtraCellMusicType(ExtraCellMusicType),
    ExtraCellClimate(ExtraCellClimate),
    ExtraDataValue13(ExtraDataValue13),
    ExtraRagDollData(ExtraRagDollData),
    ExtraCharge(ExtraCharge),
    ExtraMapMarkerData(ExtraMapMarkerData),
    ExtraByteValue31(ExtraByteValue31),
    ExtraEnableParentRef(ExtraEnableParentRef),
    ExtraPoison(ExtraPoison),
    ExtraCellImageSpace(ExtraCellImageSpace),
    ExtraPrimitive(ExtraPrimitive),
    ExtraPatrolRefData(ExtraPatrolRefData),
    ExtraOcclusionPlane(ExtraOcclusionPlane),
    ExtraDataValue72(ExtraDataValue72),
    ExtraRoomData(ExtraRoomData),
    ExtraDataValue76(ExtraDataValue76),
    ExtraPortalRefData(ExtraPortalRefData),
    ExtraHealthPerc(ExtraHealthPerc),
    ExtraLitWaterRefs(ExtraLitWaterRefs),
    ExtraDataValue05(ExtraDataValue05),
    ExtraEditorID(ExtraEditorID),
    ExtraDataValue0B(ExtraDataValue0B),
    ExtraDataValue10(ExtraDataValue10),
    ExtraDataValue29(ExtraDataValue29),
    ExtraPlayerCrimeList(ExtraPlayerCrimeList),
    ExtraDataValue40(ExtraDataValue40),
    ExtraDataValue49(ExtraDataValue49),
    ExtraDataValue61(ExtraDataValue61),
    ExtraDataValue6C(ExtraDataValue6C),
    ExtraDataValue78(ExtraDataValue78),
    ExtraDataValue09(ExtraDataValue09),
    ExtraDataValue12(ExtraDataValue12),
    ExtraDataValue2D(ExtraDataValue2D),
    ExtraCannotWear(ExtraCannotWear),
    ExtraDataValue5E(ExtraDataValue5E),
    ExtraDataValue60(ExtraDataValue60),
    ExtraDataValue82(ExtraDataValue82),
    ExtraDataValue3A(ExtraDataValue3A),
    ExtraDataValue43(ExtraDataValue43),
    ExtraWaterZoneMap(ExtraWaterZoneMap),
    ExtraGuardedRefData(ExtraGuardedRefData),
    ExtraCell3D(ExtraCell3D),
    ExtraHavok(ExtraHavok),
    ExtraCellCanopyShadowMask(ExtraCellCanopyShadowMask),
}

impl ExtraData {
    /// The type byte installed by the class constructor.
    pub fn type_id(&self) -> u8 {
        match self {
            ExtraData::ExtraIntValue0C(_) => 0x0C,
            ExtraData::ExtraScript(_) => 0x0D,
            ExtraData::ExtraIntValue0E(_) => 0x0E,
            ExtraData::ExtraStartingPosition(_) => 0x0F,
            ExtraData::ExtraIntValue15(_) => 0x15,
            ExtraData::ExtraWorn(_) => 0x16,
            ExtraData::ExtraWornLeft(_) => 0x17,
            ExtraData::ExtraPackageStartLocation(_) => 0x18,
            ExtraData::ExtraPackage(_) => 0x19,
            ExtraData::ExtraValue(_) => 0x1A,
            ExtraData::ExtraRunOncePacks(_) => 0x1B,
            ExtraData::ExtraDataValue1C(_) => 0x1C,
            ExtraData::ExtraFollower(_) => 0x1D,
            ExtraData::ExtraDataValue1E(_) => 0x1E,
            ExtraData::ExtraEnableParent(_) => 0x1F,
            ExtraData::ExtraDataValue20(_) => 0x20,
            ExtraData::ExtraOwnership(_) => 0x21,
            ExtraData::ExtraGlobal(_) => 0x22,
            ExtraData::ExtraIntValue23(_) => 0x23,
            ExtraData::ExtraCount(_) => 0x24,
            ExtraData::ExtraHealthPercentage(_) => 0x25,
            ExtraData::ExtraByteValue26(_) => 0x26,
            ExtraData::ExtraFloatValue27(_) => 0x27,
            ExtraData::ExtraLock(_) => 0x2A,
            ExtraData::ExtraTeleport(_) => 0x2B,
            ExtraData::ExtraPair2E(_) => 0x2E,
            ExtraData::ExtraIntValue2F(_) => 0x2F,
            ExtraData::ExtraHealth(_) => 0x30,
            ExtraData::ExtraMultiBoundData(_) => 0x39,
            ExtraData::ExtraDataValue38(_) => 0x38,
            ExtraData::ExtraDataValue3B(_) => 0x3B,
            ExtraData::ExtraDataValue3C(_) => 0x3C,
            ExtraData::ExtraSavedHavokData(_) => 0x3D,
            ExtraData::ExtraLastFinishedSequence(_) => 0x41,
            ExtraData::ExtraSavedAnimation(_) => 0x42,
            ExtraData::ExtraFloatValue43(_) => 0x43,
            ExtraData::ExtraDataValue44(_) => 0x44,
            ExtraData::ExtraFriendHits(_) => 0x45,
            ExtraData::ExtraHeadingTarget(_) => 0x46,
            ExtraData::ExtraFloatValue48(_) => 0x48,
            ExtraData::ExtraByteValue4A(_) => 0x4A,
            ExtraData::ExtraEditorRefMoveData(_) => 0x4C,
            ExtraData::ExtraInfoGeneralTopic(_) => 0x4D,
            ExtraData::ExtraByteData(_) => 0x4E,
            ExtraData::ExtraTriple4F(_) => 0x4F,
            ExtraData::ExtraTriple7D(_) => 0x7D,
            ExtraData::ExtraDataValue50(_) => 0x50,
            ExtraData::ExtraDataValue52(_) => 0x52,
            ExtraData::ExtraDataValue51(_) => 0x51,
            ExtraData::ExtraActivateRef(_) => 0x53,
            ExtraData::ExtraFloatValue54(_) => 0x54,
            ExtraData::ExtraObject55(_) => 0x55,
            ExtraData::ExtraFloatValue56(_) => 0x56,
            ExtraData::ExtraDecalRefs(_) => 0x57,
            ExtraData::ExtraNavMeshPortal(_) => 0x5A,
            ExtraData::ExtraPair5B(_) => 0x5B,
            ExtraData::ExtraRadius(_) => 0x5C,
            ExtraData::ExtraRadiation(_) => 0x5D,
            ExtraData::ExtraObject5F(_) => 0x5F,
            ExtraData::ExtraDataValue62(_) => 0x62,
            ExtraData::ExtraDataValue63(_) => 0x63,
            ExtraData::ExtraDataValue65(_) => 0x65,
            ExtraData::ExtraDataValue66(_) => 0x66,
            ExtraData::ExtraDataValue67(_) => 0x67,
            ExtraData::ExtraTimedValue(_) => 0x68,
            ExtraData::ExtraDataValue69(_) => 0x69,
            ExtraData::ExtraAmmo(_) => 0x6E,
            ExtraData::ExtraDataValue70(_) => 0x70,
            ExtraData::ExtraSayTopicInfoOnceADay(_) => 0x73,
            ExtraData::ExtraDataValue74(_) => 0x74,
            ExtraData::ExtraDataValue75(_) => 0x75,
            ExtraData::ExtraRoom(_) => 0x79,
            ExtraData::ExtraIgnoredBySandbox(_) => 0x80,
            ExtraData::ExtraDataValue81(_) => 0x81,
            ExtraData::ExtraWeaponIdleSound(_) => 0x83,
            ExtraData::ExtraItemList84(_) => 0x84,
            ExtraData::ExtraTriple86(_) => 0x86,
            ExtraData::ExtraTriple87(_) => 0x87,
            ExtraData::ExtraTriple8A(_) => 0x8A,
            ExtraData::ExtraDataValue88(_) => 0x88,
            ExtraData::ExtraDataValue89(_) => 0x89,
            ExtraData::ExtraObject8B(_) => 0x8B,
            ExtraData::ExtraDataValue8C(_) => 0x8C,
            ExtraData::ExtraDataValue03(_) => 0x03,
            ExtraData::ExtraRegionList(_) => 0x04,
            ExtraData::ExtraCellMusicType(_) => 0x07,
            ExtraData::ExtraCellClimate(_) => 0x08,
            ExtraData::ExtraDataValue13(_) => 0x13,
            ExtraData::ExtraRagDollData(_) => 0x14,
            ExtraData::ExtraCharge(_) => 0x28,
            ExtraData::ExtraMapMarkerData(_) => 0x2C,
            ExtraData::ExtraByteValue31(_) => 0x31,
            ExtraData::ExtraEnableParentRef(_) => 0x37,
            ExtraData::ExtraPoison(_) => 0x3F,
            ExtraData::ExtraCellImageSpace(_) => 0x59,
            ExtraData::ExtraPrimitive(_) => 0x6B,
            ExtraData::ExtraPatrolRefData(_) => 0x6F,
            ExtraData::ExtraOcclusionPlane(_) => 0x71,
            ExtraData::ExtraDataValue72(_) => 0x72,
            ExtraData::ExtraRoomData(_) => 0x7B,
            ExtraData::ExtraDataValue76(_) => 0x76,
            ExtraData::ExtraPortalRefData(_) => 0x77,
            ExtraData::ExtraHealthPerc(_) => 0x7A,
            ExtraData::ExtraLitWaterRefs(_) => 0x85,
            ExtraData::ExtraDataValue05(_) => 0x05,
            ExtraData::ExtraEditorID(_) => 0x06,
            ExtraData::ExtraDataValue0B(_) => 0x0B,
            ExtraData::ExtraDataValue10(_) => 0x10,
            ExtraData::ExtraDataValue29(_) => 0x29,
            ExtraData::ExtraPlayerCrimeList(_) => 0x35,
            ExtraData::ExtraDataValue40(_) => 0x40,
            ExtraData::ExtraDataValue49(_) => 0x49,
            ExtraData::ExtraDataValue61(_) => 0x61,
            ExtraData::ExtraDataValue6C(_) => 0x6C,
            ExtraData::ExtraDataValue78(_) => 0x78,
            ExtraData::ExtraDataValue09(_) => 0x09,
            ExtraData::ExtraDataValue12(_) => 0x12,
            ExtraData::ExtraDataValue2D(_) => 0x2D,
            ExtraData::ExtraCannotWear(_) => 0x3E,
            ExtraData::ExtraDataValue5E(_) => 0x5E,
            ExtraData::ExtraDataValue60(_) => 0x60,
            ExtraData::ExtraDataValue82(_) => 0x82,
            ExtraData::ExtraDataValue3A(_) => 0x3A,
            ExtraData::ExtraDataValue43(_) => 0x43,
            ExtraData::ExtraWaterZoneMap(_) => 0x7E,
            ExtraData::ExtraGuardedRefData(_) => 0x7C,
            ExtraData::ExtraCell3D(_) => 0x02,
            ExtraData::ExtraHavok(_) => 0x01,
            ExtraData::ExtraCellCanopyShadowMask(_) => 0x0A,
        }
    }

    /// The payload dword at the given entry-relative byte offset,
    /// when this entry's class holds a dword field at that offset.
    /// Offsets are entry-relative: the payload starts at 0x0C, so
    /// 0x0C is the first payload dword, 0x10 the second and 0x14
    /// the third. Classes whose payload word at the offset is not
    /// a single dword field (a wider field, a composite object
    /// held inline, or text) return None, as do offsets past the
    /// class's dword fields.
    pub fn payload_dword_at(&self, byte_offset: usize) -> Option<u32> {
        match self {
            ExtraData::ExtraIntValue0C(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraScript(v) if matches!(byte_offset, 0xC | 0x10) => Some(match byte_offset {
                0xC => v.script,
                0x10 => v.script_data,
                _ => unreachable!(),
            }),
            ExtraData::ExtraIntValue15(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraPackage(v) if matches!(byte_offset, 0xC | 0x10 | 0x14) => Some(match byte_offset {
                0xC => v.package_data,
                0x10 => v.field_10 as u32,
                0x14 => v.field_14 as u32,
                _ => unreachable!(),
            }),
            ExtraData::ExtraValue(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraDataValue1C(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue1E(v) if byte_offset == 0xC => Some(v.data as u32),
            ExtraData::ExtraDataValue20(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraOwnership(v) if byte_offset == 0xC => Some(v.owner),
            ExtraData::ExtraGlobal(v) if byte_offset == 0xC => Some(v.global),
            ExtraData::ExtraIntValue23(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraPoison(v) if byte_offset == 0xC => Some(v.poison),
            ExtraData::ExtraHeadingTarget(v) if byte_offset == 0xC => Some(v.target),
            ExtraData::ExtraRagDollData(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraEnableParentRef(v) if byte_offset == 0xC => Some(v.reference),
            ExtraData::ExtraDataValue03(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue3B(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue3C(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraPair2E(v) if matches!(byte_offset, 0xC | 0x10) => Some(match byte_offset {
                0xC => v.first as u32,
                0x10 => v.second as u32,
                _ => unreachable!(),
            }),
            ExtraData::ExtraDataValue44(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraMapMarkerData(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue51(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraDataValue62(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraDataValue63(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraDataValue67(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue69(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraDataValue70(v) if byte_offset == 0xC => Some(v.data as u32),
            ExtraData::ExtraDataValue72(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraDataValue74(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraDataValue89(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraSavedHavokData(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraSavedAnimation(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraPrimitive(v) if byte_offset == 0xC => Some(v.primitive),
            ExtraData::ExtraPatrolRefData(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraPair5B(v) if byte_offset == 0xC => Some(v.first as u32),
            ExtraData::ExtraRoom(v) if byte_offset == 0xC => Some(v.room),
            ExtraData::ExtraDataValue05(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue0B(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue10(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue29(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue40(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue49(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue61(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue6C(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue09(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue12(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue2D(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue5E(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue60(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue82(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue38(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue52(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraIntValue0E(v) if matches!(byte_offset, 0xC | 0x10) => Some(match byte_offset {
                0xC => v.value,
                0x10 => v.field_10,
                _ => unreachable!(),
            }),
            ExtraData::ExtraRegionList(v) if byte_offset == 0xC => Some(v.region_list),
            ExtraData::ExtraCellMusicType(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraDataValue81(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraCellClimate(v) if byte_offset == 0xC => Some(v.climate),
            ExtraData::ExtraCellImageSpace(v) if byte_offset == 0xC => Some(v.image_space),
            ExtraData::ExtraDataValue8C(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue65(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue66(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraIntValue2F(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraMultiBoundData(v) if byte_offset == 0xC => Some(v.data),
            ExtraData::ExtraDataValue75(v) if byte_offset == 0xC => Some(v.value as u32),
            ExtraData::ExtraDataValue3A(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue43(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraCellCanopyShadowMask(v) if matches!(byte_offset, 0xC | 0x10) => Some(match byte_offset {
                0xC => v.state as u32,
                0x10 => v.texture,
                _ => unreachable!(),
            }),
            _ => None,
        }
    }

    /// The payload float at the given entry-relative byte offset,
    /// when this entry's class holds a float field at that offset.
    /// Offsets are entry-relative: the payload starts at 0x0C, so
    /// 0x0C is the first payload float. Classes whose payload word
    /// at the offset is not a single float field return None, as do
    /// offsets past the class's float fields. This projection is
    /// separate from `payload_dword_at` on purpose: these classes'
    /// payload words are floats, not dwords, and the dword
    /// projection keeps returning None for them.
    pub fn payload_float_at(&self, byte_offset: usize) -> Option<f32> {
        match self {
            ExtraData::ExtraHealthPercentage(v) if byte_offset == 0xC => Some(v.health),
            ExtraData::ExtraHealthPerc(v) if byte_offset == 0xC => Some(v.health_perc),
            ExtraData::ExtraFloatValue27(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraFloatValue43(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraCharge(v) if byte_offset == 0xC => Some(v.charge),
            ExtraData::ExtraHealth(v) if byte_offset == 0xC => Some(v.health),
            ExtraData::ExtraRadius(v) if byte_offset == 0xC => Some(v.radius),
            ExtraData::ExtraRadiation(v) if byte_offset == 0xC => Some(v.radiation),
            ExtraData::ExtraFloatValue56(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraFloatValue54(v) if byte_offset == 0x14 => Some(v.value),
            ExtraData::ExtraDataValue43(v) if byte_offset == 0xC => Some(f32::from_bits(v.value)),
            _ => None,
        }
    }

    /// Mutable access to the payload dword at the given entry-relative
    /// byte offset, when this entry's class holds a single mutable dword
    /// field at that offset. Only the field-address accessor family uses
    /// this projection, and only at offset 0x0C. Classes whose payload
    /// word at the offset is not a single dword field (a wider field, a
    /// composite object held inline, a float or signed value that would
    /// have to be lent by reference, or text) return None, as do offsets
    /// past the class's dword fields.
    pub fn payload_dword_mut(&mut self, byte_offset: usize) -> Option<&mut u32> {
        match self {
            ExtraData::ExtraTimedValue(v) if byte_offset == 0xC => Some(&mut v.timed.words[0]),
            ExtraData::ExtraDataValue65(v) if byte_offset == 0xC => Some(&mut v.value),
            ExtraData::ExtraDataValue66(v) if byte_offset == 0xC => Some(&mut v.value),
            ExtraData::ExtraDataValue38(v) if byte_offset == 0xC => Some(&mut v.value),
            ExtraData::ExtraDataValue52(v) if byte_offset == 0xC => Some(&mut v.value),
            _ => None,
        }
    }

    /// Store a value into the payload dword at the given entry-relative
    /// byte offset, for the classes the set-or-create setter family
    /// writes (all at offset 0x0C). Signed fields take the value
    /// bit-reinterpreted, the exact inverse of the `as u32` reads in
    /// `payload_dword_at`. Returns whether the entry held a dword slot
    /// at the offset.
    pub fn set_payload_dword_at(&mut self, byte_offset: usize, value: u32) -> bool {
        match self {
            ExtraData::ExtraEnableParentRef(v) if byte_offset == 0xC => { v.reference = value; true }
            ExtraData::ExtraDataValue03(v) if byte_offset == 0xC => { v.value = value; true }
            ExtraData::ExtraDataValue3B(v) if byte_offset == 0xC => { v.value = value; true }
            ExtraData::ExtraDataValue51(v) if byte_offset == 0xC => { v.data = value; true }
            ExtraData::ExtraDataValue3C(v) if byte_offset == 0xC => { v.value = value as i32; true }
            ExtraData::ExtraDataValue0B(v) if byte_offset == 0xC => { v.value = value; true }
            ExtraData::ExtraDataValue44(v) if byte_offset == 0xC => { v.value = value; true }
            ExtraData::ExtraDataValue74(v) if byte_offset == 0xC => { v.data = value; true }
            ExtraData::ExtraDataValue67(v) if byte_offset == 0xC => { v.value = value; true }
            ExtraData::ExtraDataValue63(v) if byte_offset == 0xC => { v.value = value as i32; true }
            ExtraData::ExtraScript(v) if byte_offset == 0xC => { v.script = value; true }
            ExtraData::ExtraScript(v) if byte_offset == 0x10 => { v.script_data = value; true }
            ExtraData::ExtraPackage(v) if byte_offset == 0x10 => { v.field_10 = value as i32; true }
            ExtraData::ExtraPackage(v) if byte_offset == 0x14 => { v.field_14 = value as i32; true }
            ExtraData::ExtraPoison(v) if byte_offset == 0xC => { v.poison = value; true }
            ExtraData::ExtraCellMusicType(v) if byte_offset == 0xC => { v.value = value as i32; true }
            ExtraData::ExtraDataValue81(v) if byte_offset == 0xC => { v.value = value; true }
            ExtraData::ExtraCellClimate(v) if byte_offset == 0xC => { v.climate = value; true }
            ExtraData::ExtraCellImageSpace(v) if byte_offset == 0xC => { v.image_space = value; true }
            ExtraData::ExtraOwnership(v) if byte_offset == 0xC => { v.owner = value; true }
            ExtraData::ExtraGlobal(v) if byte_offset == 0xC => { v.global = value; true }
            ExtraData::ExtraIntValue0C(v) if byte_offset == 0xC => { v.value = value as i32; true }
            ExtraData::ExtraRoom(v) if byte_offset == 0xC => { v.room = value; true }
            ExtraData::ExtraDataValue61(v) if byte_offset == 0xC => { v.value = value; true }
            ExtraData::ExtraSavedAnimation(v) if byte_offset == 0xC => { v.data = value; true }
            ExtraData::ExtraSavedHavokData(v) if byte_offset == 0xC => { v.data = value; true }
            ExtraData::ExtraValue(v) if byte_offset == 0xC => { v.value = value as i32; true }
            ExtraData::ExtraIntValue0E(v) if byte_offset == 0x10 => { v.field_10 = value; true }
            _ => false,
        }
    }

    /// The three-element payload of a sound entry, read as a unit:
    /// the dword at +0xC, the single byte at +0x10 (the low byte of
    /// the second payload word only) and the dword at +0x14, in that
    /// order. Entries of any other class hold no such triple and
    /// return None.
    pub fn triple(&self) -> Option<ExtraDataTriple> {
        match self {
            ExtraData::ExtraTriple4F(v) => Some(ExtraDataTriple { id: v.value, flag: v.flag, value: v.extra as u32 }),
            ExtraData::ExtraTriple7D(v) => Some(ExtraDataTriple { id: v.value, flag: v.flag, value: v.extra as u32 }),
            ExtraData::ExtraTriple86(v) => Some(ExtraDataTriple { id: v.value, flag: v.flag, value: v.extra as u32 }),
            ExtraData::ExtraTriple87(v) => Some(ExtraDataTriple { id: v.value, flag: v.flag, value: v.extra as u32 }),
            ExtraData::ExtraTriple8A(v) => Some(ExtraDataTriple { id: v.value, flag: v.flag, value: v.extra as u32 }),
            _ => None,
        }
    }

    /// Write a three-element payload into a sound entry in place:
    /// the first element into the dword at +0xC, the byte element as
    /// the single byte at +0x10, and the last element into the dword
    /// at +0x14. Returns whether the entry held a triple slot.
    pub fn set_triple(&mut self, triple: ExtraDataTriple) -> bool {
        match self {
            ExtraData::ExtraTriple4F(v) => { v.value = triple.id; v.flag = triple.flag; v.extra = triple.value as i32; true }
            ExtraData::ExtraTriple7D(v) => { v.value = triple.id; v.flag = triple.flag; v.extra = triple.value as i32; true }
            ExtraData::ExtraTriple86(v) => { v.value = triple.id; v.flag = triple.flag; v.extra = triple.value as i32; true }
            ExtraData::ExtraTriple87(v) => { v.value = triple.id; v.flag = triple.flag; v.extra = triple.value as i32; true }
            ExtraData::ExtraTriple8A(v) => { v.value = triple.id; v.flag = triple.flag; v.extra = triple.value as i32; true }
            _ => false,
        }
    }

    /// The payload byte at the given entry-relative byte offset,
    /// when this entry's class holds a single byte field at that
    /// offset. Offsets are entry-relative: the payload starts at
    /// 0x0C. Classes whose payload byte at the offset is not a
    /// single byte field (a byte modelled at a narrower width, a
    /// wider field, or a composite object held inline) return None.
    pub fn payload_byte_at(&self, byte_offset: usize) -> Option<u8> {
        match self {
            ExtraData::ExtraByteValue26(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraByteValue31(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraIntValue0E(v) if byte_offset == 0xC => Some(v.value as u8),
            ExtraData::ExtraByteValue4A(v) if byte_offset == 0xC => Some(v.value),
            ExtraData::ExtraDataValue50(v) if byte_offset == 0xD => Some(v.field_0d),
            ExtraData::ExtraEnableParentRef(v) if byte_offset == 0x10 => Some(v.flags),
            _ => None,
        }
    }

    /// The payload bytes in entry order, starting at the given
    /// entry-relative byte offset, for the classes whose payload is
    /// a fixed sequence of words compared as a byte range. Only the
    /// first payload position (offset 0x0C) is exposed, and a count
    /// past the class's payload width returns None. Float fields
    /// contribute their bit patterns in little-endian order, so the
    /// returned bytes are the exact bytes a memory comparison over
    /// the payload would read. Every other class returns None.
    pub fn payload_byte_range(&self, byte_offset: usize, byte_count: usize) -> Option<Vec<u8>> {
        match self {
            ExtraData::ExtraStartingPosition(v) if byte_offset == 0xC && byte_count <= 24 => {
                let mut bytes = Vec::with_capacity(byte_count);
                for field in v.rotation.iter().chain(v.position.iter()) {
                    bytes.extend_from_slice(&field.to_bits().to_le_bytes());
                }
                bytes.truncate(byte_count);
                Some(bytes)
            }
            ExtraData::ExtraPackageStartLocation(v) if byte_offset == 0xC && byte_count <= 20 => {
                let mut bytes = Vec::with_capacity(byte_count);
                bytes.extend_from_slice(&v.location.to_le_bytes());
                for field in v.position.iter() {
                    bytes.extend_from_slice(&field.to_bits().to_le_bytes());
                }
                bytes.extend_from_slice(&v.z_angle.to_bits().to_le_bytes());
                bytes.truncate(byte_count);
                Some(bytes)
            }
            ExtraData::ExtraTimedValue(v) if byte_offset == 0xC && byte_count <= 16 => {
                let mut bytes = Vec::with_capacity(byte_count);
                for word in v.timed.words.iter() {
                    bytes.extend_from_slice(&word.to_le_bytes());
                }
                bytes.truncate(byte_count);
                Some(bytes)
            }
            _ => None,
        }
    }

    /// Shared reference to the payload dword at the given
    /// Read the three-dword window of a starting-position entry
    /// selected by its first payload dword: window 0 is the
    /// rotation triple, window 3 is the position triple. Each
    /// element is the bit pattern of the stored float. Any other
    /// entry kind reads as all zeros; the list rows that use this
    /// helper only call it on a starting-position entry they have
    /// already found or created.
    fn triple_window(&self, first_dword: usize) -> [u32; 3] {
        match self {
            ExtraData::ExtraStartingPosition(v) => {
                let fields = if first_dword == 0 { &v.rotation } else { &v.position };
                [fields[0].to_bits(), fields[1].to_bits(), fields[2].to_bits()]
            }
            _ => [0, 0, 0],
        }
    }

    /// Store a three-dword window into a starting-position entry:
    /// window 0 writes the rotation triple, window 3 writes the
    /// position triple, each element bit-reinterpreted as a float.
    /// The other window is untouched. Any other entry kind is
    /// left unchanged.
    fn set_triple_window(&mut self, first_dword: usize, value: [u32; 3]) {
        if let ExtraData::ExtraStartingPosition(v) = self {
            let fields = if first_dword == 0 { &mut v.rotation } else { &mut v.position };
            fields[0] = f32::from_bits(value[0]);
            fields[1] = f32::from_bits(value[1]);
            fields[2] = f32::from_bits(value[2]);
        }
    }

    /// entry-relative byte offset, for the classes whose payload
    /// address the by-type address getters return (at offset 0x0C,
    /// except the canopy shadow mask, whose handed-out address is
    /// its rectangle region at 0x14). Classes whose entry word at
    /// the offset is a pointer
    /// to a separately held object expose no such reference: the
    /// pointer itself is not a payload dword of this model. The
    /// water-zone map is the one exception: its payload is the
    /// map object itself, and the reference lends the entry's
    /// stored current-item word, the only scalar word the
    /// modelled map holds, so the address getter still reports
    /// Some exactly when the entry is present.
    pub fn payload_dword_ref(&self, byte_offset: usize) -> Option<&u32> {
        match self {
            ExtraData::ExtraPackageStartLocation(v) if byte_offset == 0xC => Some(&v.location),
            ExtraData::ExtraWaterZoneMap(v) if byte_offset == 0xC => Some(&v.current),
            ExtraData::ExtraDataValue3A(v) if byte_offset == 0xC => Some(&v.value),
            ExtraData::ExtraCellCanopyShadowMask(v) if byte_offset == 0x14 => Some(&v.rect[0]),
            _ => None,
        }
    }

    /// Store a byte into the payload byte field at the given
    /// entry-relative byte offset, for the classes the byte setter
    /// family writes. Returns whether the entry held a byte slot
    /// at the offset. Classes whose payload byte at the offset is
    /// modelled at a narrower width have no arm here.
    pub fn set_payload_byte_at(&mut self, byte_offset: usize, value: u8) -> bool {
        match self {
            ExtraData::ExtraByteValue26(v) if byte_offset == 0xC => { v.value = value; true }
            ExtraData::ExtraByteData(v) if byte_offset == 0xC => { v.value = value; true }
            ExtraData::ExtraIntValue0E(v) if byte_offset == 0xC => { v.value = (v.value & !0xFF) | value as u32; true }
            ExtraData::ExtraIntValue2F(v) if byte_offset == 0x10 => { v.flag = value; true }
            ExtraData::ExtraEnableParentRef(v) if byte_offset == 0x10 => { v.flags = value; true }
            _ => false,
        }
    }

    /// Store a float into the payload float field at the given
    /// entry-relative byte offset, for the classes the float
    /// set-or-create setter family writes (all at offset 0x0C).
    /// Returns whether the entry held a float slot at the offset.
    pub fn set_payload_float_at(&mut self, byte_offset: usize, value: f32) -> bool {
        match self {
            ExtraData::ExtraRadius(v) if byte_offset == 0xC => { v.radius = value; true }
            ExtraData::ExtraRadiation(v) if byte_offset == 0xC => { v.radiation = value; true }
            ExtraData::ExtraFloatValue54(v) if byte_offset == 0x14 => { v.value = value; true }
            _ => false,
        }
    }
    /// Base comparison: a missing other entry differs, and entries of
    /// different type bytes differ; otherwise the per-type comparator runs.
    pub fn is_not_equal(&self, other: Option<&ExtraData>) -> bool {
        let other = match other { None => return true, Some(o) => o };
        if self.type_id() != other.type_id() { return true; }
        match (self, other) {
            (ExtraData::ExtraIntValue0C(a), ExtraData::ExtraIntValue0C(b)) => a != b,
            (ExtraData::ExtraScript(a), ExtraData::ExtraScript(b)) => a.script != b.script,
            // The action comparator compares only the action byte at
            // +0x0C, not the trailing field.
            (ExtraData::ExtraIntValue0E(a), ExtraData::ExtraIntValue0E(b)) => {
                (a.value as u8) != (b.value as u8)
            }
            (ExtraData::ExtraStartingPosition(a), ExtraData::ExtraStartingPosition(b)) => a != b,
            (ExtraData::ExtraIntValue15(a), ExtraData::ExtraIntValue15(b)) => a != b,
            (ExtraData::ExtraWorn(_), ExtraData::ExtraWorn(_)) => false,
            (ExtraData::ExtraWornLeft(_), ExtraData::ExtraWornLeft(_)) => false,
            (ExtraData::ExtraPackageStartLocation(a), ExtraData::ExtraPackageStartLocation(b)) => a != b,
            (ExtraData::ExtraPackage(a), ExtraData::ExtraPackage(b)) => a != b,
            (ExtraData::ExtraValue(a), ExtraData::ExtraValue(b)) => a != b,
            (ExtraData::ExtraRunOncePacks(a), ExtraData::ExtraRunOncePacks(b)) => a != b,
            (ExtraData::ExtraDataValue1C(a), ExtraData::ExtraDataValue1C(b)) => a != b,
            (ExtraData::ExtraFollower(a), ExtraData::ExtraFollower(b)) => a != b,
            (ExtraData::ExtraDataValue1E(a), ExtraData::ExtraDataValue1E(b)) => a != b,
            (ExtraData::ExtraEnableParent(_), ExtraData::ExtraEnableParent(_)) => false,
            (ExtraData::ExtraDataValue20(a), ExtraData::ExtraDataValue20(b)) => a != b,
            (ExtraData::ExtraOwnership(a), ExtraData::ExtraOwnership(b)) => a.owner != b.owner,
            (ExtraData::ExtraGlobal(a), ExtraData::ExtraGlobal(b)) => a.global != b.global,
            (ExtraData::ExtraIntValue23(a), ExtraData::ExtraIntValue23(b)) => a != b,
            (ExtraData::ExtraCount(a), ExtraData::ExtraCount(b)) => a.count != b.count,
            (ExtraData::ExtraHealthPercentage(a), ExtraData::ExtraHealthPercentage(b)) => a.health != b.health,
            (ExtraData::ExtraByteValue26(a), ExtraData::ExtraByteValue26(b)) => a != b,
            (ExtraData::ExtraFloatValue27(a), ExtraData::ExtraFloatValue27(b)) => a != b,
            (ExtraData::ExtraLock(a), ExtraData::ExtraLock(b)) => {
                a.data.is_not_equal_categorized(&b.data)
            }
            (ExtraData::ExtraTeleport(a), ExtraData::ExtraTeleport(b)) => a != b,
            (ExtraData::ExtraPair2E(a), ExtraData::ExtraPair2E(b)) => a != b,
            (ExtraData::ExtraIntValue2F(a), ExtraData::ExtraIntValue2F(b)) => a != b,
            (ExtraData::ExtraHealth(a), ExtraData::ExtraHealth(b)) => a.health != b.health,
            (ExtraData::ExtraMultiBoundData(a), ExtraData::ExtraMultiBoundData(b)) => a != b,
            (ExtraData::ExtraDataValue3B(a), ExtraData::ExtraDataValue3B(b)) => a != b,
            (ExtraData::ExtraDataValue3C(a), ExtraData::ExtraDataValue3C(b)) => a != b,
            (ExtraData::ExtraSavedHavokData(a), ExtraData::ExtraSavedHavokData(b)) => a != b,
            (ExtraData::ExtraLastFinishedSequence(a), ExtraData::ExtraLastFinishedSequence(b)) => a.sequence != b.sequence,
            (ExtraData::ExtraSavedAnimation(a), ExtraData::ExtraSavedAnimation(b)) => a != b,
            (ExtraData::ExtraFloatValue43(a), ExtraData::ExtraFloatValue43(b)) => a != b,
            (ExtraData::ExtraDataValue44(a), ExtraData::ExtraDataValue44(b)) => a != b,
            (ExtraData::ExtraFriendHits(_), ExtraData::ExtraFriendHits(_)) => false,
            (ExtraData::ExtraHeadingTarget(a), ExtraData::ExtraHeadingTarget(b)) => a != b,
            (ExtraData::ExtraFloatValue48(a), ExtraData::ExtraFloatValue48(b)) => a != b,
            (ExtraData::ExtraByteValue4A(a), ExtraData::ExtraByteValue4A(b)) => a != b,
            (ExtraData::ExtraEditorRefMoveData(a), ExtraData::ExtraEditorRefMoveData(b)) => a != b,
            (ExtraData::ExtraInfoGeneralTopic(a), ExtraData::ExtraInfoGeneralTopic(b)) => a != b,
            (ExtraData::ExtraByteData(a), ExtraData::ExtraByteData(b)) => a != b,
            (ExtraData::ExtraTriple4F(a), ExtraData::ExtraTriple4F(b)) => a != b,
            (ExtraData::ExtraTriple7D(a), ExtraData::ExtraTriple7D(b)) => a != b,
            (ExtraData::ExtraDataValue50(a), ExtraData::ExtraDataValue50(b)) => a != b,
            (ExtraData::ExtraDataValue51(a), ExtraData::ExtraDataValue51(b)) => a != b,
            (ExtraData::ExtraActivateRef(_), ExtraData::ExtraActivateRef(_)) => false,
            (ExtraData::ExtraFloatValue54(a), ExtraData::ExtraFloatValue54(b)) => a != b,
            (ExtraData::ExtraObject55(_), ExtraData::ExtraObject55(_)) => false,
            (ExtraData::ExtraFloatValue56(a), ExtraData::ExtraFloatValue56(b)) => a != b,
            (ExtraData::ExtraDecalRefs(a), ExtraData::ExtraDecalRefs(b)) => a != b,
            (ExtraData::ExtraNavMeshPortal(a), ExtraData::ExtraNavMeshPortal(b)) => a != b,
            (ExtraData::ExtraPair5B(a), ExtraData::ExtraPair5B(b)) => a != b,
            (ExtraData::ExtraRadius(a), ExtraData::ExtraRadius(b)) => a.radius != b.radius,
            (ExtraData::ExtraRadiation(a), ExtraData::ExtraRadiation(b)) => a != b,
            (ExtraData::ExtraObject5F(_), ExtraData::ExtraObject5F(_)) => false,
            (ExtraData::ExtraDataValue62(a), ExtraData::ExtraDataValue62(b)) => a != b,
            (ExtraData::ExtraDataValue63(a), ExtraData::ExtraDataValue63(b)) => a != b,
            (ExtraData::ExtraDataValue65(a), ExtraData::ExtraDataValue65(b)) => a != b,
            (ExtraData::ExtraDataValue66(a), ExtraData::ExtraDataValue66(b)) => a != b,
            (ExtraData::ExtraDataValue67(a), ExtraData::ExtraDataValue67(b)) => a != b,
            (ExtraData::ExtraTimedValue(a), ExtraData::ExtraTimedValue(b)) => a != b,
            (ExtraData::ExtraDataValue69(a), ExtraData::ExtraDataValue69(b)) => a != b,
            (ExtraData::ExtraAmmo(a), ExtraData::ExtraAmmo(b)) => a != b,
            (ExtraData::ExtraDataValue70(a), ExtraData::ExtraDataValue70(b)) => a != b,
            (ExtraData::ExtraSayTopicInfoOnceADay(a), ExtraData::ExtraSayTopicInfoOnceADay(b)) => a != b,
            (ExtraData::ExtraDataValue74(a), ExtraData::ExtraDataValue74(b)) => a != b,
            (ExtraData::ExtraDataValue75(a), ExtraData::ExtraDataValue75(b)) => a != b,
            (ExtraData::ExtraRoom(a), ExtraData::ExtraRoom(b)) => a != b,
            (ExtraData::ExtraIgnoredBySandbox(_), ExtraData::ExtraIgnoredBySandbox(_)) => false,
            (ExtraData::ExtraDataValue81(a), ExtraData::ExtraDataValue81(b)) => a != b,
            (ExtraData::ExtraWeaponIdleSound(a), ExtraData::ExtraWeaponIdleSound(b)) => a != b,
            (ExtraData::ExtraItemList84(a), ExtraData::ExtraItemList84(b)) => a != b,
            (ExtraData::ExtraTriple86(a), ExtraData::ExtraTriple86(b)) => a != b,
            (ExtraData::ExtraTriple87(a), ExtraData::ExtraTriple87(b)) => a != b,
            (ExtraData::ExtraTriple8A(a), ExtraData::ExtraTriple8A(b)) => a != b,
            (ExtraData::ExtraDataValue88(a), ExtraData::ExtraDataValue88(b)) => a != b,
            (ExtraData::ExtraDataValue89(a), ExtraData::ExtraDataValue89(b)) => a != b,
            (ExtraData::ExtraObject8B(_), ExtraData::ExtraObject8B(_)) => false,
            // The impact-swap comparator: both handles null compares
            // equal, exactly one null differs, and two non-null handles
            // delegate to the impact data's own comparison in canon;
            // in this handle model distinct handles differ.
            (ExtraData::ExtraDataValue8C(a), ExtraData::ExtraDataValue8C(b)) => {
                match (a.value, b.value) {
                    (0, 0) => false,
                    (0, _) | (_, 0) => true,
                    _ => a.value != b.value,
                }
            }
            (ExtraData::ExtraDataValue03(a), ExtraData::ExtraDataValue03(b)) => a.value != b.value,
            (ExtraData::ExtraRegionList(a), ExtraData::ExtraRegionList(b)) => a != b,
            (ExtraData::ExtraCellMusicType(a), ExtraData::ExtraCellMusicType(b)) => a.value != b.value,
            (ExtraData::ExtraCellClimate(a), ExtraData::ExtraCellClimate(b)) => a.climate != b.climate,
            (ExtraData::ExtraDataValue13(a), ExtraData::ExtraDataValue13(b)) => a != b,
            (ExtraData::ExtraRagDollData(a), ExtraData::ExtraRagDollData(b)) => {
                match (a.data, b.data) {
                    (0, 0) => false,
                    (0, _) | (_, 0) => true,
                    _ => a.data != b.data,
                }
            }
            (ExtraData::ExtraCharge(a), ExtraData::ExtraCharge(b)) => a.charge != b.charge,
            (ExtraData::ExtraMapMarkerData(a), ExtraData::ExtraMapMarkerData(b)) => a != b,
            (ExtraData::ExtraByteValue31(a), ExtraData::ExtraByteValue31(b)) => a != b,
            (ExtraData::ExtraEnableParentRef(a), ExtraData::ExtraEnableParentRef(b)) => a != b,
            (ExtraData::ExtraPoison(a), ExtraData::ExtraPoison(b)) => a.poison != b.poison,
            (ExtraData::ExtraCellImageSpace(a), ExtraData::ExtraCellImageSpace(b)) => {
                a.image_space != b.image_space
            }
            (ExtraData::ExtraPrimitive(a), ExtraData::ExtraPrimitive(b)) => a != b,
            (ExtraData::ExtraPatrolRefData(a), ExtraData::ExtraPatrolRefData(b)) => a != b,
            (ExtraData::ExtraOcclusionPlane(a), ExtraData::ExtraOcclusionPlane(b)) => a != b,
            (ExtraData::ExtraDataValue72(a), ExtraData::ExtraDataValue72(b)) => a != b,
            (ExtraData::ExtraRoomData(a), ExtraData::ExtraRoomData(b)) => a != b,
            (ExtraData::ExtraDataValue76(a), ExtraData::ExtraDataValue76(b)) => a != b,
            (ExtraData::ExtraPortalRefData(a), ExtraData::ExtraPortalRefData(b)) => a != b,
            (ExtraData::ExtraHealthPerc(a), ExtraData::ExtraHealthPerc(b)) => {
                a.health_perc != b.health_perc
            }
            (ExtraData::ExtraLitWaterRefs(a), ExtraData::ExtraLitWaterRefs(b)) => {
                if a.refs.len() != b.refs.len() {
                    true
                } else {
                    b.refs.iter().any(|r| !a.refs.contains(r))
                }
            }
            (ExtraData::ExtraDataValue05(a), ExtraData::ExtraDataValue05(b)) => a != b,
            (ExtraData::ExtraDataValue0B(a), ExtraData::ExtraDataValue0B(b)) => a != b,
            (ExtraData::ExtraDataValue10(a), ExtraData::ExtraDataValue10(b)) => a != b,
            (ExtraData::ExtraDataValue29(a), ExtraData::ExtraDataValue29(b)) => a != b,
            (ExtraData::ExtraPlayerCrimeList(a), ExtraData::ExtraPlayerCrimeList(b)) => a != b,
            (ExtraData::ExtraDataValue40(a), ExtraData::ExtraDataValue40(b)) => a != b,
            (ExtraData::ExtraDataValue49(a), ExtraData::ExtraDataValue49(b)) => a != b,
            (ExtraData::ExtraDataValue61(a), ExtraData::ExtraDataValue61(b)) => a != b,
            (ExtraData::ExtraDataValue6C(a), ExtraData::ExtraDataValue6C(b)) => a != b,
            (ExtraData::ExtraDataValue78(a), ExtraData::ExtraDataValue78(b)) => a != b,
            (ExtraData::ExtraDataValue09(a), ExtraData::ExtraDataValue09(b)) => a != b,
            (ExtraData::ExtraDataValue12(a), ExtraData::ExtraDataValue12(b)) => a != b,
            (ExtraData::ExtraDataValue2D(a), ExtraData::ExtraDataValue2D(b)) => a != b,
            (ExtraData::ExtraCannotWear(_), ExtraData::ExtraCannotWear(_)) => false,
            (ExtraData::ExtraDataValue5E(a), ExtraData::ExtraDataValue5E(b)) => a != b,
            (ExtraData::ExtraDataValue60(a), ExtraData::ExtraDataValue60(b)) => a != b,
            (ExtraData::ExtraDataValue82(a), ExtraData::ExtraDataValue82(b)) => a != b,
            (ExtraData::ExtraDataValue3A(a), ExtraData::ExtraDataValue3A(b)) => a != b,
            (ExtraData::ExtraDataValue43(a), ExtraData::ExtraDataValue43(b)) => a != b,
            (ExtraData::ExtraWaterZoneMap(a), ExtraData::ExtraWaterZoneMap(b)) => a != b,
            (ExtraData::ExtraGuardedRefData(a), ExtraData::ExtraGuardedRefData(b)) => a != b,
            (ExtraData::ExtraCell3D(a), ExtraData::ExtraCell3D(b)) => a != b,
            (ExtraData::ExtraHavok(a), ExtraData::ExtraHavok(b)) => a != b,
            (ExtraData::ExtraCellCanopyShadowMask(a), ExtraData::ExtraCellCanopyShadowMask(b)) => a != b,
            (ExtraData::ExtraEditorID(a), ExtraData::ExtraEditorID(b)) => a != b,
            (ExtraData::ExtraDataValue38(a), ExtraData::ExtraDataValue38(b)) => a != b,
            (ExtraData::ExtraDataValue52(a), ExtraData::ExtraDataValue52(b)) => a != b,
            _ => true,
        }
    }

    /// The cast step of the cast-compare family: it succeeds only
    /// when the other entry is present and its type byte is exactly
    /// the kind's type byte, and yields the entry itself. A missing
    /// entry, or an entry of any other kind, fails the cast.
    fn cast_to_kind<'a>(other: Option<&'a ExtraData>, kind_type: u8) -> Option<&'a ExtraData> {
        match other {
            Some(e) if e.type_id() == kind_type => Some(e),
            _ => None,
        }
    }

    /// The base comparison of the cast-compare family, always run
    /// on the original (uncast) argument: a missing entry differs,
    /// otherwise the two entries' type bytes are compared for
    /// inequality. Nothing else is compared at this step.
    pub fn base_differs(&self, other: Option<&ExtraData>) -> bool {
        match other {
            None => true,
            Some(e) => self.type_id() != e.type_id(),
        }
    }

    /// The cast-compare sequence for the kinds whose payload word
    /// is a dword: cast the other entry to the kind (a failed cast
    /// differs), run the base comparison on the original argument
    /// (a difference differs), then compare the payload dword at
    /// +0x0C in full, all 32 bits. The steps run in exactly this
    /// order; the sequence is deliberately not collapsed into the
    /// generic per-type comparison, which has no cast step and so
    /// would report equality for two entries that share a type
    /// other than the kind's.
    fn differs_from_kind_dword(&self, other: Option<&ExtraData>, kind_type: u8) -> bool {
        let cast = match Self::cast_to_kind(other, kind_type) {
            Some(e) => e,
            None => return true,
        };
        if self.base_differs(other) {
            return true;
        }
        self.payload_dword_at(0xC) != cast.payload_dword_at(0xC)
    }

    /// The cast-compare sequence for the kinds whose payload word
    /// is a float: cast, then the base comparison on the original
    /// argument, then the payload float at +0x0C under the
    /// unordered float comparison. The entries differ unless the
    /// floats are ordered-equal: a NaN on either side differs (even
    /// when both NaN bit patterns are identical), while +0.0 and
    /// -0.0 compare equal. This is exactly the behaviour of the
    /// Rust `f32` inequality operator, and deliberately not a
    /// bit-pattern comparison.
    fn differs_from_kind_float(&self, other: Option<&ExtraData>, kind_type: u8) -> bool {
        let cast = match Self::cast_to_kind(other, kind_type) {
            Some(e) => e,
            None => return true,
        };
        if self.base_differs(other) {
            return true;
        }
        self.payload_float_at(0xC) != cast.payload_float_at(0xC)
    }

    /// The direct cast-compare sequence: cast the other entry to
    /// the kind (a failed cast differs), then compare only the
    /// payload dword at +0xC in full, all 32 bits. There is NO base
    /// comparison step, so this entry's own type byte has no effect
    /// on the result.
    fn differs_from_kind_dword_direct(&self, other: Option<&ExtraData>, kind_type: u8) -> bool {
        let cast = match Self::cast_to_kind(other, kind_type) {
            Some(e) => e,
            None => return true,
        };
        self.payload_dword_at(0xC) != cast.payload_dword_at(0xC)
    }

    /// The cast-compare sequence for the kinds whose payload is a
    /// single byte: cast the other entry to the kind (a failed cast
    /// differs), run the base comparison on the original argument
    /// (a difference differs), then compare only the payload byte
    /// at +0x0C. The remaining bytes of the payload word, and any
    /// later payload fields, have no effect on the result; this
    /// sequence is deliberately not the dword sequence, which would
    /// report a difference whenever any of those other bytes
    /// differ.
    fn differs_from_kind_byte(&self, other: Option<&ExtraData>, kind_type: u8) -> bool {
        let cast = match Self::cast_to_kind(other, kind_type) {
            Some(e) => e,
            None => return true,
        };
        if self.base_differs(other) {
            return true;
        }
        self.payload_byte_at(0xC) != cast.payload_byte_at(0xC)
    }

    /// The cast-compare sequence for the kinds whose payload is a
    /// fixed byte range: cast the other entry to the kind (a failed
    /// cast differs), run the base comparison on the original
    /// argument (a difference differs), then compare the first
    /// `byte_count` payload bytes as a byte sequence. The
    /// comparison is over the bytes themselves (the first differing
    /// byte decides), not over any numeric interpretation of the
    /// fields the bytes encode: identical bit patterns never
    /// differ, and bit patterns that differ always differ, even
    /// when the fields they encode would compare equal as floats.
    fn differs_from_kind_bytes(&self, other: Option<&ExtraData>, kind_type: u8, byte_count: usize) -> bool {
        let cast = match Self::cast_to_kind(other, kind_type) {
            Some(e) => e,
            None => return true,
        };
        if self.base_differs(other) {
            return true;
        }
        self.payload_byte_range(0xC, byte_count) != cast.payload_byte_range(0xC, byte_count)
    }

    /// Whether this entry differs from the other entry under the
    /// random-teleport-marker comparison (kind type byte 59, direct
    /// cast-compare: payload dword only, no base comparison).
    pub fn differs_from_random_teleport_marker(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword_direct(other, 59)
    }

    /// Whether this entry differs from the other entry under the
    /// linked-reference comparison (kind type byte 81, direct
    /// cast-compare: payload dword only, no base comparison).
    pub fn differs_from_linked_ref(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword_direct(other, 81)
    }

    /// Whether this entry differs from the other entry under the
    /// merchant-container comparison (kind type byte 60, direct
    /// cast-compare: payload dword only, no base comparison).
    pub fn differs_from_merchant_container(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword_direct(other, 60)
    }

    /// Whether this entry differs from the other entry under the
    /// levelled-creature-modifier comparison (kind type byte 30,
    /// direct cast-compare: payload dword only, no base comparison).
    pub fn differs_from_levelled_creature_modifier(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword_direct(other, 30)
    }

    /// Whether this entry differs from the other entry under the
    /// poison comparison (kind type byte 63, direct cast-compare:
    /// payload dword only, no base comparison).
    pub fn differs_from_poison(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword_direct(other, 63)
    }

    /// Whether this entry differs from the other entry under the
    /// primitive comparison (kind type byte 107, direct cast-compare:
    /// payload dword only, no base comparison).
    pub fn differs_from_primitive(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword_direct(other, 107)
    }

    /// Whether this entry differs from the other entry under the
    /// original-reference comparison (kind type byte 32, payload
    /// dword compared in full).
    pub fn differs_from_original_reference(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 32)
    }

    /// Whether this entry differs from the other entry under the
    /// ownership comparison (kind type byte 33, payload dword
    /// compared in full).
    pub fn differs_from_ownership(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 33)
    }

    /// Whether this entry differs from the other entry under the
    /// global comparison (kind type byte 34, payload dword
    /// compared in full).
    pub fn differs_from_global(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 34)
    }

    /// Whether this entry differs from the other entry under the
    /// rank comparison (kind type byte 35, payload dword compared
    /// in full).
    pub fn differs_from_rank(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 35)
    }

    /// Whether this entry differs from the other entry under the
    /// script comparison (kind type byte 13, payload dword
    /// compared in full).
    pub fn differs_from_script(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 13)
    }

    /// Whether this entry differs from the other entry under the
    /// encounter-zone comparison (kind type byte 116, payload
    /// dword compared in full).
    pub fn differs_from_encounter_zone(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 116)
    }

    /// Whether this entry differs from the other entry under the
    /// combat-style comparison (kind type byte 105, payload dword
    /// compared in full).
    pub fn differs_from_combat_style(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 105)
    }

    /// Whether this entry differs from the other entry under the
    /// health comparison (kind type byte 37, payload float under
    /// the unordered float comparison).
    pub fn differs_from_health(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_float(other, 37)
    }

    /// Whether this entry differs from the other entry under the
    /// health-percentage comparison (kind type byte 122, payload
    /// float under the unordered float comparison).
    pub fn differs_from_health_percentage(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_float(other, 122)
    }

    /// Whether this entry differs from the other entry under the
    /// time-left comparison (kind type byte 39, payload float
    /// under the unordered float comparison).
    pub fn differs_from_time_left(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_float(other, 39)
    }

    /// Whether this entry differs from the other entry under the
    /// charge comparison (kind type byte 40, payload float under
    /// the unordered float comparison).
    pub fn differs_from_charge(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_float(other, 40)
    }

    /// Whether this entry differs from the other entry under the
    /// scale comparison (kind type byte 48, payload float under
    /// the unordered float comparison).
    pub fn differs_from_scale(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_float(other, 48)
    }

    /// Whether this entry differs from the other entry under the
    /// radius comparison (kind type byte 92, payload float under
    /// the unordered float comparison).
    pub fn differs_from_radius(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_float(other, 92)
    }

    /// Whether this entry differs from the other entry under the
    /// radiation comparison (kind type byte 93, payload float
    /// under the unordered float comparison).
    pub fn differs_from_radiation(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_float(other, 93)
    }

    /// Whether this entry differs from the other entry under the
    /// cell-music-type comparison (kind type byte 7, payload dword
    /// compared in full).
    pub fn differs_from_cell_music_type(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 7)
    }

    /// Whether this entry differs from the other entry under the
    /// cell-acoustic-space comparison (kind type byte 129, payload
    /// dword compared in full).
    pub fn differs_from_cell_acoustic_space(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 129)
    }

    /// Whether this entry differs from the other entry under the
    /// cell-climate comparison (kind type byte 8, payload dword
    /// compared in full).
    pub fn differs_from_cell_climate(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 8)
    }

    /// Whether this entry differs from the other entry under the
    /// cell-image-space comparison (kind type byte 89, payload
    /// dword compared in full).
    pub fn differs_from_cell_image_space(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 89)
    }

    /// Whether this entry differs from the other entry under the
    /// cell-water-type comparison (kind type byte 3, payload dword
    /// compared in full).
    pub fn differs_from_cell_water_type(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword(other, 3)
    }

    /// Whether this entry differs from the other entry under the
    /// action comparison (kind type byte 14, payload byte only).
    pub fn differs_from_action(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_byte(other, 14)
    }

    /// Whether this entry differs from the other entry under the
    /// uses comparison (kind type byte 38, payload byte only).
    pub fn differs_from_uses(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_byte(other, 38)
    }

    /// Whether this entry differs from the other entry under the
    /// hot-key comparison (kind type byte 74, payload byte only).
    pub fn differs_from_hot_key(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_byte(other, 74)
    }

    /// Whether this entry differs from the other entry under the
    /// seed comparison (kind type byte 49, payload byte only).
    pub fn differs_from_seed(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_byte(other, 49)
    }

    /// Whether this entry differs from the other entry under the
    /// x-target comparison (kind type byte 68, direct cast-compare:
    /// payload dword only, no base comparison).
    pub fn differs_from_x_target(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword_direct(other, 68)
    }

    /// Whether this entry differs from the other entry under the
    /// emittance-source comparison (kind type byte 103, direct
    /// cast-compare: payload dword only, no base comparison).
    pub fn differs_from_emittance_source(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword_direct(other, 103)
    }

    /// Whether this entry differs from the other entry under the
    /// multi-bound-reference comparison (kind type byte 99, direct
    /// cast-compare: payload dword only, no base comparison).
    pub fn differs_from_multi_bound_ref(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_dword_direct(other, 99)
    }

    /// Whether this entry differs from the other entry under the
    /// starting-position comparison (kind type byte 15, first 24
    /// payload bytes compared as a byte sequence).
    pub fn differs_from_starting_position(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_bytes(other, 15, 24)
    }

    /// Whether this entry differs from the other entry under the
    /// package-start-location comparison (kind type byte 24, first
    /// 20 payload bytes compared as a byte sequence).
    pub fn differs_from_package_start_location(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_bytes(other, 24, 20)
    }

    /// Whether this entry differs from the other entry under the
    /// radio-data comparison (kind type byte 104, first 16 payload
    /// bytes compared as a byte sequence).
    pub fn differs_from_radio_data(&self, other: Option<&ExtraData>) -> bool {
        self.differs_from_kind_bytes(other, 104, 16)
    }
}

impl ExtraData {
    // ---- per-type entry constructors ----
    // Each constructor builds one entry of its fixed type: the type
    // byte is set by the variant, the entry starts unlinked, and the
    // payload dword at +0x0C is zero (no-argument constructors) or the
    // caller's argument (one-argument constructors, stored into the
    // variant's first payload field, bit-reinterpreted where that
    // field is signed). The type 43 constructor is deliberately not
    // part of this family: its argument is a pointer to a separately
    // allocated record, and this model holds that record inline, so
    // no payload dword exists for the pointer itself.
    /// Build a type 140 entry with a zeroed payload dword.
    pub fn new_for_type_140() -> Self {
        ExtraData::ExtraDataValue8C(ExtraDataValue8C::new(0))
    }
    /// Build a type 3 entry with a zeroed payload dword.
    pub fn new_for_type_3() -> Self {
        ExtraData::ExtraDataValue03(ExtraDataValue03::new(0))
    }
    /// Build a type 9 entry with a zeroed payload dword.
    pub fn new_for_type_9() -> Self {
        ExtraData::ExtraDataValue09(ExtraDataValue09::new(0))
    }
    /// Build a type 5 entry with a zeroed payload dword.
    pub fn new_for_type_5() -> Self {
        ExtraData::ExtraDataValue05(ExtraDataValue05::new(0))
    }
    /// Build a type 11 entry with a zeroed payload dword.
    pub fn new_for_type_11() -> Self {
        ExtraData::ExtraDataValue0B(ExtraDataValue0B::new(0))
    }
    /// Build a type 73 entry with a zeroed payload dword.
    pub fn new_for_type_73() -> Self {
        ExtraData::ExtraDataValue49(ExtraDataValue49::new(0))
    }
    /// Build a type 20 entry with a zeroed payload dword.
    pub fn new_for_type_20() -> Self {
        ExtraData::ExtraRagDollData(ExtraRagDollData::new(0))
    }
    /// Build a type 116 entry with a zeroed payload dword.
    pub fn new_for_type_116() -> Self {
        ExtraData::ExtraDataValue74(ExtraDataValue74::new(0))
    }
    /// Build a type 18 entry with a zeroed payload dword.
    pub fn new_for_type_18() -> Self {
        ExtraData::ExtraDataValue12(ExtraDataValue12::new(0))
    }
    /// Build a type 130 entry with a zeroed payload dword.
    pub fn new_for_type_130() -> Self {
        ExtraData::ExtraDataValue82(ExtraDataValue82::new(0))
    }
    /// Build a type 59 entry with a zeroed payload dword.
    pub fn new_for_type_59() -> Self {
        ExtraData::ExtraDataValue3B(ExtraDataValue3B::new(0))
    }
    /// Build a type 81 entry with a zeroed payload dword.
    pub fn new_for_type_81() -> Self {
        ExtraData::ExtraDataValue51(ExtraDataValue51::new(0))
    }
    /// Build a type 137 entry with a zeroed payload dword.
    pub fn new_for_type_137() -> Self {
        ExtraData::ExtraDataValue89(ExtraDataValue89::new(0))
    }
    /// Build a type 60 entry with a zeroed payload dword.
    pub fn new_for_type_60() -> Self {
        ExtraData::ExtraDataValue3C(ExtraDataValue3C::new(0))
    }
    /// Build a type 68 entry with a zeroed payload dword.
    pub fn new_for_type_68() -> Self {
        ExtraData::ExtraDataValue44(ExtraDataValue44::new(0))
    }
    /// Build a type 103 entry with a zeroed payload dword.
    pub fn new_for_type_103() -> Self {
        ExtraData::ExtraDataValue67(ExtraDataValue67::new(0))
    }
    /// Build a type 99 entry with a zeroed payload dword.
    pub fn new_for_type_99() -> Self {
        ExtraData::ExtraDataValue63(ExtraDataValue63::new(0))
    }
    /// Build a type 98 entry with a zeroed payload dword.
    pub fn new_for_type_98() -> Self {
        ExtraData::ExtraDataValue62(ExtraDataValue62::new(0))
    }
    /// Build a type 57 entry with a zeroed payload dword.
    pub fn new_for_type_57() -> Self {
        ExtraData::ExtraMultiBoundData(ExtraMultiBoundData::new(0))
    }
    /// Build a type 66 entry with a zeroed payload dword.
    pub fn new_for_type_66() -> Self {
        ExtraData::ExtraSavedAnimation(ExtraSavedAnimation::new(0))
    }
    /// Build a type 61 entry with a zeroed payload dword.
    pub fn new_for_type_61() -> Self {
        ExtraData::ExtraSavedHavokData(ExtraSavedHavokData::new(0))
    }
    /// Build a type 85 entry with a zeroed payload dword.
    pub fn new_for_type_85() -> Self {
        ExtraData::ExtraObject55(ExtraObject55)
    }
    /// Build a type 22 entry: type byte only, no payload store.
    pub fn new_for_type_22() -> Self {
        ExtraData::ExtraWorn(ExtraWorn)
    }
    /// Build a type 23 entry: type byte only, no payload store.
    pub fn new_for_type_23() -> Self {
        ExtraData::ExtraWornLeft(ExtraWornLeft)
    }
    /// Build a type 31 entry: type byte only, no payload store.
    /// (This model's variant for type byte 0x1F is the unit marker
    /// named in the variant list; entries are keyed by type byte.)
    pub fn new_for_type_31() -> Self {
        ExtraData::ExtraEnableParent(ExtraEnableParent)
    }
    /// Build a type 62 entry: type byte only; the canon entry has
    /// no payload at all.
    pub fn new_for_type_62() -> Self {
        ExtraData::ExtraCannotWear(ExtraCannotWear)
    }
    /// Build a type 128 entry: type byte only, no payload store.
    pub fn new_for_type_128() -> Self {
        ExtraData::ExtraIgnoredBySandbox(ExtraIgnoredBySandbox)
    }
    /// Build a type 24 entry: type byte only; every payload field
    /// is left unwritten, represented here as zero.
    pub fn new_for_type_24() -> Self {
        ExtraData::ExtraPackageStartLocation(ExtraPackageStartLocation::new(0, [0.0; 3], 0.0))
    }
    /// Build a type 79 entry from its three elements: the first
    /// into the dword at +0xC, the second as the byte at +0x10 and
    /// the third into the dword at +0x14.
    pub fn new_for_type_79(id: i32, flag: u8, value: u32) -> Self {
        ExtraData::ExtraTriple4F(ExtraTriple4F::new(id, flag, value as i32))
    }
    /// Build a type 125 entry from its three elements, laid out
    /// exactly as for type 79.
    pub fn new_for_type_125(id: i32, flag: u8, value: u32) -> Self {
        ExtraData::ExtraTriple7D(ExtraTriple7D::new(id, flag, value as i32))
    }
    /// Build a type 138 entry from its three elements, laid out
    /// exactly as for type 79.
    pub fn new_for_type_138(id: i32, flag: u8, value: u32) -> Self {
        ExtraData::ExtraTriple8A(ExtraTriple8A::new(id, flag, value as i32))
    }
    /// Build a type 134 entry from its three elements, laid out
    /// exactly as for type 79.
    pub fn new_for_type_134(id: i32, flag: u8, value: u32) -> Self {
        ExtraData::ExtraTriple86(ExtraTriple86::new(id, flag, value as i32))
    }
    /// Build a type 135 entry from its three elements, laid out
    /// exactly as for type 79.
    pub fn new_for_type_135(id: i32, flag: u8, value: u32) -> Self {
        ExtraData::ExtraTriple87(ExtraTriple87::new(id, flag, value as i32))
    }
    /// Build a type 4 entry holding `payload` in its payload dword.
    pub fn new_for_type_4(payload: u32) -> Self {
        ExtraData::ExtraRegionList(ExtraRegionList::new(payload))
    }
    /// Build a type 7 entry holding `payload` in its payload dword.
    pub fn new_for_type_7(payload: u32) -> Self {
        ExtraData::ExtraCellMusicType(ExtraCellMusicType::new(payload as i32))
    }
    /// Build a type 129 entry holding `payload` in its payload dword.
    pub fn new_for_type_129(payload: u32) -> Self {
        ExtraData::ExtraDataValue81(ExtraDataValue81::new(payload))
    }
    /// Build a type 8 entry holding `payload` in its payload dword.
    pub fn new_for_type_8(payload: u32) -> Self {
        ExtraData::ExtraCellClimate(ExtraCellClimate::new(payload))
    }
    /// Build a type 89 entry holding `payload` in its payload dword.
    pub fn new_for_type_89(payload: u32) -> Self {
        ExtraData::ExtraCellImageSpace(ExtraCellImageSpace::new(payload))
    }
    /// Build a type 16 entry holding `payload` in its payload dword.
    pub fn new_for_type_16(payload: u32) -> Self {
        ExtraData::ExtraDataValue10(ExtraDataValue10::new(payload))
    }
    /// Build a type 41 entry holding `payload` in its payload dword.
    pub fn new_for_type_41(payload: u32) -> Self {
        ExtraData::ExtraDataValue29(ExtraDataValue29::new(payload))
    }
    /// Build a type 44 entry holding `payload` in its payload dword.
    pub fn new_for_type_44(payload: u32) -> Self {
        ExtraData::ExtraMapMarkerData(ExtraMapMarkerData::new(payload))
    }
    /// Build a type 21 entry holding `payload` in its payload dword.
    pub fn new_for_type_21(payload: u32) -> Self {
        ExtraData::ExtraIntValue15(ExtraIntValue15::new(payload as i32))
    }
    /// Build a type 32 entry holding `payload` in its payload dword.
    pub fn new_for_type_32(payload: u32) -> Self {
        ExtraData::ExtraDataValue20(ExtraDataValue20::new(payload as i32))
    }
    /// Build a type 33 entry holding `payload` in its payload dword.
    pub fn new_for_type_33(payload: u32) -> Self {
        ExtraData::ExtraOwnership(ExtraOwnership::new(payload))
    }
    /// Build a type 34 entry holding `payload` in its payload dword.
    pub fn new_for_type_34(payload: u32) -> Self {
        ExtraData::ExtraGlobal(ExtraGlobal::new(payload))
    }
    /// Build a type 35 entry holding `payload` in its payload dword.
    pub fn new_for_type_35(payload: u32) -> Self {
        ExtraData::ExtraIntValue23(ExtraIntValue23::new(payload as i32))
    }
    /// Build a type 77 entry holding `payload` in its payload dword.
    pub fn new_for_type_77(payload: u32) -> Self {
        ExtraData::ExtraInfoGeneralTopic(ExtraInfoGeneralTopic::new(payload as i32, 0))
    }
    /// Build a type 28 entry holding `payload` in its payload dword.
    pub fn new_for_type_28(payload: u32) -> Self {
        ExtraData::ExtraDataValue1C(ExtraDataValue1C::new(payload))
    }
    /// Build a type 26 entry holding `payload` in its payload dword.
    pub fn new_for_type_26(payload: u32) -> Self {
        ExtraData::ExtraValue(ExtraValue::new(payload as i32))
    }
    /// Build a type 12 entry holding `payload` in its payload dword.
    pub fn new_for_type_12(payload: u32) -> Self {
        ExtraData::ExtraIntValue0C(ExtraIntValue0C::new(payload as i32))
    }
    /// Build a type 63 entry holding `payload` in its payload dword.
    pub fn new_for_type_63(payload: u32) -> Self {
        ExtraData::ExtraPoison(ExtraPoison::new(payload))
    }
    /// Build a type 70 entry holding `payload` in its payload dword.
    pub fn new_for_type_70(payload: u32) -> Self {
        ExtraData::ExtraHeadingTarget(ExtraHeadingTarget::new(payload))
    }

    // ---- strict entry constructors ----
    // Each constructor below performs only its type's element
    // stores: the type byte comes from the variant, the entry starts
    // unlinked, and the payload elements are the argument or the
    // immediate named in the constructor's doc. Byte and word stores
    // write only the low part of their payload word in the original
    // data; the unmodelled remainder is zero in this model, the
    // file-wide convention. Constructors are keyed by type byte,
    // which is not always the byte the variant's name suggests.
    /// Build a type 67 entry; the payload float at +0x0C is 0.0.
    pub fn new_for_type_67() -> Self {
        ExtraData::ExtraFloatValue43(ExtraFloatValue43::new(0.0))
    }
    /// Build a type 46 entry with both payload fields zero.
    pub fn new_for_type_46() -> Self {
        ExtraData::ExtraPair2E(ExtraPair2E::new(0, 0))
    }
    /// Build a type 14 entry; the payload byte at +0x0C is 1 and
    /// the second field is zero.
    pub fn new_for_type_14() -> Self {
        ExtraData::ExtraIntValue0E(ExtraIntValue0E::new(1))
    }
    /// Build a type 36 entry holding `value` as its count word.
    pub fn new_for_type_36(value: u16) -> Self {
        ExtraData::ExtraCount(ExtraCount::new(value as i16))
    }
    /// Build a type 37 entry holding the float `value` at +0x0C.
    pub fn new_for_type_37(value: f32) -> Self {
        ExtraData::ExtraHealthPercentage(ExtraHealthPercentage::new(value))
    }
    /// Build a type 38 entry holding the byte `value` at +0x0C.
    pub fn new_for_type_38(value: u8) -> Self {
        ExtraData::ExtraByteValue26(ExtraByteValue26::new(value))
    }
    /// Build a type 39 entry holding the float `value` at +0x0C.
    pub fn new_for_type_39(value: f32) -> Self {
        ExtraData::ExtraFloatValue27(ExtraFloatValue27::new(value))
    }
    /// Build a type 40 entry holding the float `value` at +0x0C.
    pub fn new_for_type_40(value: f32) -> Self {
        ExtraData::ExtraCharge(ExtraCharge::new(value))
    }
    /// Build a type 13 entry holding `payload` at +0x0C and zero
    /// in the second field.
    pub fn new_for_type_13(payload: u32) -> Self {
        ExtraData::ExtraScript(ExtraScript::new(payload, 0))
    }
    /// Build a type 48 entry holding the float `value` at +0x0C.
    pub fn new_for_type_48(value: f32) -> Self {
        ExtraData::ExtraHealth(ExtraHealth::new(value))
    }
    /// Build a type 74 entry holding the byte `value` at +0x0C.
    pub fn new_for_type_74(value: u8) -> Self {
        ExtraData::ExtraByteValue4A(ExtraByteValue4A::new(value))
    }
    /// Build a type 49 entry holding the byte `value` at +0x0C.
    pub fn new_for_type_49(value: u8) -> Self {
        ExtraData::ExtraByteValue31(ExtraByteValue31::new(value))
    }
    /// Build a type 24 package start location entry. The location
    /// stored at +0x0C is `cell` when it is non-zero, otherwise
    /// `world_space`; the three position elements and the angle
    /// follow in order.
    pub fn new_package_start_location(
        cell: u32,
        world_space: u32,
        position: [f32; 3],
        angle: f32,
    ) -> Self {
        let location = if cell != 0 { cell } else { world_space };
        ExtraData::ExtraPackageStartLocation(ExtraPackageStartLocation::new(
            location, position, angle,
        ))
    }
    /// Build a type 25 package entry with the default elements:
    /// data 0, second field -1, third field 0, all flag bytes false.
    pub fn new_package_entry_default() -> Self {
        ExtraData::ExtraPackage(ExtraPackage::new(0, 0, -1, 0, false, false, false))
    }
    /// Build a type 25 package entry from its six elements: the
    /// three payload dwords in order, then the three flag bytes.
    pub fn new_package_entry(
        package: u32,
        first: u32,
        second: u32,
        flag_a: bool,
        flag_b: bool,
        flag_c: bool,
    ) -> Self {
        ExtraData::ExtraPackage(ExtraPackage::new(
            package,
            0,
            first as i32,
            second as i32,
            flag_a,
            flag_b,
            flag_c,
        ))
    }
    /// Build a type 47 entry holding `payload` at +0x0C and the
    /// flag byte 1 at +0x10.
    pub fn new_for_type_47(payload: u32) -> Self {
        ExtraData::ExtraIntValue2F(ExtraIntValue2F::new(payload as i32, 1))
    }
    /// Build a type 30 entry; the payload value at +0x0C is 4.
    pub fn new_for_type_30() -> Self {
        ExtraData::ExtraDataValue1E(ExtraDataValue1E::new(4))
    }
    /// Build a type 19 entry; the position triple at +0x0C is
    /// 0.0, 0.0 and the fixed float constant whose bits are
    /// 0x3F7851EC.
    pub fn new_for_type_19() -> Self {
        ExtraData::ExtraDataValue13(ExtraDataValue13::new([
            0.0,
            0.0,
            f32::from_bits(0x3F78_51EC),
        ]))
    }
    /// Build a type 72 entry holding the float `value` at +0x0C.
    pub fn new_for_type_72(value: f32) -> Self {
        ExtraData::ExtraFloatValue48(ExtraFloatValue48::new(value))
    }
    /// Build a type 78 entry holding the byte `value` at +0x0C.
    pub fn new_for_type_78(value: u8) -> Self {
        ExtraData::ExtraByteData(ExtraByteData::new(value))
    }
    /// Build a type 117 entry with a zero payload value; the
    /// remaining payload stores of this type are zero stores into
    /// slots this model does not hold.
    pub fn new_for_type_117() -> Self {
        ExtraData::ExtraDataValue75(ExtraDataValue75::new(0))
    }
    /// Build a type 117 entry holding `payload` at +0x0C; the
    /// remaining payload stores are zero, as in the zero-payload
    /// constructor.
    pub fn new_for_type_117_with_payload(payload: u32) -> Self {
        ExtraData::ExtraDataValue75(ExtraDataValue75::new(payload as i32))
    }
    /// Build a type 136 entry holding the source entry's payload
    /// value; when there is no source, the stored value is 0 (the
    /// original data stores 0 explicitly in that case).
    pub fn new_for_type_136(source_payload: Option<u32>) -> Self {
        ExtraData::ExtraDataValue88(ExtraDataValue88::new(source_payload.unwrap_or(0)))
    }
    /// Build a type 84 entry; every payload store of this type is
    /// zero, and its only float field holds 0.0.
    pub fn new_for_type_84() -> Self {
        ExtraData::ExtraFloatValue54(ExtraFloatValue54::new(0.0))
    }
    /// Build a type 83 entry; the constructor zeroes the record
    /// list head and the flag byte, so the entry starts with an
    /// empty list and a clear flag.
    pub fn new_for_type_83() -> Self {
        ExtraData::ExtraActivateRef(ExtraActivateRef::new())
    }
    /// Build a type 87 entry; the constructor zeroes the record
    /// list head, so the entry starts with an empty record list.
    pub fn new_for_type_87() -> Self {
        ExtraData::ExtraDecalRefs(ExtraDecalRefs::new())
    }
    // ---- member-allocating entry constructors ----
    // Each constructor in this group, besides setting the type
    // byte and starting unlinked, allocates an 8-byte member
    // whose two dwords are both zero, with no member construction
    // call. Where the entry's payload dword represents the member
    // pointer, it is represented here as 0, since the member's
    // real address has no counterpart in this model and the
    // allocation-failure case stores 0 as well. Where this model
    // holds the member list inline, the member is built empty,
    // which is exactly the zeroed member's state.
    /// Build a type 29 entry; the allocated member is the
    /// follower list, held inline here and built empty.
    pub fn new_for_type_29() -> Self {
        ExtraData::ExtraFollower(ExtraFollower::new(vec![]))
    }
    /// Build a type 53 entry; the allocated member is the item
    /// list, held inline here and built empty.
    pub fn new_for_type_53() -> Self {
        ExtraData::ExtraPlayerCrimeList(ExtraPlayerCrimeList::new(Vec::new()))
    }
    /// Build a type 27 entry; the allocated member is the pack
    /// list, held inline here and built empty.
    pub fn new_for_type_27() -> Self {
        ExtraData::ExtraRunOncePacks(ExtraRunOncePacks::new(vec![]))
    }
    /// Build a type 94 entry; the payload dword at +0x0C holds
    /// the allocated member's pointer, represented here as 0.
    pub fn new_for_type_94() -> Self {
        ExtraData::ExtraDataValue5E(ExtraDataValue5E::new(0))
    }
    /// Build a type 115 entry; the allocated member is the pair
    /// list, held inline here and built empty.
    pub fn new_for_type_115() -> Self {
        ExtraData::ExtraSayTopicInfoOnceADay(ExtraSayTopicInfoOnceADay::new(vec![]))
    }
    // ---- container entry constructors ----
    // Each constructor in this group, besides setting the type
    // byte and starting unlinked, stores 0 into payload dword 0
    // (the container head). A following walk over a global list
    // never executes, because its walk register is the constant
    // 0 and the comparison always skips it, so the zero store is
    // the only observable element.
    /// Build a type 120 entry; payload dword 0 (the container
    /// head) is the null handle, held here as an empty array.
    pub fn new_for_type_120() -> Self {
        ExtraData::ExtraDataValue78(ExtraDataValue78::new(Vec::new()))
    }
    /// Build a type 121 entry; payload dword 0 (the container
    /// head) is 0.
    pub fn new_for_type_121() -> Self {
        ExtraData::ExtraRoom(ExtraRoom::new(0))
    }
}

impl ExtraDataList {
    /// Typed getter for type byte 0x0C.
    pub fn get_extra_int_value0_c(&self) -> Option<&ExtraIntValue0C> {
        match self.get_by_type(0x0C) { Some(ExtraData::ExtraIntValue0C(v)) => Some(v), _ => None }
    }
    pub fn get_extra_int_value0_c_mut(&mut self) -> Option<&mut ExtraIntValue0C> {
        match self.get_by_type_mut(0x0C) { Some(ExtraData::ExtraIntValue0C(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x0D.
    pub fn get_extra_script(&self) -> Option<&ExtraScript> {
        match self.get_by_type(0x0D) { Some(ExtraData::ExtraScript(v)) => Some(v), _ => None }
    }
    pub fn get_extra_script_mut(&mut self) -> Option<&mut ExtraScript> {
        match self.get_by_type_mut(0x0D) { Some(ExtraData::ExtraScript(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x0E.
    pub fn get_extra_int_value0_e(&self) -> Option<&ExtraIntValue0E> {
        match self.get_by_type(0x0E) { Some(ExtraData::ExtraIntValue0E(v)) => Some(v), _ => None }
    }
    pub fn get_extra_int_value0_e_mut(&mut self) -> Option<&mut ExtraIntValue0E> {
        match self.get_by_type_mut(0x0E) { Some(ExtraData::ExtraIntValue0E(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x0F.
    pub fn get_extra_starting_position(&self) -> Option<&ExtraStartingPosition> {
        match self.get_by_type(0x0F) { Some(ExtraData::ExtraStartingPosition(v)) => Some(v), _ => None }
    }
    pub fn get_extra_starting_position_mut(&mut self) -> Option<&mut ExtraStartingPosition> {
        match self.get_by_type_mut(0x0F) { Some(ExtraData::ExtraStartingPosition(v)) => Some(v), _ => None }
    }

    /// Find the type 15 entry, creating it first if absent. A
    /// created entry is born with both triples zeroed: the values
    /// a creation would copy come from a reference object outside
    /// this model, so the model has no counterpart for them and
    /// the entry starts at zero. The reference handle is accepted
    /// for the rows' shape and otherwise unused. Type 15 is not
    /// one of the head-prepended types, so a created entry lands
    /// at the tail of the list.
    fn get_or_create_entry_for_type_15(&mut self, _reference: u32) -> Option<&mut ExtraData> {
        if self.get_by_type(0x0F).is_none() {
            self.add(ExtraData::ExtraStartingPosition(ExtraStartingPosition::new([0.0; 3], [0.0; 3])));
        }
        self.get_by_type_mut(0x0F)
    }

    /// Shared read element of the type 15 triple rows: find or
    /// create the entry, then read the window selected by its
    /// first payload dword. A failed creation reads as zeros.
    fn triple_window_for_type_15(&mut self, reference: u32, first_dword: usize) -> [u32; 3] {
        match self.get_or_create_entry_for_type_15(reference) {
            Some(entry) => entry.triple_window(first_dword),
            None => [0, 0, 0],
        }
    }

    /// Shared write element of the type 15 triple rows: find or
    /// create the entry, then store the value into the window
    /// selected by its first payload dword. The returned triple
    /// is the stored argument itself.
    fn set_triple_window_for_type_15(
        &mut self,
        reference: u32,
        first_dword: usize,
        value: [u32; 3],
    ) -> [u32; 3] {
        if let Some(entry) = self.get_or_create_entry_for_type_15(reference) {
            entry.set_triple_window(first_dword, value);
        }
        value
    }

    /// Return the type 15 entry's window at payload dwords 3 to 5
    /// (the position triple), creating the entry from the
    /// reference if absent.
    pub fn triple_window_for_type_15_at_dword_3(&mut self, reference: u32) -> [u32; 3] {
        self.triple_window_for_type_15(reference, 3)
    }

    /// Return the type 15 entry's window at payload dwords 0 to 2
    /// (the rotation triple), creating the entry from the
    /// reference if absent.
    pub fn triple_window_for_type_15_at_dword_0(&mut self, reference: u32) -> [u32; 3] {
        self.triple_window_for_type_15(reference, 0)
    }

    /// Store a triple into the type 15 entry's window at payload
    /// dwords 3 to 5 (the position triple) and return the stored
    /// triple, creating the entry from the reference if absent.
    pub fn set_triple_window_for_type_15_at_dword_3(
        &mut self,
        reference: u32,
        value: [u32; 3],
    ) -> [u32; 3] {
        self.set_triple_window_for_type_15(reference, 3, value)
    }

    /// Store a triple into the type 15 entry's window at payload
    /// dwords 0 to 2 (the rotation triple) and return the stored
    /// triple, creating the entry from the reference if absent.
    pub fn set_triple_window_for_type_15_at_dword_0(
        &mut self,
        reference: u32,
        value: [u32; 3],
    ) -> [u32; 3] {
        self.set_triple_window_for_type_15(reference, 0, value)
    }
    /// Typed getter for type byte 0x15.
    pub fn get_extra_int_value15(&self) -> Option<&ExtraIntValue15> {
        match self.get_by_type(0x15) { Some(ExtraData::ExtraIntValue15(v)) => Some(v), _ => None }
    }
    pub fn get_extra_int_value15_mut(&mut self) -> Option<&mut ExtraIntValue15> {
        match self.get_by_type_mut(0x15) { Some(ExtraData::ExtraIntValue15(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x16.
    pub fn get_extra_worn(&self) -> Option<&ExtraWorn> {
        match self.get_by_type(0x16) { Some(ExtraData::ExtraWorn(v)) => Some(v), _ => None }
    }
    pub fn get_extra_worn_mut(&mut self) -> Option<&mut ExtraWorn> {
        match self.get_by_type_mut(0x16) { Some(ExtraData::ExtraWorn(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x17.
    pub fn get_extra_worn_left(&self) -> Option<&ExtraWornLeft> {
        match self.get_by_type(0x17) { Some(ExtraData::ExtraWornLeft(v)) => Some(v), _ => None }
    }
    pub fn get_extra_worn_left_mut(&mut self) -> Option<&mut ExtraWornLeft> {
        match self.get_by_type_mut(0x17) { Some(ExtraData::ExtraWornLeft(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x18.
    pub fn get_extra_package_start_location(&self) -> Option<&ExtraPackageStartLocation> {
        match self.get_by_type(0x18) { Some(ExtraData::ExtraPackageStartLocation(v)) => Some(v), _ => None }
    }
    pub fn get_extra_package_start_location_mut(&mut self) -> Option<&mut ExtraPackageStartLocation> {
        match self.get_by_type_mut(0x18) { Some(ExtraData::ExtraPackageStartLocation(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x19.
    pub fn get_extra_package(&self) -> Option<&ExtraPackage> {
        match self.get_by_type(0x19) { Some(ExtraData::ExtraPackage(v)) => Some(v), _ => None }
    }
    pub fn get_extra_package_mut(&mut self) -> Option<&mut ExtraPackage> {
        match self.get_by_type_mut(0x19) { Some(ExtraData::ExtraPackage(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x1A.
    pub fn get_extra_value(&self) -> Option<&ExtraValue> {
        match self.get_by_type(0x1A) { Some(ExtraData::ExtraValue(v)) => Some(v), _ => None }
    }
    pub fn get_extra_value_mut(&mut self) -> Option<&mut ExtraValue> {
        match self.get_by_type_mut(0x1A) { Some(ExtraData::ExtraValue(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x1B.
    pub fn get_extra_run_once_packs(&self) -> Option<&ExtraRunOncePacks> {
        match self.get_by_type(0x1B) { Some(ExtraData::ExtraRunOncePacks(v)) => Some(v), _ => None }
    }
    pub fn get_extra_run_once_packs_mut(&mut self) -> Option<&mut ExtraRunOncePacks> {
        match self.get_by_type_mut(0x1B) { Some(ExtraData::ExtraRunOncePacks(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x1C.
    pub fn get_extra_data_value1_c(&self) -> Option<&ExtraDataValue1C> {
        match self.get_by_type(0x1C) { Some(ExtraData::ExtraDataValue1C(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value1_c_mut(&mut self) -> Option<&mut ExtraDataValue1C> {
        match self.get_by_type_mut(0x1C) { Some(ExtraData::ExtraDataValue1C(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x1D.
    pub fn get_extra_follower(&self) -> Option<&ExtraFollower> {
        match self.get_by_type(0x1D) { Some(ExtraData::ExtraFollower(v)) => Some(v), _ => None }
    }
    pub fn get_extra_follower_mut(&mut self) -> Option<&mut ExtraFollower> {
        match self.get_by_type_mut(0x1D) { Some(ExtraData::ExtraFollower(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x1E.
    pub fn get_extra_data_value1_e(&self) -> Option<&ExtraDataValue1E> {
        match self.get_by_type(0x1E) { Some(ExtraData::ExtraDataValue1E(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value1_e_mut(&mut self) -> Option<&mut ExtraDataValue1E> {
        match self.get_by_type_mut(0x1E) { Some(ExtraData::ExtraDataValue1E(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x1F.
    pub fn get_extra_enable_parent(&self) -> Option<&ExtraEnableParent> {
        match self.get_by_type(0x1F) { Some(ExtraData::ExtraEnableParent(v)) => Some(v), _ => None }
    }
    pub fn get_extra_enable_parent_mut(&mut self) -> Option<&mut ExtraEnableParent> {
        match self.get_by_type_mut(0x1F) { Some(ExtraData::ExtraEnableParent(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x20.
    pub fn get_extra_data_value20(&self) -> Option<&ExtraDataValue20> {
        match self.get_by_type(0x20) { Some(ExtraData::ExtraDataValue20(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value20_mut(&mut self) -> Option<&mut ExtraDataValue20> {
        match self.get_by_type_mut(0x20) { Some(ExtraData::ExtraDataValue20(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x21.
    pub fn get_extra_ownership(&self) -> Option<&ExtraOwnership> {
        match self.get_by_type(0x21) { Some(ExtraData::ExtraOwnership(v)) => Some(v), _ => None }
    }
    pub fn get_extra_ownership_mut(&mut self) -> Option<&mut ExtraOwnership> {
        match self.get_by_type_mut(0x21) { Some(ExtraData::ExtraOwnership(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x22.
    pub fn get_extra_global(&self) -> Option<&ExtraGlobal> {
        match self.get_by_type(0x22) { Some(ExtraData::ExtraGlobal(v)) => Some(v), _ => None }
    }
    pub fn get_extra_global_mut(&mut self) -> Option<&mut ExtraGlobal> {
        match self.get_by_type_mut(0x22) { Some(ExtraData::ExtraGlobal(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x23.
    pub fn get_extra_int_value23(&self) -> Option<&ExtraIntValue23> {
        match self.get_by_type(0x23) { Some(ExtraData::ExtraIntValue23(v)) => Some(v), _ => None }
    }
    pub fn get_extra_int_value23_mut(&mut self) -> Option<&mut ExtraIntValue23> {
        match self.get_by_type_mut(0x23) { Some(ExtraData::ExtraIntValue23(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x24.
    pub fn get_extra_count(&self) -> Option<&ExtraCount> {
        match self.get_by_type(0x24) { Some(ExtraData::ExtraCount(v)) => Some(v), _ => None }
    }
    pub fn get_extra_count_mut(&mut self) -> Option<&mut ExtraCount> {
        match self.get_by_type_mut(0x24) { Some(ExtraData::ExtraCount(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x25.
    pub fn get_extra_health_percentage(&self) -> Option<&ExtraHealthPercentage> {
        match self.get_by_type(0x25) { Some(ExtraData::ExtraHealthPercentage(v)) => Some(v), _ => None }
    }
    pub fn get_extra_health_percentage_mut(&mut self) -> Option<&mut ExtraHealthPercentage> {
        match self.get_by_type_mut(0x25) { Some(ExtraData::ExtraHealthPercentage(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x26.
    pub fn get_extra_byte_value26(&self) -> Option<&ExtraByteValue26> {
        match self.get_by_type(0x26) { Some(ExtraData::ExtraByteValue26(v)) => Some(v), _ => None }
    }
    pub fn get_extra_byte_value26_mut(&mut self) -> Option<&mut ExtraByteValue26> {
        match self.get_by_type_mut(0x26) { Some(ExtraData::ExtraByteValue26(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x27.
    pub fn get_extra_float_value27(&self) -> Option<&ExtraFloatValue27> {
        match self.get_by_type(0x27) { Some(ExtraData::ExtraFloatValue27(v)) => Some(v), _ => None }
    }
    pub fn get_extra_float_value27_mut(&mut self) -> Option<&mut ExtraFloatValue27> {
        match self.get_by_type_mut(0x27) { Some(ExtraData::ExtraFloatValue27(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x2A.
    pub fn get_extra_lock(&self) -> Option<&ExtraLock> {
        match self.get_by_type(0x2A) { Some(ExtraData::ExtraLock(v)) => Some(v), _ => None }
    }
    pub fn get_extra_lock_mut(&mut self) -> Option<&mut ExtraLock> {
        match self.get_by_type_mut(0x2A) { Some(ExtraData::ExtraLock(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x2B.
    pub fn get_extra_teleport(&self) -> Option<&ExtraTeleport> {
        match self.get_by_type(0x2B) { Some(ExtraData::ExtraTeleport(v)) => Some(v), _ => None }
    }
    pub fn get_extra_teleport_mut(&mut self) -> Option<&mut ExtraTeleport> {
        match self.get_by_type_mut(0x2B) { Some(ExtraData::ExtraTeleport(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x2E.
    pub fn get_extra_pair2_e(&self) -> Option<&ExtraPair2E> {
        match self.get_by_type(0x2E) { Some(ExtraData::ExtraPair2E(v)) => Some(v), _ => None }
    }
    pub fn get_extra_pair2_e_mut(&mut self) -> Option<&mut ExtraPair2E> {
        match self.get_by_type_mut(0x2E) { Some(ExtraData::ExtraPair2E(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x2F.
    pub fn get_extra_int_value2_f(&self) -> Option<&ExtraIntValue2F> {
        match self.get_by_type(0x2F) { Some(ExtraData::ExtraIntValue2F(v)) => Some(v), _ => None }
    }
    pub fn get_extra_int_value2_f_mut(&mut self) -> Option<&mut ExtraIntValue2F> {
        match self.get_by_type_mut(0x2F) { Some(ExtraData::ExtraIntValue2F(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x30.
    pub fn get_extra_health(&self) -> Option<&ExtraHealth> {
        match self.get_by_type(0x30) { Some(ExtraData::ExtraHealth(v)) => Some(v), _ => None }
    }
    pub fn get_extra_health_mut(&mut self) -> Option<&mut ExtraHealth> {
        match self.get_by_type_mut(0x30) { Some(ExtraData::ExtraHealth(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x39.
    pub fn get_extra_multi_bound_data(&self) -> Option<&ExtraMultiBoundData> {
        match self.get_by_type(0x39) { Some(ExtraData::ExtraMultiBoundData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_multi_bound_data_mut(&mut self) -> Option<&mut ExtraMultiBoundData> {
        match self.get_by_type_mut(0x39) { Some(ExtraData::ExtraMultiBoundData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x3B.
    pub fn get_extra_data_value3_b(&self) -> Option<&ExtraDataValue3B> {
        match self.get_by_type(0x3B) { Some(ExtraData::ExtraDataValue3B(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value3_b_mut(&mut self) -> Option<&mut ExtraDataValue3B> {
        match self.get_by_type_mut(0x3B) { Some(ExtraData::ExtraDataValue3B(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x3C.
    pub fn get_extra_data_value3_c(&self) -> Option<&ExtraDataValue3C> {
        match self.get_by_type(0x3C) { Some(ExtraData::ExtraDataValue3C(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value3_c_mut(&mut self) -> Option<&mut ExtraDataValue3C> {
        match self.get_by_type_mut(0x3C) { Some(ExtraData::ExtraDataValue3C(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x3D.
    pub fn get_extra_saved_havok_data(&self) -> Option<&ExtraSavedHavokData> {
        match self.get_by_type(0x3D) { Some(ExtraData::ExtraSavedHavokData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_saved_havok_data_mut(&mut self) -> Option<&mut ExtraSavedHavokData> {
        match self.get_by_type_mut(0x3D) { Some(ExtraData::ExtraSavedHavokData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x41.
    pub fn get_extra_last_finished_sequence(&self) -> Option<&ExtraLastFinishedSequence> {
        match self.get_by_type(0x41) { Some(ExtraData::ExtraLastFinishedSequence(v)) => Some(v), _ => None }
    }
    pub fn get_extra_last_finished_sequence_mut(&mut self) -> Option<&mut ExtraLastFinishedSequence> {
        match self.get_by_type_mut(0x41) { Some(ExtraData::ExtraLastFinishedSequence(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x42.
    pub fn get_extra_saved_animation(&self) -> Option<&ExtraSavedAnimation> {
        match self.get_by_type(0x42) { Some(ExtraData::ExtraSavedAnimation(v)) => Some(v), _ => None }
    }
    pub fn get_extra_saved_animation_mut(&mut self) -> Option<&mut ExtraSavedAnimation> {
        match self.get_by_type_mut(0x42) { Some(ExtraData::ExtraSavedAnimation(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x43.
    pub fn get_extra_float_value43(&self) -> Option<&ExtraFloatValue43> {
        match self.get_by_type(0x43) { Some(ExtraData::ExtraFloatValue43(v)) => Some(v), _ => None }
    }
    pub fn get_extra_float_value43_mut(&mut self) -> Option<&mut ExtraFloatValue43> {
        match self.get_by_type_mut(0x43) { Some(ExtraData::ExtraFloatValue43(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x44.
    pub fn get_extra_data_value44(&self) -> Option<&ExtraDataValue44> {
        match self.get_by_type(0x44) { Some(ExtraData::ExtraDataValue44(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value44_mut(&mut self) -> Option<&mut ExtraDataValue44> {
        match self.get_by_type_mut(0x44) { Some(ExtraData::ExtraDataValue44(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x45.
    pub fn get_extra_friend_hits(&self) -> Option<&ExtraFriendHits> {
        match self.get_by_type(0x45) { Some(ExtraData::ExtraFriendHits(v)) => Some(v), _ => None }
    }
    pub fn get_extra_friend_hits_mut(&mut self) -> Option<&mut ExtraFriendHits> {
        match self.get_by_type_mut(0x45) { Some(ExtraData::ExtraFriendHits(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x46.
    pub fn get_extra_heading_target(&self) -> Option<&ExtraHeadingTarget> {
        match self.get_by_type(0x46) { Some(ExtraData::ExtraHeadingTarget(v)) => Some(v), _ => None }
    }
    pub fn get_extra_heading_target_mut(&mut self) -> Option<&mut ExtraHeadingTarget> {
        match self.get_by_type_mut(0x46) { Some(ExtraData::ExtraHeadingTarget(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x48.
    pub fn get_extra_float_value48(&self) -> Option<&ExtraFloatValue48> {
        match self.get_by_type(0x48) { Some(ExtraData::ExtraFloatValue48(v)) => Some(v), _ => None }
    }
    pub fn get_extra_float_value48_mut(&mut self) -> Option<&mut ExtraFloatValue48> {
        match self.get_by_type_mut(0x48) { Some(ExtraData::ExtraFloatValue48(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x4A.
    pub fn get_extra_byte_value4_a(&self) -> Option<&ExtraByteValue4A> {
        match self.get_by_type(0x4A) { Some(ExtraData::ExtraByteValue4A(v)) => Some(v), _ => None }
    }
    pub fn get_extra_byte_value4_a_mut(&mut self) -> Option<&mut ExtraByteValue4A> {
        match self.get_by_type_mut(0x4A) { Some(ExtraData::ExtraByteValue4A(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x4C.
    pub fn get_extra_editor_ref_move_data(&self) -> Option<&ExtraEditorRefMoveData> {
        match self.get_by_type(0x4C) { Some(ExtraData::ExtraEditorRefMoveData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_editor_ref_move_data_mut(&mut self) -> Option<&mut ExtraEditorRefMoveData> {
        match self.get_by_type_mut(0x4C) { Some(ExtraData::ExtraEditorRefMoveData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x4D.
    pub fn get_extra_info_general_topic(&self) -> Option<&ExtraInfoGeneralTopic> {
        match self.get_by_type(0x4D) { Some(ExtraData::ExtraInfoGeneralTopic(v)) => Some(v), _ => None }
    }
    pub fn get_extra_info_general_topic_mut(&mut self) -> Option<&mut ExtraInfoGeneralTopic> {
        match self.get_by_type_mut(0x4D) { Some(ExtraData::ExtraInfoGeneralTopic(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x4E.
    pub fn get_extra_byte_data(&self) -> Option<&ExtraByteData> {
        match self.get_by_type(0x4E) { Some(ExtraData::ExtraByteData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_byte_data_mut(&mut self) -> Option<&mut ExtraByteData> {
        match self.get_by_type_mut(0x4E) { Some(ExtraData::ExtraByteData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x4F.
    pub fn get_extra_triple4_f(&self) -> Option<&ExtraTriple4F> {
        match self.get_by_type(0x4F) { Some(ExtraData::ExtraTriple4F(v)) => Some(v), _ => None }
    }
    pub fn get_extra_triple4_f_mut(&mut self) -> Option<&mut ExtraTriple4F> {
        match self.get_by_type_mut(0x4F) { Some(ExtraData::ExtraTriple4F(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x7D.
    pub fn get_extra_triple7_d(&self) -> Option<&ExtraTriple7D> {
        match self.get_by_type(0x7D) { Some(ExtraData::ExtraTriple7D(v)) => Some(v), _ => None }
    }
    pub fn get_extra_triple7_d_mut(&mut self) -> Option<&mut ExtraTriple7D> {
        match self.get_by_type_mut(0x7D) { Some(ExtraData::ExtraTriple7D(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x50.
    pub fn get_extra_data_value50(&self) -> Option<&ExtraDataValue50> {
        match self.get_by_type(0x50) { Some(ExtraData::ExtraDataValue50(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value50_mut(&mut self) -> Option<&mut ExtraDataValue50> {
        match self.get_by_type_mut(0x50) { Some(ExtraData::ExtraDataValue50(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x51.
    pub fn get_extra_data_value51(&self) -> Option<&ExtraDataValue51> {
        match self.get_by_type(0x51) { Some(ExtraData::ExtraDataValue51(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value51_mut(&mut self) -> Option<&mut ExtraDataValue51> {
        match self.get_by_type_mut(0x51) { Some(ExtraData::ExtraDataValue51(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x53.
    pub fn get_extra_activate_ref(&self) -> Option<&ExtraActivateRef> {
        match self.get_by_type(0x53) { Some(ExtraData::ExtraActivateRef(v)) => Some(v), _ => None }
    }
    pub fn get_extra_activate_ref_mut(&mut self) -> Option<&mut ExtraActivateRef> {
        match self.get_by_type_mut(0x53) { Some(ExtraData::ExtraActivateRef(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x54.
    pub fn get_extra_float_value54(&self) -> Option<&ExtraFloatValue54> {
        match self.get_by_type(0x54) { Some(ExtraData::ExtraFloatValue54(v)) => Some(v), _ => None }
    }
    pub fn get_extra_float_value54_mut(&mut self) -> Option<&mut ExtraFloatValue54> {
        match self.get_by_type_mut(0x54) { Some(ExtraData::ExtraFloatValue54(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x55.
    pub fn get_extra_object55(&self) -> Option<&ExtraObject55> {
        match self.get_by_type(0x55) { Some(ExtraData::ExtraObject55(v)) => Some(v), _ => None }
    }
    pub fn get_extra_object55_mut(&mut self) -> Option<&mut ExtraObject55> {
        match self.get_by_type_mut(0x55) { Some(ExtraData::ExtraObject55(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x56.
    pub fn get_extra_float_value56(&self) -> Option<&ExtraFloatValue56> {
        match self.get_by_type(0x56) { Some(ExtraData::ExtraFloatValue56(v)) => Some(v), _ => None }
    }
    pub fn get_extra_float_value56_mut(&mut self) -> Option<&mut ExtraFloatValue56> {
        match self.get_by_type_mut(0x56) { Some(ExtraData::ExtraFloatValue56(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x57.
    pub fn get_extra_decal_refs(&self) -> Option<&ExtraDecalRefs> {
        match self.get_by_type(0x57) { Some(ExtraData::ExtraDecalRefs(v)) => Some(v), _ => None }
    }
    pub fn get_extra_decal_refs_mut(&mut self) -> Option<&mut ExtraDecalRefs> {
        match self.get_by_type_mut(0x57) { Some(ExtraData::ExtraDecalRefs(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x5A.
    pub fn get_extra_nav_mesh_portal(&self) -> Option<&ExtraNavMeshPortal> {
        match self.get_by_type(0x5A) { Some(ExtraData::ExtraNavMeshPortal(v)) => Some(v), _ => None }
    }
    pub fn get_extra_nav_mesh_portal_mut(&mut self) -> Option<&mut ExtraNavMeshPortal> {
        match self.get_by_type_mut(0x5A) { Some(ExtraData::ExtraNavMeshPortal(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x5B.
    pub fn get_extra_pair5_b(&self) -> Option<&ExtraPair5B> {
        match self.get_by_type(0x5B) { Some(ExtraData::ExtraPair5B(v)) => Some(v), _ => None }
    }
    pub fn get_extra_pair5_b_mut(&mut self) -> Option<&mut ExtraPair5B> {
        match self.get_by_type_mut(0x5B) { Some(ExtraData::ExtraPair5B(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x5C.
    pub fn get_extra_radius(&self) -> Option<&ExtraRadius> {
        match self.get_by_type(0x5C) { Some(ExtraData::ExtraRadius(v)) => Some(v), _ => None }
    }
    pub fn get_extra_radius_mut(&mut self) -> Option<&mut ExtraRadius> {
        match self.get_by_type_mut(0x5C) { Some(ExtraData::ExtraRadius(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x5D.
    pub fn get_extra_radiation(&self) -> Option<&ExtraRadiation> {
        match self.get_by_type(0x5D) { Some(ExtraData::ExtraRadiation(v)) => Some(v), _ => None }
    }
    pub fn get_extra_radiation_mut(&mut self) -> Option<&mut ExtraRadiation> {
        match self.get_by_type_mut(0x5D) { Some(ExtraData::ExtraRadiation(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x5F.
    pub fn get_extra_object5_f(&self) -> Option<&ExtraObject5F> {
        match self.get_by_type(0x5F) { Some(ExtraData::ExtraObject5F(v)) => Some(v), _ => None }
    }
    pub fn get_extra_object5_f_mut(&mut self) -> Option<&mut ExtraObject5F> {
        match self.get_by_type_mut(0x5F) { Some(ExtraData::ExtraObject5F(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x62.
    pub fn get_extra_data_value62(&self) -> Option<&ExtraDataValue62> {
        match self.get_by_type(0x62) { Some(ExtraData::ExtraDataValue62(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value62_mut(&mut self) -> Option<&mut ExtraDataValue62> {
        match self.get_by_type_mut(0x62) { Some(ExtraData::ExtraDataValue62(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x63.
    pub fn get_extra_data_value63(&self) -> Option<&ExtraDataValue63> {
        match self.get_by_type(0x63) { Some(ExtraData::ExtraDataValue63(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value63_mut(&mut self) -> Option<&mut ExtraDataValue63> {
        match self.get_by_type_mut(0x63) { Some(ExtraData::ExtraDataValue63(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x65.
    pub fn get_extra_data_value65(&self) -> Option<&ExtraDataValue65> {
        match self.get_by_type(0x65) { Some(ExtraData::ExtraDataValue65(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value65_mut(&mut self) -> Option<&mut ExtraDataValue65> {
        match self.get_by_type_mut(0x65) { Some(ExtraData::ExtraDataValue65(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x66.
    pub fn get_extra_data_value66(&self) -> Option<&ExtraDataValue66> {
        match self.get_by_type(0x66) { Some(ExtraData::ExtraDataValue66(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value66_mut(&mut self) -> Option<&mut ExtraDataValue66> {
        match self.get_by_type_mut(0x66) { Some(ExtraData::ExtraDataValue66(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x67.
    pub fn get_extra_data_value67(&self) -> Option<&ExtraDataValue67> {
        match self.get_by_type(0x67) { Some(ExtraData::ExtraDataValue67(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value67_mut(&mut self) -> Option<&mut ExtraDataValue67> {
        match self.get_by_type_mut(0x67) { Some(ExtraData::ExtraDataValue67(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x68.
    pub fn get_extra_timed_value(&self) -> Option<&ExtraTimedValue> {
        match self.get_by_type(0x68) { Some(ExtraData::ExtraTimedValue(v)) => Some(v), _ => None }
    }
    pub fn get_extra_timed_value_mut(&mut self) -> Option<&mut ExtraTimedValue> {
        match self.get_by_type_mut(0x68) { Some(ExtraData::ExtraTimedValue(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x69.
    pub fn get_extra_data_value69(&self) -> Option<&ExtraDataValue69> {
        match self.get_by_type(0x69) { Some(ExtraData::ExtraDataValue69(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value69_mut(&mut self) -> Option<&mut ExtraDataValue69> {
        match self.get_by_type_mut(0x69) { Some(ExtraData::ExtraDataValue69(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x6E.
    pub fn get_extra_ammo(&self) -> Option<&ExtraAmmo> {
        match self.get_by_type(0x6E) { Some(ExtraData::ExtraAmmo(v)) => Some(v), _ => None }
    }
    pub fn get_extra_ammo_mut(&mut self) -> Option<&mut ExtraAmmo> {
        match self.get_by_type_mut(0x6E) { Some(ExtraData::ExtraAmmo(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x70.
    pub fn get_extra_data_value70(&self) -> Option<&ExtraDataValue70> {
        match self.get_by_type(0x70) { Some(ExtraData::ExtraDataValue70(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value70_mut(&mut self) -> Option<&mut ExtraDataValue70> {
        match self.get_by_type_mut(0x70) { Some(ExtraData::ExtraDataValue70(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x73.
    pub fn get_extra_say_topic_info_once_a_day(&self) -> Option<&ExtraSayTopicInfoOnceADay> {
        match self.get_by_type(0x73) { Some(ExtraData::ExtraSayTopicInfoOnceADay(v)) => Some(v), _ => None }
    }
    pub fn get_extra_say_topic_info_once_a_day_mut(&mut self) -> Option<&mut ExtraSayTopicInfoOnceADay> {
        match self.get_by_type_mut(0x73) { Some(ExtraData::ExtraSayTopicInfoOnceADay(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x74.
    pub fn get_extra_data_value74(&self) -> Option<&ExtraDataValue74> {
        match self.get_by_type(0x74) { Some(ExtraData::ExtraDataValue74(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value74_mut(&mut self) -> Option<&mut ExtraDataValue74> {
        match self.get_by_type_mut(0x74) { Some(ExtraData::ExtraDataValue74(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x75.
    pub fn get_extra_data_value75(&self) -> Option<&ExtraDataValue75> {
        match self.get_by_type(0x75) { Some(ExtraData::ExtraDataValue75(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value75_mut(&mut self) -> Option<&mut ExtraDataValue75> {
        match self.get_by_type_mut(0x75) { Some(ExtraData::ExtraDataValue75(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x79.
    pub fn get_extra_room(&self) -> Option<&ExtraRoom> {
        match self.get_by_type(0x79) { Some(ExtraData::ExtraRoom(v)) => Some(v), _ => None }
    }
    pub fn get_extra_room_mut(&mut self) -> Option<&mut ExtraRoom> {
        match self.get_by_type_mut(0x79) { Some(ExtraData::ExtraRoom(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x80.
    pub fn get_extra_ignored_by_sandbox(&self) -> Option<&ExtraIgnoredBySandbox> {
        match self.get_by_type(0x80) { Some(ExtraData::ExtraIgnoredBySandbox(v)) => Some(v), _ => None }
    }
    pub fn get_extra_ignored_by_sandbox_mut(&mut self) -> Option<&mut ExtraIgnoredBySandbox> {
        match self.get_by_type_mut(0x80) { Some(ExtraData::ExtraIgnoredBySandbox(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x81.
    pub fn get_extra_data_value81(&self) -> Option<&ExtraDataValue81> {
        match self.get_by_type(0x81) { Some(ExtraData::ExtraDataValue81(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value81_mut(&mut self) -> Option<&mut ExtraDataValue81> {
        match self.get_by_type_mut(0x81) { Some(ExtraData::ExtraDataValue81(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x83.
    pub fn get_extra_weapon_idle_sound(&self) -> Option<&ExtraWeaponIdleSound> {
        match self.get_by_type(0x83) { Some(ExtraData::ExtraWeaponIdleSound(v)) => Some(v), _ => None }
    }
    pub fn get_extra_weapon_idle_sound_mut(&mut self) -> Option<&mut ExtraWeaponIdleSound> {
        match self.get_by_type_mut(0x83) { Some(ExtraData::ExtraWeaponIdleSound(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x84.
    pub fn get_extra_item_list84(&self) -> Option<&ExtraItemList84> {
        match self.get_by_type(0x84) { Some(ExtraData::ExtraItemList84(v)) => Some(v), _ => None }
    }
    pub fn get_extra_item_list84_mut(&mut self) -> Option<&mut ExtraItemList84> {
        match self.get_by_type_mut(0x84) { Some(ExtraData::ExtraItemList84(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x86.
    pub fn get_extra_triple86(&self) -> Option<&ExtraTriple86> {
        match self.get_by_type(0x86) { Some(ExtraData::ExtraTriple86(v)) => Some(v), _ => None }
    }
    pub fn get_extra_triple86_mut(&mut self) -> Option<&mut ExtraTriple86> {
        match self.get_by_type_mut(0x86) { Some(ExtraData::ExtraTriple86(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x87.
    pub fn get_extra_triple87(&self) -> Option<&ExtraTriple87> {
        match self.get_by_type(0x87) { Some(ExtraData::ExtraTriple87(v)) => Some(v), _ => None }
    }
    pub fn get_extra_triple87_mut(&mut self) -> Option<&mut ExtraTriple87> {
        match self.get_by_type_mut(0x87) { Some(ExtraData::ExtraTriple87(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x8A.
    pub fn get_extra_triple8_a(&self) -> Option<&ExtraTriple8A> {
        match self.get_by_type(0x8A) { Some(ExtraData::ExtraTriple8A(v)) => Some(v), _ => None }
    }
    pub fn get_extra_triple8_a_mut(&mut self) -> Option<&mut ExtraTriple8A> {
        match self.get_by_type_mut(0x8A) { Some(ExtraData::ExtraTriple8A(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x88.
    pub fn get_extra_data_value88(&self) -> Option<&ExtraDataValue88> {
        match self.get_by_type(0x88) { Some(ExtraData::ExtraDataValue88(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value88_mut(&mut self) -> Option<&mut ExtraDataValue88> {
        match self.get_by_type_mut(0x88) { Some(ExtraData::ExtraDataValue88(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x89.
    pub fn get_extra_data_value89(&self) -> Option<&ExtraDataValue89> {
        match self.get_by_type(0x89) { Some(ExtraData::ExtraDataValue89(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value89_mut(&mut self) -> Option<&mut ExtraDataValue89> {
        match self.get_by_type_mut(0x89) { Some(ExtraData::ExtraDataValue89(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x8B.
    pub fn get_extra_object8_b(&self) -> Option<&ExtraObject8B> {
        match self.get_by_type(0x8B) { Some(ExtraData::ExtraObject8B(v)) => Some(v), _ => None }
    }
    pub fn get_extra_object8_b_mut(&mut self) -> Option<&mut ExtraObject8B> {
        match self.get_by_type_mut(0x8B) { Some(ExtraData::ExtraObject8B(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x8C.
    pub fn get_extra_data_value8_c(&self) -> Option<&ExtraDataValue8C> {
        match self.get_by_type(0x8C) { Some(ExtraData::ExtraDataValue8C(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value8_c_mut(&mut self) -> Option<&mut ExtraDataValue8C> {
        match self.get_by_type_mut(0x8C) { Some(ExtraData::ExtraDataValue8C(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x03.
    pub fn get_extra_data_value03(&self) -> Option<&ExtraDataValue03> {
        match self.get_by_type(0x03) { Some(ExtraData::ExtraDataValue03(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value03_mut(&mut self) -> Option<&mut ExtraDataValue03> {
        match self.get_by_type_mut(0x03) { Some(ExtraData::ExtraDataValue03(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x04.
    pub fn get_extra_region_list(&self) -> Option<&ExtraRegionList> {
        match self.get_by_type(0x04) { Some(ExtraData::ExtraRegionList(v)) => Some(v), _ => None }
    }
    pub fn get_extra_region_list_mut(&mut self) -> Option<&mut ExtraRegionList> {
        match self.get_by_type_mut(0x04) { Some(ExtraData::ExtraRegionList(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x07.
    pub fn get_extra_cell_music_type(&self) -> Option<&ExtraCellMusicType> {
        match self.get_by_type(0x07) { Some(ExtraData::ExtraCellMusicType(v)) => Some(v), _ => None }
    }
    pub fn get_extra_cell_music_type_mut(&mut self) -> Option<&mut ExtraCellMusicType> {
        match self.get_by_type_mut(0x07) { Some(ExtraData::ExtraCellMusicType(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x08.
    pub fn get_extra_cell_climate(&self) -> Option<&ExtraCellClimate> {
        match self.get_by_type(0x08) { Some(ExtraData::ExtraCellClimate(v)) => Some(v), _ => None }
    }
    pub fn get_extra_cell_climate_mut(&mut self) -> Option<&mut ExtraCellClimate> {
        match self.get_by_type_mut(0x08) { Some(ExtraData::ExtraCellClimate(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x13.
    pub fn get_extra_data_value13(&self) -> Option<&ExtraDataValue13> {
        match self.get_by_type(0x13) { Some(ExtraData::ExtraDataValue13(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value13_mut(&mut self) -> Option<&mut ExtraDataValue13> {
        match self.get_by_type_mut(0x13) { Some(ExtraData::ExtraDataValue13(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x14.
    pub fn get_extra_rag_doll_data(&self) -> Option<&ExtraRagDollData> {
        match self.get_by_type(0x14) { Some(ExtraData::ExtraRagDollData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_rag_doll_data_mut(&mut self) -> Option<&mut ExtraRagDollData> {
        match self.get_by_type_mut(0x14) { Some(ExtraData::ExtraRagDollData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x28.
    pub fn get_extra_charge(&self) -> Option<&ExtraCharge> {
        match self.get_by_type(0x28) { Some(ExtraData::ExtraCharge(v)) => Some(v), _ => None }
    }
    pub fn get_extra_charge_mut(&mut self) -> Option<&mut ExtraCharge> {
        match self.get_by_type_mut(0x28) { Some(ExtraData::ExtraCharge(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x2C.
    pub fn get_extra_map_marker_data(&self) -> Option<&ExtraMapMarkerData> {
        match self.get_by_type(0x2C) { Some(ExtraData::ExtraMapMarkerData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_map_marker_data_mut(&mut self) -> Option<&mut ExtraMapMarkerData> {
        match self.get_by_type_mut(0x2C) { Some(ExtraData::ExtraMapMarkerData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x31.
    pub fn get_extra_byte_value31(&self) -> Option<&ExtraByteValue31> {
        match self.get_by_type(0x31) { Some(ExtraData::ExtraByteValue31(v)) => Some(v), _ => None }
    }
    pub fn get_extra_byte_value31_mut(&mut self) -> Option<&mut ExtraByteValue31> {
        match self.get_by_type_mut(0x31) { Some(ExtraData::ExtraByteValue31(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x37.
    pub fn get_extra_enable_parent_ref(&self) -> Option<&ExtraEnableParentRef> {
        match self.get_by_type(0x37) { Some(ExtraData::ExtraEnableParentRef(v)) => Some(v), _ => None }
    }
    pub fn get_extra_enable_parent_ref_mut(&mut self) -> Option<&mut ExtraEnableParentRef> {
        match self.get_by_type_mut(0x37) { Some(ExtraData::ExtraEnableParentRef(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x3F.
    pub fn get_extra_poison(&self) -> Option<&ExtraPoison> {
        match self.get_by_type(0x3F) { Some(ExtraData::ExtraPoison(v)) => Some(v), _ => None }
    }
    pub fn get_extra_poison_mut(&mut self) -> Option<&mut ExtraPoison> {
        match self.get_by_type_mut(0x3F) { Some(ExtraData::ExtraPoison(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x59.
    pub fn get_extra_cell_image_space(&self) -> Option<&ExtraCellImageSpace> {
        match self.get_by_type(0x59) { Some(ExtraData::ExtraCellImageSpace(v)) => Some(v), _ => None }
    }
    pub fn get_extra_cell_image_space_mut(&mut self) -> Option<&mut ExtraCellImageSpace> {
        match self.get_by_type_mut(0x59) { Some(ExtraData::ExtraCellImageSpace(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x6B.
    pub fn get_extra_primitive(&self) -> Option<&ExtraPrimitive> {
        match self.get_by_type(0x6B) { Some(ExtraData::ExtraPrimitive(v)) => Some(v), _ => None }
    }
    pub fn get_extra_primitive_mut(&mut self) -> Option<&mut ExtraPrimitive> {
        match self.get_by_type_mut(0x6B) { Some(ExtraData::ExtraPrimitive(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x6F.
    pub fn get_extra_patrol_ref_data(&self) -> Option<&ExtraPatrolRefData> {
        match self.get_by_type(0x6F) { Some(ExtraData::ExtraPatrolRefData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_patrol_ref_data_mut(&mut self) -> Option<&mut ExtraPatrolRefData> {
        match self.get_by_type_mut(0x6F) { Some(ExtraData::ExtraPatrolRefData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x71.
    pub fn get_extra_occlusion_plane(&self) -> Option<&ExtraOcclusionPlane> {
        match self.get_by_type(0x71) { Some(ExtraData::ExtraOcclusionPlane(v)) => Some(v), _ => None }
    }
    pub fn get_extra_occlusion_plane_mut(&mut self) -> Option<&mut ExtraOcclusionPlane> {
        match self.get_by_type_mut(0x71) { Some(ExtraData::ExtraOcclusionPlane(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x72.
    pub fn get_extra_data_value72(&self) -> Option<&ExtraDataValue72> {
        match self.get_by_type(0x72) { Some(ExtraData::ExtraDataValue72(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value72_mut(&mut self) -> Option<&mut ExtraDataValue72> {
        match self.get_by_type_mut(0x72) { Some(ExtraData::ExtraDataValue72(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x7B.
    pub fn get_extra_room_data(&self) -> Option<&ExtraRoomData> {
        match self.get_by_type(0x7B) { Some(ExtraData::ExtraRoomData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_room_data_mut(&mut self) -> Option<&mut ExtraRoomData> {
        match self.get_by_type_mut(0x7B) { Some(ExtraData::ExtraRoomData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x76.
    pub fn get_extra_data_value76(&self) -> Option<&ExtraDataValue76> {
        match self.get_by_type(0x76) { Some(ExtraData::ExtraDataValue76(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value76_mut(&mut self) -> Option<&mut ExtraDataValue76> {
        match self.get_by_type_mut(0x76) { Some(ExtraData::ExtraDataValue76(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x77.
    pub fn get_extra_portal_ref_data(&self) -> Option<&ExtraPortalRefData> {
        match self.get_by_type(0x77) { Some(ExtraData::ExtraPortalRefData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_portal_ref_data_mut(&mut self) -> Option<&mut ExtraPortalRefData> {
        match self.get_by_type_mut(0x77) { Some(ExtraData::ExtraPortalRefData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x7A.
    pub fn get_extra_health_perc(&self) -> Option<&ExtraHealthPerc> {
        match self.get_by_type(0x7A) { Some(ExtraData::ExtraHealthPerc(v)) => Some(v), _ => None }
    }
    pub fn get_extra_health_perc_mut(&mut self) -> Option<&mut ExtraHealthPerc> {
        match self.get_by_type_mut(0x7A) { Some(ExtraData::ExtraHealthPerc(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x85.
    pub fn get_extra_lit_water_refs(&self) -> Option<&ExtraLitWaterRefs> {
        match self.get_by_type(0x85) { Some(ExtraData::ExtraLitWaterRefs(v)) => Some(v), _ => None }
    }
    pub fn get_extra_lit_water_refs_mut(&mut self) -> Option<&mut ExtraLitWaterRefs> {
        match self.get_by_type_mut(0x85) { Some(ExtraData::ExtraLitWaterRefs(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x05.
    pub fn get_extra_data_value05(&self) -> Option<&ExtraDataValue05> {
        match self.get_by_type(0x05) { Some(ExtraData::ExtraDataValue05(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value05_mut(&mut self) -> Option<&mut ExtraDataValue05> {
        match self.get_by_type_mut(0x05) { Some(ExtraData::ExtraDataValue05(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x0B.
    pub fn get_extra_data_value0_b(&self) -> Option<&ExtraDataValue0B> {
        match self.get_by_type(0x0B) { Some(ExtraData::ExtraDataValue0B(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value0_b_mut(&mut self) -> Option<&mut ExtraDataValue0B> {
        match self.get_by_type_mut(0x0B) { Some(ExtraData::ExtraDataValue0B(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x06.
    pub fn get_extra_editor_id(&self) -> Option<&ExtraEditorID> {
        match self.get_by_type(0x06) { Some(ExtraData::ExtraEditorID(v)) => Some(v), _ => None }
    }
    pub fn get_extra_editor_id_mut(&mut self) -> Option<&mut ExtraEditorID> {
        match self.get_by_type_mut(0x06) { Some(ExtraData::ExtraEditorID(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x38.
    pub fn get_extra_data_value38(&self) -> Option<&ExtraDataValue38> {
        match self.get_by_type(0x38) { Some(ExtraData::ExtraDataValue38(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value38_mut(&mut self) -> Option<&mut ExtraDataValue38> {
        match self.get_by_type_mut(0x38) { Some(ExtraData::ExtraDataValue38(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x52.
    pub fn get_extra_data_value52(&self) -> Option<&ExtraDataValue52> {
        match self.get_by_type(0x52) { Some(ExtraData::ExtraDataValue52(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value52_mut(&mut self) -> Option<&mut ExtraDataValue52> {
        match self.get_by_type_mut(0x52) { Some(ExtraData::ExtraDataValue52(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x10.
    pub fn get_extra_data_value10(&self) -> Option<&ExtraDataValue10> {
        match self.get_by_type(0x10) { Some(ExtraData::ExtraDataValue10(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value10_mut(&mut self) -> Option<&mut ExtraDataValue10> {
        match self.get_by_type_mut(0x10) { Some(ExtraData::ExtraDataValue10(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x7C.
    pub fn get_extra_guarded_ref_data(&self) -> Option<&ExtraGuardedRefData> {
        match self.get_by_type(0x7C) { Some(ExtraData::ExtraGuardedRefData(v)) => Some(v), _ => None }
    }
    pub fn get_extra_guarded_ref_data_mut(&mut self) -> Option<&mut ExtraGuardedRefData> {
        match self.get_by_type_mut(0x7C) { Some(ExtraData::ExtraGuardedRefData(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x02.
    pub fn get_extra_cell3_d(&self) -> Option<&ExtraCell3D> {
        match self.get_by_type(0x02) { Some(ExtraData::ExtraCell3D(v)) => Some(v), _ => None }
    }
    pub fn get_extra_cell3_d_mut(&mut self) -> Option<&mut ExtraCell3D> {
        match self.get_by_type_mut(0x02) { Some(ExtraData::ExtraCell3D(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x01.
    pub fn get_extra_havok(&self) -> Option<&ExtraHavok> {
        match self.get_by_type(0x01) { Some(ExtraData::ExtraHavok(v)) => Some(v), _ => None }
    }
    pub fn get_extra_havok_mut(&mut self) -> Option<&mut ExtraHavok> {
        match self.get_by_type_mut(0x01) { Some(ExtraData::ExtraHavok(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x0A.
    pub fn get_extra_cell_canopy_shadow_mask(&self) -> Option<&ExtraCellCanopyShadowMask> {
        match self.get_by_type(0x0A) { Some(ExtraData::ExtraCellCanopyShadowMask(v)) => Some(v), _ => None }
    }
    pub fn get_extra_cell_canopy_shadow_mask_mut(&mut self) -> Option<&mut ExtraCellCanopyShadowMask> {
        match self.get_by_type_mut(0x0A) { Some(ExtraData::ExtraCellCanopyShadowMask(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x29.
    pub fn get_extra_data_value29(&self) -> Option<&ExtraDataValue29> {
        match self.get_by_type(0x29) { Some(ExtraData::ExtraDataValue29(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value29_mut(&mut self) -> Option<&mut ExtraDataValue29> {
        match self.get_by_type_mut(0x29) { Some(ExtraData::ExtraDataValue29(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x35.
    pub fn get_extra_player_crime_list(&self) -> Option<&ExtraPlayerCrimeList> {
        match self.get_by_type(0x35) { Some(ExtraData::ExtraPlayerCrimeList(v)) => Some(v), _ => None }
    }
    pub fn get_extra_player_crime_list_mut(&mut self) -> Option<&mut ExtraPlayerCrimeList> {
        match self.get_by_type_mut(0x35) { Some(ExtraData::ExtraPlayerCrimeList(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x40.
    pub fn get_extra_data_value40(&self) -> Option<&ExtraDataValue40> {
        match self.get_by_type(0x40) { Some(ExtraData::ExtraDataValue40(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value40_mut(&mut self) -> Option<&mut ExtraDataValue40> {
        match self.get_by_type_mut(0x40) { Some(ExtraData::ExtraDataValue40(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x49.
    pub fn get_extra_data_value49(&self) -> Option<&ExtraDataValue49> {
        match self.get_by_type(0x49) { Some(ExtraData::ExtraDataValue49(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value49_mut(&mut self) -> Option<&mut ExtraDataValue49> {
        match self.get_by_type_mut(0x49) { Some(ExtraData::ExtraDataValue49(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x61.
    pub fn get_extra_data_value61(&self) -> Option<&ExtraDataValue61> {
        match self.get_by_type(0x61) { Some(ExtraData::ExtraDataValue61(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value61_mut(&mut self) -> Option<&mut ExtraDataValue61> {
        match self.get_by_type_mut(0x61) { Some(ExtraData::ExtraDataValue61(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x6C.
    pub fn get_extra_data_value6c(&self) -> Option<&ExtraDataValue6C> {
        match self.get_by_type(0x6C) { Some(ExtraData::ExtraDataValue6C(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value6c_mut(&mut self) -> Option<&mut ExtraDataValue6C> {
        match self.get_by_type_mut(0x6C) { Some(ExtraData::ExtraDataValue6C(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x78.
    pub fn get_extra_data_value78(&self) -> Option<&ExtraDataValue78> {
        match self.get_by_type(0x78) { Some(ExtraData::ExtraDataValue78(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value78_mut(&mut self) -> Option<&mut ExtraDataValue78> {
        match self.get_by_type_mut(0x78) { Some(ExtraData::ExtraDataValue78(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x09.
    pub fn get_extra_data_value09(&self) -> Option<&ExtraDataValue09> {
        match self.get_by_type(0x09) { Some(ExtraData::ExtraDataValue09(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value09_mut(&mut self) -> Option<&mut ExtraDataValue09> {
        match self.get_by_type_mut(0x09) { Some(ExtraData::ExtraDataValue09(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x12.
    pub fn get_extra_data_value12(&self) -> Option<&ExtraDataValue12> {
        match self.get_by_type(0x12) { Some(ExtraData::ExtraDataValue12(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value12_mut(&mut self) -> Option<&mut ExtraDataValue12> {
        match self.get_by_type_mut(0x12) { Some(ExtraData::ExtraDataValue12(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x2D.
    pub fn get_extra_data_value2_d(&self) -> Option<&ExtraDataValue2D> {
        match self.get_by_type(0x2D) { Some(ExtraData::ExtraDataValue2D(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value2_d_mut(&mut self) -> Option<&mut ExtraDataValue2D> {
        match self.get_by_type_mut(0x2D) { Some(ExtraData::ExtraDataValue2D(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x3E.
    pub fn get_extra_cannot_wear(&self) -> Option<&ExtraCannotWear> {
        match self.get_by_type(0x3E) { Some(ExtraData::ExtraCannotWear(v)) => Some(v), _ => None }
    }
    pub fn get_extra_cannot_wear_mut(&mut self) -> Option<&mut ExtraCannotWear> {
        match self.get_by_type_mut(0x3E) { Some(ExtraData::ExtraCannotWear(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x5E.
    pub fn get_extra_data_value5_e(&self) -> Option<&ExtraDataValue5E> {
        match self.get_by_type(0x5E) { Some(ExtraData::ExtraDataValue5E(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value5_e_mut(&mut self) -> Option<&mut ExtraDataValue5E> {
        match self.get_by_type_mut(0x5E) { Some(ExtraData::ExtraDataValue5E(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x60.
    pub fn get_extra_data_value60(&self) -> Option<&ExtraDataValue60> {
        match self.get_by_type(0x60) { Some(ExtraData::ExtraDataValue60(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value60_mut(&mut self) -> Option<&mut ExtraDataValue60> {
        match self.get_by_type_mut(0x60) { Some(ExtraData::ExtraDataValue60(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x82.
    pub fn get_extra_data_value82(&self) -> Option<&ExtraDataValue82> {
        match self.get_by_type(0x82) { Some(ExtraData::ExtraDataValue82(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value82_mut(&mut self) -> Option<&mut ExtraDataValue82> {
        match self.get_by_type_mut(0x82) { Some(ExtraData::ExtraDataValue82(v)) => Some(v), _ => None }
    }
}


impl ExtraDataList {
    // ---- typed value accessors (canon getter/setter family) ----

    /// Count getter: the count field, defaulting to 1 when absent.
    pub fn get_count(&self) -> i16 {
        match self.get_extra_count() {
            Some(c) => c.count,
            None => 1,
        }
    }

    /// Health getter: the health field, defaulting to 1.0 when absent.
    pub fn get_health(&self) -> f32 {
        match self.get_extra_health() {
            Some(h) => h.health,
            None => 1.0,
        }
    }

    /// Health-percentage getter: falls back to the shared canon global.
    pub fn get_health_percentage(&self) -> f32 {
        match self.get_extra_health_percentage() {
            Some(h) => h.health,
            None => SHARED_FLOAT_DEFAULT,
        }
    }

    /// Health-percentage setter: writes the entry, creating it if absent.
    pub fn set_health_percentage(&mut self, value: f32) {
        if let Some(h) = self.get_extra_health_percentage_mut() {
            h.health = value;
            return;
        }
        self.add(ExtraData::ExtraHealthPercentage(ExtraHealthPercentage { health: value }));
    }

    /// Byte-value (0x26) setter: writes the entry, creating it if absent.
    pub fn set_byte_value_26(&mut self, value: u8) {
        if let Some(b) = self.get_extra_byte_value26_mut() {
            b.value = value;
            return;
        }
        self.add(ExtraData::ExtraByteValue26(ExtraByteValue26 { value }));
    }

    /// Float-value (0x27) setter: writes the entry, creating it if absent.
    pub fn set_float_value_27(&mut self, value: f32) {
        if let Some(f) = self.get_extra_float_value27_mut() {
            f.value = value;
            return;
        }
        self.add(ExtraData::ExtraFloatValue27(ExtraFloatValue27 { value }));
    }

    /// Float-value (0x56) setter: writes the entry, creating it if absent.
    pub fn set_float_value_56(&mut self, value: f32) {
        if let Some(f) = self.get_extra_float_value56_mut() {
            f.value = value;
            return;
        }
        self.add(ExtraData::ExtraFloatValue56(ExtraFloatValue56 { value }));
    }

    /// Radius setter: 0.0 removes the entry; otherwise writes or creates.
    pub fn set_radius(&mut self, radius: f32) {
        if radius == 0.0 {
            self.remove_by_type(0x5C);
            return;
        }
        if let Some(r) = self.get_extra_radius_mut() {
            r.radius = radius;
            return;
        }
        self.add(ExtraData::ExtraRadius(ExtraRadius { radius }));
    }

    /// Radiation setter: 0.0 removes the entry; otherwise writes or creates.
    pub fn set_radiation(&mut self, radiation: f32) {
        if radiation == 0.0 {
            self.remove_by_type(0x5D);
            return;
        }
        if let Some(r) = self.get_extra_radiation_mut() {
            r.radiation = radiation;
            return;
        }
        self.add(ExtraData::ExtraRadiation(ExtraRadiation { radiation }));
    }

    /// Script setter: writes the script field of the existing entry, or
    /// creates the entry with it.
    pub fn set_script(&mut self, script: FormRef) {
        if let Some(s) = self.get_extra_script_mut() {
            s.script = script;
            return;
        }
        self.add(ExtraData::ExtraScript(ExtraScript { script, script_data: 0 }));
    }

    /// Clear the script entry's second field.
    pub fn clear_script_data(&mut self) {
        if let Some(s) = self.get_extra_script_mut() {
            s.script_data = 0;
        }
    }

    /// Enable/disable the 0x1F marker entry.
    pub fn set_enable_parent(&mut self, enable: bool) {
        let has = self.has_type(0x1F);
        if enable {
            if !has {
                self.add(ExtraData::ExtraEnableParent(ExtraEnableParent));
            }
        } else if has {
            self.remove_by_type(0x1F);
        }
    }

    /// Canon add accessor for type 0x20: an existing entry is written
    /// first, then a new entry is still appended and returned.
    pub fn add_value_20(&mut self, value: i32) -> &ExtraData {
        if let Some(v) = self.get_extra_data_value20_mut() {
            v.value = value;
        }
        self.add(ExtraData::ExtraDataValue20(ExtraDataValue20 { value }));
        self.entries.last().unwrap()
    }

    /// Timed-value setter: a supplied value is applied to the held data
    /// (creating the entry when absent); None removes the entry.
    pub fn set_timed_value(&mut self, value: Option<TimedValueData>) {
        match value {
            Some(v) => {
                if let Some(t) = self.get_extra_timed_value_mut() {
                    t.timed = v;
                    return;
                }
                self.add(ExtraData::ExtraTimedValue(ExtraTimedValue { timed: v }));
            }
            None => self.remove_by_type(0x68),
        }
    }

    /// Teleport data getter: the held teleport data, or None.
    pub fn get_teleport_data(&self) -> Option<&TeleportData> {
        self.get_extra_teleport().map(|t| &t.data)
    }

    /// Lock-data setter: replaces the held lock data, creating the entry
    /// when absent.
    pub fn set_lock_data(&mut self, data: LockData) {
        if let Some(l) = self.get_extra_lock_mut() {
            l.data = data;
            return;
        }
        self.add(ExtraData::ExtraLock(ExtraLock { data }));
    }

    /// Package-start-location setter: creates the entry when absent;
    /// otherwise updates it. On both paths the location is the world
    /// handle when it is non-zero and the cell handle otherwise. The
    /// update path writes location and position only; the angle field
    /// is written solely by the constructor on the create path.
    pub fn set_package_start_location(
        &mut self,
        world: FormRef,
        cell: FormRef,
        position: [f32; 3],
        rotation: f32,
    ) {
        let location = if world != 0 { world } else { cell };
        if self.get_extra_package_start_location().is_none() {
            self.add(ExtraData::ExtraPackageStartLocation(ExtraPackageStartLocation {
                location,
                position,
                z_angle: rotation,
            }));
            return;
        }
        let entry = self.get_extra_package_start_location_mut().unwrap();
        entry.location = location;
        entry.position = position;
    }

    /// Package setter: with a null package, an existing entry is
    /// removed and an absent one is a no-op. With a non-null package
    /// the call first passes a gate made of checks on the package
    /// object itself, in this order: when the first check holds and
    /// the package's type byte is not 1 the call returns; when the
    /// second check holds the call returns; and when the type byte
    /// is 0x18 or 0x17 the call returns. Those checks and the type
    /// byte are the package object's own state, not list state, so
    /// the caller supplies them (`first_package_check`,
    /// `second_package_check`, `package_type`); the gate is skipped
    /// entirely for a null package. Past the gate, the six values
    /// are written to the entry, creating it when absent. The
    /// entry's serialized-length field has no counterpart in the
    /// canon object, so the create path constructs it as zero and
    /// the update path leaves it untouched.
    pub fn set_package(
        &mut self,
        package: FormRef,
        value: i32,
        options: i32,
        flag_18: bool,
        flag_19: bool,
        flag_1a: bool,
        first_package_check: bool,
        second_package_check: bool,
        package_type: u8,
    ) {
        if package != 0 {
            if first_package_check && package_type != 1 {
                return;
            }
            if second_package_check {
                return;
            }
            if package_type == 0x18 || package_type == 0x17 {
                return;
            }
        }
        if package == 0 {
            if self.get_extra_package().is_some() {
                self.remove_entry_of_type(0x19);
            }
            return;
        }
        if let Some(v) = self.get_extra_package_mut() {
            v.package_data = package;
            v.field_10 = value;
            v.field_14 = options;
            v.flag_18 = flag_18;
            v.flag_19 = flag_19;
            v.flag_1a = flag_1a;
            return;
        }
        self.add(ExtraData::ExtraPackage(ExtraPackage::new(
            package, 0, value, options, flag_18, flag_19, flag_1a,
        )));
    }

    /// Starting-position setter: returns the existing entry unchanged
    /// when present; otherwise creates it from the supplied rotation
    /// and position triples (copied from the source reference by the
    /// canon body) and returns the created entry.
    pub fn set_starting_position(
        &mut self,
        rotation: [f32; 3],
        position: [f32; 3],
    ) -> &ExtraData {
        if self.get_extra_starting_position().is_none() {
            self.add(ExtraData::ExtraStartingPosition(ExtraStartingPosition::new(
                rotation, position,
            )));
        }
        self.get_by_type(0x0F).unwrap()
    }

    /// Container-changes value setter: a zero value is a complete
    /// no-op (the canon body returns before any lookup); a non-zero
    /// value is written to the entry, creating it when absent.
    pub fn set_container_changes_value(&mut self, value: i32) {
        if value == 0 {
            return;
        }
        if let Some(v) = self.get_extra_int_value15_mut() {
            v.value = value;
            return;
        }
        self.add(ExtraData::ExtraIntValue15(ExtraIntValue15 { value }));
    }

    /// Reference-pointer setter: when the combined external gate
    /// (a manager check plus a check on the value itself, neither of
    /// which is modelled here) blocks the call, it returns without
    /// touching the list; otherwise the value is written to the
    /// entry, creating it when absent.
    pub fn set_reference_pointer(&mut self, value: u32, blocked: bool) {
        if blocked {
            return;
        }
        if let Some(v) = self.get_extra_data_value1_c_mut() {
            v.value = value;
            return;
        }
        self.add(ExtraData::ExtraDataValue1C(ExtraDataValue1C { value }));
    }

    /// Trespass-package setter: writes the package handle to the
    /// entry, creating it when absent. Replacing a held package
    /// releases the old one (reference-count bookkeeping modelled as
    /// the value replacement itself).
    pub fn set_trespass_package(&mut self, package: u32) {
        if let Some(v) = self.get_extra_value_mut() {
            v.value = package as i32;
            return;
        }
        self.add(ExtraData::ExtraValue(ExtraValue { value: package as i32 }));
    }

    /// Leveled-item setter: writes the value to the entry, creating
    /// it when absent, and clears the entry's flag byte on both
    /// paths (the constructor sets the flag, and the canon body
    /// clears it again after the create-or-find).
    pub fn set_leveled_item(&mut self, value: i32) {
        if let Some(v) = self.get_extra_int_value2_f_mut() {
            v.value = value;
            v.flag = 0;
            return;
        }
        self.add(ExtraData::ExtraIntValue2F(ExtraIntValue2F { value, flag: 0 }));
    }

    /// Run-once pack registration: ensures the entry exists (creating
    /// it with an empty pack list when absent), then records the
    /// pack in the entry's list. A pack that is already recorded
    /// keeps its position and has the byte stored for it rewritten;
    /// a new pack goes at the head of the list, ahead of every pack
    /// recorded earlier. The byte stored per pack is the low byte
    /// of the second argument.
    pub fn add_run_once_pack(&mut self, pack: FormRef, byte_value: i32) {
        let byte = byte_value as u8;
        if self.get_extra_run_once_packs().is_none() {
            self.add(ExtraData::ExtraRunOncePacks(ExtraRunOncePacks::new(vec![])));
        }
        let packs = &mut self.get_extra_run_once_packs_mut().unwrap().packs;
        if let Some(element) = packs.iter_mut().find(|element| element.0 == pack) {
            element.1 = byte;
        } else {
            packs.insert(0, (pack, byte));
        }
    }

    /// Item-dropper data setter: a zero value removes the entry;
    /// otherwise the value is written to the entry, creating it when
    /// absent (the constructor zeroes the field and the canon body
    /// stores the value after the create).
    pub fn set_item_dropper_data(&mut self, value: u32) {
        if value == 0 {
            self.remove_by_type(0x39);
            return;
        }
        if let Some(v) = self.get_extra_multi_bound_data_mut() {
            v.data = value;
            return;
        }
        self.add(ExtraData::ExtraMultiBoundData(ExtraMultiBoundData { data: value }));
    }

    /// Data-value (0x6C) setter: a zero value removes the entry;
    /// otherwise the value is written to the entry, creating it when
    /// absent.
    pub fn set_data_value_6c(&mut self, value: u32) {
        if value == 0 {
            self.remove_by_type(0x6C);
            return;
        }
        if let Some(v) = self.get_extra_data_value6c_mut() {
            v.value = value;
            return;
        }
        self.add(ExtraData::ExtraDataValue6C(ExtraDataValue6C { value }));
    }

    /// Data-value (0x70) setter: writes the value to the entry,
    /// creating it when absent.
    pub fn set_data_value_70(&mut self, value: i32) {
        if let Some(v) = self.get_extra_data_value70_mut() {
            v.data = value;
            return;
        }
        self.add(ExtraData::ExtraDataValue70(ExtraDataValue70 { data: value }));
    }

    /// Leveled-creature pair setter: when either handle is zero the
    /// entry is removed; otherwise both handles are written to the
    /// entry, creating it when absent (the constructor zeroes both
    /// fields and the canon body stores both after the create).
    pub fn set_leveled_creature_pair(&mut self, first: u32, second: u32) {
        if first == 0 || second == 0 {
            self.remove_by_type(0x2E);
            return;
        }
        if let Some(v) = self.get_extra_pair2_e_mut() {
            v.first = first as i32;
            v.second = second as i32;
            return;
        }
        self.add(ExtraData::ExtraPair2E(ExtraPair2E {
            first: first as i32,
            second: second as i32,
        }));
    }

    /// Seen-data setter: a zero value removes the entry; otherwise
    /// the value is written to the entry, creating it when absent
    /// (replacing a held value releases the old one, modelled as the
    /// value replacement itself).
    pub fn set_seen_data(&mut self, value: u32) {
        if value == 0 {
            self.remove_by_type(0x05);
            return;
        }
        if let Some(v) = self.get_extra_data_value05_mut() {
            v.value = value;
            return;
        }
        self.add(ExtraData::ExtraDataValue05(ExtraDataValue05 { value }));
    }

    /// North-rotation setter: a zero value removes the entry;
    /// otherwise the value is written to the entry, creating it
    /// when absent. An unordered (NaN) value compares unequal to
    /// zero, so it is stored like any other non-zero value.
    pub fn set_north_rotation(&mut self, value: f32) {
        if value == 0.0 {
            self.remove_by_type(0x43);
            return;
        }
        if let Some(v) = self.get_extra_float_value43_mut() {
            v.value = value;
            return;
        }
        self.add(ExtraData::ExtraFloatValue43(ExtraFloatValue43 { value }));
    }

    /// Hot-key setter: stores the low byte of the value in the
    /// entry, creating it when absent.
    pub fn set_hot_key(&mut self, value: i32) {
        let byte = value as u8;
        if let Some(v) = self.get_extra_byte_value4_a_mut() {
            v.value = byte;
            return;
        }
        self.add(ExtraData::ExtraByteValue4A(ExtraByteValue4A { value: byte }));
    }

    /// Info-general-topic setter: writes the value to the entry,
    /// creating it when absent.
    pub fn set_info_general_topic(&mut self, value: i32) {
        if let Some(v) = self.get_extra_info_general_topic_mut() {
            v.value = value;
            return;
        }
        self.add(ExtraData::ExtraInfoGeneralTopic(ExtraInfoGeneralTopic::new(value, 0)));
    }

    /// Pair (0x5B) setter: writes both fields to the entry, creating
    /// it when absent.
    pub fn set_pair_5b(&mut self, first: i32, second: i32) {
        if let Some(v) = self.get_extra_pair5_b_mut() {
            v.first = first;
            v.second = second;
            return;
        }
        self.add(ExtraData::ExtraPair5B(ExtraPair5B { first, second }));
    }

    /// Faction-changes entry creation: creates the entry only when
    /// absent; a present entry is left completely untouched.
    pub fn ensure_faction_changes_entry(&mut self) {
        if self.get_extra_data_value5_e().is_none() {
            self.add(ExtraData::new_for_type_94());
        }
    }

    /// Consume the saved-animation entry: returns its data and removes
    /// the entry, or None when absent.
    pub fn take_saved_animation(&mut self) -> Option<u32> {
        let data = self.get_extra_saved_animation()?.data;
        self.remove_by_type(0x42);
        Some(data)
    }

    /// Consume the saved-Havok-data entry: returns its data and removes
    /// the entry, or None when absent.
    pub fn take_saved_havok_data(&mut self) -> Option<u32> {
        let data = self.get_extra_saved_havok_data()?.data;
        self.remove_by_type(0x3D);
        Some(data)
    }

    /// Ammo setter: when either the ammo form or the count is
    /// zero the entry is removed by type; otherwise both fields are
    /// written to the entry, creating it when absent.
    pub fn set_ammo(&mut self, ammo: FormRef, count: i32) {
        if ammo == 0 || count == 0 {
            self.remove_by_type(0x6E);
            return;
        }
        if let Some(a) = self.get_extra_ammo_mut() {
            a.ammo = ammo;
            a.count = count;
            return;
        }
        self.add(ExtraData::ExtraAmmo(ExtraAmmo { ammo, count }));
    }

    /// Remove helpers for the single-type removers in the canon family.
    pub fn remove_ownership(&mut self) {
        self.remove_by_type(0x21);
    }
    pub fn remove_health_percentage(&mut self) {
        self.remove_by_type(0x25);
    }
    pub fn remove_count(&mut self) {
        self.remove_by_type(0x24);
    }
    pub fn remove_data_value_3f(&mut self) {
        self.remove_by_type(0x3F);
    }
    pub fn remove_script(&mut self) {
        self.remove_by_type(0x0D);
    }
    pub fn remove_health(&mut self) {
        self.remove_by_type(0x30);
    }
    pub fn remove_byte_data(&mut self) {
        self.remove_by_type(0x4E);
    }
    pub fn remove_pair_5b(&mut self) {
        self.remove_by_type(0x5B);
    }

    // ---- canon setter family (write-or-create / remove-on-sentinel) ----

    /// Ownership setter: an existing entry is removed for a null
    /// owner and written otherwise; a non-null owner creates the
    /// entry when absent.
    pub fn set_ownership(&mut self, owner: FormRef) {
        if self.get_extra_ownership().is_some() {
            if owner == 0 {
                self.remove_entry_of_type(0x21);
            } else if let Some(o) = self.get_extra_ownership_mut() {
                o.owner = owner;
            }
            return;
        }
        if owner != 0 {
            self.add(ExtraData::ExtraOwnership(ExtraOwnership { owner }));
        }
    }

    /// Global setter: an existing entry is removed for value 0 and
    /// written otherwise; a non-zero value creates the entry when
    /// absent.
    pub fn set_global(&mut self, value: i32) {
        if self.get_extra_global().is_some() {
            if value == 0 {
                self.remove_entry_of_type(0x22);
            } else if let Some(g) = self.get_extra_global_mut() {
                g.global = value as FormRef;
            }
            return;
        }
        if value != 0 {
            self.add(ExtraData::ExtraGlobal(ExtraGlobal { global: value as FormRef }));
        }
    }

    /// Rank setter: value -1 removes an existing entry and never
    /// creates one; any other value writes or creates the entry.
    pub fn set_rank(&mut self, value: i32) {
        if self.get_extra_int_value23().is_some() {
            if value == -1 {
                self.remove_entry_of_type(0x23);
            } else if let Some(r) = self.get_extra_int_value23_mut() {
                r.value = value;
            }
            return;
        }
        if value != -1 {
            self.add(ExtraData::ExtraIntValue23(ExtraIntValue23 { value }));
        }
    }

    /// Action setter: with no entry, value 1 does nothing and any
    /// other value creates the entry first; with an entry, value 1
    /// removes it while its trailing field is zero. The action byte
    /// is written last.
    pub fn set_action(&mut self, value: i32) {
        if self.get_extra_int_value0_e().is_none() {
            if value == 1 {
                return;
            }
            self.add(ExtraData::ExtraIntValue0E(ExtraIntValue0E::new(0)));
        } else if value == 1
            && self.get_extra_int_value0_e().map(|e| e.field_10) == Some(0)
        {
            self.remove_entry_of_type(0x0E);
            return;
        }
        if let Some(e) = self.get_extra_int_value0_e_mut() {
            e.value = (value as u8) as u32;
        }
    }

    /// Count setter: counts 0 and 1 remove an existing entry;
    /// any other count writes or creates the entry.
    pub fn set_count(&mut self, count: i16) {
        if count == 0 || count == 1 {
            if self.get_extra_count().is_some() {
                self.remove_entry_of_type(0x24);
            }
            return;
        }
        if let Some(c) = self.get_extra_count_mut() {
            c.count = count;
            return;
        }
        self.add(ExtraData::ExtraCount(ExtraCount { count }));
    }

    /// Health-percentage setter (type 0x7A class): value 1.0 removes
    /// the entry; any other value writes or creates it.
    pub fn set_health_perc(&mut self, value: f32) {
        if value != 1.0 {
            if let Some(h) = self.get_extra_health_perc_mut() {
                h.health_perc = value;
                return;
            }
            self.add(ExtraData::ExtraHealthPerc(ExtraHealthPerc { health_perc: value }));
        } else {
            self.remove_by_type(0x7A);
        }
    }

    /// Charge setter: writes the entry, creating it if absent.
    pub fn set_charge(&mut self, value: f32) {
        if let Some(c) = self.get_extra_charge_mut() {
            c.charge = value;
            return;
        }
        self.add(ExtraData::ExtraCharge(ExtraCharge { charge: value }));
    }

    /// Poison setter: writes the entry, creating it if absent
    /// (the canon body creates even for a null poison).
    pub fn set_poison(&mut self, poison: FormRef) {
        if let Some(p) = self.get_extra_poison_mut() {
            p.poison = poison;
            return;
        }
        self.add(ExtraData::ExtraPoison(ExtraPoison { poison }));
    }

    /// Music-type setter: value 0 removes an existing entry; a
    /// non-zero value writes or creates the entry.
    pub fn set_music_type(&mut self, value: i32) {
        if value == 0 {
            if self.get_extra_cell_music_type().is_some() {
                self.remove_entry_of_type(0x07);
            }
            return;
        }
        if self.get_extra_cell_music_type().is_none() {
            self.add(ExtraData::ExtraCellMusicType(ExtraCellMusicType { value }));
            return;
        }
        if let Some(m) = self.get_extra_cell_music_type_mut() {
            m.value = value;
        }
    }

    /// Acoustic-space setter: a null value removes an existing
    /// entry; a non-null value writes or creates the entry.
    pub fn set_acoustic_space(&mut self, value: FormRef) {
        if value == 0 {
            if self.get_extra_data_value81().is_some() {
                self.remove_entry_of_type(0x81);
            }
            return;
        }
        if let Some(a) = self.get_extra_data_value81_mut() {
            a.value = value;
            return;
        }
        self.add(ExtraData::ExtraDataValue81(ExtraDataValue81 { value }));
    }

    /// Cell-climate setter: a null value removes an existing entry;
    /// a non-null value writes or creates the entry.
    pub fn set_cell_climate(&mut self, value: FormRef) {
        if value == 0 {
            if self.get_extra_cell_climate().is_some() {
                self.remove_entry_of_type(0x08);
            }
            return;
        }
        if let Some(c) = self.get_extra_cell_climate_mut() {
            c.climate = value;
            return;
        }
        self.add(ExtraData::ExtraCellClimate(ExtraCellClimate { climate: value }));
    }

    /// Cell-image-space setter: a null value removes an existing
    /// entry; a non-null value writes or creates the entry.
    pub fn set_cell_image_space(&mut self, value: FormRef) {
        if value == 0 {
            if self.get_extra_cell_image_space().is_some() {
                self.remove_entry_of_type(0x59);
            }
            return;
        }
        if let Some(c) = self.get_extra_cell_image_space_mut() {
            c.image_space = value;
            return;
        }
        self.add(ExtraData::ExtraCellImageSpace(ExtraCellImageSpace { image_space: value }));
    }

    /// Type 0x03 setter: a non-null value writes or creates the
    /// entry; null removes the entry by type.
    pub fn set_data_value_03(&mut self, value: u32) {
        if value != 0 {
            if let Some(v) = self.get_extra_data_value03_mut() {
                v.value = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue03(ExtraDataValue03 { value }));
        } else {
            self.remove_by_type(0x03);
        }
    }

    /// Position (type 0x13) setter: creates the entry when absent,
    /// then writes the position triple.
    pub fn set_position_13(&mut self, position: [f32; 3]) {
        if let Some(v) = self.get_extra_data_value13_mut() {
            v.position = position;
            return;
        }
        self.add(ExtraData::ExtraDataValue13(ExtraDataValue13 { position }));
    }

    /// Seed byte (type 0x31) setter: the sentinel value 255 removes
    /// an existing entry; any other value writes or creates it.
    pub fn set_seed_value(&mut self, value: u8) {
        if value != 255 {
            if let Some(v) = self.get_extra_byte_value31_mut() {
                v.value = value;
                return;
            }
            self.add(ExtraData::ExtraByteValue31(ExtraByteValue31 { value }));
            return;
        }
        if self.get_extra_byte_value31().is_some() {
            self.remove_entry_of_type(0x31);
        }
    }

    /// Enable-parent reference setter (type 0x37): a non-null
    /// reference writes or creates the entry; null removes it.
    pub fn set_enable_parent_ref(&mut self, reference: FormRef) {
        if reference != 0 {
            if let Some(v) = self.get_extra_enable_parent_ref_mut() {
                v.reference = reference;
                return;
            }
            self.add(ExtraData::ExtraEnableParentRef(ExtraEnableParentRef::new(reference)));
        } else {
            self.remove_by_type(0x37);
        }
    }

    /// Enable-parent flags setter (type 0x37): writes the flags byte
    /// of the existing entry only.
    pub fn set_enable_parent_flags(&mut self, flags: u8) {
        if let Some(v) = self.get_extra_enable_parent_ref_mut() {
            v.flags = flags;
        }
    }

    /// Type 0x3B setter: a non-null value writes or creates the
    /// entry; null removes the entry by type.
    pub fn set_data_value_3b(&mut self, value: u32) {
        if value != 0 {
            if let Some(v) = self.get_extra_data_value3_b_mut() {
                v.value = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue3B(ExtraDataValue3B { value }));
        } else {
            self.remove_by_type(0x3B);
        }
    }

    /// Type 0x51 setter: a non-null value writes or creates the
    /// entry; null removes the entry by type.
    pub fn set_data_value_51(&mut self, value: u32) {
        if value != 0 {
            if let Some(v) = self.get_extra_data_value51_mut() {
                v.data = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue51(ExtraDataValue51 { data: value }));
        } else {
            self.remove_by_type(0x51);
        }
    }

    /// Type 0x3C setter: a non-null value writes or creates the
    /// entry; null removes the entry by type.
    pub fn set_data_value_3c(&mut self, value: i32) {
        if value != 0 {
            if let Some(v) = self.get_extra_data_value3_c_mut() {
                v.value = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue3C(ExtraDataValue3C { value }));
        } else {
            self.remove_by_type(0x3C);
        }
    }

    /// Type 0x1E setter: any value other than 4 writes or creates
    /// the entry; value 4 removes the entry by type.
    pub fn set_data_value_1e(&mut self, value: i32) {
        if value != 4 {
            if let Some(v) = self.get_extra_data_value1_e_mut() {
                v.data = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue1E(ExtraDataValue1E { data: value }));
        } else {
            self.remove_by_type(0x1E);
        }
    }

    /// Crosshair-target setter (type 0x44): a non-null value writes
    /// or creates the entry; null removes the entry by type.
    pub fn set_x_target(&mut self, value: FormRef) {
        if value != 0 {
            if let Some(v) = self.get_extra_data_value44_mut() {
                v.value = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue44(ExtraDataValue44 { value }));
        } else {
            self.remove_by_type(0x44);
        }
    }

    /// Encounter-zone setter (type 0x74): a non-null value writes or
    /// creates the entry; null removes the entry by type.
    pub fn set_encounter_zone(&mut self, value: FormRef) {
        if value != 0 {
            if let Some(v) = self.get_extra_data_value74_mut() {
                v.data = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue74(ExtraDataValue74 { data: value }));
        } else {
            self.remove_by_type(0x74);
        }
    }

    /// Emittance-source setter (type 0x67): a non-null value writes
    /// or creates the entry; null removes the entry by type.
    pub fn set_emittance_source(&mut self, value: FormRef) {
        if value != 0 {
            if let Some(v) = self.get_extra_data_value67_mut() {
                v.value = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue67(ExtraDataValue67 { value }));
        } else {
            self.remove_by_type(0x67);
        }
    }

    /// Type 0x63 setter: a non-null value writes or creates the
    /// entry; null removes the entry by type.
    pub fn set_data_value_63(&mut self, value: i32) {
        if value != 0 {
            if let Some(v) = self.get_extra_data_value63_mut() {
                v.value = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue63(ExtraDataValue63 { value }));
        } else {
            self.remove_by_type(0x63);
        }
    }

    /// Type 0x62 setter: a non-null value replaces the held data
    /// (creating the entry when absent); null removes the entry.
    pub fn set_data_value_62(&mut self, value: u32) {
        if value != 0 {
            if let Some(v) = self.get_extra_data_value62_mut() {
                v.data = value;
                return;
            }
            self.add(ExtraData::ExtraDataValue62(ExtraDataValue62 { data: value }));
        } else {
            self.remove_by_type(0x62);
        }
    }

    /// Nav-mesh portal add: creates the entry only when absent,
    /// copying the source's portal dword and the source's word at
    /// +0x10; when the entry is present nothing is stored.
    pub fn add_nav_mesh_portal(&mut self, portal: u32, field_10: u16) {
        if self.get_extra_nav_mesh_portal().is_none() {
            self.add(ExtraData::ExtraNavMeshPortal(ExtraNavMeshPortal { portal, field_10 }));
        }
    }

    /// Cannot-wear marker update (type 0x3E): with the enable byte
    /// set, the marker entry is created when the owner flag reports
    /// it absent; with the enable byte clear, the entry is removed
    /// when the owner flag reports it present; the other two
    /// combinations do nothing. The entry is payload-less in canon.
    /// The owner flag is read in canon from the owning object's own
    /// byte (bit 6 of the byte at +0x0F, the marker's presence bit
    /// in canon's layout); this port takes it as a caller-supplied
    /// input, following the file's precedent for state held outside
    /// the list (as with the chunk loader's owner checks).
    pub fn set_cannot_wear(&mut self, enable: bool, owner_flag: bool) {
        if enable {
            if !owner_flag {
                self.add(ExtraData::ExtraCannotWear(ExtraCannotWear));
            }
        } else if owner_flag {
            self.remove_by_type(0x3E);
        }
    }

    /// Ignored-by-sandbox setter: a true value creates the marker
    /// when absent; a false value removes an existing marker.
    pub fn set_ignored_by_sandbox(&mut self, ignored: bool) {
        let has = self.get_extra_ignored_by_sandbox().is_some();
        if !has && ignored {
            self.add(ExtraData::ExtraIgnoredBySandbox(ExtraIgnoredBySandbox));
        } else if has && !ignored {
            self.remove_entry_of_type(0x80);
        }
    }

    /// Lit-water reference list update (type 0x85): adding places
    /// the reference at the head of the list unless already present
    /// (creating the entry when absent; a zero value is never
    /// recorded, as the canon list-prepend body treats zero as a
    /// no-op); removing deletes the first matching element and
    /// removes the entry when the list becomes empty.
    pub fn update_lit_water_ref(&mut self, value: FormRef, add: bool) {
        if self.get_extra_lit_water_refs().is_some() {
            if add {
                if value != 0 {
                    if let Some(v) = self.get_extra_lit_water_refs_mut() {
                        if !v.refs.contains(&value) {
                            v.refs.insert(0, value);
                        }
                    }
                }
            } else {
                let mut empty = false;
                if let Some(v) = self.get_extra_lit_water_refs_mut() {
                    if let Some(pos) = v.refs.iter().position(|r| *r == value) {
                        v.refs.remove(pos);
                    }
                    empty = v.refs.is_empty();
                }
                if empty {
                    self.remove_entry_of_type(0x85);
                }
            }
            return;
        }
        if add {
            self.add(ExtraData::ExtraLitWaterRefs(ExtraLitWaterRefs { refs: Vec::new() }));
            if value != 0 {
                if let Some(v) = self.get_extra_lit_water_refs_mut() {
                    v.refs.insert(0, value);
                }
            }
        }
    }

    /// Teleport-data setter returning the entry when one remains:
    /// an existing entry is removed for None (the canon body
    /// returns the removed entry itself; in this owned model the
    /// result is None after the removal) and has its held data
    /// replaced otherwise; Some creates the entry when absent, and
    /// None with no entry returns None. The held data is the canon
    /// data object held inline by value in this model.
    pub fn set_teleport_data(&mut self, data: Option<TeleportData>) -> Option<&ExtraData> {
        if self.get_extra_teleport().is_some() {
            match data {
                None => {
                    self.remove_entry_of_type(0x2B);
                    return None;
                }
                Some(d) => {
                    if let Some(t) = self.get_extra_teleport_mut() {
                        t.data = d;
                    }
                }
            }
            return self.get_by_type(0x2B);
        }
        if let Some(d) = data {
            self.add(ExtraData::ExtraTeleport(ExtraTeleport { data: d }));
            return self.get_by_type(0x2B);
        }
        None
    }

    /// Map-marker data getter: the held marker data handle, or 0
    /// when the entry is absent.
    pub fn get_map_marker_data(&self) -> u32 {
        match self.get_extra_map_marker_data() {
            Some(m) => m.value,
            None => 0,
        }
    }

    /// Map-marker data setter: an existing entry is removed for a
    /// null handle and has its held data replaced otherwise; a
    /// non-null handle creates the entry when absent. Returns the
    /// stored handle after the operation, or None.
    pub fn set_map_marker_data(&mut self, data: u32) -> Option<u32> {
        if self.get_extra_map_marker_data().is_some() {
            if data == 0 {
                self.remove_entry_of_type(0x2C);
                return None;
            }
            if let Some(m) = self.get_extra_map_marker_data_mut() {
                m.value = data;
            }
            return Some(data);
        }
        if data != 0 {
            self.add(ExtraData::ExtraMapMarkerData(ExtraMapMarkerData { value: data }));
            return Some(data);
        }
        None
    }

    /// Region-list setter: None removes an existing entry; Some
    /// replaces the held list handle, creating the entry when absent.
    pub fn set_region_list(&mut self, region_list: Option<u32>) {
        match region_list {
            None => {
                if self.get_extra_region_list().is_some() {
                    self.remove_entry_of_type(0x04);
                }
            }
            Some(list) => {
                if let Some(r) = self.get_extra_region_list_mut() {
                    r.region_list = list;
                    return;
                }
                self.add(ExtraData::ExtraRegionList(ExtraRegionList { region_list: list }));
            }
        }
    }

    /// Occlusion-plane setter: a non-null plane writes or creates
    /// the entry; null removes the entry by type.
    pub fn set_occlusion_plane(&mut self, plane: u32) {
        if plane != 0 {
            if let Some(p) = self.get_extra_occlusion_plane_mut() {
                p.plane = plane;
                return;
            }
            self.add(ExtraData::ExtraOcclusionPlane(ExtraOcclusionPlane { plane }));
        } else {
            self.remove_by_type(0x71);
        }
    }

    /// Primitive setter: appends a new entry for every non-null
    /// primitive, without checking for an existing entry.
    pub fn set_primitive(&mut self, primitive: u32) {
        if primitive != 0 {
            self.add(ExtraData::ExtraPrimitive(ExtraPrimitive { primitive }));
        }
    }

    /// Patrol data getter: the held patrol data handle, or 0 when
    /// the entry is absent.
    pub fn get_patrol_data(&self) -> u32 {
        match self.get_extra_patrol_ref_data() {
            Some(p) => p.data,
            None => 0,
        }
    }

    /// Patrol reference data setter: removes any existing entry,
    /// then appends a new one when the handle is non-null.
    pub fn set_patrol_ref_data(&mut self, data: u32) {
        if self.get_extra_patrol_ref_data().is_some() {
            self.remove_entry_of_type(0x6F);
        }
        if data != 0 {
            self.add(ExtraData::ExtraPatrolRefData(ExtraPatrolRefData { data }));
        }
    }

    /// Type 0x76 install setter: removes any existing entry, then
    /// appends a new one holding the supplied array when it is
    /// non-empty (an empty array is the null handle, which only
    /// removes). The argument is the array the entry's handle
    /// points to, held inline in this model.
    pub fn set_data_value_76(&mut self, slots: Vec<u32>) {
        if self.get_extra_data_value76().is_some() {
            self.remove_entry_of_type(0x76);
        }
        if !slots.is_empty() {
            self.add(ExtraData::ExtraDataValue76(ExtraDataValue76 { slots }));
        }
    }

    /// Portal reference data install setter: removes any existing
    /// entry, then appends a new one holding the supplied array
    /// when it is non-empty (an empty array is the null handle,
    /// which only removes).
    pub fn set_portal_ref_data(&mut self, slots: Vec<u32>) {
        if self.get_extra_portal_ref_data().is_some() {
            self.remove_entry_of_type(0x77);
        }
        if !slots.is_empty() {
            self.add(ExtraData::ExtraPortalRefData(ExtraPortalRefData { slots }));
        }
    }

    /// Room data setter: removes any existing entry, then appends a
    /// new one when the room data is present.
    pub fn set_room_data(&mut self, data: Option<RoomData>) {
        if self.get_extra_room_data().is_some() {
            self.remove_entry_of_type(0x7B);
        }
        if let Some(d) = data {
            self.add(ExtraData::ExtraRoomData(ExtraRoomData { data: d }));
        }
    }

    // ---- BESPOKE-8 D1 slice B rows ----

    /// Decal reference registration (type 0x57): a zero key does
    /// nothing. Otherwise the entry is found or created (creation
    /// starts with an empty record list) and the record for the
    /// key is upserted: an existing record's two value arrays are
    /// overwritten in place, a missing key appends a new record
    /// holding the key and both arrays.
    pub fn add_decal_ref(&mut self, key: u32, first: [u32; 3], second: [u32; 3]) {
        if key == 0 {
            return;
        }
        if self.get_extra_decal_refs().is_none() {
            self.add(ExtraData::ExtraDecalRefs(ExtraDecalRefs::new()));
        }
        let v = self.get_extra_decal_refs_mut().expect("entry present");
        match v.records.iter_mut().find(|r| r.key == key) {
            Some(record) => {
                record.first = first;
                record.second = second;
            }
            None => v.records.push(DecalRefRecord::new(key, first, second)),
        }
    }

    /// Room member registration (type 0x7B, first list): the item
    /// is appended to the room block's first reference list when
    /// it is not already recorded. When there is no entry, a
    /// non-zero item first creates the entry holding a zeroed
    /// room block; a zero item with no entry does nothing. With
    /// an entry present, the contains check runs for every item,
    /// zero included.
    pub fn add_room_ref(&mut self, item: FormRef) {
        if self.get_extra_room_data().is_none() {
            if item == 0 {
                return;
            }
            self.add(ExtraData::ExtraRoomData(ExtraRoomData::new(RoomData::default())));
        }
        let v = self.get_extra_room_data_mut().expect("entry present");
        if !v.data.refs.contains(&item) {
            v.data.refs.push(item);
        }
    }

    /// Room member registration (type 0x7B, second list): the
    /// same registration as `add_room_ref`, against the room
    /// block's second reference list.
    pub fn add_room_ref_at_8(&mut self, item: FormRef) {
        if self.get_extra_room_data().is_none() {
            if item == 0 {
                return;
            }
            self.add(ExtraData::ExtraRoomData(ExtraRoomData::new(RoomData::default())));
        }
        let v = self.get_extra_room_data_mut().expect("entry present");
        if !v.data.refs_at_8.contains(&item) {
            v.data.refs_at_8.push(item);
        }
    }

    /// Activation-reference flag (type 0x53): with an entry, the
    /// flag is set or cleared to match the argument. Without an
    /// entry, a set request creates the entry (with an empty
    /// record list and the flag set); a clear request does
    /// nothing.
    pub fn set_activate_ref_flag(&mut self, set: bool) {
        if let Some(v) = self.get_extra_activate_ref_mut() {
            v.flag_14 = set;
            return;
        }
        if set {
            let mut entry = ExtraActivateRef::new();
            entry.flag_14 = true;
            self.add(ExtraData::ExtraActivateRef(entry));
        }
    }

    /// Activation-reference registration (type 0x53): a zero
    /// reference does nothing. Otherwise the entry is found or
    /// created and the reference is appended with a zero time
    /// when it is not already recorded; a recorded reference is
    /// left untouched.
    pub fn add_activate_ref(&mut self, form: FormRef) {
        if form == 0 {
            return;
        }
        if self.get_extra_activate_ref().is_none() {
            self.add(ExtraData::ExtraActivateRef(ExtraActivateRef::new()));
        }
        let v = self.get_extra_activate_ref_mut().expect("entry present");
        if !v.entries.iter().any(|e| e.form == form) {
            v.entries.push(ActivateRefEntry::new(form, 0.0));
        }
    }

    /// Timed activation-reference registration (type 0x53): a
    /// zero reference does nothing. Otherwise the entry is found
    /// or created, the reference is appended when missing, and
    /// its recorded time is overwritten with the argument on both
    /// paths.
    pub fn add_activate_ref_timed(&mut self, form: FormRef, time: f32) {
        if form == 0 {
            return;
        }
        if self.get_extra_activate_ref().is_none() {
            self.add(ExtraData::ExtraActivateRef(ExtraActivateRef::new()));
        }
        let v = self.get_extra_activate_ref_mut().expect("entry present");
        match v.entries.iter_mut().find(|e| e.form == form) {
            Some(entry) => entry.time = time,
            None => v.entries.push(ActivateRefEntry::new(form, time)),
        }
    }

    /// Player crime list registration (type 0x35): the item is
    /// appended to the entry's list; when there is no entry, one
    /// is created whose list holds the item as its first element
    /// (the constructor itself appends it). There is no value
    /// test and no duplicate check: every call appends.
    pub fn add_player_crime(&mut self, item: u32) {
        if let Some(v) = self.get_extra_player_crime_list_mut() {
            v.items.push(item);
            return;
        }
        self.add(ExtraData::ExtraPlayerCrimeList(ExtraPlayerCrimeList::new(vec![item])));
    }

    /// Water zone map update (type 0x7E): the entry is found or
    /// created (creation starts with an empty map and no current
    /// item), then the map update runs. `readings` carries, for
    /// the key and for every recorded item, the fields the update
    /// reads from the item objects themselves — their float field
    /// and the dword this row returns — since those objects live
    /// outside this list and reading them is the caller's part.
    ///
    /// With `add` set, the key's count is stored as one (created
    /// or overwritten), and the key becomes the current item
    /// unless its float field is at or below the smallest finite
    /// float value. With `add` clear, a key whose count is above
    /// one is decremented and nothing else changes; otherwise the
    /// key is erased and the remaining items are scanned in
    /// order: an item becomes the current item when its float
    /// field strictly exceeds every value seen before it in the
    /// scan (which starts from the smallest finite float), and
    /// when no item qualifies the current item is unchanged.
    ///
    /// After the update, an empty map removes the entry and the
    /// row returns zero; a zero current item also returns zero.
    /// Otherwise the row returns the recorded dword field of the
    /// current item.
    pub fn update_water_zone_map(
        &mut self,
        key: u32,
        add: bool,
        readings: &[(u32, f32, u32)],
    ) -> u32 {
        if self.get_extra_water_zone_map().is_none() {
            self.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
        }
        let reading = |item: u32| readings.iter().find(|r| r.0 == item);
        {
            let v = self.get_extra_water_zone_map_mut().expect("entry present");
            if add {
                match v.entries.iter_mut().find(|e| e.0 == key) {
                    Some(pair) => pair.1 = 1,
                    None => v.entries.push((key, 1)),
                }
                let key_value = reading(key).map(|r| r.1).unwrap_or(0.0);
                if key_value > f32::MIN {
                    v.current = key;
                }
            } else {
                let stored = v
                    .entries
                    .iter()
                    .find(|e| e.0 == key)
                    .map(|e| e.1)
                    .unwrap_or(0);
                if stored > 1 {
                    let pair = v
                        .entries
                        .iter_mut()
                        .find(|e| e.0 == key)
                        .expect("counted entry");
                    pair.1 = stored - 1;
                } else {
                    v.entries.retain(|e| e.0 != key);
                    let mut best = f32::MIN;
                    let mut scanned = None;
                    for &(item, _) in &v.entries {
                        if let Some(r) = reading(item) {
                            if best < r.1 {
                                best = r.1;
                                scanned = Some(item);
                            }
                        }
                    }
                    if let Some(item) = scanned {
                        v.current = item;
                    }
                }
            }
        }
        let (is_empty, current) = {
            let v = self.get_extra_water_zone_map().expect("entry present");
            (v.entries.is_empty(), v.current)
        };
        if is_empty {
            self.remove_entry_of_type(0x7E);
            return 0;
        }
        if current == 0 {
            return 0;
        }
        reading(current).map(|r| r.2).unwrap_or(0)
    }

    /// Indexed array write (type 0x76): when there is no entry,
    /// or the entry's array handle is null (an empty array), and
    /// the value is non-zero, a fresh zeroed array of four slots
    /// is installed through the install setter first. The value
    /// is then stored at the given index of the entry's array.
    /// The original store is unchecked: an index past the end of
    /// the array has no defined result there, so this port leaves
    /// the array unchanged for such an index instead.
    pub fn write_data_value_76_slot(&mut self, value: u32, index: usize) {
        let needs_array = match self.get_extra_data_value76() {
            None => true,
            Some(v) => v.slots.is_empty(),
        };
        if needs_array && value != 0 {
            self.set_data_value_76(vec![0; 4]);
        }
        if let Some(v) = self.get_extra_data_value76_mut() {
            if index < v.slots.len() {
                v.slots[index] = value;
            }
        }
    }

    /// Portal reference row (types 0x77, 0x78, 0x79): first, the
    /// value is stored into this list's type 0x77 array at the
    /// given index — creating the entry with a fresh zeroed
    /// two-slot array through the install setter when there is
    /// no entry or its handle is null, and only when the value
    /// is non-zero. That store is unchecked in the original: an
    /// index past the end of the array has no defined result
    /// there, so this port leaves the array unchanged for such
    /// an index instead.
    ///
    /// The row then reads the scalar held by the type 0x79 entry
    /// of the value object's own list (zero when the value is
    /// zero or that entry is absent) and returns it. Which
    /// object's list that is can depend on the value object's
    /// room data — a check that lives outside this list — so the
    /// caller supplies the resolved list as `value_list`.
    /// Finally, when this list's type 0x78 entry holds an array,
    /// the read scalar is stored at slot 63 for index 0 or slot
    /// 64 for index 1 (other indices store nothing); an installed
    /// array shorter than the slot is first grown with zeros,
    /// since no row implemented so far fixes that array's
    /// creation size.
    pub fn update_portal_ref_data(
        &mut self,
        index: u32,
        value: u32,
        value_list: Option<&ExtraDataList>,
    ) -> u32 {
        let needs_array = match self.get_extra_portal_ref_data() {
            None => true,
            Some(v) => v.slots.is_empty(),
        };
        if needs_array && value != 0 {
            self.set_portal_ref_data(vec![0; 2]);
        }
        if let Some(v) = self.get_extra_portal_ref_data_mut() {
            let slot = index as usize;
            if slot < v.slots.len() {
                v.slots[slot] = value;
            }
        }
        let mut result = 0;
        if value != 0 {
            if let Some(list) = value_list {
                if let Some(entry) = list.get_by_type(0x79) {
                    result = entry.payload_dword_at(0xC).unwrap_or(0);
                }
            }
        }
        let slot = match index {
            0 => Some(63usize),
            1 => Some(64usize),
            _ => None,
        };
        if let Some(slot) = slot {
            if let Some(v) = self.get_extra_data_value78_mut() {
                if !v.slots.is_empty() {
                    if v.slots.len() <= slot {
                        v.slots.resize(slot + 1, 0);
                    }
                    v.slots[slot] = result;
                }
            }
        }
        result
    }

    /// Type 0x72 setter: removes any existing entry, then appends a
    /// new one when the data handle is non-null.
    pub fn set_data_value_72(&mut self, data: u32) {
        if self.get_extra_data_value72().is_some() {
            self.remove_entry_of_type(0x72);
        }
        if data != 0 {
            self.add(ExtraData::ExtraDataValue72(ExtraDataValue72 { data }));
        }
    }

    // ---- BESPOKE-8 D2 rows ----

    /// Guarded reference registration (type 0x7C): the entry is
    /// found or created (creation starts with an empty list), and
    /// on both paths the value is appended to the entry's list
    /// when it is not already recorded. The canon argument is an
    /// object whose first payload dword is the value; the port
    /// takes that dword directly.
    pub fn add_guarded_ref(&mut self, value: u32) {
        if self.get_extra_guarded_ref_data().is_none() {
            self.add(ExtraData::ExtraGuardedRefData(ExtraGuardedRefData::new(Vec::new())));
        }
        let v = self.get_extra_guarded_ref_data_mut().expect("entry present");
        if !v.entries.contains(&value) {
            v.entries.push(value);
        }
    }

    /// Cell 3D node setter (type 0x02): with a zero node and an
    /// entry whose stored node is also zero, the entry is removed;
    /// with a zero node and no entry, nothing happens. Otherwise
    /// the entry is found or created (created holding zero) and
    /// the node is stored into it, so a zero node stored into an
    /// entry holding a non-zero node leaves the entry in place
    /// holding zero. The stored value is a reference-counted
    /// object handle in the original code; the port stores the
    /// handle value, and releasing the previously held object is
    /// modelled as the value replacement itself.
    pub fn set_cell_3d_node(&mut self, node: u32) {
        if node == 0 {
            match self.get_extra_cell3_d() {
                None => return,
                Some(v) if v.cell_node == 0 => {
                    self.remove_by_type(0x02);
                    return;
                }
                Some(_) => {}
            }
        } else if self.get_extra_cell3_d().is_none() {
            self.add(ExtraData::ExtraCell3D(ExtraCell3D::new(0)));
        }
        if let Some(v) = self.get_extra_cell3_d_mut() {
            v.cell_node = node;
        }
    }

    /// Havok first-reference setter (type 0x01): a null value
    /// removes an existing entry and returns; with no entry it
    /// does nothing. A non-null value is stored into the entry's
    /// first reference word, creating the entry when absent with
    /// the value as the constructor's seed (the second reference
    /// word starts at zero). The stored value is a
    /// reference-counted object handle in the original code; the
    /// port stores the handle value, and releasing the previously
    /// held object is modelled as the value replacement itself.
    pub fn set_havok_first_ref(&mut self, value: u32) {
        if value == 0 {
            if self.get_extra_havok().is_some() {
                self.remove_by_type(0x01);
            }
            return;
        }
        if let Some(v) = self.get_extra_havok_mut() {
            v.first_ref = value;
            return;
        }
        self.add(ExtraData::ExtraHavok(ExtraHavok::new(value, 0)));
    }

    /// Havok second-reference setter (type 0x01): the value is
    /// stored into the entry's second reference word. With no
    /// entry, a non-null value first creates the entry with a
    /// zero constructor seed (both reference words zero) and the
    /// store then runs. A null value with no entry has no defined
    /// result in the original code (it writes through the missing
    /// entry), so the port models only the defined paths and
    /// leaves the list unchanged on that path. The stored value
    /// is a reference-counted object handle in the original code;
    /// the port stores the handle value, and releasing the
    /// previously held object is modelled as the value replacement
    /// itself.
    pub fn set_havok_second_ref(&mut self, value: u32) {
        if self.get_extra_havok().is_none() {
            if value == 0 {
                return;
            }
            self.add(ExtraData::ExtraHavok(ExtraHavok::new(0, 0)));
        }
        if let Some(v) = self.get_extra_havok_mut() {
            v.second_ref = value;
        }
    }

    /// Cell canopy shadow mask setter (type 0x0A): a zero state
    /// removes an existing entry and returns without handing out
    /// the rectangle (None). A non-zero state stores the state
    /// and the texture into the entry, creating it when absent
    /// (creation seeds both from the arguments), and hands out
    /// the entry's rectangle region. The texture is a
    /// reference-counted object handle in the original code; the
    /// port stores the handle value, and releasing the previously
    /// held object is modelled as the value replacement itself.
    /// The rectangle's first word is zero at creation here as a
    /// modelling choice: the original constructor never stores
    /// that word, so its creation value is not defined by the
    /// original code (the second word's zero is stored by the
    /// constructor and is proven).
    pub fn set_cell_canopy_shadow_mask(&mut self, state: i32, texture: u32) -> Option<&[u32; 2]> {
        if state == 0 {
            if self.get_extra_cell_canopy_shadow_mask().is_some() {
                self.remove_by_type(0x0A);
            }
            return None;
        }
        if self.get_extra_cell_canopy_shadow_mask().is_none() {
            self.add(ExtraData::ExtraCellCanopyShadowMask(ExtraCellCanopyShadowMask::new(
                state,
                texture,
                [0, 0],
            )));
        } else if let Some(v) = self.get_extra_cell_canopy_shadow_mask_mut() {
            v.state = state;
            v.texture = texture;
        }
        match self.get_extra_cell_canopy_shadow_mask() {
            Some(v) => Some(&v.rect),
            None => None,
        }
    }

    // ---- BESPOKE-7 get-or-create family ----

    /// Timed-value (0x69) setter: a zero value removes the entry by
    /// type; a non-zero value is written to the entry, creating it
    /// when absent.
    pub fn set_data_value_69(&mut self, value: u32) {
        if value == 0 {
            self.remove_by_type(0x69);
            return;
        }
        if let Some(v) = self.get_extra_data_value69_mut() {
            v.data = value;
            return;
        }
        self.add(ExtraData::ExtraDataValue69(ExtraDataValue69 { data: value }));
    }

    /// Data-value (0x10) setter returning the entry: the value is
    /// written to the entry, creating it when absent, and the entry
    /// is returned on both paths. A zero value still creates and
    /// stores (there is no null gate on the argument); replacing a
    /// held handle releases the old object, modelled as the value
    /// replacement itself.
    pub fn set_data_value_10(&mut self, value: u32) -> &ExtraData {
        if self.get_extra_data_value10().is_none() {
            self.add(ExtraData::ExtraDataValue10(ExtraDataValue10 { value }));
        } else if let Some(v) = self.get_extra_data_value10_mut() {
            v.value = value;
        }
        self.get_by_type(0x10).unwrap()
    }

    /// Heading-target setter: a null reference removes an existing
    /// entry and returns at once; otherwise the reference is written
    /// to the entry, creating it when absent — including for a null
    /// reference when no entry exists, which creates an entry
    /// holding zero. For a non-null reference the canon body then
    /// calls a method on the reference object itself; that call
    /// touches the object's own state, not the list, and is not
    /// modelled here.
    pub fn set_heading_target(&mut self, target: FormRef) {
        if target == 0 && self.get_extra_heading_target().is_some() {
            self.remove_entry_of_type(0x46);
            return;
        }
        if let Some(v) = self.get_extra_heading_target_mut() {
            v.target = target;
            return;
        }
        self.add(ExtraData::ExtraHeadingTarget(ExtraHeadingTarget { target }));
    }

    /// Health setter: a value of exactly 1.0 removes an existing
    /// entry; any other value is written to the entry, creating it
    /// when absent. The comparison is the canon floating-point
    /// equality, so an unordered (NaN) value compares unequal to
    /// 1.0 and is stored or created like any other value.
    pub fn set_health(&mut self, value: f32) {
        if value == 1.0 {
            if self.get_extra_health().is_some() {
                self.remove_entry_of_type(0x30);
            }
            return;
        }
        if let Some(v) = self.get_extra_health_mut() {
            v.health = value;
            return;
        }
        self.add(ExtraData::ExtraHealth(ExtraHealth { health: value }));
    }

    /// Seed byte (type 0x31) setter taking the canon integer
    /// argument: only its low byte is used — a low byte of 0xFF
    /// removes an existing entry, and any other low byte is stored
    /// in the entry, creating it when absent.
    pub fn set_seed_value_from_int(&mut self, value: i32) {
        let byte = value as u8;
        if byte == 0xFF {
            if self.get_extra_byte_value31().is_some() {
                self.remove_entry_of_type(0x31);
            }
            return;
        }
        if let Some(v) = self.get_extra_byte_value31_mut() {
            v.value = byte;
            return;
        }
        self.add(ExtraData::ExtraByteValue31(ExtraByteValue31 { value: byte }));
    }

    /// Data-value (0x49) setter: a zero form removes the entry by
    /// type; a non-zero form is written to the entry, creating it
    /// when absent (the constructor zeroes the field and the canon
    /// body stores the form after the create, so both paths end
    /// holding the form).
    pub fn set_data_value_49(&mut self, form: u32) {
        if form == 0 {
            self.remove_by_type(0x49);
            return;
        }
        if self.get_extra_data_value49().is_none() {
            self.add(ExtraData::ExtraDataValue49(ExtraDataValue49 { value: 0 }));
        }
        if let Some(v) = self.get_extra_data_value49_mut() {
            v.value = form;
        }
    }

    /// Data-value (0x50) flag setter: a true value stores the byte
    /// 1 in the entry, creating it when absent (the created entry's
    /// +0x0C byte is zero in canon, as this variant now models); a
    /// false value stores the byte 0 in an existing entry without
    /// removing it, and does nothing when absent.
    pub fn set_data_value_50_flag(&mut self, value: bool) {
        if value {
            if self.get_extra_data_value50().is_none() {
                self.add(ExtraData::ExtraDataValue50(ExtraDataValue50 { field_0c: 0, field_0d: 0 }));
            }
            if let Some(v) = self.get_extra_data_value50_mut() {
                v.field_0d = 1;
            }
        } else if let Some(v) = self.get_extra_data_value50_mut() {
            v.field_0d = 0;
        }
    }

    /// Data-value (0x50) value setter: a non-zero byte is stored at
    /// +0x0C, creating the entry when absent (creation installs 0 at
    /// +0x0C and 0xFF at +0x0D before the store, so both the created
    /// and the present path end holding the byte). A zero byte, when
    /// the entry is present, clears +0x0C to 0 and removes the entry
    /// only when the +0x0D byte is 0xFF; when absent it does nothing.
    pub fn set_data_value_50_value(&mut self, value: u8) {
        if value != 0 {
            if self.get_extra_data_value50().is_none() {
                self.add(ExtraData::ExtraDataValue50(ExtraDataValue50 { field_0c: 0, field_0d: 0xFF }));
            }
            if let Some(v) = self.get_extra_data_value50_mut() {
                v.field_0c = value;
            }
        } else if self.get_extra_data_value50().is_some() {
            let remove = {
                let v = self.get_extra_data_value50_mut().expect("entry present");
                v.field_0c = 0;
                v.field_0d == 0xFF
            };
            if remove {
                self.remove_entry_of_type(0x50);
            }
        }
    }

    /// Data-value (0x8C) setter: a zero value removes an existing
    /// entry; a non-zero value is written to the entry, creating it
    /// when absent.
    pub fn set_data_value_8c(&mut self, value: i32) {
        if value == 0 {
            if self.get_extra_data_value8_c().is_some() {
                self.remove_entry_of_type(0x8C);
            }
            return;
        }
        if let Some(v) = self.get_extra_data_value8_c_mut() {
            v.value = value as u32;
            return;
        }
        self.add(ExtraData::ExtraDataValue8C(ExtraDataValue8C { value: value as u32 }));
    }

    /// Data-value (0x89) setter: a non-zero value is written to the
    /// entry, creating it when absent (the constructor zeroes the
    /// field and the canon body stores the value after the create);
    /// a zero value removes an existing entry.
    pub fn set_data_value_89(&mut self, value: u32) {
        if value != 0 {
            if self.get_extra_data_value89().is_none() {
                self.add(ExtraData::ExtraDataValue89(ExtraDataValue89 { value: 0 }));
            }
            if let Some(v) = self.get_extra_data_value89_mut() {
                v.value = value;
            }
        } else if self.get_extra_data_value89().is_some() {
            self.remove_entry_of_type(0x89);
        }
    }

    /// Float-value (0x48) setter: with the enable flag set, the
    /// value is written to the entry, creating it when absent; with
    /// the flag clear, an existing entry is removed.
    pub fn set_float_value_48(&mut self, enable: bool, value: f32) {
        if enable {
            if let Some(v) = self.get_extra_float_value48_mut() {
                v.value = value;
                return;
            }
            self.add(ExtraData::ExtraFloatValue48(ExtraFloatValue48 { value }));
        } else if self.get_extra_float_value48().is_some() {
            self.remove_entry_of_type(0x48);
        }
    }

    /// Last-finished-sequence setter (replace semantics): any
    /// existing entry is removed by type first, unconditionally;
    /// then a supplied text creates a fresh entry holding it, and
    /// no text leaves the list without the entry.
    pub fn set_last_finished_sequence(&mut self, value: Option<&str>) {
        self.remove_by_type(0x41);
        if let Some(text) = value {
            self.add(ExtraData::ExtraLastFinishedSequence(ExtraLastFinishedSequence {
                sequence: text.to_string(),
            }));
        }
    }

    /// Data-value (0x60) setter: a zero cause removes the entry by
    /// type. Otherwise, when the entry already holds the same cause
    /// nothing happens; a different cause is written to the entry,
    /// creating it when absent. Releasing the old cause and
    /// acquiring the new one are cause-object reference-count
    /// bookkeeping, modelled as the value replacement itself.
    pub fn set_data_value_60(&mut self, cause: u32) {
        if cause == 0 {
            self.remove_by_type(0x60);
            return;
        }
        if let Some(v) = self.get_extra_data_value60_mut() {
            if v.value != cause {
                v.value = cause;
            }
            return;
        }
        self.add(ExtraData::ExtraDataValue60(ExtraDataValue60 { value: cause }));
    }

    /// Data-value (0x88) setter: the argument models the canon data
    /// object — None when it is null, and Some(field) with the
    /// dword read from the object's own data field when it is not
    /// (that read is the caller's, as in canon). With no entry, a
    /// non-null object creates the entry holding the field. With an
    /// entry, a null object removes the entry, while a non-null
    /// object leaves the entry completely unchanged (the field is
    /// not re-read).
    pub fn set_data_value_88(&mut self, data_field: Option<u32>) {
        if self.get_extra_data_value88().is_none() {
            if let Some(field) = data_field {
                self.add(ExtraData::ExtraDataValue88(ExtraDataValue88 { value: field }));
            }
        } else if data_field.is_none() {
            self.remove_entry_of_type(0x88);
        }
    }

    /// Data-value (0x40) setter returning the entry: the holder is
    /// written to the entry, creating it when absent, and the entry
    /// is returned on both paths. On the create path the canon
    /// constructor first stamps the entry with a different type
    /// byte and the canon body then overwrites that byte with 0x40
    /// before the entry is added, so the added entry is type 0x40
    /// with the single-dword payload — exactly what constructing
    /// this variant and adding it produces. Replacing a held holder
    /// releases the old one, modelled as the value replacement
    /// itself.
    pub fn set_data_value_40(&mut self, holder: u32) -> &ExtraData {
        if self.get_extra_data_value40().is_none() {
            self.add(ExtraData::ExtraDataValue40(ExtraDataValue40 { value: holder }));
        } else if let Some(v) = self.get_extra_data_value40_mut() {
            v.value = holder;
        }
        self.get_by_type(0x40).unwrap()
    }

    /// Follower registration: when the reference is the sentinel
    /// object (modelled by `is_sentinel`, a comparison against a
    /// canon global that the caller performs), the call returns
    /// without touching the list. Otherwise the entry is ensured
    /// (created with an empty list when absent) and the reference
    /// is placed at the head of the follower list when it is not
    /// already recorded; a zero reference is never recorded (the
    /// canon list-prepend body treats zero as a no-op).
    pub fn add_follower(&mut self, follower: FormRef, is_sentinel: bool) {
        if is_sentinel {
            return;
        }
        if self.get_extra_follower().is_none() {
            self.add(ExtraData::ExtraFollower(ExtraFollower { followers: Vec::new() }));
        }
        if follower != 0 {
            if let Some(v) = self.get_extra_follower_mut() {
                if !v.followers.contains(&follower) {
                    v.followers.insert(0, follower);
                }
            }
        }
    }

    /// Data-value (0x75) setter: a zero value removes an existing
    /// entry; a non-zero value is written to the entry, creating it
    /// when absent. The created entry's remaining fields (the second
    /// topic reference and the flag byte) are zeroed by the canon
    /// constructor and are not touched by this body.
    pub fn set_data_value_75(&mut self, value: i32) {
        if value == 0 {
            if self.get_extra_data_value75().is_some() {
                self.remove_entry_of_type(0x75);
            }
            return;
        }
        if let Some(v) = self.get_extra_data_value75_mut() {
            v.value = value;
            return;
        }
        self.add(ExtraData::ExtraDataValue75(ExtraDataValue75::new(value)));
    }

    /// Data-value (0x75) topic setter: a zero topic removes the
    /// entry when present. A non-zero topic is stored at +0x10,
    /// creating the entry when absent (creation zeroes the +0x0C
    /// handle after the constructor, so a created entry holds 0
    /// there, and its flag byte stays zeroed).
    pub fn set_data_value_75_topic(&mut self, topic: u32) {
        if topic == 0 {
            if self.get_extra_data_value75().is_some() {
                self.remove_entry_of_type(0x75);
            }
            return;
        }
        if self.get_extra_data_value75().is_none() {
            self.add(ExtraData::ExtraDataValue75(ExtraDataValue75::new(0)));
        }
        if let Some(v) = self.get_extra_data_value75_mut() {
            v.topic_ref = topic;
        }
    }

    /// Float-value (0x54) key registration: a zero key returns at
    /// once, without any lookup. Otherwise the entry is found or
    /// created (creation zeroes the held float at +0x14), and the
    /// pair (key, 0.0) is appended to the entry's list only when no
    /// pair with that key is already present. The held float at
    /// +0x14 is never written by this row.
    pub fn add_float_value_54_entry_key(&mut self, key: u32) {
        if key == 0 {
            return;
        }
        if self.get_extra_float_value54().is_none() {
            self.add(ExtraData::ExtraFloatValue54(ExtraFloatValue54::new(0.0)));
        }
        if let Some(v) = self.get_extra_float_value54_mut() {
            if !v.entries.iter().any(|&(k, _)| k == key) {
                v.entries.push((key, 0.0));
            }
        }
    }

    /// Drop the friend-hit timestamps that are more than the
    /// retention window behind the current time. Removal follows
    /// the canon array erase exactly: the last element is copied
    /// into the removed slot and the same slot is examined again.
    /// The window (10.0) and the timestamps are floats; the
    /// comparison is strict, so an entry exactly one window old is
    /// kept, as is any entry whose difference is unordered.
    fn prune_friend_hits(hits: &mut Vec<f32>, current_time: f32) {
        let mut i = 0;
        while i < hits.len() {
            if current_time - hits[i] > 10.0 {
                let last = *hits.last().expect("list non-empty");
                hits[i] = last;
                hits.pop();
            } else {
                i += 1;
            }
        }
    }

    /// Friend-hit record (type 0x45): the entry is found or created
    /// (creation starts with an empty timestamp array), then both of
    /// the entry's helper computations run in order: the first
    /// prunes timestamps older than the retention window (10.0) and
    /// appends the current time unless the newest remaining
    /// timestamp is less than the minimum interval (0.5, read from
    /// the original executable's data) behind it; the second prunes
    /// again and yields the timestamp count, which is this row's
    /// return value. Canon reads the current time from a global the
    /// game clock maintains; that state lives outside the list, so
    /// the caller supplies it here, following the file's precedent
    /// for externally held state.
    pub fn record_friend_hit(&mut self, current_time: f32) -> usize {
        if self.get_extra_friend_hits().is_none() {
            self.add(ExtraData::ExtraFriendHits(ExtraFriendHits { hits: Vec::new() }));
        }
        let v = self.get_extra_friend_hits_mut().expect("entry present");
        Self::prune_friend_hits(&mut v.hits, current_time);
        let skip = match v.hits.last() {
            Some(&last) => current_time - last < 0.5,
            None => false,
        };
        if !skip {
            v.hits.push(current_time);
        }
        Self::prune_friend_hits(&mut v.hits, current_time);
        v.hits.len()
    }

    /// Item-list (0x84) update: with the add flag set, the value is
    /// appended to the entry's list only when not already present,
    /// creating the entry (with the value as its sole element) when
    /// absent. With the add flag clear, the value is removed from
    /// the list when the entry is present (the entry itself stays,
    /// even when its list becomes empty); when absent, nothing
    /// happens.
    pub fn update_item_list_84(&mut self, value: u32, add: bool) {
        if self.get_extra_item_list84().is_some() {
            if let Some(v) = self.get_extra_item_list84_mut() {
                if add {
                    if !v.items.contains(&value) {
                        v.items.push(value);
                    }
                } else if let Some(pos) = v.items.iter().position(|&item| item == value) {
                    v.items.remove(pos);
                }
            }
        } else if add {
            self.add(ExtraData::ExtraItemList84(ExtraItemList84 { items: vec![value] }));
        }
    }

    /// Editor-identifier update (type 0x06): the canon argument is
    /// a nullable text pointer. No text (None here) removes the
    /// entry when present. Text (Some) is stored into the entry's
    /// string on both paths, creating the entry holding that text
    /// when absent; an empty text is still text, so Some("") stores
    /// an empty identifier and does not remove the entry.
    pub fn set_editor_id(&mut self, editor_id: Option<&str>) {
        match editor_id {
            None => {
                if self.get_extra_editor_id().is_some() {
                    self.remove_entry_of_type(0x06);
                }
            }
            Some(text) => {
                if self.get_extra_editor_id().is_none() {
                    self.add(ExtraData::ExtraEditorID(ExtraEditorID { editor_id: text.to_string() }));
                } else if let Some(v) = self.get_extra_editor_id_mut() {
                    v.editor_id = text.to_string();
                }
            }
        }
    }

    /// Say-topic-info registration: a zero value removes an
    /// existing entry and returns. Otherwise the value is placed at
    /// the head of the entry's list (most recent first, duplicates
    /// allowed — there is no contains check), creating the entry
    /// with exactly that one element when absent. Canon list
    /// elements are single handles; this variant stores each
    /// element as a pair whose second component is always zero in
    /// every writer in this code base, so the element is stored as
    /// (value, 0).
    pub fn add_say_topic_info_once_a_day(&mut self, value: FormRef) {
        if value == 0 {
            if self.get_extra_say_topic_info_once_a_day().is_some() {
                self.remove_entry_of_type(0x73);
            }
            return;
        }
        if self.get_extra_say_topic_info_once_a_day().is_none() {
            self.add(ExtraData::ExtraSayTopicInfoOnceADay(ExtraSayTopicInfoOnceADay {
                pairs: vec![(value, 0)],
            }));
            return;
        }
        if let Some(v) = self.get_extra_say_topic_info_once_a_day_mut() {
            v.pairs.insert(0, (value, 0));
        }
    }

    /// Data-value (0x29) setter returning the entry: the value is
    /// written to the entry, creating it when absent, and the entry
    /// is returned on both paths. Replacing a held value releases
    /// the old object, modelled as the value replacement itself.
    pub fn set_data_value_29(&mut self, value: u32) -> &ExtraData {
        if self.get_extra_data_value29().is_none() {
            self.add(ExtraData::ExtraDataValue29(ExtraDataValue29 { value }));
        } else if let Some(v) = self.get_extra_data_value29_mut() {
            v.value = value;
        }
        self.get_by_type(0x29).unwrap()
    }

    /// Remove the entry of the given type through the canon
    /// remove-entry path (the entry itself is destroyed).
    fn remove_entry_of_type(&mut self, type_id: u8) {
        if let Some(pos) = self.entries.iter().position(|e| e.type_id() == type_id) {
            let _ = self.remove_entry(pos);
        }
    }

    // ---- TESFile chunk load ----
    //
    // Loads one extra-data chunk (subrecord) from the plugin file
    // currently being read: the chunk tag selects the payload shape,
    // and each case reads the chunk through the file's chunk surface
    // and forwards the value to the matching list setter above.
    // `owner_base_is_door` carries the owning reference's base-form
    // check (base form type 0x23) that gates two cases in canon.
    // Cases whose payload is built by an external system (region
    // list, ragdoll data, package data, multi-bound data, occlusion
    // planes, script data, the teleport and map-marker data loads,
    // the power entry list) are not handled here; the chunk is left
    // for the caller's advance, exactly as an unmatched tag is.
    pub fn load_from_tes_file(
        &mut self,
        file: &mut fo3_esm::form_runtime::TesFile,
        owner_base_is_door: bool,
    ) {
        fn chunk_bytes(
            file: &mut fo3_esm::form_runtime::TesFile,
            diagnostics: &mut Vec<String>,
        ) -> Vec<u8> {
            file.read_chunk_data(0, diagnostics)
        }
        fn word(bytes: &[u8], index: usize, swapped: bool) -> u32 {
            let offset = index * 4;
            if offset + 4 > bytes.len() {
                return 0;
            }
            let raw =
                u32::from_le_bytes([bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]]);
            if swapped {
                raw.swap_bytes()
            } else {
                raw
            }
        }
        fn real(bytes: &[u8], index: usize, swapped: bool) -> f32 {
            f32::from_bits(word(bytes, index, swapped))
        }

        let mut diagnostics: Vec<String> = Vec::new();
        let swapped = file.endian_swap;
        match file.chunk_type {
            // XACT: action value.
            0x5443_4158 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_action(word(&bytes, 0, swapped) as i32);
            }
            // XOWN: ownership owner.
            0x4e57_4f58 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_ownership(word(&bytes, 0, swapped) as FormRef);
            }
            // XGLB: ownership condition global.
            0x424c_4758 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_global(word(&bytes, 0, swapped) as i32);
            }
            // XRNK: faction rank.
            0x4b4e_5258 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_rank(word(&bytes, 0, swapped) as i32);
            }
            // XHLT: an int read, converted to float for the type
            // 0x25 setter.
            0x544c_4858 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_health_percentage(word(&bytes, 0, swapped) as i32 as f32);
            }
            // XHLP: health percentage (type 0x7A class).
            0x504c_4858 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_health_perc(real(&bytes, 0, swapped));
            }
            // XUSE: uses, truncated to a byte.
            0x4553_5558 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_byte_value_26(word(&bytes, 0, swapped) as u8);
            }
            // XTIM: time left.
            0x4d49_5458 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_float_value_27(real(&bytes, 0, swapped));
            }
            // XCNT: count, truncated to a short.
            0x544e_4358 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_count((word(&bytes, 0, swapped) as u16) as i16);
            }
            // XAMC: ammo count for the already-held ammo form.
            0x434d_4158 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                let count = word(&bytes, 0, swapped) as i32;
                if let Some(ammo) = self.get_extra_ammo().map(|a| a.ammo) {
                    self.set_ammo(ammo, count);
                }
            }
            // XAMT: ammo form with the fixed count 999.
            0x544d_4158 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_ammo(word(&bytes, 0, swapped) as FormRef, 999);
            }
            // XCHG: charge.
            0x4748_4358 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_charge(real(&bytes, 0, swapped));
            }
            // XPSN: poison.
            0x4e53_5058 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_poison(word(&bytes, 0, swapped) as FormRef);
            }
            // XLOC: lock data, 0x14 raw bytes. The word order in this
            // port's lock data is: level word, key word, flags word,
            // then the two trailing words. A byte-swapped file swaps
            // only the key word; afterwards the loaded flag is set.
            0x434f_4c58 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                let mut data = LockData {
                    key: word(&bytes, 0, false),
                    field_04: word(&bytes, 1, false),
                    field_08: word(&bytes, 2, false),
                    field_0c: word(&bytes, 3, false),
                    field_10: word(&bytes, 4, false),
                };
                if swapped {
                    data.field_04 = data.field_04.swap_bytes();
                }
                data.field_08 |= 1;
                self.set_lock_data(data);
            }
            // XRDO: timed (radio) value, four words, swapped whole
            // when the file is byte-swapped.
            0x4f44_5258 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                let mut timed = TimedValueData {
                    words: [
                        word(&bytes, 0, false),
                        word(&bytes, 1, false),
                        word(&bytes, 2, false),
                        word(&bytes, 3, false),
                    ],
                };
                if swapped {
                    timed.swap_words();
                }
                self.set_timed_value(Some(timed));
            }
            // XSED: seed byte; a 4-byte chunk carries it in an int.
            0x4445_5358 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                let value = if file.chunk_size == 4 {
                    word(&bytes, 0, swapped) as u8
                } else {
                    bytes.first().copied().unwrap_or(0)
                };
                self.set_seed_value(value);
            }
            // XCMT / XCET: single byte read and discarded.
            0x544d_4358 | 0x5445_4358 => {
                let _ = chunk_bytes(file, &mut diagnostics);
            }
            // XCMO: cell music type.
            0x4f4d_4358 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_music_type(word(&bytes, 0, swapped) as i32);
            }
            // XCAS: cell acoustic space.
            0x5341_4358 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_acoustic_space(word(&bytes, 0, swapped) as FormRef);
            }
            // XCCM: cell climate.
            0x4d43_4358 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_cell_climate(word(&bytes, 0, swapped) as FormRef);
            }
            // XCIM: cell image space.
            0x4d49_4358 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_cell_image_space(word(&bytes, 0, swapped) as FormRef);
            }
            // XCWT: the type 0x03 value.
            0x5457_4358 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_data_value_03(word(&bytes, 0, swapped));
            }
            // XPSL: package start location data, 0x14 bytes: reference,
            // position triple, heading. A byte-swapped file swaps the
            // first four words only.
            0x4c53_5058 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                let reference = word(&bytes, 0, swapped);
                let position = [
                    real(&bytes, 1, swapped),
                    real(&bytes, 2, swapped),
                    real(&bytes, 3, swapped),
                ];
                let heading = real(&bytes, 4, false);
                self.set_package_start_location(reference, 0, position, heading);
            }
            // XLOD: load position triple (type 0x13).
            0x444f_4c58 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                let position = [
                    real(&bytes, 0, swapped),
                    real(&bytes, 1, swapped),
                    real(&bytes, 2, swapped),
                ];
                self.set_position_13(position);
            }
            // XESP: enable-parent data, 8 bytes: reference and flags.
            // A byte-swapped file swaps only the reference word; the
            // flags word is read as stored.
            0x5053_4558 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                let reference = word(&bytes, 0, swapped);
                let flags = word(&bytes, 1, false);
                self.set_enable_parent_ref(reference);
                self.set_enable_parent_flags(flags as u8);
            }
            // XRTM: type 0x3B value.
            0x4d54_5258 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_data_value_3b(word(&bytes, 0, swapped));
            }
            // XLKR: type 0x51 value.
            0x524b_4c58 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_data_value_51(word(&bytes, 0, swapped));
            }
            // XMRC: type 0x3C value.
            0x4352_4d58 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_data_value_3c(word(&bytes, 0, swapped) as i32);
            }
            // XTRG: crosshair target.
            0x4752_5458 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_x_target(word(&bytes, 0, swapped) as FormRef);
            }
            // XEZN: encounter zone.
            0x4e5a_4558 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_encounter_zone(word(&bytes, 0, swapped) as FormRef);
            }
            // XEMI: emittance source.
            0x494d_4558 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_emittance_source(word(&bytes, 0, swapped) as FormRef);
            }
            // XMBR: type 0x63 value.
            0x5242_4d58 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_data_value_63(word(&bytes, 0, swapped) as i32);
            }
            // XLCM: type 0x1E value.
            0x4d43_4c58 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_data_value_1e(word(&bytes, 0, swapped) as i32);
            }
            // XPCI: consumes one form reference from the file and
            // stores nothing.
            0x4943_5058 => {}
            // XNDP: nav-mesh portal data, 8 bytes. The canon add
            // copies its source object's dword at +0x0C and word at
            // +0x10; the source payload begins after the standard
            // header, so the dword is the chunk's first word and the
            // word is the low half of the chunk's second word. (No
            // separate source object is constructed anywhere in this
            // port; this loader is the only portal construction
            // path, and it keeps both fields from the same chunk.)
            0x5044_4e58 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.add_nav_mesh_portal(word(&bytes, 0, swapped), word(&bytes, 1, swapped) as u16);
            }
            // XRDS: radius.
            0x5344_5258 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_radius(real(&bytes, 0, swapped));
            }
            // XRAD: radiation.
            0x4441_5258 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_radiation(real(&bytes, 0, swapped));
            }
            // XLTW: lit water reference; skipped entirely when the
            // owner's base form is a door (the chunk is not read).
            0x5754_4c58 => {
                if !owner_base_is_door {
                    let bytes = chunk_bytes(file, &mut diagnostics);
                    let value = word(&bytes, 0, swapped) as FormRef;
                    self.update_lit_water_ref(value, true);
                }
            }
            // XPTL: portal data, 36 bytes read and discarded.
            0x4c54_5058 => {
                let _ = chunk_bytes(file, &mut diagnostics);
            }
            // XPRD: patrol value, one word; the patrol data object is
            // built from this value, held here as its handle payload.
            0x4452_5058 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_patrol_ref_data(word(&bytes, 0, swapped));
            }
            // XTRI: trigger data, one word.
            0x4952_5458 => {
                let bytes = chunk_bytes(file, &mut diagnostics);
                self.set_data_value_72(word(&bytes, 0, swapped));
            }
            // XIBS: ignored-by-sandbox marker.
            0x5342_4958 => {
                self.set_ignored_by_sandbox(true);
            }
            _ => {}
        }
    }
}


impl ExtraDataList {
    // ---- by-type entry lookups and removals ----
    // Each method below is one fixed-type specialization of the list
    // lookup / removal bodies: the lookup returns the entry itself
    // (absent when the type is not present); the removal unlinks the
    // first entry of its type and clears that type's presence bit
    // even when no entry was present.
    /// The type 45 entry itself, or absent when not present.
    pub fn entry_for_type_45(&self) -> Option<&ExtraData> {
        self.get_by_type(45)
    }
    /// The type 47 entry itself, or absent when not present.
    pub fn entry_for_type_47(&self) -> Option<&ExtraData> {
        self.get_by_type(47)
    }
    /// The type 29 entry itself, or absent when not present.
    pub fn entry_for_type_29(&self) -> Option<&ExtraData> {
        self.get_by_type(29)
    }
    /// The type 72 entry itself, or absent when not present.
    pub fn entry_for_type_72(&self) -> Option<&ExtraData> {
        self.get_by_type(72)
    }
    /// The type 85 entry itself, or absent when not present.
    pub fn entry_for_type_85(&self) -> Option<&ExtraData> {
        self.get_by_type(85)
    }
    /// The type 90 entry itself, or absent when not present.
    pub fn entry_for_type_90(&self) -> Option<&ExtraData> {
        self.get_by_type(90)
    }
    /// The type 94 entry itself, or absent when not present.
    pub fn entry_for_type_94(&self) -> Option<&ExtraData> {
        self.get_by_type(94)
    }
    /// The type 95 entry itself, or absent when not present.
    pub fn entry_for_type_95(&self) -> Option<&ExtraData> {
        self.get_by_type(95)
    }
    /// The type 96 entry itself, or absent when not present.
    pub fn entry_for_type_96(&self) -> Option<&ExtraData> {
        self.get_by_type(96)
    }
    /// The type 110 entry itself, or absent when not present.
    pub fn entry_for_type_110(&self) -> Option<&ExtraData> {
        self.get_by_type(110)
    }
    /// The type 117 entry itself, or absent when not present.
    pub fn entry_for_type_117(&self) -> Option<&ExtraData> {
        self.get_by_type(117)
    }
    /// The type 115 entry itself, or absent when not present.
    pub fn entry_for_type_115(&self) -> Option<&ExtraData> {
        self.get_by_type(115)
    }
    /// Remove the first type 16 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_16(&mut self) {
        self.remove_by_type(16)
    }
    /// Remove the first type 45 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_45(&mut self) {
        self.remove_by_type(45)
    }
    /// Remove the first type 41 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_41(&mut self) {
        self.remove_by_type(41)
    }
    /// Remove the first type 64 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_64(&mut self) {
        self.remove_by_type(64)
    }
    /// Remove the first type 42 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_42(&mut self) {
        self.remove_by_type(42)
    }
    /// Remove the first type 43 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_43(&mut self) {
        self.remove_by_type(43)
    }
    /// Remove the first type 21 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_21(&mut self) {
        self.remove_by_type(21)
    }
    /// Remove the first type 33 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_33(&mut self) {
        self.remove_by_type(33)
    }
    /// Remove the first type 37 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_37(&mut self) {
        self.remove_by_type(37)
    }
    /// Remove the first type 36 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_36(&mut self) {
        self.remove_by_type(36)
    }
    /// Remove the first type 63 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_63(&mut self) {
        self.remove_by_type(63)
    }
    /// Remove the first type 13 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_13(&mut self) {
        self.remove_by_type(13)
    }
    /// Remove the first type 48 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_48(&mut self) {
        self.remove_by_type(48)
    }
    /// Remove the first type 62 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_62(&mut self) {
        self.remove_by_type(62)
    }
    /// Remove the first type 86 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_86(&mut self) {
        self.remove_by_type(86)
    }
    /// Remove the first type 78 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_78(&mut self) {
        self.remove_by_type(78)
    }
    /// Remove the first type 69 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_69(&mut self) {
        self.remove_by_type(69)
    }
    /// Remove the first type 65 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_65(&mut self) {
        self.remove_by_type(65)
    }
    /// Remove the first type 66 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_66(&mut self) {
        self.remove_by_type(66)
    }
    /// Remove the first type 61 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_61(&mut self) {
        self.remove_by_type(61)
    }
    /// Remove the first type 74 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_74(&mut self) {
        self.remove_by_type(74)
    }
    /// Remove the first type 77 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_77(&mut self) {
        self.remove_by_type(77)
    }
    /// Remove the first type 85 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_85(&mut self) {
        self.remove_by_type(85)
    }
    /// Remove the first type 91 entry from the list; the type's
    /// presence bit is cleared even when no entry was present.
    pub fn remove_entry_for_type_91(&mut self) {
        self.remove_by_type(91)
    }
}

impl ExtraDataList {
    /// Shared element of the by-type field-address accessors below:
    /// look the type up through the mutable lookup and lend the
    /// payload dword at the given entry-relative byte offset; absent
    /// (or no dword field at the offset) yields None.
    fn field_ref_or_none(&mut self, data_type: u8, byte_offset: usize) -> Option<&mut u32> {
        self.get_by_type_mut(data_type)
            .and_then(|entry| entry.payload_dword_mut(byte_offset))
    }

    /// Mutable reference to the payload dword 0 (byte offset 0xc) of
    /// the type 104 entry; None when the entry is absent.
    pub fn field_ref_for_type_104_at_dword_0(&mut self) -> Option<&mut u32> {
        self.field_ref_or_none(104, 0xc)
    }
    /// Mutable reference to the payload dword 0 (byte offset 0xc) of
    /// the type 56 entry; None when the entry is absent.
    pub fn field_ref_for_type_56_at_dword_0(&mut self) -> Option<&mut u32> {
        self.field_ref_or_none(56, 0xc)
    }
    /// Mutable reference to the payload dword 0 (byte offset 0xc) of
    /// the type 82 entry; None when the entry is absent.
    pub fn field_ref_for_type_82_at_dword_0(&mut self) -> Option<&mut u32> {
        self.field_ref_or_none(82, 0xc)
    }
    /// Mutable reference to the payload dword 0 (byte offset 0xc) of
    /// the type 87 entry; None when the entry is absent. The word
    /// at that offset is the record list's head pointer, not a
    /// mutable dword field of this model, so a present entry also
    /// yields None.
    pub fn field_ref_for_type_87_at_dword_0(&mut self) -> Option<&mut u32> {
        self.field_ref_or_none(87, 0xc)
    }
    /// Mutable reference to the payload dword 0 (byte offset 0xc) of
    /// the type 101 entry; None when the entry is absent.
    pub fn field_ref_for_type_101_at_dword_0(&mut self) -> Option<&mut u32> {
        self.field_ref_or_none(101, 0xc)
    }
    /// Mutable reference to the payload dword 0 (byte offset 0xc) of
    /// the type 102 entry; None when the entry is absent.
    pub fn field_ref_for_type_102_at_dword_0(&mut self) -> Option<&mut u32> {
        self.field_ref_or_none(102, 0xc)
    }

    /// Shared element of the set-or-create setters below: a zero
    /// value removes the type's entry; a non-zero value is stored
    /// into the existing entry's payload dword 0, or, when the type
    /// is absent, into a newly constructed entry which is then added
    /// to the list. The element order (value test, lookup, store, or
    /// construct, store, add) is the original computation.
    fn set_or_create_value(
        &mut self,
        data_type: u8,
        value: u32,
        construct: fn() -> ExtraData,
    ) {
        if value == 0 {
            self.remove_by_type(data_type);
            return;
        }
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_dword_at(0xC, value);
            return;
        }
        let mut entry = construct();
        entry.set_payload_dword_at(0xC, value);
        self.add(entry);
    }

    /// Set-or-remove setter for type 55: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry. A created entry holds
    /// the stored reference at +0x0C and a zeroed flags byte at
    /// +0x10, which the enable-parent reference constructor already
    /// produces from a zero reference.
    pub fn set_or_remove_value_for_type_55(&mut self, value: u32) {
        self.set_or_create_value(55, value, || {
            ExtraData::ExtraEnableParentRef(ExtraEnableParentRef::new(0))
        })
    }
    /// Set-or-remove setter for type 3: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry.
    pub fn set_or_remove_value_for_type_3(&mut self, value: u32) {
        self.set_or_create_value(3, value, ExtraData::new_for_type_3)
    }
    /// Set-or-remove setter for type 59: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry.
    pub fn set_or_remove_value_for_type_59(&mut self, value: u32) {
        self.set_or_create_value(59, value, ExtraData::new_for_type_59)
    }
    /// Set-or-remove setter for type 81: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry.
    pub fn set_or_remove_value_for_type_81(&mut self, value: u32) {
        self.set_or_create_value(81, value, ExtraData::new_for_type_81)
    }
    /// Set-or-remove setter for type 60: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry.
    pub fn set_or_remove_value_for_type_60(&mut self, value: u32) {
        self.set_or_create_value(60, value, ExtraData::new_for_type_60)
    }
    /// Set-or-remove setter for type 11: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry.
    pub fn set_or_remove_value_for_type_11(&mut self, value: u32) {
        self.set_or_create_value(11, value, ExtraData::new_for_type_11)
    }
    /// Set-or-remove setter for type 68: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry.
    pub fn set_or_remove_value_for_type_68(&mut self, value: u32) {
        self.set_or_create_value(68, value, ExtraData::new_for_type_68)
    }
    /// Set-or-remove setter for type 116: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry.
    pub fn set_or_remove_value_for_type_116(&mut self, value: u32) {
        self.set_or_create_value(116, value, ExtraData::new_for_type_116)
    }
    /// Set-or-remove setter for type 103: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry.
    pub fn set_or_remove_value_for_type_103(&mut self, value: u32) {
        self.set_or_create_value(103, value, ExtraData::new_for_type_103)
    }
    /// Set-or-remove setter for type 99: a non-zero value is stored
    /// into the entry's payload dword 0 (creating the entry when
    /// absent); a zero value removes the entry.
    pub fn set_or_remove_value_for_type_99(&mut self, value: u32) {
        self.set_or_create_value(99, value, ExtraData::new_for_type_99)
    }

    /// The payload dword 1 (byte offset 0x10) of the type 14
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_14_at_dword_1(&self) -> u32 {
        self.field_dword_or_zero(14, 0x10)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 4
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_4_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(4, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 7
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_7_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(7, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 129
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_129_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(129, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 8
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_8_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(8, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 89
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_89_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(89, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 140
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_140_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(140, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 6
    /// entry; 0 when the entry is absent. The type 6 payload word
    /// is the editor-identifier string's data pointer in canon, not
    /// a value dword, so the string model exposes no dword for it
    /// and this accessor yields 0 for a present entry as well.
    pub fn field_for_type_6_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(6, 0xc)
    }

    /// Shared element of the remove-if-present wrappers below: the
    /// gated lookup runs first; only when it finds an entry is the
    /// first match unlinked and dropped, which also clears the
    /// presence bit read from the removed entry itself. When the
    /// lookup finds nothing, nothing at all happens; in particular
    /// the presence bit is left untouched.
    fn remove_found_entry(&mut self, data_type: u8) {
        if self.get_by_type(data_type).is_none() {
            return;
        }
        if let Some(pos) = self.entries.iter().position(|e| e.type_id() == data_type) {
            drop(self.remove_entry(pos));
        }
    }

    /// Remove the type 32 entry only when the gated lookup finds
    /// it; when the type is absent nothing happens and the presence
    /// bit is left untouched.
    pub fn remove_present_entry_for_type_32(&mut self) {
        self.remove_found_entry(32)
    }
    /// Remove the type 28 entry only when the gated lookup finds
    /// it; when the type is absent nothing happens and the presence
    /// bit is left untouched.
    pub fn remove_present_entry_for_type_28(&mut self) {
        self.remove_found_entry(28)
    }
    /// Remove the type 25 entry only when the gated lookup finds
    /// it; when the type is absent nothing happens and the presence
    /// bit is left untouched.
    pub fn remove_present_entry_for_type_25(&mut self) {
        self.remove_found_entry(25)
    }
    /// Remove the type 47 entry only when the gated lookup finds
    /// it; when the type is absent nothing happens and the presence
    /// bit is left untouched.
    pub fn remove_present_entry_for_type_47(&mut self) {
        self.remove_found_entry(47)
    }
    /// Remove the type 112 entry only when the gated lookup finds
    /// it; when the type is absent nothing happens and the presence
    /// bit is left untouched.
    pub fn remove_present_entry_for_type_112(&mut self) {
        self.remove_found_entry(112)
    }
    /// Remove the type 90 entry only when the gated lookup finds
    /// it; when the type is absent nothing happens and the presence
    /// bit is left untouched.
    pub fn remove_present_entry_for_type_90(&mut self) {
        self.remove_found_entry(90)
    }
    /// Remove the type 95 entry only when the gated lookup finds
    /// it; when the type is absent nothing happens and the presence
    /// bit is left untouched.
    pub fn remove_present_entry_for_type_95(&mut self) {
        self.remove_found_entry(95)
    }
    /// Remove the type 117 entry only when the gated lookup finds
    /// it; when the type is absent nothing happens and the presence
    /// bit is left untouched.
    pub fn remove_present_entry_for_type_117(&mut self) {
        self.remove_found_entry(117)
    }
}

impl ExtraDataList {
    /// Shared element of the by-type field accessors below: look the
    /// type up and read the payload dword at the given entry-relative
    /// byte offset; 0 when the type is absent (or holds no dword
    /// field at that offset).
    fn field_dword_or_zero(&self, data_type: u8, byte_offset: usize) -> u32 {
        match self.get_by_type(data_type) {
            Some(entry) => entry.payload_dword_at(byte_offset).unwrap_or(0),
            None => 0,
        }
    }

    /// The payload dword 0 (byte offset 0xc) of the type 16
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_16_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(16, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 41
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_41_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(41, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 64
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_64_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(64, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 44
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_44_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(44, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 21
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_21_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(21, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 32
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_32_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(32, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 33
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_33_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(33, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 34
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_34_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(34, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 63
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_63_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(63, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 13
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_13_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(13, 0xc)
    }
    /// The payload dword 1 (byte offset 0x10) of the type 13
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_13_at_dword_1(&self) -> u32 {
        self.field_dword_or_zero(13, 0x10)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 70
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_70_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(70, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 73
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_73_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(73, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 28
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_28_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(28, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 25
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_25_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(25, 0xc)
    }
    /// The payload dword 1 (byte offset 0x10) of the type 25
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_25_at_dword_1(&self) -> u32 {
        self.field_dword_or_zero(25, 0x10)
    }
    /// The payload dword 2 (byte offset 0x14) of the type 25
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_25_at_dword_2(&self) -> u32 {
        self.field_dword_or_zero(25, 0x14)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 26
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_26_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(26, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 53
    /// entry; 0 when the entry is absent. The word at that offset
    /// is the item list's head pointer, which this model holds
    /// inline as the list itself, so a present entry also reads 0.
    pub fn field_for_type_53_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(53, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 12
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_12_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(12, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 20
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_20_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(20, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 55
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_55_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(55, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 3
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_3_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(3, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 59
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_59_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(59, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 137
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_137_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(137, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 81
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_81_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(81, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 108
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_108_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(108, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 107
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_107_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(107, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 111
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_111_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(111, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 118
    /// entry; 0 when the entry is absent. The word at that offset
    /// is the held array's handle, which this model holds inline
    /// as the array itself, so a present entry also reads 0.
    pub fn field_for_type_118_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(118, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 119
    /// entry; 0 when the entry is absent. The word at that offset
    /// is the held array's handle, which this model holds inline
    /// as the array itself, so a present entry also reads 0.
    pub fn field_for_type_119_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(119, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 114
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_114_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(114, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 112
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_112_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(112, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 113
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_113_at_dword_0(&self) -> u32 {
        match self.get_extra_occlusion_plane() {
            Some(v) => v.plane,
            None => 0,
        }
    }
    /// The payload dword 0 (byte offset 0xc) of the type 60
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_60_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(60, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 46
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_46_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(46, 0xc)
    }
    /// The payload dword 1 (byte offset 0x10) of the type 46
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_46_at_dword_1(&self) -> u32 {
        self.field_dword_or_zero(46, 0x10)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 11
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_11_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(11, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 5
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_5_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(5, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 68
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_68_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(68, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 116
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_116_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(116, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 103
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_103_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(103, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 99
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_99_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(99, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 98
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_98_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(98, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 66
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_66_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(66, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 61
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_61_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(61, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 91
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_91_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(91, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 105
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_105_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(105, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 120
    /// entry; 0 when the entry is absent. The word at that offset
    /// is the held array's handle, which this model holds inline
    /// as the array itself, so a present entry also reads 0.
    pub fn field_for_type_120_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(120, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 121
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_121_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(121, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 97
    /// entry; 0 when the entry is absent.
    pub fn field_for_type_97_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(97, 0xc)
    }
}

impl ExtraDataList {
    /// Shared element of the triple read family: the found entry's
    /// three elements, or the absent default (-1, 0, 0).
    fn triple_or_default(&self, data_type: u8) -> ExtraDataTriple {
        match self.get_by_type(data_type) {
            Some(entry) => entry.triple().unwrap_or(ExtraDataTriple { id: -1, flag: 0, value: 0 }),
            None => ExtraDataTriple { id: -1, flag: 0, value: 0 },
        }
    }

    /// The three elements of the type 79 entry; (-1, 0, 0) when absent.
    pub fn triple_for_type_79(&self) -> ExtraDataTriple { self.triple_or_default(79) }
    /// The three elements of the type 125 entry; (-1, 0, 0) when absent.
    pub fn triple_for_type_125(&self) -> ExtraDataTriple { self.triple_or_default(125) }
    /// The three elements of the type 138 entry; (-1, 0, 0) when absent.
    pub fn triple_for_type_138(&self) -> ExtraDataTriple { self.triple_or_default(138) }
    /// The three elements of the type 134 entry; (-1, 0, 0) when absent.
    pub fn triple_for_type_134(&self) -> ExtraDataTriple { self.triple_or_default(134) }
    /// The three elements of the type 135 entry; (-1, 0, 0) when absent.
    pub fn triple_for_type_135(&self) -> ExtraDataTriple { self.triple_or_default(135) }

    /// Shared element of the triple set family: when an entry of
    /// the type is present, a first element of -1 removes that
    /// entry and any other value writes the three elements into it
    /// in place; when absent, a first element other than -1
    /// constructs a new entry (appended at the tail for these
    /// types) and -1 does nothing.
    fn set_or_remove_triple(&mut self, data_type: u8, triple: ExtraDataTriple, construct: fn(i32, u8, u32) -> ExtraData) {
        if self.get_by_type(data_type).is_some() {
            if triple.id == -1 {
                self.remove_found_entry(data_type);
                return;
            }
            let entry = self.get_by_type_mut(data_type).unwrap();
            entry.set_triple(triple);
            return;
        }
        if triple.id != -1 {
            self.add(construct(triple.id, triple.flag, triple.value));
        }
    }

    /// Set-or-remove the type 79 entry from a three-element value.
    pub fn set_or_remove_triple_for_type_79(&mut self, triple: ExtraDataTriple) {
        self.set_or_remove_triple(79, triple, ExtraData::new_for_type_79)
    }
    /// Set-or-remove the type 125 entry from a three-element value.
    pub fn set_or_remove_triple_for_type_125(&mut self, triple: ExtraDataTriple) {
        self.set_or_remove_triple(125, triple, ExtraData::new_for_type_125)
    }
    /// Set-or-remove the type 138 entry from a three-element value.
    pub fn set_or_remove_triple_for_type_138(&mut self, triple: ExtraDataTriple) {
        self.set_or_remove_triple(138, triple, ExtraData::new_for_type_138)
    }
    /// Set-or-remove the type 134 entry from a three-element value.
    pub fn set_or_remove_triple_for_type_134(&mut self, triple: ExtraDataTriple) {
        self.set_or_remove_triple(134, triple, ExtraData::new_for_type_134)
    }
    /// Set-or-remove the type 135 entry from a three-element value.
    pub fn set_or_remove_triple_for_type_135(&mut self, triple: ExtraDataTriple) {
        self.set_or_remove_triple(135, triple, ExtraData::new_for_type_135)
    }
}


impl ExtraDataList {
    /// Typed getter for type byte 0x3A.
    pub fn get_extra_data_value3_a(&self) -> Option<&ExtraDataValue3A> {
        match self.get_by_type(0x3A) { Some(ExtraData::ExtraDataValue3A(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value3_a_mut(&mut self) -> Option<&mut ExtraDataValue3A> {
        match self.get_by_type_mut(0x3A) { Some(ExtraData::ExtraDataValue3A(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x43.
    pub fn get_extra_data_value43(&self) -> Option<&ExtraDataValue43> {
        match self.get_by_type(0x43) { Some(ExtraData::ExtraDataValue43(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value43_mut(&mut self) -> Option<&mut ExtraDataValue43> {
        match self.get_by_type_mut(0x43) { Some(ExtraData::ExtraDataValue43(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x7E.
    pub fn get_extra_water_zone_map(&self) -> Option<&ExtraWaterZoneMap> {
        match self.get_by_type(0x7E) { Some(ExtraData::ExtraWaterZoneMap(v)) => Some(v), _ => None }
    }
    pub fn get_extra_water_zone_map_mut(&mut self) -> Option<&mut ExtraWaterZoneMap> {
        match self.get_by_type_mut(0x7E) { Some(ExtraData::ExtraWaterZoneMap(v)) => Some(v), _ => None }
    }

    /// Shared element of the by-type float getters below: look the
    /// type up and read the payload float at the given
    /// entry-relative byte offset; when the type is absent, return
    /// the getter's own default, which is an argument of the call
    /// site because the getter family has three distinct defaults
    /// (a shared fallback value, 1.0, and 0.0).
    fn float_field_or(&self, data_type: u8, byte_offset: usize, default: f32) -> f32 {
        match self.get_by_type(data_type) {
            Some(entry) => entry.payload_float_at(byte_offset).unwrap_or(default),
            None => default,
        }
    }

    /// The payload float 0 (byte offset 0xc) of the type 37 entry
    /// as a single-precision float; the shared fallback value when
    /// the entry is absent.
    pub fn float_for_type_37_at_dword_0(&self) -> f32 {
        self.float_field_or(37, 0xc, SHARED_FLOAT_DEFAULT)
    }
    /// The payload float 0 (byte offset 0xc) of the type 40 entry;
    /// the shared fallback value when the entry is absent.
    pub fn float_for_type_40_at_dword_0(&self) -> f32 {
        self.float_field_or(40, 0xc, SHARED_FLOAT_DEFAULT)
    }
    /// The payload float 0 (byte offset 0xc) of the type 86 entry;
    /// the shared fallback value when the entry is absent.
    pub fn float_for_type_86_at_dword_0(&self) -> f32 {
        self.float_field_or(86, 0xc, SHARED_FLOAT_DEFAULT)
    }
    /// The payload float 2 (byte offset 0x14) of the type 84 entry;
    /// the shared fallback value when the entry is absent.
    pub fn float_for_type_84_at_dword_2(&self) -> f32 {
        self.float_field_or(84, 0x14, SHARED_FLOAT_DEFAULT)
    }
    /// The payload float 0 (byte offset 0xc) of the type 48 entry;
    /// 1.0 when the entry is absent.
    pub fn float_for_type_48_at_dword_0(&self) -> f32 {
        self.float_field_or(48, 0xc, 1.0)
    }
    /// The payload float 0 (byte offset 0xc) of the type 122 entry;
    /// 1.0 when the entry is absent.
    pub fn float_for_type_122_at_dword_0(&self) -> f32 {
        self.float_field_or(122, 0xc, 1.0)
    }
    /// The payload float 0 (byte offset 0xc) of the type 67 entry;
    /// 0.0 when the entry is absent.
    pub fn float_for_type_67_at_dword_0(&self) -> f32 {
        self.float_field_or(67, 0xc, 0.0)
    }
    /// The payload float 0 (byte offset 0xc) of the type 92 entry;
    /// 0.0 when the entry is absent.
    pub fn float_for_type_92_at_dword_0(&self) -> f32 {
        self.float_field_or(92, 0xc, 0.0)
    }
    /// The payload float 0 (byte offset 0xc) of the type 93 entry;
    /// 0.0 when the entry is absent.
    pub fn float_for_type_93_at_dword_0(&self) -> f32 {
        self.float_field_or(93, 0xc, 0.0)
    }

    /// Shared element of the by-type byte getters below: look the
    /// type up and read the payload byte at the given
    /// entry-relative byte offset; when the type is absent, return
    /// the getter's own default, an argument of the call site.
    fn byte_field_or(&self, data_type: u8, byte_offset: usize, default: u8) -> u8 {
        match self.get_by_type(data_type) {
            Some(entry) => entry.payload_byte_at(byte_offset).unwrap_or(default),
            None => default,
        }
    }

    /// The payload byte 0 (byte offset 0xc) of the type 38 entry;
    /// 0 when the entry is absent.
    pub fn byte_for_type_38_at_byte_0(&self) -> u8 {
        self.byte_field_or(38, 0xc, 0)
    }
    /// The payload byte 0 (byte offset 0xc) of the type 49 entry;
    /// 0xff when the entry is absent.
    pub fn byte_or_full_for_type_49_at_byte_0(&self) -> u8 {
        self.byte_field_or(49, 0xc, 0xFF)
    }
    /// The payload byte 1 (byte offset 0xd) of the type 80 entry;
    /// 0xff when the entry is absent.
    pub fn byte_or_full_for_type_80_at_byte_1(&self) -> u8 {
        self.byte_field_or(80, 0xd, 0xFF)
    }

    /// Shared element of the signed by-type getters below: look
    /// the type up and read the payload dword at the given
    /// entry-relative byte offset as a signed value; -1 when the
    /// type is absent.
    fn field_or_minus_one(&self, data_type: u8, byte_offset: usize) -> i32 {
        match self.get_by_type(data_type) {
            Some(entry) => entry.payload_dword_at(byte_offset).unwrap_or(0) as i32,
            None => -1,
        }
    }

    /// The payload dword 0 (byte offset 0xc) of the type 35 entry
    /// as a signed value; -1 when the entry is absent.
    pub fn field_or_minus_one_for_type_35_at_dword_0(&self) -> i32 {
        self.field_or_minus_one(35, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 47 entry
    /// as a signed value; -1 when the entry is absent.
    pub fn field_or_minus_one_for_type_47_at_dword_0(&self) -> i32 {
        self.field_or_minus_one(47, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 57 entry;
    /// 0 when the entry is absent.
    pub fn field_for_type_57_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(57, 0xc)
    }
    /// The payload dword 0 (byte offset 0xc) of the type 117 entry;
    /// 0 when the entry is absent.
    pub fn field_for_type_117_at_dword_0(&self) -> u32 {
        self.field_dword_or_zero(117, 0xc)
    }

    /// Shared element of the by-type payload-address getters
    /// below: look the type up and lend a shared reference to the
    /// payload dword at the given entry-relative byte offset;
    /// None when the type is absent.
    fn field_ref_shared_or_none(&self, data_type: u8, byte_offset: usize) -> Option<&u32> {
        self.get_by_type(data_type)
            .and_then(|entry| entry.payload_dword_ref(byte_offset))
    }

    /// Shared reference to the payload dword 0 (byte offset 0xc)
    /// of the type 24 entry; None when the entry is absent.
    pub fn field_ref_shared_for_type_24_at_dword_0(&self) -> Option<&u32> {
        self.field_ref_shared_or_none(24, 0xc)
    }
    /// Shared reference to the payload dword 0 (byte offset 0xc)
    /// of the type 126 entry; None when the entry is absent.
    pub fn field_ref_shared_for_type_126_at_dword_0(&self) -> Option<&u32> {
        self.field_ref_shared_or_none(126, 0xc)
    }
    /// Shared reference to the payload dword 0 (byte offset 0xc)
    /// of the type 58 entry; None when the entry is absent.
    pub fn field_address_for_type_58_at_dword_0(&self) -> Option<&u32> {
        self.field_ref_shared_or_none(58, 0xc)
    }

    /// Shared element of the by-type flag-bit getters below: look
    /// the type up, read the payload byte at the given
    /// entry-relative byte offset, shift it right by the given
    /// amount and keep only the lowest bit; 0 when the type is
    /// absent.
    fn byte_bit_or_zero(&self, data_type: u8, byte_offset: usize, shift: u8) -> u8 {
        match self.get_by_type(data_type) {
            Some(entry) => (entry.payload_byte_at(byte_offset).unwrap_or(0) >> shift) & 1,
            None => 0,
        }
    }

    /// Bit 0 of the payload byte 4 (byte offset 0x10) of the
    /// type 55 entry; 0 when the entry is absent.
    pub fn flag_bit_0_for_type_55(&self) -> u8 {
        self.byte_bit_or_zero(55, 0x10, 0)
    }
    /// Bit 1 of the payload byte 4 (byte offset 0x10) of the
    /// type 55 entry; 0 when the entry is absent.
    pub fn flag_bit_1_for_type_55(&self) -> u8 {
        self.byte_bit_or_zero(55, 0x10, 1)
    }
    /// Bit 2 of the payload byte 4 (byte offset 0x10) of the
    /// type 55 entry; 0 when the entry is absent.
    pub fn flag_bit_2_for_type_55(&self) -> u8 {
        self.byte_bit_or_zero(55, 0x10, 2)
    }

    /// Shared element of the by-type field setters below: look the
    /// type up through the mutable lookup and store the value
    /// into the payload dword at the given entry-relative byte
    /// offset; when the type is absent, nothing happens.
    fn set_field_dword(&mut self, data_type: u8, byte_offset: usize, value: u32) {
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_dword_at(byte_offset, value);
        }
    }

    /// Store a value into the payload dword 1 (byte offset 0x10)
    /// of the type 13 entry; nothing happens when it is absent.
    pub fn set_field_for_type_13_at_dword_1(&mut self, value: u32) {
        self.set_field_dword(13, 0x10, value)
    }
    /// Clear the payload dword 1 (byte offset 0x10) of the
    /// type 13 entry; nothing happens when it is absent.
    pub fn clear_field_for_type_13_at_dword_1(&mut self) {
        self.set_field_for_type_13_at_dword_1(0)
    }
    /// Store a value into the payload dword 2 (byte offset 0x14)
    /// of the type 25 entry; nothing happens when it is absent.
    pub fn set_field_for_type_25_at_dword_2(&mut self, value: u32) {
        self.set_field_dword(25, 0x14, value)
    }
    /// Store a value into the payload dword 1 (byte offset 0x10)
    /// of the type 25 entry; nothing happens when it is absent.
    pub fn set_field_for_type_25_at_dword_1(&mut self, value: u32) {
        self.set_field_dword(25, 0x10, value)
    }

    /// Shared element of the by-type byte setters below: look the
    /// type up through the mutable lookup and store the value
    /// into the payload byte at the given entry-relative byte
    /// offset; when the type is absent, nothing happens.
    fn set_field_byte(&mut self, data_type: u8, byte_offset: usize, value: u8) {
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_byte_at(byte_offset, value);
        }
    }

    /// Store a byte into the payload byte 4 (byte offset 0x10) of
    /// the type 47 entry; nothing happens when it is absent.
    pub fn set_byte_for_type_47_at_byte_4(&mut self, value: u8) {
        self.set_field_byte(47, 0x10, value)
    }
    /// Store a byte into the payload byte 4 (byte offset 0x10) of
    /// the type 55 entry; nothing happens when it is absent.
    pub fn set_byte_for_type_55_at_byte_4(&mut self, value: u8) {
        self.set_field_byte(55, 0x10, value)
    }

    /// Shared element of the remove-if-present wrappers below:
    /// the gated lookup runs first; only when it finds an entry
    /// does the remove-by-type body run. When the lookup finds
    /// nothing (the type is absent, or its presence bit is clear
    /// while an entry is in the list), nothing at all happens and
    /// the presence bit is left untouched — which is exactly what
    /// separates this element from a bare remove-by-type call.
    fn remove_by_type_if_present(&mut self, data_type: u8) {
        if self.get_by_type(data_type).is_some() {
            self.remove_by_type(data_type);
        }
    }

    /// Remove the type 58 entry when the gated lookup finds it;
    /// otherwise nothing happens.
    pub fn remove_entry_by_type_if_present_for_type_58(&mut self) {
        self.remove_by_type_if_present(58)
    }
    /// Remove the type 29 entry when the gated lookup finds it;
    /// otherwise nothing happens.
    pub fn remove_entry_by_type_if_present_for_type_29(&mut self) {
        self.remove_by_type_if_present(29)
    }

    /// Shared element of the byte set-or-create setters below:
    /// look the type up; when found, store the value into the
    /// payload byte 0; when absent, construct an entry holding
    /// the value and add it (the list add body decides the link
    /// position from the type byte).
    fn set_or_create_byte(
        &mut self,
        data_type: u8,
        value: u8,
        construct: fn(u8) -> ExtraData,
    ) {
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_byte_at(0xC, value);
            return;
        }
        self.add(construct(value));
    }

    /// Set the payload byte 0 of the type 38 entry, constructing
    /// and adding the entry when it is absent.
    pub fn set_or_create_byte_for_type_38(&mut self, value: u8) {
        self.set_or_create_byte(38, value, |value| {
            ExtraData::ExtraByteValue26(ExtraByteValue26::new(value))
        })
    }
    /// Set the payload byte 0 of the type 78 entry, constructing
    /// and adding the entry when it is absent.
    pub fn set_or_create_byte_for_type_78(&mut self, value: u8) {
        self.set_or_create_byte(78, value, |value| {
            ExtraData::ExtraByteData(ExtraByteData::new(value))
        })
    }

    /// Shared element of the dword set-or-create setters below:
    /// look the type up; when found, store the value into the
    /// payload dword 0; when absent, construct an entry holding
    /// the value and add it. The link position of a created entry
    /// comes from the list add body itself (head for the head
    /// types, tail for the rest); there is no position argument.
    /// A value of zero is stored like any other value: this
    /// family has no value test.
    fn set_or_create_dword(
        &mut self,
        data_type: u8,
        value: u32,
        construct: fn(u32) -> ExtraData,
    ) {
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_dword_at(0xC, value);
            return;
        }
        self.add(construct(value));
    }

    /// Set the payload dword 0 of the type 63 entry, constructing
    /// and adding the entry when it is absent.
    pub fn set_or_create_value_for_type_63(&mut self, value: u32) {
        self.set_or_create_dword(63, value, |value| {
            ExtraData::ExtraPoison(ExtraPoison::new(value))
        })
    }
    /// Set the payload dword 0 of the type 13 entry, constructing
    /// and adding the entry when it is absent. A created entry
    /// holds the value in its first field and zero in its second,
    /// which is what the type's constructor installs.
    pub fn set_or_create_value_for_type_13(&mut self, value: u32) {
        self.set_or_create_dword(13, value, |value| {
            ExtraData::ExtraScript(ExtraScript::new(value, 0))
        })
    }

    /// Shared element of the float set-or-create setters below:
    /// the value is tested first, before any lookup: a value
    /// equal to 0.0 (including negative zero; a NaN is not equal
    /// to 0.0 and takes the store path) removes the type's entry
    /// through the ungated remove-by-type body and ends. Any
    /// other value is stored into the existing entry's payload
    /// float 0, or, when the type is absent, into a newly
    /// constructed entry which is then added.
    fn set_or_create_float_with_zero_remove(
        &mut self,
        data_type: u8,
        value: f32,
        construct: fn(f32) -> ExtraData,
    ) {
        if value == 0.0 {
            self.remove_by_type(data_type);
            return;
        }
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_float_at(0xC, value);
            return;
        }
        self.add(construct(value));
    }

    /// Set the payload float 0 of the type 92 entry, constructing
    /// and adding the entry when it is absent; a value of 0.0
    /// removes the entry instead.
    pub fn set_or_remove_float_for_type_92(&mut self, value: f32) {
        self.set_or_create_float_with_zero_remove(92, value, |value| {
            ExtraData::ExtraRadius(ExtraRadius::new(value))
        })
    }
    /// Set the payload float 0 of the type 93 entry, constructing
    /// and adding the entry when it is absent; a value of 0.0
    /// removes the entry instead.
    pub fn set_or_remove_float_for_type_93(&mut self, value: f32) {
        self.set_or_create_float_with_zero_remove(93, value, |value| {
            ExtraData::ExtraRadiation(ExtraRadiation::new(value))
        })
    }

    /// Shared element of the replace-pointer setters below: the
    /// existing entry is removed first (the gated entry-remove:
    /// when the lookup finds nothing, nothing is removed), and
    /// only then is the value tested: zero ends the setter, any
    /// other value is stored into a newly constructed entry
    /// which is added at the tail. The old entry is destroyed,
    /// never overwritten in place.
    fn replace_pointer(
        &mut self,
        data_type: u8,
        value: u32,
        construct: fn(u32) -> ExtraData,
    ) {
        self.remove_found_entry(data_type);
        if value == 0 {
            return;
        }
        self.add(construct(value));
    }

    /// Replace the type 111 entry with a new entry holding the
    /// value; a value of 0 only removes the old entry.
    pub fn replace_pointer_for_type_111(&mut self, value: u32) {
        self.replace_pointer(111, value, |value| {
            ExtraData::ExtraPatrolRefData(ExtraPatrolRefData::new(value))
        })
    }
    /// Replace the type 118 entry with a new entry holding the
    /// supplied array; an empty array (the null handle) only
    /// removes the old entry. The argument is the array the
    /// entry's handle points to, held inline in this model.
    pub fn replace_pointer_for_type_118(&mut self, slots: Vec<u32>) {
        self.remove_found_entry(118);
        if !slots.is_empty() {
            self.add(ExtraData::ExtraDataValue76(ExtraDataValue76::new(slots)));
        }
    }
    /// Replace the type 119 entry with a new entry holding the
    /// supplied array; an empty array (the null handle) only
    /// removes the old entry.
    pub fn replace_pointer_for_type_119(&mut self, slots: Vec<u32>) {
        self.remove_found_entry(119);
        if !slots.is_empty() {
            self.add(ExtraData::ExtraPortalRefData(ExtraPortalRefData::new(slots)));
        }
    }
    /// Replace the type 114 entry with a new entry holding the
    /// value; a value of 0 only removes the old entry.
    pub fn replace_pointer_for_type_114(&mut self, value: u32) {
        self.replace_pointer(114, value, |value| {
            ExtraData::ExtraDataValue72(ExtraDataValue72::new(value))
        })
    }

    /// Shared element of the get-or-create accessors below: look
    /// the type up; when absent, construct the entry and add it
    /// (the list add body decides the link position from the
    /// type byte); then return the first matching entry through
    /// the mutable lookup.
    fn get_or_create(
        &mut self,
        data_type: u8,
        construct: fn() -> ExtraData,
    ) -> Option<&mut ExtraData> {
        if self.get_by_type(data_type).is_none() {
            self.add(construct());
        }
        self.get_by_type_mut(data_type)
    }

    /// Return the type 14 entry, constructing and adding it when
    /// absent. A created entry holds the value 1 in its first
    /// field and zero in its second, which is what the type's
    /// constructor installs.
    pub fn get_or_create_for_type_14(&mut self) -> Option<&mut ExtraData> {
        self.get_or_create(14, || {
            ExtraData::ExtraIntValue0E(ExtraIntValue0E::new(1))
        })
    }
    /// Return the type 139 entry, constructing and adding it
    /// when absent. The type's constructor installs only zero
    /// values in its defined initial state, which the payload-less
    /// entry reproduces through every projection.
    pub fn get_or_create_for_type_139(&mut self) -> Option<&mut ExtraData> {
        self.get_or_create(139, || ExtraData::ExtraObject8B(ExtraObject8B))
    }
}



impl ExtraDataList {
    /// Shared element of the value set-or-remove group whose
    /// value test comes first: a value of zero removes the entry
    /// the gated lookup finds (and nothing when it finds none,
    /// which is what separates this removal from a remove by
    /// type). A non-zero value is stored into the found entry's
    /// payload dword 0, or, when the type is absent, into a newly
    /// constructed entry which is then added.
    fn set_or_remove_value_value_first(
        &mut self,
        data_type: u8,
        value: u32,
        construct: fn(u32) -> ExtraData,
    ) {
        if value == 0 {
            self.remove_found_entry(data_type);
            return;
        }
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_dword_at(0xC, value);
            return;
        }
        self.add(construct(value));
    }

    /// Set the payload dword 0 of the type 7 entry, constructing
    /// and adding the entry when it is absent. A value of zero
    /// removes the entry.
    pub fn set_or_remove_value_for_type_7(&mut self, value: u32) {
        self.set_or_remove_value_value_first(7, value, ExtraData::new_for_type_7)
    }
    /// Set the payload dword 0 of the type 129 entry,
    /// constructing and adding the entry when it is absent.
    /// A value of zero removes the entry.
    pub fn set_or_remove_value_for_type_129(&mut self, value: u32) {
        self.set_or_remove_value_value_first(129, value, ExtraData::new_for_type_129)
    }
    /// Set the payload dword 0 of the type 8 entry, constructing
    /// and adding the entry when it is absent. A value of zero
    /// removes the entry.
    pub fn set_or_remove_value_for_type_8(&mut self, value: u32) {
        self.set_or_remove_value_value_first(8, value, ExtraData::new_for_type_8)
    }
    /// Set the payload dword 0 of the type 89 entry,
    /// constructing and adding the entry when it is absent.
    /// A value of zero removes the entry.
    pub fn set_or_remove_value_for_type_89(&mut self, value: u32) {
        self.set_or_remove_value_value_first(89, value, ExtraData::new_for_type_89)
    }

    /// Shared element of the value set-or-remove group whose
    /// lookup result is tested first: when the lookup finds an
    /// entry, a value of zero removes it and any other value is
    /// stored into its payload dword 0. When the lookup finds
    /// nothing, a value of zero does nothing and any other value
    /// constructs an entry and adds it (the list add body decides
    /// the link position from the type byte). The evaluation
    /// order differs from the value-first group, so the two are
    /// not merged.
    fn set_or_remove_value_lookup_first(
        &mut self,
        data_type: u8,
        value: u32,
        construct: fn(u32) -> ExtraData,
    ) {
        if self.get_by_type(data_type).is_some() {
            if value == 0 {
                self.remove_found_entry(data_type);
            } else if let Some(entry) = self.get_by_type_mut(data_type) {
                entry.set_payload_dword_at(0xC, value);
            }
            return;
        }
        if value == 0 {
            return;
        }
        self.add(construct(value));
    }

    /// Set the payload dword 0 of the type 33 entry, constructing
    /// and adding the entry when it is absent. A value of zero
    /// removes the entry.
    pub fn set_or_remove_value_for_type_33(&mut self, value: u32) {
        self.set_or_remove_value_lookup_first(33, value, ExtraData::new_for_type_33)
    }
    /// Set the payload dword 0 of the type 34 entry, constructing
    /// and adding the entry when it is absent. A value of zero
    /// removes the entry.
    pub fn set_or_remove_value_for_type_34(&mut self, value: u32) {
        self.set_or_remove_value_lookup_first(34, value, ExtraData::new_for_type_34)
    }
    /// Set the payload dword 0 of the type 12 entry, constructing
    /// and adding the entry when it is absent (the add body links
    /// this type at the head). A value of zero removes the entry.
    pub fn set_or_remove_value_for_type_12(&mut self, value: u32) {
        self.set_or_remove_value_lookup_first(12, value, ExtraData::new_for_type_12)
    }

    /// Shared element of the container-pointer set-or-remove
    /// group: a value of zero removes the type's entry by type
    /// and ends. Any other value is assigned into the found
    /// entry's payload dword 0, or, when the type is absent, into
    /// a newly constructed zeroed entry which is assigned before
    /// it is added (construct, assign, add, in that order). The
    /// assignment's release of the old pointee and incref of the
    /// new one act on the pointee, outside this model; the only
    /// payload-visible effect is the store.
    fn set_or_remove_container_pointer(
        &mut self,
        data_type: u8,
        value: u32,
        construct: fn() -> ExtraData,
    ) {
        if value == 0 {
            self.remove_by_type(data_type);
            return;
        }
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_dword_at(0xC, value);
            return;
        }
        let mut entry = construct();
        entry.set_payload_dword_at(0xC, value);
        self.add(entry);
    }

    /// Install the array in the type 120 entry, constructing and
    /// adding the entry when it is absent. The payload dword 0 of
    /// this type is the handle of a separately held dword array,
    /// so the value installed here is the array itself, held
    /// inline in this model; an empty array is the null handle
    /// and removes the entry. (This row therefore does not share
    /// the scalar container-pointer element above: there is no
    /// scalar to store.)
    pub fn set_or_remove_container_pointer_for_type_120(&mut self, slots: Vec<u32>) {
        if slots.is_empty() {
            self.remove_by_type(120);
            return;
        }
        if let Some(v) = self.get_extra_data_value78_mut() {
            v.slots = slots;
            return;
        }
        self.add(ExtraData::ExtraDataValue78(ExtraDataValue78::new(slots)));
    }
    /// Set the container pointer in the payload dword 0 of the
    /// type 121 entry, constructing and adding the entry when it
    /// is absent. A value of zero removes the entry.
    pub fn set_or_remove_container_pointer_for_type_121(&mut self, value: u32) {
        self.set_or_remove_container_pointer(121, value, || {
            ExtraData::ExtraRoom(ExtraRoom::new(0))
        })
    }
    /// Set the container pointer in the payload dword 0 of the
    /// type 97 entry, constructing and adding the entry when it
    /// is absent. A value of zero removes the entry.
    pub fn set_or_remove_container_pointer_for_type_97(&mut self, value: u32) {
        self.set_or_remove_container_pointer(97, value, || {
            ExtraData::ExtraDataValue61(ExtraDataValue61::new(0))
        })
    }

    /// Shared element of the saved-pointer set-or-remove group:
    /// a value of zero removes the type's entry by type and ends.
    /// Any other value is stored into the found entry's payload
    /// dword 0 (the manager notification and the release of the
    /// old payload pointer that precede the store act outside
    /// the entry and are not modelled), or, when the type is
    /// absent, the entry is constructed and added first and the
    /// value stored afterwards (add, then store, in that order).
    fn set_or_remove_saved_pointer(
        &mut self,
        data_type: u8,
        value: u32,
        construct: fn() -> ExtraData,
    ) {
        if value == 0 {
            self.remove_by_type(data_type);
            return;
        }
        if self.get_by_type(data_type).is_some() {
            if let Some(entry) = self.get_by_type_mut(data_type) {
                entry.set_payload_dword_at(0xC, value);
            }
            return;
        }
        self.add(construct());
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_dword_at(0xC, value);
        }
    }

    /// Set the saved pointer in the payload dword 0 of the
    /// type 66 entry, constructing and adding the entry when it
    /// is absent. A value of zero removes the entry.
    pub fn set_or_remove_saved_pointer_for_type_66(&mut self, value: u32) {
        self.set_or_remove_saved_pointer(66, value, ExtraData::new_for_type_66)
    }
    /// Set the saved pointer in the payload dword 0 of the
    /// type 61 entry, constructing and adding the entry when it
    /// is absent. A value of zero removes the entry.
    pub fn set_or_remove_saved_pointer_for_type_61(&mut self, value: u32) {
        self.set_or_remove_saved_pointer(61, value, ExtraData::new_for_type_61)
    }

    /// Shared element of the saved-pointer take group: look the
    /// type up; when it is absent, return false. When it is
    /// found, the payload dword 0 value is handed to the outside
    /// helper together with the output object (that helper is a
    /// subsystem operation on the caller's object, outside this
    /// model, and the output is taken as an opaque token), the
    /// payload dword 0 is zeroed, the entry is removed by type,
    /// and true is returned, in that order.
    fn take_saved_pointer(&mut self, data_type: u8, output: u32) -> bool {
        let detached = match self.get_by_type(data_type) {
            Some(entry) => entry.payload_dword_at(0xC).unwrap_or(0),
            None => return false,
        };
        let _ = (detached, output);
        if let Some(entry) = self.get_by_type_mut(data_type) {
            entry.set_payload_dword_at(0xC, 0);
        }
        self.remove_by_type(data_type);
        true
    }

    /// Take the saved pointer from the type 66 entry. When the
    /// entry is absent, returns false; otherwise the entry is
    /// removed and true is returned.
    pub fn take_saved_pointer_for_type_66(&mut self, output: u32) -> bool {
        self.take_saved_pointer(66, output)
    }
    /// Take the saved pointer from the type 61 entry. When the
    /// entry is absent, returns false; otherwise the entry is
    /// removed and true is returned.
    pub fn take_saved_pointer_for_type_61(&mut self, output: u32) -> bool {
        self.take_saved_pointer(61, output)
    }

    /// Shared element of the paired-pointer set-or-remove group:
    /// the lookup runs first. When an entry is found, a value of
    /// zero removes it, and any other value is assigned into the
    /// sub-object behind the payload pointer only, leaving the
    /// entry and its payload dword untouched. When the type is
    /// absent, a value of zero does nothing and any other value
    /// constructs the entry and adds it. The sub-object lives
    /// behind the payload pointer, outside the entry, and has no
    /// in-model address, so a created entry's payload dword 0 is
    /// the zero the type's constructor installs. The two wrappers
    /// stay separate because their assignment operations differ
    /// (value-driven versus object copy), both outside this model.
    fn set_or_remove_paired_pointer(&mut self, data_type: u8, value: u32) {
        if self.get_by_type(data_type).is_some() {
            if value == 0 {
                self.remove_found_entry(data_type);
            }
            return;
        }
        if value == 0 {
            return;
        }
        self.add(ExtraData::new_for_type_20());
    }

    /// Set a value into the sub-object of the type 20 entry
    /// (the value-driven assignment). When the entry is absent,
    /// the entry and its sub-object are constructed and added.
    /// A value of zero removes the entry.
    pub fn set_or_remove_paired_value_for_type_20(&mut self, value: u32) {
        self.set_or_remove_paired_pointer(20, value)
    }
    /// Set an object into the sub-object of the type 20 entry
    /// (the data-copy assignment). When the entry is absent,
    /// the entry and its sub-object are constructed and added.
    /// A value of zero removes the entry.
    pub fn set_or_remove_paired_object_for_type_20(&mut self, value: u32) {
        self.set_or_remove_paired_pointer(20, value)
    }
}

impl ExtraDataList {
    // ---- Re-homed single-shape rows (lookup-gated only) ----
    // Each row below shares only the by-type lookup gate; its
    // default, write target and return shape are its own and were
    // verified element by element against the original binary.

    /// Whether the list holds a type 128 entry.
    pub fn has_entry_for_type_128(&self) -> bool {
        self.get_by_type(128).is_some()
    }

    /// The payload word 0 (the low two bytes at byte offset 0xc)
    /// of the type 36 entry, read as a signed word; 1 when the
    /// entry is absent. The type 36 class holds that word itself
    /// as its count field, so the read goes through the typed
    /// getter for the class.
    pub fn word_for_type_36_at_word_0(&self) -> i16 {
        match self.get_extra_count() {
            Some(entry) => entry.count,
            None => 1,
        }
    }

    /// The payload byte 0 (byte offset 0xc) of the type 14 entry
    /// as an unsigned 32-bit value; 1 when the entry is absent.
    pub fn byte_for_type_14_at_byte_0_or_one(&self) -> u32 {
        self.byte_field_or(14, 0xc, 1) as u32
    }

    /// Clear the payload dword 0 (byte offset 0xc) of the type 26
    /// entry, but only when its current value equals the argument;
    /// nothing happens when the entry is absent or differs.
    pub fn clear_field_for_type_26_at_dword_0_if_matches(&mut self, value: u32) {
        if let Some(entry) = self.get_by_type_mut(26) {
            if entry.payload_dword_at(0xC) == Some(value) {
                entry.set_payload_dword_at(0xC, 0);
            }
        }
    }

    /// Store a float into the payload dword 2 (byte offset 0x14)
    /// of the type 84 entry and return the entry itself; None,
    /// with nothing stored, when the entry is absent.
    pub fn set_float_for_type_84_at_dword_2_returning_entry(
        &mut self,
        value: f32,
    ) -> Option<&mut ExtraData> {
        let entry = self.get_by_type_mut(84)?;
        entry.set_payload_float_at(0x14, value);
        Some(entry)
    }

    /// Remove the type 23 entry when `enabled` is set, otherwise
    /// remove the type 22 entry. The removal is the ungated
    /// remove-by-type body itself: it unlinks the first matching
    /// entry and clears the type's presence bit whether or not
    /// the gated lookup would have found the entry.
    pub fn remove_type_23_if_enabled_else_type_22(&mut self, enabled: bool) {
        if enabled {
            self.remove_by_type(23);
        } else {
            self.remove_by_type(22);
        }
    }

    /// Set or clear bit 0 of the payload byte 4 (byte offset 0x10)
    /// of the type 55 entry, according to `on`; the rest of the
    /// byte is preserved. Nothing happens when the entry is absent.
    pub fn set_bit_0_for_type_55_at_byte_4(&mut self, on: bool) {
        let byte = match self.get_by_type(55) {
            Some(entry) => entry.payload_byte_at(0x10).unwrap_or(0),
            None => return,
        };
        let updated = if on { byte | 1 } else { byte & 0xFE };
        self.set_byte_for_type_55_at_byte_4(updated);
    }

    /// The payload byte 0 (byte offset 0xc) of the type 74 entry;
    /// 0xFF when the entry is absent.
    pub fn byte_for_type_74_at_byte_0_or_ff(&self) -> u8 {
        self.byte_field_or(74, 0xc, 0xFF)
    }

    /// Whether the argument mask shares a bit with the payload
    /// byte 0 (byte offset 0xc) of the type 14 entry. When the
    /// entry is absent, the mask is tested against the constant 1
    /// instead, so an odd mask is true and an even mask is false.
    /// The found entry is necessarily the type 14 class, whose
    /// payload byte at that offset is its value's low byte.
    pub fn mask_matches_type_14_payload_byte(&self, mask: u32) -> bool {
        match self.get_by_type(14) {
            Some(entry) => mask & entry.payload_byte_at(0xC).unwrap_or(0) as u32 != 0,
            None => mask & 1 != 0,
        }
    }

    /// Whether the given key appears in the follower list held by
    /// the type 29 entry, searched from the head. The entry holds
    /// that list inline in order, and the result only reports
    /// existence, so scanning the held list in order gives the
    /// same result as walking the linked nodes key by key. False
    /// when the entry is absent or its list is empty.
    pub fn key_present_in_type_29_linked_list(&self, key: u32) -> bool {
        match self.get_extra_follower() {
            Some(entry) => entry.followers.iter().any(|&stored| stored == key),
            None => false,
        }
    }

    /// Remove the effect entries for a flag source: first the
    /// type 66, 61 and 65 entries, then the type 18 entry only
    /// when the source dword has its sign bit set. Each removal
    /// is the ungated remove-by-type body itself, which unlinks
    /// the first matching entry and clears the type's presence
    /// bit whether or not the entry was present. The source is
    /// modelled as that dword's value.
    pub fn remove_effect_types_for_flag_source(&mut self, source_dword: u32) {
        self.remove_by_type(66);
        self.remove_by_type(61);
        self.remove_by_type(65);
        if source_dword & 0x8000_0000 != 0 {
            self.remove_by_type(18);
        }
    }

    /// Write the state float and state code of the type 30
    /// entry into two outputs. The float output first receives
    /// 1.0 and the code output 0, in that order; when an entry
    /// is present, its payload dword 0 is read as the state and
    /// both outputs are overwritten, float first, with the
    /// state value conversion and the state code conversion of
    /// that state, in that order.
    pub fn state_outputs_for_type_30(&self, out_float: &mut f32, out_code: &mut i32) {
        *out_float = 1.0;
        *out_code = 0;
        if let Some(entry) = self.get_by_type(30) {
            let state = entry.payload_dword_at(0xC).unwrap_or(0);
            *out_float = crate::flag_predicates::StateValueAtC::new(state).value();
            *out_code = crate::flag_predicates::StateCode::new(state as i32).code();
        }
    }

    /// Store a byte into payload byte 0 (byte offset 0xC) of
    /// the type 14 entry. When an entry is present and the
    /// value is 1 while the entry's payload dword 1 (byte
    /// offset 0x10) is 0, the entry is removed instead of
    /// storing, through the gated remove-if-present body.
    /// When the entry is absent, a value of 1 does nothing;
    /// any other value constructs the entry through the
    /// get-or-create body and then stores into it.
    pub fn set_byte_for_type_14(&mut self, value: u32) {
        if self.get_by_type(14).is_some() {
            let vanish = value == 1
                && self.get_by_type(14).unwrap().payload_dword_at(0x10).unwrap_or(0) == 0;
            if vanish {
                self.remove_by_type_if_present(14);
                return;
            }
            self.get_by_type_mut(14)
                .unwrap()
                .set_payload_byte_at(0xC, value as u8);
            return;
        }
        if value == 1 {
            return;
        }
        if let Some(entry) = self.get_or_create_for_type_14() {
            entry.set_payload_byte_at(0xC, value as u8);
        }
    }

    /// Set bits in payload byte 0 (byte offset 0xC) of the
    /// type 14 entry. The new value is the current byte (1
    /// when the entry is absent) with the argument bits set.
    /// The store, remove and create handling is then exactly
    /// the byte store's, with the new value in place of the
    /// argument. The entry is looked up a second time for
    /// that handling, after the read, in the same order.
    pub fn add_bits_to_byte_for_type_14(&mut self, bits: u32) {
        let current = match self.get_by_type(14) {
            Some(entry) => entry.payload_byte_at(0xC).unwrap_or(0) as u32,
            None => 1,
        };
        let new_value = current | bits;
        if self.get_by_type(14).is_some() {
            let vanish = new_value == 1
                && self.get_by_type(14).unwrap().payload_dword_at(0x10).unwrap_or(0) == 0;
            if vanish {
                self.remove_by_type_if_present(14);
                return;
            }
            self.get_by_type_mut(14)
                .unwrap()
                .set_payload_byte_at(0xC, new_value as u8);
            return;
        }
        if new_value == 1 {
            return;
        }
        if let Some(entry) = self.get_or_create_for_type_14() {
            entry.set_payload_byte_at(0xC, new_value as u8);
        }
    }

    /// Clear bits from payload byte 0 (byte offset 0xC) of
    /// the type 14 entry. The new value is the current byte
    /// (1 when the entry is absent) with the argument mask's
    /// bits cleared. The store, remove and create handling
    /// is then exactly the bit-setting row's.
    pub fn clear_bits_from_byte_for_type_14(&mut self, mask: u32) {
        let current = match self.get_by_type(14) {
            Some(entry) => entry.payload_byte_at(0xC).unwrap_or(0) as u32,
            None => 1,
        };
        let new_value = current & !mask;
        if self.get_by_type(14).is_some() {
            let vanish = new_value == 1
                && self.get_by_type(14).unwrap().payload_dword_at(0x10).unwrap_or(0) == 0;
            if vanish {
                self.remove_by_type_if_present(14);
                return;
            }
            self.get_by_type_mut(14)
                .unwrap()
                .set_payload_byte_at(0xC, new_value as u8);
            return;
        }
        if new_value == 1 {
            return;
        }
        if let Some(entry) = self.get_or_create_for_type_14() {
            entry.set_payload_byte_at(0xC, new_value as u8);
        }
    }

    /// Store a value into payload dword 1 (byte offset 0x10)
    /// of the type 14 entry. When an entry is present and its
    /// payload byte 0 is 1 while the value is 0, the entry is
    /// removed instead of storing, through the gated
    /// remove-if-present body. When the entry is absent, a
    /// value of 0 does nothing; any other value constructs
    /// the entry through the get-or-create body and then
    /// stores into it.
    pub fn set_dword_at_1_for_type_14(&mut self, value: u32) {
        if self.get_by_type(14).is_some() {
            let vanish = value == 0
                && self.get_by_type(14).unwrap().payload_byte_at(0xC).unwrap_or(0) == 1;
            if vanish {
                self.remove_by_type_if_present(14);
                return;
            }
            self.get_by_type_mut(14)
                .unwrap()
                .set_payload_dword_at(0x10, value);
            return;
        }
        if value == 0 {
            return;
        }
        if let Some(entry) = self.get_or_create_for_type_14() {
            entry.set_payload_dword_at(0x10, value);
        }
    }
}

#[cfg(test)]
mod sl12_rehome_tests {
    use super::*;

    /// Entry type bytes in list order (head first).
    fn entry_types(list: &ExtraDataList) -> Vec<u8> {
        list.entries().iter().map(|e| e.type_id()).collect()
    }

    /// Build the float-kind entry for a type byte, holding
    /// `value` in the payload float its getter reads (the type 67
    /// entry holds the float's bit pattern in its dword field;
    /// the type 84 entry's float field is the one its getter reads
    /// at the third payload dword position).
    fn float_entry(data_type: u8, value: f32) -> ExtraData {
        match data_type {
            37 => ExtraData::ExtraHealthPercentage(ExtraHealthPercentage::new(value)),
            40 => ExtraData::ExtraCharge(ExtraCharge::new(value)),
            86 => ExtraData::ExtraFloatValue56(ExtraFloatValue56::new(value)),
            84 => ExtraData::ExtraFloatValue54(ExtraFloatValue54::new(value)),
            48 => ExtraData::ExtraHealth(ExtraHealth::new(value)),
            122 => ExtraData::ExtraHealthPerc(ExtraHealthPerc::new(value)),
            67 => ExtraData::ExtraDataValue43(ExtraDataValue43::new(value.to_bits())),
            92 => ExtraData::ExtraRadius(ExtraRadius::new(value)),
            93 => ExtraData::ExtraRadiation(ExtraRadiation::new(value)),
            _ => panic!("not a float getter kind: {data_type}"),
        }
    }

    /// The float getter rows: (type, entry-relative byte offset,
    /// absent default, getter). The parameters are the values
    /// derived from the original executable's getter bodies; the
    /// shared fallback value was read from the executable's data.
    const FLOAT_GETTER_TABLE: &[(u8, usize, f32, fn(&ExtraDataList) -> f32)] = &[
        (37, 0xc, -1.0, ExtraDataList::float_for_type_37_at_dword_0),
        (40, 0xc, -1.0, ExtraDataList::float_for_type_40_at_dword_0),
        (86, 0xc, -1.0, ExtraDataList::float_for_type_86_at_dword_0),
        (84, 0x14, -1.0, ExtraDataList::float_for_type_84_at_dword_2),
        (48, 0xc, 1.0, ExtraDataList::float_for_type_48_at_dword_0),
        (122, 0xc, 1.0, ExtraDataList::float_for_type_122_at_dword_0),
        (67, 0xc, 0.0, ExtraDataList::float_for_type_67_at_dword_0),
        (92, 0xc, 0.0, ExtraDataList::float_for_type_92_at_dword_0),
        (93, 0xc, 0.0, ExtraDataList::float_for_type_93_at_dword_0),
    ];

    #[test]
    fn float_getter_table_covers_every_row() {
        assert_eq!(FLOAT_GETTER_TABLE.len(), 9);
        for (i, a) in FLOAT_GETTER_TABLE.iter().enumerate() {
            for b in FLOAT_GETTER_TABLE.iter().skip(i + 1) {
                assert!((a.0, a.1) != (b.0, b.1));
            }
        }
        // The shared fallback is the value read from the binary.
        assert_eq!(SHARED_FLOAT_DEFAULT, -1.0);
        assert_eq!(SHARED_FLOAT_DEFAULT.to_bits(), 0xBF80_0000);
    }

    #[test]
    fn every_float_getter_returns_planted_field_value() {
        // A distinct planted value per row, different from every
        // default kind, must come back from that row's getter.
        for (i, &(data_type, _, _, getter)) in FLOAT_GETTER_TABLE.iter().enumerate() {
            let planted = 10.0 + i as f32;
            let mut list = ExtraDataList::new();
            list.add(float_entry(data_type, planted));
            assert_eq!(getter(&list), planted, "type {data_type}");
        }
    }

    #[test]
    fn every_float_getter_returns_its_default_kind_when_absent() {
        // The absent defaults differ per group: the shared
        // fallback (-1.0), 1.0, and 0.0; confusing them fails here.
        let empty = ExtraDataList::new();
        for &(data_type, _, default, getter) in FLOAT_GETTER_TABLE {
            assert_eq!(getter(&empty), default, "type {data_type}");
        }
        // An unrelated type present does not satisfy the getter.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
        for &(data_type, _, default, getter) in FLOAT_GETTER_TABLE {
            assert_eq!(getter(&list), default, "type {data_type}");
        }
    }

    #[test]
    fn byte_getters_read_the_addressed_byte() {
        // Type 38 reads the first payload byte. (The type 25 byte
        // rows are not part of this re-home; see the exclusion
        // pin test.)
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraByteValue26(ExtraByteValue26::new(0xDD)));
        assert_eq!(list.byte_for_type_38_at_byte_0(), 0xDD);
        let empty = ExtraDataList::new();
        assert_eq!(empty.byte_for_type_38_at_byte_0(), 0);
    }

    #[test]
    fn byte_getters_with_full_default_read_and_default() {
        // Present: the addressed byte; absent: 0xff. Type 80 reads
        // the byte at +0x0D, held in its own byte field.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraByteValue31(ExtraByteValue31::new(0xDD)));
        list.add(ExtraData::ExtraDataValue50(ExtraDataValue50::new(0xCC)));
        assert_eq!(list.byte_or_full_for_type_49_at_byte_0(), 0xDD);
        assert_eq!(list.byte_or_full_for_type_80_at_byte_1(), 0xCC);
        let empty = ExtraDataList::new();
        assert_eq!(empty.byte_or_full_for_type_49_at_byte_0(), 0xFF);
        assert_eq!(empty.byte_or_full_for_type_80_at_byte_1(), 0xFF);
    }

    #[test]
    fn minus_one_getters_return_signed_value_or_minus_one() {
        // Present: the dword read signed; absent: -1. The planted
        // -2 is distinguishable from the -1 default.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraIntValue23(ExtraIntValue23::new(-2)));
        list.add(ExtraData::ExtraIntValue2F(ExtraIntValue2F::new(42, 0)));
        assert_eq!(list.field_or_minus_one_for_type_35_at_dword_0(), -2);
        assert_eq!(list.field_or_minus_one_for_type_47_at_dword_0(), 42);
        let empty = ExtraDataList::new();
        assert_eq!(empty.field_or_minus_one_for_type_35_at_dword_0(), -1);
        assert_eq!(empty.field_or_minus_one_for_type_47_at_dword_0(), -1);
    }

    #[test]
    fn dword_getter_for_type_117_reads_dword_zero() {
        // Type 117's getter in this re-home reads payload dword 0
        // only (the dword 1 row is not part of this re-home; see
        // the exclusion pin test). Type 57 reads its dword 0.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue75(ExtraDataValue75::new(
            0x1111_1111,
        )));
        list.add(ExtraData::ExtraMultiBoundData(ExtraMultiBoundData::new(
            0x3333_3333,
        )));
        assert_eq!(list.field_for_type_117_at_dword_0(), 0x1111_1111);
        assert_eq!(list.field_for_type_57_at_dword_0(), 0x3333_3333);
        let empty = ExtraDataList::new();
        assert_eq!(empty.field_for_type_117_at_dword_0(), 0);
        assert_eq!(empty.field_for_type_57_at_dword_0(), 0);
    }

    #[test]
    fn shared_ref_getters_return_payload_reference_or_none() {
        // Present: a shared reference to the payload dword;
        // absent: None.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraPackageStartLocation(
            ExtraPackageStartLocation::new(0xDEAD_BEEF, [0.0; 3], 0.0),
        ));
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap {
            entries: Vec::new(),
            current: 0x0BAD_F00D,
        }));
        assert_eq!(
            list.field_ref_shared_for_type_24_at_dword_0(),
            Some(&0xDEAD_BEEF)
        );
        assert_eq!(
            list.field_ref_shared_for_type_126_at_dword_0(),
            Some(&0x0BAD_F00D)
        );
        // A write through the mutable path is visible through the
        // shared reference: both name the same payload dword.
        match list.get_by_type_mut(24) {
            Some(ExtraData::ExtraPackageStartLocation(v)) => v.location = 0x1234_5678,
            _ => panic!("type 24 entry missing"),
        }
        assert_eq!(
            list.field_ref_shared_for_type_24_at_dword_0(),
            Some(&0x1234_5678)
        );
        let empty = ExtraDataList::new();
        assert_eq!(empty.field_ref_shared_for_type_24_at_dword_0(), None);
        assert_eq!(empty.field_ref_shared_for_type_126_at_dword_0(), None);
    }

    #[test]
    fn flag_bit_getters_extract_the_addressed_bit() {
        // Bits 1 and 2 of the type 55 entry's byte at +0x10: the
        // planted byte discriminates the shift amounts.
        let planted = |flags: u8| {
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraEnableParentRef(ExtraEnableParentRef {
                reference: 0,
                flags,
            }));
            list
        };
        let list = planted(0b0000_0010);
        assert_eq!(list.flag_bit_1_for_type_55(), 1);
        assert_eq!(list.flag_bit_2_for_type_55(), 0);
        let list = planted(0b0000_0100);
        assert_eq!(list.flag_bit_1_for_type_55(), 0);
        assert_eq!(list.flag_bit_2_for_type_55(), 1);
        // High bits do not leak into the result.
        let list = planted(0b1111_1001);
        assert_eq!(list.flag_bit_1_for_type_55(), 0);
        assert_eq!(list.flag_bit_2_for_type_55(), 0);
        let empty = ExtraDataList::new();
        assert_eq!(empty.flag_bit_1_for_type_55(), 0);
        assert_eq!(empty.flag_bit_2_for_type_55(), 0);
    }

    /// The dword field setter rows: (type, byte offset, setter).
    const DWORD_SETTER_TABLE: &[(u8, usize, fn(&mut ExtraDataList, u32))] = &[
        (13, 0x10, ExtraDataList::set_field_for_type_13_at_dword_1),
        (25, 0x14, ExtraDataList::set_field_for_type_25_at_dword_2),
        (25, 0x10, ExtraDataList::set_field_for_type_25_at_dword_1),
    ];

    /// The byte field setter rows: (type, byte offset, setter).
    /// The type 25 byte row is not part of this re-home.
    const BYTE_SETTER_TABLE: &[(u8, usize, fn(&mut ExtraDataList, u8))] = &[
        (47, 0x10, ExtraDataList::set_byte_for_type_47_at_byte_4),
        (55, 0x10, ExtraDataList::set_byte_for_type_55_at_byte_4),
    ];

    /// The replace-pointer rows: (type, replacer). The type 123
    /// row is not part of this re-home.
    const REPLACE_POINTER_TABLE: &[(u8, fn(&mut ExtraDataList, u32))] = &[
        (111, ExtraDataList::replace_pointer_for_type_111),
        (114, ExtraDataList::replace_pointer_for_type_114),
    ];

    #[test]
    fn setter_tables_cover_every_row() {
        assert_eq!(DWORD_SETTER_TABLE.len(), 3);
        assert_eq!(BYTE_SETTER_TABLE.len(), 2);
        assert_eq!(REPLACE_POINTER_TABLE.len(), 2);
        for (i, a) in DWORD_SETTER_TABLE.iter().enumerate() {
            for b in DWORD_SETTER_TABLE.iter().skip(i + 1) {
                assert!((a.0, a.1) != (b.0, b.1));
            }
        }
        for (i, a) in BYTE_SETTER_TABLE.iter().enumerate() {
            for b in BYTE_SETTER_TABLE.iter().skip(i + 1) {
                assert!((a.0, a.1) != (b.0, b.1));
            }
        }
        for (i, a) in REPLACE_POINTER_TABLE.iter().enumerate() {
            for b in REPLACE_POINTER_TABLE.iter().skip(i + 1) {
                assert_ne!(a.0, b.0);
            }
        }
    }

    /// Plant the entry a dword setter row writes, with distinct
    /// values in each of its first three payload dwords.
    fn dword_setter_entry(data_type: u8) -> ExtraData {
        match data_type {
            13 => ExtraData::ExtraScript(ExtraScript::new(0x1111_1111, 0x2222_2222)),
            25 => ExtraData::ExtraPackage(ExtraPackage::new(
                0x1111_1111,
                0,
                0x2222_2222,
                0x3333_3333,
                false,
                false,
                false,
            )),
            _ => panic!("not a dword setter kind: {data_type}"),
        }
    }

    #[test]
    fn dword_setters_store_only_when_present() {
        for &(data_type, byte_offset, setter) in DWORD_SETTER_TABLE {
            // Present: only the addressed dword changes.
            let mut list = ExtraDataList::new();
            list.add(dword_setter_entry(data_type));
            let before: Vec<Option<u32>> = [0xC, 0x10, 0x14]
                .iter()
                .map(|off| list.get_by_type(data_type).unwrap().payload_dword_at(*off))
                .collect();
            setter(&mut list, 0xDEAD_BEEF);
            let entry = list.get_by_type(data_type).unwrap();
            for (i, off) in [0xC, 0x10, 0x14].iter().enumerate() {
                let expected = if *off == byte_offset {
                    Some(0xDEAD_BEEF)
                } else {
                    before[i]
                };
                assert_eq!(entry.payload_dword_at(*off), expected, "type {data_type}");
            }
            // Absent: nothing happens, no entry is created.
            let mut empty = ExtraDataList::new();
            setter(&mut empty, 0xDEAD_BEEF);
            assert_eq!(empty.get_by_type(data_type), None);
            assert_eq!(empty.count(), 0);
        }
        byte_setters_store_one_byte_only_when_present();
    }

    // Byte half of the field-setter test above, kept as a plain
    // function so the pair counts as the plan's single item.
    fn byte_setters_store_one_byte_only_when_present() {
        // Type 47: the byte at +0x10 is the entry's flag byte; the
        // value dword sharing the entry must not move.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraIntValue2F(ExtraIntValue2F::new(
            0x1122_3344, 0x55,
        )));
        list.set_byte_for_type_47_at_byte_4(0x42);
        match list.get_by_type(47) {
            Some(ExtraData::ExtraIntValue2F(v)) => {
                assert_eq!(v.flag, 0x42);
                assert_eq!(v.value, 0x1122_3344);
            }
            _ => panic!("type 47 entry missing"),
        }
        // Type 55: the byte at +0x10 is the entry's flags byte;
        // the reference dword must not move.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraEnableParentRef(ExtraEnableParentRef {
            reference: 0x1122_3344,
            flags: 0x55,
        }));
        list.set_byte_for_type_55_at_byte_4(0x42);
        match list.get_by_type(55) {
            Some(ExtraData::ExtraEnableParentRef(v)) => {
                assert_eq!(v.flags, 0x42);
                assert_eq!(v.reference, 0x1122_3344);
            }
            _ => panic!("type 55 entry missing"),
        }
        // Absent: nothing happens for either row.
        for &(_, _, setter) in BYTE_SETTER_TABLE {
            let mut empty = ExtraDataList::new();
            setter(&mut empty, 0x42);
            assert_eq!(empty.count(), 0);
        }
    }

    #[test]
    fn excluded_sl12_types_are_not_claimed() {
        // The rows left out of this re-home: the type 25 flag-byte
        // rows (byte getter and setter), the type 117 dword 1 row,
        // the type 123 replace-pointer row, and the type 95
        // get-or-create row. No table above names any of them.
        assert!(BYTE_SETTER_TABLE.iter().all(|(t, _, _)| *t != 25));
        assert!(REPLACE_POINTER_TABLE.iter().all(|(t, _)| *t != 123));
        // The package entry's flag bytes are modelled at a
        // narrower width than the original byte, so the byte
        // projection deliberately has no arm for them: reading or
        // writing through it must report no byte slot.
        let package = ExtraData::ExtraPackage(ExtraPackage::new(
            0, 0, 0, 0, false, false, false,
        ));
        for off in [0x18, 0x19, 0x1A] {
            assert_eq!(package.payload_byte_at(off), None);
        }
        let mut package = package;
        assert!(!package.set_payload_byte_at(0x18, 0x42));
        // The room-data entry holds its object inline, so it has
        // no payload dword for a replace-pointer to store into.
        let room = ExtraData::ExtraRoomData(ExtraRoomData::new(RoomData::default()));
        assert_eq!(room.payload_dword_at(0xC), None);
    }

    /// The remove-if-present rows: (type, remover).
    const REMOVE_BY_TYPE_TABLE: &[(u8, fn(&mut ExtraDataList))] = &[
        (58, ExtraDataList::remove_entry_by_type_if_present_for_type_58),
        (29, ExtraDataList::remove_entry_by_type_if_present_for_type_29),
    ];

    /// Plant the entry a remove-if-present row removes.
    fn removable_entry(data_type: u8) -> ExtraData {
        match data_type {
            58 => ExtraData::ExtraDataValue3A(ExtraDataValue3A::new(1)),
            29 => ExtraData::ExtraFollower(ExtraFollower::new(vec![7])),
            _ => panic!("not a remove-if-present kind: {data_type}"),
        }
    }

    #[test]
    fn remove_by_type_if_present_removes_only_when_found() {
        for &(data_type, remover) in REMOVE_BY_TYPE_TABLE {
            // Found: removed, the other entry stays.
            let mut list = ExtraDataList::new();
            list.add(removable_entry(data_type));
            list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
            remover(&mut list);
            assert_eq!(list.get_by_type(data_type), None);
            assert_eq!(entry_types(&list), vec![126]);
            // Absent: nothing happens.
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
            remover(&mut list);
            assert_eq!(entry_types(&list), vec![126]);
            // In the list but with the presence bit clear, the
            // gated lookup does not find it, so it is not removed
            // and the bit stays clear (a bare remove-by-type would
            // remove it: that is the discriminating case).
            let mut list = ExtraDataList::new();
            list.add(removable_entry(data_type));
            list.mark_type(data_type, false);
            remover(&mut list);
            assert_eq!(entry_types(&list), vec![data_type]);
            assert!(!list.has_type(data_type));
            // Absent with the presence bit set: the bit stays set
            // (a bare remove-by-type would clear it).
            let mut list = ExtraDataList::new();
            list.mark_type(data_type, true);
            remover(&mut list);
            assert!(list.has_type(data_type));
            assert_eq!(list.count(), 0);
        }
    }

    #[test]
    fn set_or_create_byte_stores_or_creates_at_tail() {
        // Type 38: absent creates at the tail.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
        list.set_or_create_byte_for_type_38(0x42);
        assert_eq!(entry_types(&list), vec![126, 38]);
        assert_eq!(list.byte_for_type_38_at_byte_0(), 0x42);
        // Present: stored in place, the order does not change.
        list.set_or_create_byte_for_type_38(0x77);
        assert_eq!(entry_types(&list), vec![126, 38]);
        assert_eq!(list.byte_for_type_38_at_byte_0(), 0x77);
        // Type 78: same shape on its own byte entry.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraByteData(ExtraByteData::new(0xDD)));
        list.set_or_create_byte_for_type_78(0x42);
        match list.get_by_type(78) {
            Some(ExtraData::ExtraByteData(v)) => assert_eq!(v.value, 0x42),
            _ => panic!("type 78 entry missing"),
        }
        let mut empty = ExtraDataList::new();
        empty.set_or_create_byte_for_type_78(0x42);
        match empty.get_by_type(78) {
            Some(ExtraData::ExtraByteData(v)) => assert_eq!(v.value, 0x42),
            _ => panic!("type 78 entry missing"),
        }
    }

    #[test]
    fn set_or_create_dword_stores_or_creates_with_type_link_position() {
        // Type 63 links at the tail.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
        list.set_or_create_value_for_type_63(0xCAFE_F00D);
        assert_eq!(entry_types(&list), vec![126, 63]);
        assert_eq!(list.field_for_type_63_at_dword_0(), 0xCAFE_F00D);
        list.set_or_create_value_for_type_63(0x0BAD_F00D);
        assert_eq!(entry_types(&list), vec![126, 63]);
        assert_eq!(list.field_for_type_63_at_dword_0(), 0x0BAD_F00D);
        // Type 13 links at the head (the list add body decides),
        // and a created entry's payload is [value, 0].
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
        list.set_or_create_value_for_type_13(0xCAFE_F00D);
        assert_eq!(entry_types(&list), vec![13, 126]);
        let entry = list.get_by_type(13).unwrap();
        assert_eq!(entry.payload_dword_at(0xC), Some(0xCAFE_F00D));
        assert_eq!(entry.payload_dword_at(0x10), Some(0));
        // Present: only dword 0 changes.
        list.set_or_create_value_for_type_13(0x1234_5678);
        assert_eq!(entry_types(&list), vec![13, 126]);
        let entry = list.get_by_type(13).unwrap();
        assert_eq!(entry.payload_dword_at(0xC), Some(0x1234_5678));
        assert_eq!(entry.payload_dword_at(0x10), Some(0));
        // A value of 0 does not remove (this family has no value
        // test, unlike the float family below).
        let mut list = ExtraDataList::new();
        list.set_or_create_value_for_type_63(0);
        assert_eq!(
            list.get_by_type(63).unwrap().payload_dword_at(0xC),
            Some(0)
        );
    }

    #[test]
    fn float_set_or_create_removes_on_zero_and_creates_otherwise() {
        const FLOAT_SETTER_TABLE: &[(u8, fn(&mut ExtraDataList, f32))] = &[
            (92, ExtraDataList::set_or_remove_float_for_type_92),
            (93, ExtraDataList::set_or_remove_float_for_type_93),
        ];
        for &(data_type, setter) in FLOAT_SETTER_TABLE {
            // Absent + non-zero: created at the tail.
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
            setter(&mut list, 2.5);
            assert_eq!(entry_types(&list), vec![126, data_type]);
            assert_eq!(
                list.get_by_type(data_type)
                    .unwrap()
                    .payload_float_at(0xC),
                Some(2.5)
            );
            // Present + non-zero: stored in place.
            setter(&mut list, -1.25);
            assert_eq!(entry_types(&list), vec![126, data_type]);
            assert_eq!(
                list.get_by_type(data_type)
                    .unwrap()
                    .payload_float_at(0xC),
                Some(-1.25)
            );
            // Present + 0.0: removed.
            setter(&mut list, 0.0);
            assert_eq!(list.get_by_type(data_type), None);
            assert_eq!(entry_types(&list), vec![126]);
            // Present + -0.0: equal to 0.0, so removed.
            setter(&mut list, 3.5);
            setter(&mut list, -0.0);
            assert_eq!(list.get_by_type(data_type), None);
            // Absent + 0.0: nothing is created.
            let mut empty = ExtraDataList::new();
            setter(&mut empty, 0.0);
            assert_eq!(empty.count(), 0);
            // NaN is not equal to 0.0: it takes the store path,
            // with its bit pattern stored.
            let mut list = ExtraDataList::new();
            setter(&mut list, f32::NAN);
            assert_eq!(
                list.get_by_type(data_type)
                    .unwrap()
                    .payload_float_at(0xC)
                    .map(f32::to_bits),
                Some(f32::NAN.to_bits())
            );
        }
    }

    /// Plant the entry a replace-pointer row replaces.
    fn pointer_entry(data_type: u8, value: u32) -> ExtraData {
        match data_type {
            111 => ExtraData::ExtraPatrolRefData(ExtraPatrolRefData::new(value)),
            114 => ExtraData::ExtraDataValue72(ExtraDataValue72::new(value)),
            _ => panic!("not a replace-pointer kind: {data_type}"),
        }
    }

    #[test]
    fn replace_pointer_removes_old_and_creates_new_at_tail() {
        for &(data_type, replacer) in REPLACE_POINTER_TABLE {
            // Present + non-zero: the old entry is gone, a new one
            // holding the argument sits at the tail.
            let mut list = ExtraDataList::new();
            list.add(pointer_entry(data_type, 0x1111_1111));
            list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
            replacer(&mut list, 0xDEAD_BEEF);
            assert_eq!(entry_types(&list), vec![126, data_type]);
            assert_eq!(
                list.get_by_type(data_type)
                    .unwrap()
                    .payload_dword_at(0xC),
                Some(0xDEAD_BEEF)
            );
            // Present + 0: removal only.
            replacer(&mut list, 0);
            assert_eq!(list.get_by_type(data_type), None);
            assert_eq!(entry_types(&list), vec![126]);
            // Absent + non-zero: created at the tail.
            replacer(&mut list, 0x0BAD_F00D);
            assert_eq!(entry_types(&list), vec![126, data_type]);
            // Absent + 0: nothing happens.
            let mut empty = ExtraDataList::new();
            replacer(&mut empty, 0);
            assert_eq!(empty.count(), 0);
        }
    }

    #[test]
    fn get_or_create_returns_existing_or_creates() {
        // Type 14: created at the head with the constructor
        // payload (value 1, second field 0); a second call returns
        // the same entry and creates no duplicate. (The type 95
        // row is not part of this re-home.)
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
        {
            let entry = list.get_or_create_for_type_14().unwrap();
            match entry {
                ExtraData::ExtraIntValue0E(v) => {
                    assert_eq!(v.value, 1);
                    assert_eq!(v.field_10, 0);
                    v.value = 0xABCD;
                }
                _ => panic!("type 14 entry has the wrong class"),
            }
        }
        assert_eq!(entry_types(&list), vec![14, 126]);
        {
            let entry = list.get_or_create_for_type_14().unwrap();
            match entry {
                ExtraData::ExtraIntValue0E(v) => assert_eq!(v.value, 0xABCD),
                _ => panic!("type 14 entry has the wrong class"),
            }
        }
        assert_eq!(entry_types(&list), vec![14, 126]);
        // Type 139: created at the tail; the entry is the
        // payload-less class, identified by its type byte.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
        {
            let entry = list.get_or_create_for_type_139().unwrap();
            assert_eq!(entry.type_id(), 139);
        }
        assert_eq!(entry_types(&list), vec![126, 139]);
        // An existing entry is returned, not overwritten.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraIntValue0E(ExtraIntValue0E::new(0x7777)));
        {
            let entry = list.get_or_create_for_type_14().unwrap();
            match entry {
                ExtraData::ExtraIntValue0E(v) => assert_eq!(v.value, 0x7777),
                _ => panic!("type 14 entry has the wrong class"),
            }
        }
        assert_eq!(list.count(), 1);
    }

    #[test]
    fn new_variant_types_round_trip_through_list() {
        // Type 0x3A: construct, add, read back, then the
        // remove-if-present wrapper removes it and clears the bit.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue3A(ExtraDataValue3A::new(
            0xAABB_CCDD,
        )));
        assert_eq!(
            list.get_extra_data_value3_a().map(|v| v.value),
            Some(0xAABB_CCDD)
        );
        assert_eq!(
            list.get_by_type(0x3A).unwrap().payload_dword_at(0xC),
            Some(0xAABB_CCDD)
        );
        list.remove_entry_by_type_if_present_for_type_58();
        assert_eq!(list.get_by_type(0x3A), None);
        assert!(!list.has_type(0x3A));
        // Type 0x43: the float getter reads the held dword's bit
        // pattern as a float.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue43(ExtraDataValue43::new(
            2.5f32.to_bits(),
        )));
        assert_eq!(
            list.get_extra_data_value43().map(|v| v.value),
            Some(2.5f32.to_bits())
        );
        assert_eq!(list.float_for_type_67_at_dword_0(), 2.5);
        // Type 0x7E: the shared-reference getter reads the held
        // dword through the reference.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap {
            entries: Vec::new(),
            current: 0x0BAD_F00D,
        }));
        assert_eq!(
            list.get_extra_water_zone_map().map(|v| v.current),
            Some(0x0BAD_F00D)
        );
        assert_eq!(
            list.field_ref_shared_for_type_126_at_dword_0(),
            Some(&0x0BAD_F00D)
        );
    }

    #[test]
    fn pointer_payloads_have_no_shared_ref_projection() {
        // Classes whose entry word is a pointer to a separately
        // held object expose no shared reference to a payload
        // dword: the pointer itself is not a payload dword of
        // this model.
        let lock = ExtraData::ExtraLock(ExtraLock::new(LockData::default()));
        assert_eq!(lock.payload_dword_ref(0xC), None);
        let teleport = ExtraData::ExtraTeleport(ExtraTeleport::new(TeleportData::default()));
        assert_eq!(teleport.payload_dword_ref(0xC), None);
        let sequence = ExtraData::ExtraLastFinishedSequence(ExtraLastFinishedSequence::new(
            "seq".to_string(),
        ));
        assert_eq!(sequence.payload_dword_ref(0xC), None);
        let room = ExtraData::ExtraRoomData(ExtraRoomData::new(RoomData::default()));
        assert_eq!(room.payload_dword_ref(0xC), None);
    }
}


#[cfg(test)]
mod ga_accessor_tests {
    use super::*;

    /// Planted payload for one accessor-table row: builds the entry of
    /// the row's type holding the three planted dwords at payload
    /// offsets 0x0C, 0x10 and 0x14 (only the fields the class has).
    fn planted_entry(data_type: u8, d: [u32; 3]) -> ExtraData {
        match data_type {
            3 => ExtraData::ExtraDataValue03(ExtraDataValue03::new(d[0])),
            5 => ExtraData::ExtraDataValue05(ExtraDataValue05::new(d[0])),
            11 => ExtraData::ExtraDataValue0B(ExtraDataValue0B::new(d[0])),
            12 => ExtraData::ExtraIntValue0C(ExtraIntValue0C::new(d[0] as i32)),
            13 => ExtraData::ExtraScript(ExtraScript::new(d[0], d[1])),
            16 => ExtraData::ExtraDataValue10(ExtraDataValue10::new(d[0])),
            20 => ExtraData::ExtraRagDollData(ExtraRagDollData::new(d[0])),
            21 => ExtraData::ExtraIntValue15(ExtraIntValue15::new(d[0] as i32)),
            25 => ExtraData::ExtraPackage(ExtraPackage::new(d[0], 0, d[1] as i32, d[2] as i32, false, false, false)),
            26 => ExtraData::ExtraValue(ExtraValue::new(d[0] as i32)),
            28 => ExtraData::ExtraDataValue1C(ExtraDataValue1C::new(d[0])),
            32 => ExtraData::ExtraDataValue20(ExtraDataValue20::new(d[0] as i32)),
            33 => ExtraData::ExtraOwnership(ExtraOwnership::new(d[0])),
            34 => ExtraData::ExtraGlobal(ExtraGlobal::new(d[0])),
            41 => ExtraData::ExtraDataValue29(ExtraDataValue29::new(d[0])),
            44 => ExtraData::ExtraMapMarkerData(ExtraMapMarkerData::new(d[0])),
            46 => ExtraData::ExtraPair2E(ExtraPair2E::new(d[0] as i32, d[1] as i32)),
            55 => ExtraData::ExtraEnableParentRef(ExtraEnableParentRef::new(d[0])),
            59 => ExtraData::ExtraDataValue3B(ExtraDataValue3B::new(d[0])),
            60 => ExtraData::ExtraDataValue3C(ExtraDataValue3C::new(d[0] as i32)),
            61 => ExtraData::ExtraSavedHavokData(ExtraSavedHavokData::new(d[0])),
            63 => ExtraData::ExtraPoison(ExtraPoison::new(d[0])),
            64 => ExtraData::ExtraDataValue40(ExtraDataValue40::new(d[0])),
            66 => ExtraData::ExtraSavedAnimation(ExtraSavedAnimation::new(d[0])),
            68 => ExtraData::ExtraDataValue44(ExtraDataValue44::new(d[0])),
            70 => ExtraData::ExtraHeadingTarget(ExtraHeadingTarget::new(d[0])),
            73 => ExtraData::ExtraDataValue49(ExtraDataValue49::new(d[0])),
            81 => ExtraData::ExtraDataValue51(ExtraDataValue51::new(d[0])),
            91 => ExtraData::ExtraPair5B(ExtraPair5B::new(d[0] as i32, 0)),
            97 => ExtraData::ExtraDataValue61(ExtraDataValue61::new(d[0])),
            98 => ExtraData::ExtraDataValue62(ExtraDataValue62::new(d[0])),
            99 => ExtraData::ExtraDataValue63(ExtraDataValue63::new(d[0] as i32)),
            103 => ExtraData::ExtraDataValue67(ExtraDataValue67::new(d[0])),
            105 => ExtraData::ExtraDataValue69(ExtraDataValue69::new(d[0])),
            107 => ExtraData::ExtraPrimitive(ExtraPrimitive::new(d[0])),
            108 => ExtraData::ExtraDataValue6C(ExtraDataValue6C::new(d[0])),
            111 => ExtraData::ExtraPatrolRefData(ExtraPatrolRefData::new(d[0])),
            112 => ExtraData::ExtraDataValue70(ExtraDataValue70::new(d[0] as i32)),
            114 => ExtraData::ExtraDataValue72(ExtraDataValue72::new(d[0])),
            116 => ExtraData::ExtraDataValue74(ExtraDataValue74::new(d[0])),
            121 => ExtraData::ExtraRoom(ExtraRoom::new(d[0])),
            137 => ExtraData::ExtraDataValue89(ExtraDataValue89::new(d[0])),
            _ => panic!("no planted constructor for type {data_type}"),
        }
    }

    /// The re-homed accessor rows: (type, entry-relative byte offset,
    /// accessor). The (type, offset) pairs are the values derived from
    /// the original executable's accessor bodies, not from either
    /// implementation's output.
    const ACCESSOR_TABLE: &[(u8, usize, fn(&ExtraDataList) -> u32)] = &[
        (16, 0xc, ExtraDataList::field_for_type_16_at_dword_0),
        (41, 0xc, ExtraDataList::field_for_type_41_at_dword_0),
        (64, 0xc, ExtraDataList::field_for_type_64_at_dword_0),
        (44, 0xc, ExtraDataList::field_for_type_44_at_dword_0),
        (21, 0xc, ExtraDataList::field_for_type_21_at_dword_0),
        (32, 0xc, ExtraDataList::field_for_type_32_at_dword_0),
        (33, 0xc, ExtraDataList::field_for_type_33_at_dword_0),
        (34, 0xc, ExtraDataList::field_for_type_34_at_dword_0),
        (63, 0xc, ExtraDataList::field_for_type_63_at_dword_0),
        (13, 0xc, ExtraDataList::field_for_type_13_at_dword_0),
        (13, 0x10, ExtraDataList::field_for_type_13_at_dword_1),
        (70, 0xc, ExtraDataList::field_for_type_70_at_dword_0),
        (73, 0xc, ExtraDataList::field_for_type_73_at_dword_0),
        (28, 0xc, ExtraDataList::field_for_type_28_at_dword_0),
        (25, 0xc, ExtraDataList::field_for_type_25_at_dword_0),
        (25, 0x10, ExtraDataList::field_for_type_25_at_dword_1),
        (25, 0x14, ExtraDataList::field_for_type_25_at_dword_2),
        (26, 0xc, ExtraDataList::field_for_type_26_at_dword_0),
        (12, 0xc, ExtraDataList::field_for_type_12_at_dword_0),
        (20, 0xc, ExtraDataList::field_for_type_20_at_dword_0),
        (55, 0xc, ExtraDataList::field_for_type_55_at_dword_0),
        (3, 0xc, ExtraDataList::field_for_type_3_at_dword_0),
        (59, 0xc, ExtraDataList::field_for_type_59_at_dword_0),
        (137, 0xc, ExtraDataList::field_for_type_137_at_dword_0),
        (81, 0xc, ExtraDataList::field_for_type_81_at_dword_0),
        (108, 0xc, ExtraDataList::field_for_type_108_at_dword_0),
        (107, 0xc, ExtraDataList::field_for_type_107_at_dword_0),
        (111, 0xc, ExtraDataList::field_for_type_111_at_dword_0),
        (114, 0xc, ExtraDataList::field_for_type_114_at_dword_0),
        (112, 0xc, ExtraDataList::field_for_type_112_at_dword_0),
        (60, 0xc, ExtraDataList::field_for_type_60_at_dword_0),
        (46, 0xc, ExtraDataList::field_for_type_46_at_dword_0),
        (46, 0x10, ExtraDataList::field_for_type_46_at_dword_1),
        (11, 0xc, ExtraDataList::field_for_type_11_at_dword_0),
        (5, 0xc, ExtraDataList::field_for_type_5_at_dword_0),
        (68, 0xc, ExtraDataList::field_for_type_68_at_dword_0),
        (116, 0xc, ExtraDataList::field_for_type_116_at_dword_0),
        (103, 0xc, ExtraDataList::field_for_type_103_at_dword_0),
        (99, 0xc, ExtraDataList::field_for_type_99_at_dword_0),
        (98, 0xc, ExtraDataList::field_for_type_98_at_dword_0),
        (66, 0xc, ExtraDataList::field_for_type_66_at_dword_0),
        (61, 0xc, ExtraDataList::field_for_type_61_at_dword_0),
        (91, 0xc, ExtraDataList::field_for_type_91_at_dword_0),
        (105, 0xc, ExtraDataList::field_for_type_105_at_dword_0),
        (121, 0xc, ExtraDataList::field_for_type_121_at_dword_0),
        (97, 0xc, ExtraDataList::field_for_type_97_at_dword_0),
    ];

    #[test]
    fn accessor_table_covers_every_row() {
        assert_eq!(ACCESSOR_TABLE.len(), 46);
        for (i, a) in ACCESSOR_TABLE.iter().enumerate() {
            for b in ACCESSOR_TABLE.iter().skip(i + 1) {
                assert!((a.0, a.1) != (b.0, b.1));
            }
        }
    }

    #[test]
    fn every_accessor_returns_planted_field_value() {
        for &(data_type, byte_offset, accessor) in ACCESSOR_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(
                data_type,
                [0xA5A5_0001, 0xA5A5_0002, 0xA5A5_0003],
            ));
            let planted = [0xA5A5_0001_u32, 0xA5A5_0002, 0xA5A5_0003]
                [(byte_offset - 0xC) / 4];
            assert_eq!(
                accessor(&list),
                planted,
                "type {data_type} offset {byte_offset:#x}"
            );
        }
    }

    #[test]
    fn every_accessor_returns_zero_when_type_absent() {
        let empty = ExtraDataList::new();
        for &(_, _, accessor) in ACCESSOR_TABLE {
            assert_eq!(accessor(&empty), 0);
        }
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraCharge(ExtraCharge::new(1.0)));
        for &(data_type, _, accessor) in ACCESSOR_TABLE {
            if data_type != 40 {
                assert_eq!(accessor(&list), 0, "type {data_type}");
            }
        }
    }

    #[test]
    fn lookup_walks_past_nonmatching_entries() {
        let mut list = ExtraDataList::new();
        list.add(planted_entry(25, [0x1111_1111, 0x2222_2222, 0x3333_3333]));
        list.add(planted_entry(46, [0x4444_4444, 0x5555_5555, 0x6666_6666]));
        list.add(planted_entry(13, [0x7777_7777, 0x8888_8888, 0x9999_9999]));
        assert_eq!(list.field_for_type_25_at_dword_0(), 0x1111_1111);
        assert_eq!(list.field_for_type_25_at_dword_1(), 0x2222_2222);
        assert_eq!(list.field_for_type_25_at_dword_2(), 0x3333_3333);
        assert_eq!(list.field_for_type_46_at_dword_1(), 0x5555_5555);
        assert_eq!(list.field_for_type_13_at_dword_0(), 0x7777_7777);
    }

    #[test]
    fn presence_flag_gates_the_lookup() {
        // Two entries of the type are added, then one is removed: the
        // removal clears the presence bit even though the duplicate
        // entry remains in the list, so the lookup must report the
        // type absent until a later add sets the bit again.
        let mut list = ExtraDataList::new();
        list.add(planted_entry(16, [0x1111_2222, 0, 0]));
        list.add(planted_entry(16, [0x3333_4444, 0, 0]));
        list.remove_by_type(16);
        assert_eq!(list.count(), 1);
        assert_eq!(list.get_by_type(16), None);
        assert_eq!(list.field_for_type_16_at_dword_0(), 0);
        list.add(planted_entry(16, [0x5555_6666, 0, 0]));
        // First match in list order is the surviving duplicate.
        assert_eq!(list.field_for_type_16_at_dword_0(), 0x3333_4444);
    }

    #[test]
    fn type_beyond_lookup_flag_limit_is_absent() {
        // Type bytes whose flag-byte index reaches the lookup limit
        // are absent regardless of list state.
        let list = ExtraDataList::new();
        assert!(!list.has_type(144));
        assert_eq!(list.get_by_type(144), None);
        let mut list = ExtraDataList::new();
        list.add(planted_entry(16, [0x1234_5678, 0, 0]));
        assert!(!list.has_type(144));
        assert_eq!(list.get_by_type(144), None);
    }

    #[test]
    fn inlined_object_payloads_have_no_dword_projection() {
        // Classes whose entry word is a pointer to a separately held
        // object (lock data, teleport data, room data) or the text
        // itself (last finished sequence) are held inline in this
        // model and expose no dword at the payload offset.
        let lock = ExtraData::ExtraLock(ExtraLock::new(LockData::default()));
        assert_eq!(lock.payload_dword_at(0xC), None);
        let teleport = ExtraData::ExtraTeleport(ExtraTeleport::new(TeleportData::default()));
        assert_eq!(teleport.payload_dword_at(0xC), None);
        let room = ExtraData::ExtraRoomData(ExtraRoomData::new(RoomData {
            flags: 0,
            refs: Vec::new(),
            refs_at_8: Vec::new(),
            field_10: 0,
        }));
        assert_eq!(room.payload_dword_at(0xC), None);
        let sequence = ExtraData::ExtraLastFinishedSequence(ExtraLastFinishedSequence::new(
            "seq".to_string(),
        ));
        assert_eq!(sequence.payload_dword_at(0xC), None);
    }
}

#[cfg(test)]
mod gb_gc_rehome_tests {
    use super::*;

    /// Builds the entry of the given type holding the planted payload
    /// dword (only the fields the class has; unit classes ignore it).
    fn planted_entry(data_type: u8, dword: u32) -> ExtraData {
        match data_type {
            45 => ExtraData::ExtraDataValue2D(ExtraDataValue2D::new(dword)),
            47 => ExtraData::ExtraIntValue2F(ExtraIntValue2F::new(dword as i32, 0)),
            29 => ExtraData::ExtraFollower(ExtraFollower::new(vec![dword])),
            72 => ExtraData::ExtraFloatValue48(ExtraFloatValue48::new(f32::from_bits(dword))),
            85 => ExtraData::ExtraObject55(ExtraObject55),
            90 => ExtraData::ExtraNavMeshPortal(ExtraNavMeshPortal::new(dword)),
            94 => ExtraData::ExtraDataValue5E(ExtraDataValue5E::new(dword)),
            95 => ExtraData::ExtraObject5F(ExtraObject5F),
            96 => ExtraData::ExtraDataValue60(ExtraDataValue60::new(dword)),
            110 => ExtraData::ExtraAmmo(ExtraAmmo::new(dword, 0)),
            117 => ExtraData::ExtraDataValue75(ExtraDataValue75::new(dword as i32)),
            115 => ExtraData::ExtraSayTopicInfoOnceADay(ExtraSayTopicInfoOnceADay::new(vec![(dword, 0)])),
            16 => ExtraData::ExtraDataValue10(ExtraDataValue10::new(dword)),
            41 => ExtraData::ExtraDataValue29(ExtraDataValue29::new(dword)),
            64 => ExtraData::ExtraDataValue40(ExtraDataValue40::new(dword)),
            42 => ExtraData::ExtraLock(ExtraLock::new(LockData::default())),
            43 => ExtraData::ExtraTeleport(ExtraTeleport::new(TeleportData::default())),
            21 => ExtraData::ExtraIntValue15(ExtraIntValue15::new(dword as i32)),
            33 => ExtraData::ExtraOwnership(ExtraOwnership::new(dword)),
            37 => ExtraData::ExtraHealthPercentage(ExtraHealthPercentage::new(f32::from_bits(dword))),
            36 => ExtraData::ExtraCount(ExtraCount::new(dword as i16)),
            63 => ExtraData::ExtraPoison(ExtraPoison::new(dword)),
            13 => ExtraData::ExtraScript(ExtraScript::new(dword, 0)),
            48 => ExtraData::ExtraHealth(ExtraHealth::new(f32::from_bits(dword))),
            62 => ExtraData::ExtraCannotWear(ExtraCannotWear),
            86 => ExtraData::ExtraFloatValue56(ExtraFloatValue56::new(f32::from_bits(dword))),
            78 => ExtraData::ExtraByteData(ExtraByteData::new(dword as u8)),
            69 => ExtraData::ExtraFriendHits(ExtraFriendHits::new(Vec::new())),
            65 => ExtraData::ExtraLastFinishedSequence(ExtraLastFinishedSequence::new(String::new())),
            66 => ExtraData::ExtraSavedAnimation(ExtraSavedAnimation::new(dword)),
            61 => ExtraData::ExtraSavedHavokData(ExtraSavedHavokData::new(dword)),
            74 => ExtraData::ExtraByteValue4A(ExtraByteValue4A::new(dword as u8)),
            77 => ExtraData::ExtraInfoGeneralTopic(ExtraInfoGeneralTopic::new(dword as i32, 0)),
            91 => ExtraData::ExtraPair5B(ExtraPair5B::new(dword as i32, 0)),
            other => panic!("no planted-entry builder for type {other}"),
        }
    }

    /// The payload dword a planted entry reports: the projection where
    /// one exists, the typed first field for the unit classes (no
    /// payload) and for the classes whose payload is not a plain
    /// dword (followers list, topic pairs, count, bytes, pair head).
    fn planted_payload(entry: &ExtraData) -> u32 {
        if let Some(v) = entry.payload_dword_at(0xC) {
            return v;
        }
        match entry {
            ExtraData::ExtraObject55(_) => 0,
            ExtraData::ExtraObject5F(_) => 0,
            ExtraData::ExtraFriendHits(_) => 0,
            ExtraData::ExtraFollower(f) => f.followers[0],
            ExtraData::ExtraSayTopicInfoOnceADay(s) => s.pairs[0].0,
            ExtraData::ExtraCount(c) => c.count as u16 as u32,
            ExtraData::ExtraByteData(b) => b.value as u32,
            ExtraData::ExtraByteValue4A(b) => b.value as u32,
            ExtraData::ExtraFloatValue48(f) => f.value.to_bits(),
            ExtraData::ExtraFloatValue56(f) => f.value.to_bits(),
            ExtraData::ExtraHealthPercentage(h) => h.health.to_bits(),
            ExtraData::ExtraHealth(h) => h.health.to_bits(),
            ExtraData::ExtraPair5B(p) => p.first as u32,
            ExtraData::ExtraIntValue2F(v) => v.value as u32,
            ExtraData::ExtraNavMeshPortal(v) => v.portal,
            ExtraData::ExtraAmmo(v) => v.ammo,
            ExtraData::ExtraDataValue75(v) => v.value as u32,
            other => panic!("no payload reader for {other:?}"),
        }
    }

    /// Entry-lookup rows: (type, accessor). The types are the fixed
    /// parameters of the re-homed lookup thunks.
    const ENTRY_TABLE: &[(u8, fn(&ExtraDataList) -> Option<&ExtraData>)] = &[
        (45, ExtraDataList::entry_for_type_45),
        (47, ExtraDataList::entry_for_type_47),
        (29, ExtraDataList::entry_for_type_29),
        (72, ExtraDataList::entry_for_type_72),
        (85, ExtraDataList::entry_for_type_85),
        (90, ExtraDataList::entry_for_type_90),
        (94, ExtraDataList::entry_for_type_94),
        (95, ExtraDataList::entry_for_type_95),
        (96, ExtraDataList::entry_for_type_96),
        (110, ExtraDataList::entry_for_type_110),
        (117, ExtraDataList::entry_for_type_117),
        (115, ExtraDataList::entry_for_type_115),
    ];

    /// Removal rows: (type, remover).
    const REMOVE_TABLE: &[(u8, fn(&mut ExtraDataList))] = &[
        (16, ExtraDataList::remove_entry_for_type_16),
        (45, ExtraDataList::remove_entry_for_type_45),
        (41, ExtraDataList::remove_entry_for_type_41),
        (64, ExtraDataList::remove_entry_for_type_64),
        (42, ExtraDataList::remove_entry_for_type_42),
        (43, ExtraDataList::remove_entry_for_type_43),
        (21, ExtraDataList::remove_entry_for_type_21),
        (33, ExtraDataList::remove_entry_for_type_33),
        (37, ExtraDataList::remove_entry_for_type_37),
        (36, ExtraDataList::remove_entry_for_type_36),
        (63, ExtraDataList::remove_entry_for_type_63),
        (13, ExtraDataList::remove_entry_for_type_13),
        (48, ExtraDataList::remove_entry_for_type_48),
        (62, ExtraDataList::remove_entry_for_type_62),
        (86, ExtraDataList::remove_entry_for_type_86),
        (78, ExtraDataList::remove_entry_for_type_78),
        (69, ExtraDataList::remove_entry_for_type_69),
        (65, ExtraDataList::remove_entry_for_type_65),
        (66, ExtraDataList::remove_entry_for_type_66),
        (61, ExtraDataList::remove_entry_for_type_61),
        (74, ExtraDataList::remove_entry_for_type_74),
        (77, ExtraDataList::remove_entry_for_type_77),
        (85, ExtraDataList::remove_entry_for_type_85),
        (91, ExtraDataList::remove_entry_for_type_91),
    ];

    /// No-argument constructor rows: (type, constructor).
    const NOARG_CTOR_TABLE: &[(u8, fn() -> ExtraData)] = &[
        (140, ExtraData::new_for_type_140),
        (3, ExtraData::new_for_type_3),
        (9, ExtraData::new_for_type_9),
        (5, ExtraData::new_for_type_5),
        (11, ExtraData::new_for_type_11),
        (73, ExtraData::new_for_type_73),
        (20, ExtraData::new_for_type_20),
        (116, ExtraData::new_for_type_116),
        (18, ExtraData::new_for_type_18),
        (130, ExtraData::new_for_type_130),
        (59, ExtraData::new_for_type_59),
        (81, ExtraData::new_for_type_81),
        (137, ExtraData::new_for_type_137),
        (60, ExtraData::new_for_type_60),
        (68, ExtraData::new_for_type_68),
        (103, ExtraData::new_for_type_103),
        (99, ExtraData::new_for_type_99),
        (98, ExtraData::new_for_type_98),
        (57, ExtraData::new_for_type_57),
        (66, ExtraData::new_for_type_66),
        (61, ExtraData::new_for_type_61),
        (85, ExtraData::new_for_type_85),
    ];

    /// One-argument constructor rows: (type, constructor). Type 43 is
    /// deliberately absent: its constructor is not part of the family.
    const ARG_CTOR_TABLE: &[(u8, fn(u32) -> ExtraData)] = &[
        (4, ExtraData::new_for_type_4),
        (7, ExtraData::new_for_type_7),
        (129, ExtraData::new_for_type_129),
        (8, ExtraData::new_for_type_8),
        (89, ExtraData::new_for_type_89),
        (16, ExtraData::new_for_type_16),
        (41, ExtraData::new_for_type_41),
        (44, ExtraData::new_for_type_44),
        (21, ExtraData::new_for_type_21),
        (32, ExtraData::new_for_type_32),
        (33, ExtraData::new_for_type_33),
        (34, ExtraData::new_for_type_34),
        (35, ExtraData::new_for_type_35),
        (77, ExtraData::new_for_type_77),
        (28, ExtraData::new_for_type_28),
        (26, ExtraData::new_for_type_26),
        (12, ExtraData::new_for_type_12),
        (63, ExtraData::new_for_type_63),
        (70, ExtraData::new_for_type_70),
    ];

    /// The payload dword at +0x0C of a constructor-built entry, read
    /// through the projection where one exists and through the typed
    /// field where it does not.
    fn ctor_payload(entry: &ExtraData) -> Option<u32> {
        if let Some(v) = entry.payload_dword_at(0xC) {
            return Some(v);
        }
        match entry {
            ExtraData::ExtraDataValue8C(v) => Some(v.value),
            ExtraData::ExtraMultiBoundData(v) => Some(v.data),
            ExtraData::ExtraObject55(_) => None,
            ExtraData::ExtraRegionList(v) => Some(v.region_list),
            ExtraData::ExtraCellMusicType(v) => Some(v.value as u32),
            ExtraData::ExtraCellClimate(v) => Some(v.climate),
            ExtraData::ExtraCellImageSpace(v) => Some(v.image_space),
            ExtraData::ExtraIntValue23(v) => Some(v.value as u32),
            ExtraData::ExtraInfoGeneralTopic(v) => Some(v.value as u32),
            ExtraData::ExtraDataValue81(v) => Some(v.value),
            other => panic!("no ctor payload reader for {other:?}"),
        }
    }

    #[test]
    fn entry_table_covers_every_row() {
        assert_eq!(ENTRY_TABLE.len(), 12);
        for (i, a) in ENTRY_TABLE.iter().enumerate() {
            for b in ENTRY_TABLE.iter().skip(i + 1) {
                assert_ne!(a.0, b.0);
            }
        }
    }

    #[test]
    fn remove_table_covers_every_row() {
        assert_eq!(REMOVE_TABLE.len(), 24);
        for (i, a) in REMOVE_TABLE.iter().enumerate() {
            for b in REMOVE_TABLE.iter().skip(i + 1) {
                assert_ne!(a.0, b.0);
            }
        }
    }

    #[test]
    fn every_entry_accessor_returns_planted_entry() {
        for &(data_type, accessor) in ENTRY_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0xB5B5_0001));
            let entry = accessor(&list).expect("planted entry must be found");
            assert_eq!(entry.type_id(), data_type);
            // The unit classes (types 85 and 95) hold no payload;
            // for them the type identity is the whole comparison.
            if data_type != 85 && data_type != 95 {
                assert_eq!(planted_payload(entry), 0xB5B5_0001, "type {data_type}");
            }
        }
    }

    #[test]
    fn every_entry_accessor_returns_none_when_type_absent() {
        let empty = ExtraDataList::new();
        for &(_, accessor) in ENTRY_TABLE {
            assert_eq!(accessor(&empty), None);
        }
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue03(ExtraDataValue03::new(0xFFFF_FFFF)));
        for &(data_type, accessor) in ENTRY_TABLE {
            assert_eq!(accessor(&list), None, "type {data_type}");
        }
    }

    #[test]
    fn every_remove_accessor_removes_only_its_type() {
        for &(data_type, remover) in REMOVE_TABLE {
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraDataValue03(ExtraDataValue03::new(0x2222_2222)));
            list.add(planted_entry(data_type, 0x1111_1111));
            remover(&mut list);
            // The target (an interior slot for appended types, the
            // head for prepended ones) is gone; the other entry and
            // its presence bit survive.
            assert_eq!(list.entries().len(), 1, "type {data_type}");
            assert_eq!(list.entries()[0].type_id(), 3, "type {data_type}");
            assert!(!list.has_type(data_type), "type {data_type}");
            assert!(list.has_type(3), "type {data_type}");
            assert_eq!(list.get_by_type(data_type), None, "type {data_type}");
        }
    }

    #[test]
    fn remove_clears_presence_flag_even_when_entry_absent() {
        // The removal body clears the type's presence bit even when
        // no entry of the type is in the list.
        for &(data_type, remover) in REMOVE_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0x1111_1111));
            list.entries.clear();
            remover(&mut list);
            assert!(!list.has_type(data_type), "type {data_type}");
            assert!(list.entries().is_empty(), "type {data_type}");
        }
    }

    #[test]
    fn remove_walks_chain_without_presence_flag_gate() {
        // Unlike the lookup, the removal body does not consult the
        // presence bit: an entry whose bit was cleared is still
        // removed, even though the lookup no longer reports it.
        let mut list = ExtraDataList::new();
        list.add(planted_entry(16, 0xDEAD_BEEF));
        list.mark_type(16, false);
        assert_eq!(list.get_by_type(16), None);
        list.remove_entry_for_type_16();
        assert!(list.entries().is_empty());
    }

    #[test]
    fn remove_first_duplicate_still_clears_presence_flag() {
        // With two entries of one type, the removal unlinks only the
        // head-side one, and the presence bit still falls, so the
        // survivor is invisible to the lookup. Type 45 appends, so
        // the first-added entry is the head-side one.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue2D(ExtraDataValue2D::new(0xAAAA_AAAA)));
        list.add(ExtraData::ExtraDataValue2D(ExtraDataValue2D::new(0xBBBB_BBBB)));
        list.remove_entry_for_type_45();
        assert_eq!(list.entries().len(), 1);
        assert_eq!(list.entries()[0].payload_dword_at(0xC), Some(0xBBBB_BBBB));
        assert_eq!(list.get_by_type(45), None);
    }

    #[test]
    fn ctor_tables_cover_every_row() {
        assert_eq!(NOARG_CTOR_TABLE.len(), 22);
        assert_eq!(ARG_CTOR_TABLE.len(), 19);
        // Types are distinct across both tables, and the excluded
        // type 43 appears in neither.
        let mut types: Vec<u8> = NOARG_CTOR_TABLE.iter().map(|e| e.0).collect();
        types.extend(ARG_CTOR_TABLE.iter().map(|e| e.0));
        assert!(!types.contains(&43));
        for (i, a) in types.iter().enumerate() {
            for b in types.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn every_noarg_ctor_builds_zeroed_entry() {
        for &(data_type, ctor) in NOARG_CTOR_TABLE {
            let entry = ctor();
            assert_eq!(entry.type_id(), data_type, "type {data_type}");
            if let Some(payload) = ctor_payload(&entry) {
                assert_eq!(payload, 0, "type {data_type}");
            }
        }
    }

    #[test]
    fn every_arg_ctor_stores_its_argument() {
        for &(data_type, ctor) in ARG_CTOR_TABLE {
            let entry = ctor(0xDEAD_BEEF);
            assert_eq!(entry.type_id(), data_type, "type {data_type}");
            assert_eq!(ctor_payload(&entry), Some(0xDEAD_BEEF), "type {data_type}");
            assert_eq!(ctor_payload(&ctor(0)), Some(0), "type {data_type}");
        }
    }

    #[test]
    fn constructed_entries_are_found_by_lookup() {
        for &(data_type, ctor) in NOARG_CTOR_TABLE {
            let mut list = ExtraDataList::new();
            list.add(ctor());
            let found = list.get_by_type(data_type).expect("type present");
            if let Some(payload) = ctor_payload(found) {
                assert_eq!(payload, 0, "type {data_type}");
            }
        }
        for &(data_type, ctor) in ARG_CTOR_TABLE {
            let mut list = ExtraDataList::new();
            list.add(ctor(0x1234_5678));
            let found = list.get_by_type(data_type).expect("type present");
            assert_eq!(ctor_payload(found), Some(0x1234_5678), "type {data_type}");
        }
    }

    #[test]
    fn new_variant_types_round_trip_through_list() {
        // The seven single-dword variants added by this re-home:
        // construct, add, look up with the planted dword, remove,
        // and confirm absence with the presence bit cleared.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue2D(ExtraDataValue2D::new(0x2D2D_2D2D)));
        assert_eq!(list.entry_for_type_45().and_then(|e| e.payload_dword_at(0xC)), Some(0x2D2D_2D2D));
        list.remove_entry_for_type_45();
        assert_eq!(list.get_by_type(45), None);
        assert!(!list.has_type(45));

        // Type 62 is payload-less in canon: the entry is the header
        // alone, so it is found by type and reports no payload dword.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraCannotWear(ExtraCannotWear));
        assert!(list.get_by_type(62).is_some());
        assert_eq!(list.get_by_type(62).and_then(|e| e.payload_dword_at(0xC)), None);
        list.remove_entry_for_type_62();
        assert_eq!(list.get_by_type(62), None);
        assert!(!list.has_type(62));

        for (data_type, entry) in [
            (94u8, ExtraData::ExtraDataValue5E(ExtraDataValue5E::new(0x5E5E_5E5E))),
            (96, ExtraData::ExtraDataValue60(ExtraDataValue60::new(0x6060_6060))),
            (9, ExtraData::new_for_type_9()),
            (18, ExtraData::new_for_type_18()),
            (130, ExtraData::new_for_type_130()),
        ] {
            let planted = entry.payload_dword_at(0xC);
            let mut list = ExtraDataList::new();
            list.add(entry);
            let found = list.get_by_type(data_type).expect("type present");
            assert_eq!(found.payload_dword_at(0xC), planted, "type {data_type}");
            list.remove_by_type(data_type);
            assert_eq!(list.get_by_type(data_type), None, "type {data_type}");
            assert!(!list.has_type(data_type), "type {data_type}");
        }
    }

    #[test]
    fn teleport_ctor_row_is_not_claimed() {
        // The type 43 constructor's argument is a pointer to a
        // separately allocated record; this model holds the record
        // inline, so the entry exposes no payload dword for it and
        // no constructor of that family exists for the type.
        assert_eq!(ExtraData::ExtraTeleport(ExtraTeleport::default()).payload_dword_at(0xC), None);
    }
}

#[cfg(test)]
mod gd_ge_gf_gg_rehome_tests {
    use super::*;

    /// Planted entry for one table row's type: `d0` lands in the
    /// payload dword at entry-relative offset 0x0C (for type 104, the
    /// timed value's first word: the payload sits inline after the
    /// entry's 0x0C header, so entry offset 0x0C is payload word 0,
    /// not the payload-relative word at offset 0x0C) and `d1` in the
    /// class's second field where it has one (type 14's field at
    /// 0x10, type 25's field at 0x10; type 104's remaining timed
    /// words).
    fn planted_entry(data_type: u8, d0: u32, d1: u32) -> ExtraData {
        match data_type {
            3 => ExtraData::ExtraDataValue03(ExtraDataValue03::new(d0)),
            4 => ExtraData::ExtraRegionList(ExtraRegionList::new(d0)),
            6 => ExtraData::ExtraEditorID(ExtraEditorID::new(String::new())),
            7 => ExtraData::ExtraCellMusicType(ExtraCellMusicType::new(d0 as i32)),
            8 => ExtraData::ExtraCellClimate(ExtraCellClimate::new(d0)),
            11 => ExtraData::ExtraDataValue0B(ExtraDataValue0B::new(d0)),
            14 => ExtraData::ExtraIntValue0E(ExtraIntValue0E { value: d0, field_10: d1 }),
            25 => ExtraData::ExtraPackage(ExtraPackage::new(d0, 0, d1 as i32, 0, false, false, false)),
            28 => ExtraData::ExtraDataValue1C(ExtraDataValue1C::new(d0)),
            32 => ExtraData::ExtraDataValue20(ExtraDataValue20::new(d0 as i32)),
            47 => ExtraData::ExtraIntValue2F(ExtraIntValue2F::new(d0 as i32, 0)),
            55 => ExtraData::ExtraEnableParentRef(ExtraEnableParentRef::new(d0)),
            56 => ExtraData::ExtraDataValue38(ExtraDataValue38::new(d0)),
            59 => ExtraData::ExtraDataValue3B(ExtraDataValue3B::new(d0)),
            60 => ExtraData::ExtraDataValue3C(ExtraDataValue3C::new(d0 as i32)),
            68 => ExtraData::ExtraDataValue44(ExtraDataValue44::new(d0)),
            81 => ExtraData::ExtraDataValue51(ExtraDataValue51::new(d0)),
            82 => ExtraData::ExtraDataValue52(ExtraDataValue52::new(d0)),
            89 => ExtraData::ExtraCellImageSpace(ExtraCellImageSpace::new(d0)),
            90 => ExtraData::ExtraNavMeshPortal(ExtraNavMeshPortal::new(d0)),
            95 => ExtraData::ExtraObject5F(ExtraObject5F),
            99 => ExtraData::ExtraDataValue63(ExtraDataValue63::new(d0 as i32)),
            101 => ExtraData::ExtraDataValue65(ExtraDataValue65::new(d0)),
            102 => ExtraData::ExtraDataValue66(ExtraDataValue66::new(d0)),
            103 => ExtraData::ExtraDataValue67(ExtraDataValue67::new(d0)),
            104 => ExtraData::ExtraTimedValue(ExtraTimedValue::new(TimedValueData {
                words: [d0, d1, d1, d1],
            })),
            112 => ExtraData::ExtraDataValue70(ExtraDataValue70::new(d0 as i32)),
            116 => ExtraData::ExtraDataValue74(ExtraDataValue74::new(d0)),
            117 => ExtraData::ExtraDataValue75(ExtraDataValue75::new(d0 as i32)),
            129 => ExtraData::ExtraDataValue81(ExtraDataValue81::new(d0)),
            140 => ExtraData::ExtraDataValue8C(ExtraDataValue8C::new(d0)),
            _ => panic!("no planted constructor for type {data_type}"),
        }
    }

    /// The stored payload dword 0 of an entry of one of the setter
    /// types, read back through the field each setter writes (the two
    /// signed fields are read by pattern, as no read projection covers
    /// them in this batch).
    fn stored_dword(entry: &ExtraData) -> u32 {
        match entry {
            ExtraData::ExtraDataValue3C(v) => v.value as u32,
            ExtraData::ExtraDataValue63(v) => v.value as u32,
            other => other.payload_dword_at(0xC).expect("dword projection"),
        }
    }

    /// The planted dword of an entry of one of the remove-if-present
    /// types, where the class holds one (type 95 holds no payload).
    fn planted_dword(entry: &ExtraData) -> Option<u32> {
        match entry {
            ExtraData::ExtraIntValue2F(v) => Some(v.value as u32),
            ExtraData::ExtraNavMeshPortal(v) => Some(v.portal),
            ExtraData::ExtraDataValue75(v) => Some(v.value as u32),
            ExtraData::ExtraObject5F(_) => None,
            other => other.payload_dword_at(0xC),
        }
    }

    /// The re-homed field-address rows: (ledger line, type, accessor).
    const FIELD_REF_TABLE: &[(u32, u8, fn(&mut ExtraDataList) -> Option<&mut u32>)] = &[
        (277, 104, ExtraDataList::field_ref_for_type_104_at_dword_0),
        (390, 56, ExtraDataList::field_ref_for_type_56_at_dword_0),
        (402, 82, ExtraDataList::field_ref_for_type_82_at_dword_0),
        (415, 101, ExtraDataList::field_ref_for_type_101_at_dword_0),
        (416, 102, ExtraDataList::field_ref_for_type_102_at_dword_0),
    ];

    /// Field-address types deliberately not claimed by this batch:
    /// their payload word at 0x0C is not a single mutable dword field
    /// in this model (a unit class, a float field, a signed field that
    /// would have to be lent by reference, and an inline reference
    /// list), so no accessor of this family exists for them.
    const EXCLUDED_FIELD_REF_TYPES: &[u8] = &[83, 84, 132, 133];

    /// The re-homed set-or-create rows: (ledger line, type, setter).
    const SET_OR_CREATE_TABLE: &[(u32, u8, fn(&mut ExtraDataList, u32))] = &[
        (384, 55, ExtraDataList::set_or_remove_value_for_type_55),
        (396, 3, ExtraDataList::set_or_remove_value_for_type_3),
        (398, 59, ExtraDataList::set_or_remove_value_for_type_59),
        (401, 81, ExtraDataList::set_or_remove_value_for_type_81),
        (433, 60, ExtraDataList::set_or_remove_value_for_type_60),
        (443, 11, ExtraDataList::set_or_remove_value_for_type_11),
        (449, 68, ExtraDataList::set_or_remove_value_for_type_68),
        (451, 116, ExtraDataList::set_or_remove_value_for_type_116),
        (453, 103, ExtraDataList::set_or_remove_value_for_type_103),
        (455, 99, ExtraDataList::set_or_remove_value_for_type_99),
    ];

    /// The re-homed branched-accessor rows: (type, byte offset, accessor).
    const BRANCHED_ACCESSOR_TABLE: &[(u8, usize, fn(&ExtraDataList) -> u32)] = &[
        (14, 0x10, ExtraDataList::field_for_type_14_at_dword_1),
        (4, 0xc, ExtraDataList::field_for_type_4_at_dword_0),
        (7, 0xc, ExtraDataList::field_for_type_7_at_dword_0),
        (129, 0xc, ExtraDataList::field_for_type_129_at_dword_0),
        (8, 0xc, ExtraDataList::field_for_type_8_at_dword_0),
        (89, 0xc, ExtraDataList::field_for_type_89_at_dword_0),
        (140, 0xc, ExtraDataList::field_for_type_140_at_dword_0),
    ];

    /// The re-homed remove-if-present rows: (type, remover).
    const REMOVE_IF_PRESENT_TABLE: &[(u8, fn(&mut ExtraDataList))] = &[
        (32, ExtraDataList::remove_present_entry_for_type_32),
        (28, ExtraDataList::remove_present_entry_for_type_28),
        (25, ExtraDataList::remove_present_entry_for_type_25),
        (47, ExtraDataList::remove_present_entry_for_type_47),
        (112, ExtraDataList::remove_present_entry_for_type_112),
        (90, ExtraDataList::remove_present_entry_for_type_90),
        (95, ExtraDataList::remove_present_entry_for_type_95),
        (117, ExtraDataList::remove_present_entry_for_type_117),
    ];

    #[test]
    fn field_ref_table_covers_every_row() {
        assert_eq!(FIELD_REF_TABLE.len(), 5);
        for (i, a) in FIELD_REF_TABLE.iter().enumerate() {
            for b in FIELD_REF_TABLE.iter().skip(i + 1) {
                assert_ne!(a.1, b.1);
            }
        }
    }

    #[test]
    fn every_field_ref_points_at_payload_dword_zero() {
        for &(_, data_type, accessor) in FIELD_REF_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0x1111_2222, 0x3333_4444));
            let slot = accessor(&mut list).expect("entry present");
            assert_eq!(*slot, 0x1111_2222, "type {data_type}");
            *slot = 0x5A5A_5A5A;
            let entry = list.get_by_type(data_type).expect("entry present");
            let readback = match entry {
                // Entry-relative readback: the accessor addresses
                // entry offset 0x0C, which for the inline timed
                // payload is its first word — not `field_at_0c`,
                // which is payload-relative (entry offset 0x18).
                ExtraData::ExtraTimedValue(v) => v.timed.words[0],
                other => other.payload_dword_at(0xC).expect("dword projection"),
            };
            assert_eq!(readback, 0x5A5A_5A5A, "type {data_type}");
            // Neighbouring state is untouched by the write.
            if data_type == 104 {
                let timed = list.get_extra_timed_value().expect("timed entry");
                assert_eq!(timed.timed.words[1], 0x3333_4444);
                assert_eq!(timed.timed.words[2], 0x3333_4444);
                assert_eq!(timed.timed.words[3], 0x3333_4444);
            }
        }
    }

    #[test]
    fn every_field_ref_returns_none_when_type_absent() {
        let mut empty = ExtraDataList::new();
        for &(_, data_type, accessor) in FIELD_REF_TABLE {
            assert!(accessor(&mut empty).is_none(), "type {data_type}");
        }
        let mut list = ExtraDataList::new();
        list.add(planted_entry(3, 0x1111_2222, 0));
        for &(_, data_type, accessor) in FIELD_REF_TABLE {
            assert!(accessor(&mut list).is_none(), "type {data_type}");
        }
    }

    #[test]
    fn field_ref_lookup_walks_past_nonmatching_entries() {
        for &(_, data_type, accessor) in FIELD_REF_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(3, 0x0101_0101, 0));
            list.add(planted_entry(25, 0x0202_0202, 0));
            list.add(planted_entry(data_type, 0x0303_0303, 0x0404_0404));
            let slot = accessor(&mut list).expect("entry present");
            assert_eq!(*slot, 0x0303_0303, "type {data_type}");
        }
    }

    #[test]
    fn field_ref_respects_presence_flag_gate() {
        for &(_, data_type, accessor) in FIELD_REF_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0x1111_2222, 0x3333_4444));
            list.mark_type(data_type, false);
            assert!(accessor(&mut list).is_none(), "type {data_type}");
            list.mark_type(data_type, true);
            let slot = accessor(&mut list).expect("entry present");
            assert_eq!(*slot, 0x1111_2222, "type {data_type}");
        }
    }

    #[test]
    fn set_or_create_table_covers_every_row() {
        assert_eq!(SET_OR_CREATE_TABLE.len(), 10);
        for (i, a) in SET_OR_CREATE_TABLE.iter().enumerate() {
            for b in SET_OR_CREATE_TABLE.iter().skip(i + 1) {
                assert_ne!(a.1, b.1);
            }
        }
    }

    #[test]
    fn every_setter_creates_entry_with_value_when_absent() {
        for &(_, data_type, setter) in SET_OR_CREATE_TABLE {
            let mut list = ExtraDataList::new();
            setter(&mut list, 0x5EED_0001);
            assert_eq!(list.entries().len(), 1, "type {data_type}");
            assert_eq!(list.entries()[0].type_id(), data_type, "type {data_type}");
            let entry = list.get_by_type(data_type).expect("created entry found");
            assert_eq!(stored_dword(entry), 0x5EED_0001, "type {data_type}");
        }
    }

    #[test]
    fn every_setter_appends_created_entry_at_tail() {
        for &(_, data_type, setter) in SET_OR_CREATE_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(25, 0x1111_1111, 0));
            list.add(planted_entry(28, 0x2222_2222, 0));
            setter(&mut list, 0x5EED_0001);
            let order: Vec<u8> = list.entries().iter().map(|e| e.type_id()).collect();
            assert_eq!(order, vec![25, 28, data_type], "type {data_type}");
        }
    }

    #[test]
    fn every_setter_overwrites_existing_entry_in_place() {
        for &(_, data_type, setter) in SET_OR_CREATE_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(25, 0x1111_1111, 0));
            list.add(planted_entry(data_type, 0x2222_2222, 0x3333_3333));
            setter(&mut list, 0x5EED_0001);
            assert_eq!(list.entries().len(), 2, "type {data_type}");
            let order: Vec<u8> = list.entries().iter().map(|e| e.type_id()).collect();
            assert_eq!(order, vec![25, data_type], "type {data_type}");
            let entry = list.get_by_type(data_type).expect("entry present");
            assert_eq!(stored_dword(entry), 0x5EED_0001, "type {data_type}");
        }
    }

    #[test]
    fn every_setter_with_zero_removes_entry() {
        for &(_, data_type, setter) in SET_OR_CREATE_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0x2222_2222, 0));
            setter(&mut list, 0);
            assert!(list.entries().is_empty(), "type {data_type}");
            assert_eq!(list.get_by_type(data_type), None, "type {data_type}");
            assert!(!list.has_type(data_type), "type {data_type}");
            // Zero on an absent type creates nothing, and the removal
            // path still clears the type's presence bit.
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0x2222_2222, 0));
            list.entries.clear();
            assert!(list.has_type(data_type), "type {data_type}");
            setter(&mut list, 0);
            assert!(list.entries().is_empty(), "type {data_type}");
            assert!(!list.has_type(data_type), "type {data_type}");
        }
    }

    #[test]
    fn type_55_created_entry_has_zeroed_second_dword() {
        // The type 55 constructor zeroes the byte at +0x10; in this
        // model that byte is the entry's flags byte, fully stored by
        // the enable-parent reference constructor.
        let mut list = ExtraDataList::new();
        list.set_or_remove_value_for_type_55(0x00C0_FFEE);
        match list.get_by_type(55) {
            Some(ExtraData::ExtraEnableParentRef(v)) => {
                assert_eq!(v.reference, 0x00C0_FFEE);
                assert_eq!(v.flags, 0);
            }
            _ => panic!("type 55 entry missing"),
        }
    }

    #[test]
    fn branched_accessor_table_covers_every_row() {
        // Type 6 is no longer a row here: its payload word is the
        // editor-identifier string's data pointer in canon, which
        // the string model cannot report as a dword.
        assert_eq!(BRANCHED_ACCESSOR_TABLE.len(), 7);
        assert!(BRANCHED_ACCESSOR_TABLE.iter().any(|e| (e.0, e.1) == (14, 0x10)));
        for (i, a) in BRANCHED_ACCESSOR_TABLE.iter().enumerate() {
            for b in BRANCHED_ACCESSOR_TABLE.iter().skip(i + 1) {
                assert!((a.0, a.1) != (b.0, b.1));
            }
        }
    }

    #[test]
    fn every_branched_accessor_returns_planted_field_value() {
        for &(data_type, byte_offset, accessor) in BRANCHED_ACCESSOR_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0xA5A5_0001, 0xA5A5_0002));
            let expected = if byte_offset == 0x10 { 0xA5A5_0002 } else { 0xA5A5_0001 };
            assert_eq!(accessor(&list), expected, "type {data_type} offset {byte_offset:#x}");
        }
    }

    #[test]
    fn every_branched_accessor_returns_zero_when_type_absent() {
        let empty = ExtraDataList::new();
        for &(_, _, accessor) in BRANCHED_ACCESSOR_TABLE {
            assert_eq!(accessor(&empty), 0);
        }
        for &(data_type, _, accessor) in BRANCHED_ACCESSOR_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0xA5A5_0001, 0xA5A5_0002));
            list.mark_type(data_type, false);
            assert_eq!(accessor(&list), 0, "type {data_type}");
        }
    }

    #[test]
    fn remove_if_present_table_covers_every_row() {
        assert_eq!(REMOVE_IF_PRESENT_TABLE.len(), 8);
        for (i, a) in REMOVE_IF_PRESENT_TABLE.iter().enumerate() {
            for b in REMOVE_IF_PRESENT_TABLE.iter().skip(i + 1) {
                assert_ne!(a.0, b.0);
            }
        }
    }

    #[test]
    fn every_remove_if_present_removes_only_its_type() {
        for &(data_type, remover) in REMOVE_IF_PRESENT_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(3, 0x2222_2222, 0));
            list.add(planted_entry(data_type, 0x1111_1111, 0x3333_3333));
            remover(&mut list);
            assert_eq!(list.entries().len(), 1, "type {data_type}");
            assert_eq!(list.entries()[0].type_id(), 3, "type {data_type}");
            assert!(!list.has_type(data_type), "type {data_type}");
            assert!(list.has_type(3), "type {data_type}");
            assert_eq!(list.get_by_type(data_type), None, "type {data_type}");
        }
    }

    #[test]
    fn remove_if_present_does_nothing_when_type_absent() {
        // Distinguishing: the presence bit is set but no entry exists.
        // The gated lookup finds nothing, so nothing happens and the
        // bit stays set (an ungated removal would clear it).
        for &(data_type, remover) in REMOVE_IF_PRESENT_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0x1111_1111, 0));
            list.entries.clear();
            assert!(list.has_type(data_type), "type {data_type}");
            remover(&mut list);
            assert!(list.entries().is_empty(), "type {data_type}");
            assert!(list.has_type(data_type), "type {data_type}");
        }
    }

    #[test]
    fn remove_if_present_respects_presence_flag_gate() {
        // Distinguishing: an entry whose presence bit was cleared is
        // invisible to the gated lookup, so it survives the removal
        // (an ungated removal would unlink it).
        for &(data_type, remover) in REMOVE_IF_PRESENT_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0x1111_1111, 0));
            list.mark_type(data_type, false);
            remover(&mut list);
            assert_eq!(list.entries().len(), 1, "type {data_type}");
            assert_eq!(list.entries()[0].type_id(), data_type, "type {data_type}");
        }
    }

    #[test]
    fn remove_if_present_removes_first_duplicate_and_clears_flag() {
        for &(data_type, remover) in REMOVE_IF_PRESENT_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0xAAAA_AAAA, 0xCCCC_CCCC));
            list.add(planted_entry(data_type, 0xBBBB_BBBB, 0xDDDD_DDDD));
            remover(&mut list);
            assert_eq!(list.entries().len(), 1, "type {data_type}");
            if let Some(survivor) = planted_dword(&list.entries()[0]) {
                assert_eq!(survivor, 0xBBBB_BBBB, "type {data_type}");
            }
            assert!(!list.has_type(data_type), "type {data_type}");
            assert_eq!(list.get_by_type(data_type), None, "type {data_type}");
        }
    }

    #[test]
    fn new_variant_types_round_trip_through_mut_and_read_paths() {
        // Type 6: the editor identifier is text; set it through the
        // update row, read it through the typed getter, confirm the
        // payload reports no dword (the canon payload word is the
        // text's data pointer), then remove.
        let mut list = ExtraDataList::new();
        list.set_editor_id(Some("EditorID06"));
        assert_eq!(list.field_for_type_6_at_dword_0(), 0);
        assert_eq!(
            list.get_extra_editor_id().map(|v| v.editor_id.as_str()),
            Some("EditorID06")
        );
        assert_eq!(list.get_by_type(6).and_then(|e| e.payload_dword_at(0xC)), None);
        list.remove_by_type(6);
        assert_eq!(list.get_by_type(6), None);
        assert!(!list.has_type(6));

        // Types 56 and 82: write through the field-address accessor,
        // read back through the read projection, then remove.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue38(ExtraDataValue38::new(0)));
        *list.field_ref_for_type_56_at_dword_0().expect("entry present") = 0x3838_3838;
        assert_eq!(
            list.get_by_type(56).and_then(|e| e.payload_dword_at(0xC)),
            Some(0x3838_3838)
        );
        assert_eq!(list.get_extra_data_value38().map(|v| v.value), Some(0x3838_3838));
        list.remove_by_type(56);
        assert_eq!(list.get_by_type(56), None);
        assert!(!list.has_type(56));

        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue52(ExtraDataValue52::new(0)));
        *list.field_ref_for_type_82_at_dword_0().expect("entry present") = 0x5252_5252;
        assert_eq!(
            list.get_by_type(82).and_then(|e| e.payload_dword_at(0xC)),
            Some(0x5252_5252)
        );
        assert_eq!(list.get_extra_data_value52().map(|v| v.value), Some(0x5252_5252));
        list.remove_by_type(82);
        assert_eq!(list.get_by_type(82), None);
        assert!(!list.has_type(82));
    }

    #[test]
    fn pointer_payloads_have_no_mutable_dword_projection() {
        // The mutable projection extends the read projection's
        // exclusion: classes whose entry word is a pointer to a
        // separately held object, or the text itself, are held inline
        // in this model and expose no mutable dword either.
        let mut lock = ExtraData::ExtraLock(ExtraLock::new(LockData::default()));
        assert!(lock.payload_dword_mut(0xC).is_none());
        let mut teleport = ExtraData::ExtraTeleport(ExtraTeleport::new(TeleportData::default()));
        assert!(teleport.payload_dword_mut(0xC).is_none());
        let mut room = ExtraData::ExtraRoomData(ExtraRoomData::new(RoomData {
            flags: 0,
            refs: Vec::new(),
            refs_at_8: Vec::new(),
            field_10: 0,
        }));
        assert!(room.payload_dword_mut(0xC).is_none());
        let mut sequence = ExtraData::ExtraLastFinishedSequence(ExtraLastFinishedSequence::new(
            "seq".to_string(),
        ));
        assert!(sequence.payload_dword_mut(0xC).is_none());
    }

    #[test]
    fn excluded_gd_types_are_not_claimed() {
        assert_eq!(EXCLUDED_FIELD_REF_TYPES, [83, 84, 132, 133].as_slice());
        for excluded in EXCLUDED_FIELD_REF_TYPES {
            assert!(FIELD_REF_TABLE.iter().all(|row| row.1 != *excluded));
        }
        assert_eq!(FIELD_REF_TABLE.len(), 5);
    }
}

#[cfg(test)]
mod gh_rehome_tests {
    use super::*;

    /// One cast-compare wrapper under test: the row's kind type
    /// byte paired with the wrapper as a function pointer.
    type CompareFn = fn(&ExtraData, Option<&ExtraData>) -> bool;

    /// The seven dword-payload cast-compares, keyed by kind type
    /// byte.
    const COMPARE_DWORD_TABLE: &[(u8, CompareFn)] = &[
        (32, ExtraData::differs_from_original_reference),
        (33, ExtraData::differs_from_ownership),
        (34, ExtraData::differs_from_global),
        (35, ExtraData::differs_from_rank),
        (13, ExtraData::differs_from_script),
        (116, ExtraData::differs_from_encounter_zone),
        (105, ExtraData::differs_from_combat_style),
    ];

    /// The seven float-payload cast-compares, keyed by kind type
    /// byte. Note the type bytes are the identity of each row: the
    /// entry class holding type byte 37's float is not the class
    /// holding type byte 48's, whatever their names suggest.
    const COMPARE_FLOAT_TABLE: &[(u8, CompareFn)] = &[
        (37, ExtraData::differs_from_health),
        (122, ExtraData::differs_from_health_percentage),
        (39, ExtraData::differs_from_time_left),
        (40, ExtraData::differs_from_charge),
        (48, ExtraData::differs_from_scale),
        (92, ExtraData::differs_from_radius),
        (93, ExtraData::differs_from_radiation),
    ];

    /// Build the dword-kind entry for a type byte, storing `bits`
    /// in the payload dword at +0x0C (bit-reinterpreted into the
    /// signed fields of the two signed kinds).
    fn dword_entry(data_type: u8, bits: u32) -> ExtraData {
        match data_type {
            32 => ExtraData::ExtraDataValue20(ExtraDataValue20::new(bits as i32)),
            33 => ExtraData::ExtraOwnership(ExtraOwnership::new(bits)),
            34 => ExtraData::ExtraGlobal(ExtraGlobal::new(bits)),
            35 => ExtraData::ExtraIntValue23(ExtraIntValue23::new(bits as i32)),
            13 => ExtraData::ExtraScript(ExtraScript::new(bits, 0)),
            116 => ExtraData::ExtraDataValue74(ExtraDataValue74::new(bits)),
            105 => ExtraData::ExtraDataValue69(ExtraDataValue69::new(bits)),
            _ => panic!("not a dword cast-compare kind: {data_type}"),
        }
    }

    /// Build the float-kind entry for a type byte, storing the
    /// float whose bit pattern is `bits` in the payload float at
    /// +0x0C, so NaN and signed-zero patterns are planted exactly.
    fn float_entry(data_type: u8, bits: u32) -> ExtraData {
        let value = f32::from_bits(bits);
        match data_type {
            37 => ExtraData::ExtraHealthPercentage(ExtraHealthPercentage::new(value)),
            122 => ExtraData::ExtraHealthPerc(ExtraHealthPerc::new(value)),
            39 => ExtraData::ExtraFloatValue27(ExtraFloatValue27::new(value)),
            40 => ExtraData::ExtraCharge(ExtraCharge::new(value)),
            48 => ExtraData::ExtraHealth(ExtraHealth::new(value)),
            92 => ExtraData::ExtraRadius(ExtraRadius::new(value)),
            93 => ExtraData::ExtraRadiation(ExtraRadiation::new(value)),
            _ => panic!("not a float cast-compare kind: {data_type}"),
        }
    }

    /// An entry of a kind that is none of the fourteen cast-compare
    /// kinds (type byte 36), planted holding the low word of
    /// `bits` in its count field. The cast rejects it on its type
    /// byte alone, before either payload is read.
    fn wrong_kind_entry(bits: u32) -> ExtraData {
        ExtraData::ExtraCount(ExtraCount::new(bits as u16 as i16))
    }

    #[test]
    fn compare_tables_cover_every_row() {
        assert_eq!(COMPARE_DWORD_TABLE.len(), 7);
        assert_eq!(COMPARE_FLOAT_TABLE.len(), 7);
        let mut types: Vec<u8> = COMPARE_DWORD_TABLE
            .iter()
            .chain(COMPARE_FLOAT_TABLE.iter())
            .map(|(data_type, _)| *data_type)
            .collect();
        types.sort_unstable();
        types.dedup();
        assert_eq!(types.len(), 14);
        // Each builder plants an entry of exactly its table type
        // byte, so the tables and builders cannot drift apart.
        for (data_type, _) in COMPARE_DWORD_TABLE {
            assert_eq!(dword_entry(*data_type, 0).type_id(), *data_type);
        }
        for (data_type, _) in COMPARE_FLOAT_TABLE {
            assert_eq!(float_entry(*data_type, 0).type_id(), *data_type);
        }
    }

    #[test]
    fn every_dword_compare_matches_on_equal_payload() {
        let payload = 0x89AB_CDEF;
        for (data_type, compare) in COMPARE_DWORD_TABLE {
            let receiver = dword_entry(*data_type, payload);
            let argument = dword_entry(*data_type, payload);
            assert!(!compare(&receiver, Some(&argument)), "type {data_type}");
        }
    }

    #[test]
    fn every_dword_compare_differs_on_unequal_payload() {
        // A difference in the lowest bit and a difference in the
        // highest bit only: the payload comparison is a full
        // 32-bit equality, so both must report a difference.
        for (data_type, compare) in COMPARE_DWORD_TABLE {
            let receiver = dword_entry(*data_type, 0x89AB_CDEF);
            let low_bit = dword_entry(*data_type, 0x89AB_CDEE);
            assert!(compare(&receiver, Some(&low_bit)), "type {data_type}");
            let high_bit = dword_entry(*data_type, 0x09AB_CDEF);
            assert!(compare(&receiver, Some(&high_bit)), "type {data_type}");
        }
    }

    #[test]
    fn every_compare_differs_when_other_absent_or_wrong_kind() {
        // A missing other entry fails the cast, and so does an
        // entry of a wrong kind: both differ outright, whatever
        // payload the wrong-kind entry was planted with.
        for (data_type, compare) in COMPARE_DWORD_TABLE {
            let receiver = dword_entry(*data_type, 0x89AB_CDEF);
            assert!(compare(&receiver, None), "type {data_type}");
            let wrong = wrong_kind_entry(0x89AB_CDEF);
            assert!(compare(&receiver, Some(&wrong)), "type {data_type}");
        }
        for (data_type, compare) in COMPARE_FLOAT_TABLE {
            let receiver = float_entry(*data_type, 0x3FC0_0000);
            assert!(compare(&receiver, None), "type {data_type}");
            let wrong = wrong_kind_entry(0x3FC0_0000);
            assert!(compare(&receiver, Some(&wrong)), "type {data_type}");
        }
    }

    #[test]
    fn every_compare_differs_when_receiver_type_differs() {
        // The receiver is of a wrong kind and the argument is of
        // the row's kind: the cast inspects only the argument and
        // passes, so the base comparison on the original argument
        // is what reports the difference.
        for (data_type, compare) in COMPARE_DWORD_TABLE {
            let receiver = wrong_kind_entry(0x89AB_CDEF);
            let argument = dword_entry(*data_type, 0x89AB_CDEF);
            assert!(compare(&receiver, Some(&argument)), "type {data_type}");
        }
        for (data_type, compare) in COMPARE_FLOAT_TABLE {
            let receiver = wrong_kind_entry(0x3FC0_0000);
            let argument = float_entry(*data_type, 0x3FC0_0000);
            assert!(compare(&receiver, Some(&argument)), "type {data_type}");
        }
    }

    #[test]
    fn every_float_compare_matches_on_equal_value() {
        for (data_type, compare) in COMPARE_FLOAT_TABLE {
            let receiver = float_entry(*data_type, 0x3FC0_0000); // 1.5
            let argument = float_entry(*data_type, 0x3FC0_0000);
            assert!(!compare(&receiver, Some(&argument)), "type {data_type}");
        }
    }

    #[test]
    fn every_float_compare_differs_on_unequal_value() {
        for (data_type, compare) in COMPARE_FLOAT_TABLE {
            let receiver = float_entry(*data_type, 0x3FC0_0000); // 1.5
            let argument = float_entry(*data_type, 0x3FA0_0000); // 1.25
            assert!(compare(&receiver, Some(&argument)), "type {data_type}");
        }
    }

    #[test]
    fn every_float_compare_treats_signed_zeroes_as_equal() {
        // +0.0 and -0.0 are ordered-equal under the float
        // comparison even though their bit patterns differ; a
        // bit-pattern comparison would wrongly report a difference.
        for (data_type, compare) in COMPARE_FLOAT_TABLE {
            let receiver = float_entry(*data_type, 0x0000_0000);
            let argument = float_entry(*data_type, 0x8000_0000);
            assert!(!compare(&receiver, Some(&argument)), "type {data_type}");
        }
    }

    #[test]
    fn every_float_compare_differs_on_nan() {
        // A NaN is unordered against everything, including a NaN
        // with the identical bit pattern; a bit-pattern comparison
        // would wrongly report equality for the identical pair.
        let nan = 0x7FC0_0000;
        for (data_type, compare) in COMPARE_FLOAT_TABLE {
            let receiver = float_entry(*data_type, nan);
            let same_nan = float_entry(*data_type, nan);
            assert!(compare(&receiver, Some(&same_nan)), "type {data_type}");
            let one_half = float_entry(*data_type, 0x3FC0_0000);
            assert!(compare(&receiver, Some(&one_half)), "type {data_type}");
            assert!(compare(&one_half, Some(&receiver)), "type {data_type}");
        }
    }

    #[test]
    fn float_projection_exposes_typed_field_for_every_float_kind() {
        for (data_type, _) in COMPARE_FLOAT_TABLE {
            let entry = float_entry(*data_type, 0x3FC0_0000); // 1.5
            assert_eq!(entry.payload_float_at(0xC), Some(1.5), "type {data_type}");
            // The projection reads the typed field itself, so a
            // NaN bit pattern round-trips through it unchanged.
            let nan_entry = float_entry(*data_type, 0x7FC0_0000);
            assert_eq!(
                nan_entry.payload_float_at(0xC).map(f32::to_bits),
                Some(0x7FC0_0000),
                "type {data_type}"
            );
            // No float is exposed at any other offset.
            assert_eq!(entry.payload_float_at(0x10), None, "type {data_type}");
        }
        // The float projection does not leak onto non-float kinds.
        let dword_entry = dword_entry(32, 0x3FC0_0000);
        assert_eq!(dword_entry.payload_float_at(0xC), None);
        let lock_entry = ExtraData::ExtraLock(ExtraLock::default());
        assert_eq!(lock_entry.payload_float_at(0xC), None);
    }

    #[test]
    fn compare_differs_when_both_entries_share_a_non_kind_type() {
        // Receiver and argument share a type that is not the row's
        // kind, with equal planted payloads: the cast still fails,
        // so every wrapper reports a difference. A comparison that
        // skipped the cast and compared the two entries directly
        // would report equality here and fail this test.
        for (_, compare) in COMPARE_DWORD_TABLE.iter().chain(COMPARE_FLOAT_TABLE.iter()) {
            let receiver = wrong_kind_entry(0x89AB_CDEF);
            let argument = wrong_kind_entry(0x89AB_CDEF);
            assert!(compare(&receiver, Some(&argument)));
        }
    }

    #[test]
    fn rank_payload_dword_projects_through_new_arm() {
        // The rank kind's signed field is read back as the full
        // 32-bit pattern, most significant bit included.
        let negative = ExtraData::ExtraIntValue23(ExtraIntValue23::new(-1));
        assert_eq!(negative.payload_dword_at(0xC), Some(0xFFFF_FFFF));
        let high_bit = ExtraData::ExtraIntValue23(ExtraIntValue23::new(0x89AB_CDEFu32 as i32));
        assert_eq!(high_bit.payload_dword_at(0xC), Some(0x89AB_CDEF));
    }

    #[test]
    fn dword_projection_unchanged_for_float_kinds() {
        // The float kinds' payload words stay invisible to the
        // dword projection: they are floats, exposed only through
        // the float projection.
        for (data_type, _) in COMPARE_FLOAT_TABLE {
            let entry = float_entry(*data_type, 0x3FC0_0000);
            assert_eq!(entry.payload_dword_at(0xC), None, "type {data_type}");
        }
    }
}

#[cfg(test)]
mod gi_gj_gk1_gl_gm_rehome_tests {
    use super::*;

    fn chain_types(list: &ExtraDataList) -> Vec<u8> {
        list.entries().iter().map(|e| e.type_id()).collect()
    }

    // ---------- type-only constructors (6 rows) ----------
    const TYPE_ONLY_CTOR_TABLE: &[(u8, fn() -> ExtraData)] = &[
        (31, ExtraData::new_for_type_31),
        (22, ExtraData::new_for_type_22),
        (23, ExtraData::new_for_type_23),
        (62, ExtraData::new_for_type_62),
        (128, ExtraData::new_for_type_128),
        (24, ExtraData::new_for_type_24),
    ];

    #[test]
    fn type_only_ctor_table_covers_every_row() {
        assert_eq!(TYPE_ONLY_CTOR_TABLE.len(), 6);
        let mut types: Vec<u8> = TYPE_ONLY_CTOR_TABLE.iter().map(|e| e.0).collect();
        types.sort_unstable(); types.dedup();
        assert_eq!(types.len(), 6);
        assert_eq!(types, vec![22, 23, 24, 31, 62, 128]);
    }

    #[test]
    fn every_type_only_ctor_sets_only_type_and_empty_link() {
        // Only the type byte is installed; the payload is never
        // written, represented here as zero for every field.
        for (data_type, ctor) in TYPE_ONLY_CTOR_TABLE {
            let entry = ctor();
            assert_eq!(entry.type_id(), *data_type, "type {data_type}");
            match &entry {
                ExtraData::ExtraWorn(_) | ExtraData::ExtraWornLeft(_)
                | ExtraData::ExtraEnableParent(_) | ExtraData::ExtraIgnoredBySandbox(_)
                | ExtraData::ExtraCannotWear(_) => {}
                ExtraData::ExtraPackageStartLocation(v) => {
                    assert_eq!(v.location, 0);
                    assert_eq!(v.position, [0.0; 3]);
                    assert_eq!(v.z_angle, 0.0);
                }
                other => panic!("unexpected variant for type {data_type}: {other:?}"),
            }
        }
    }

    // ---------- triple constructors (5 rows) ----------
    const TRIPLE_CTOR_TABLE: &[(u8, fn(i32, u8, u32) -> ExtraData)] = &[
        (79, ExtraData::new_for_type_79),
        (125, ExtraData::new_for_type_125),
        (138, ExtraData::new_for_type_138),
        (134, ExtraData::new_for_type_134),
        (135, ExtraData::new_for_type_135),
    ];

    #[test]
    fn triple_ctor_table_covers_every_row() {
        assert_eq!(TRIPLE_CTOR_TABLE.len(), 5);
        let mut types: Vec<u8> = TRIPLE_CTOR_TABLE.iter().map(|e| e.0).collect();
        types.sort_unstable(); types.dedup();
        assert_eq!(types, vec![79, 125, 134, 135, 138]);
    }

    #[test]
    fn every_triple_ctor_stores_all_three_elements() {
        for (data_type, ctor) in TRIPLE_CTOR_TABLE {
            let entry = ctor(0x1122_3344, 0xAB, 0x5566_7788);
            assert_eq!(entry.type_id(), *data_type, "type {data_type}");
            assert_eq!(
                entry.triple(),
                Some(ExtraDataTriple { id: 0x1122_3344, flag: 0xAB, value: 0x5566_7788 }),
                "type {data_type}"
            );
        }
    }

    #[test]
    fn triple_ctor_preserves_negative_id_bit_pattern() {
        for (data_type, ctor) in TRIPLE_CTOR_TABLE {
            let entry = ctor(-2, 0, 0);
            assert_eq!(entry.triple().map(|t| t.id), Some(-2), "type {data_type}");
            assert_eq!(entry.triple().map(|t| t.id as u32), Some(0xFFFF_FFFE), "type {data_type}");
        }
    }

    // ---------- triple reads (5 rows) ----------
    const TRIPLE_READ_TABLE: &[(u8, fn(&ExtraDataList) -> ExtraDataTriple)] = &[
        (79, ExtraDataList::triple_for_type_79),
        (125, ExtraDataList::triple_for_type_125),
        (138, ExtraDataList::triple_for_type_138),
        (134, ExtraDataList::triple_for_type_134),
        (135, ExtraDataList::triple_for_type_135),
    ];

    fn triple_entry(data_type: u8, id: i32, flag: u8, value: u32) -> ExtraData {
        match data_type {
            79 => ExtraData::ExtraTriple4F(ExtraTriple4F::new(id, flag, value as i32)),
            125 => ExtraData::ExtraTriple7D(ExtraTriple7D::new(id, flag, value as i32)),
            138 => ExtraData::ExtraTriple8A(ExtraTriple8A::new(id, flag, value as i32)),
            134 => ExtraData::ExtraTriple86(ExtraTriple86::new(id, flag, value as i32)),
            135 => ExtraData::ExtraTriple87(ExtraTriple87::new(id, flag, value as i32)),
            _ => panic!("not a triple type: {data_type}"),
        }
    }

    #[test]
    fn triple_read_table_covers_every_row() {
        assert_eq!(TRIPLE_READ_TABLE.len(), 5);
        let mut types: Vec<u8> = TRIPLE_READ_TABLE.iter().map(|e| e.0).collect();
        types.sort_unstable(); types.dedup();
        assert_eq!(types, vec![79, 125, 134, 135, 138]);
    }

    #[test]
    fn every_triple_read_copies_planted_elements() {
        // The byte element is a single byte: planting flag 0xDD
        // reads back exactly 0xDD as the middle element.
        for (data_type, read) in TRIPLE_READ_TABLE {
            let mut list = ExtraDataList::new();
            list.add(triple_entry(*data_type, 0x0102_0304, 0xDD, 0x0506_0708));
            assert_eq!(
                read(&list),
                ExtraDataTriple { id: 0x0102_0304, flag: 0xDD, value: 0x0506_0708 },
                "type {data_type}"
            );
        }
    }

    #[test]
    fn every_triple_read_returns_default_when_absent() {
        let empty = ExtraDataList::new();
        for (data_type, read) in TRIPLE_READ_TABLE {
            assert_eq!(
                read(&empty),
                ExtraDataTriple { id: -1, flag: 0, value: 0 },
                "type {data_type}"
            );
        }
        // An entry of another type does not count as present.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraCellMusicType(ExtraCellMusicType::new(-1)));
        for (data_type, read) in TRIPLE_READ_TABLE {
            assert_eq!(read(&list).id, -1, "type {data_type}");
        }
    }

    // ---------- triple sets (5 rows) ----------
    const TRIPLE_SET_TABLE: &[(u8, fn(&mut ExtraDataList, ExtraDataTriple))] = &[
        (79, ExtraDataList::set_or_remove_triple_for_type_79),
        (125, ExtraDataList::set_or_remove_triple_for_type_125),
        (138, ExtraDataList::set_or_remove_triple_for_type_138),
        (134, ExtraDataList::set_or_remove_triple_for_type_134),
        (135, ExtraDataList::set_or_remove_triple_for_type_135),
    ];

    #[test]
    fn triple_set_table_covers_every_row() {
        assert_eq!(TRIPLE_SET_TABLE.len(), 5);
        let mut types: Vec<u8> = TRIPLE_SET_TABLE.iter().map(|e| e.0).collect();
        types.sort_unstable(); types.dedup();
        assert_eq!(types, vec![79, 125, 134, 135, 138]);
    }

    #[test]
    fn every_triple_set_creates_at_tail_when_absent() {
        for (data_type, setter) in TRIPLE_SET_TABLE {
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraCellMusicType(ExtraCellMusicType::new(0)));
            setter(&mut list, ExtraDataTriple { id: 0x0BAD_F00D, flag: 0x5A, value: 0x1234_5678 });
            assert_eq!(chain_types(&list), vec![7, *data_type], "type {data_type}");
            let entry = list.get_by_type(*data_type).unwrap();
            assert_eq!(
                entry.triple(),
                Some(ExtraDataTriple { id: 0x0BAD_F00D, flag: 0x5A, value: 0x1234_5678 }),
                "type {data_type}"
            );
        }
    }

    #[test]
    fn every_triple_set_with_sentinel_creates_nothing_when_absent() {
        for (data_type, setter) in TRIPLE_SET_TABLE {
            let mut list = ExtraDataList::new();
            setter(&mut list, ExtraDataTriple { id: -1, flag: 0xFF, value: 0xFFFF_FFFF });
            assert_eq!(chain_types(&list), Vec::<u8>::new(), "type {data_type}");
            assert!(list.get_by_type(*data_type).is_none(), "type {data_type}");
        }
    }

    #[test]
    fn every_triple_set_updates_present_entry_in_place() {
        // A present entry is written in place: chain position and
        // count are unchanged and all three elements take the new
        // values. A second set that changes only the flag leaves
        // the other two elements untouched.
        for (data_type, setter) in TRIPLE_SET_TABLE {
            let mut list = ExtraDataList::new();
            list.add(triple_entry(*data_type, 0x1111_1111, 0x00, 0x2222_2222));
            setter(&mut list, ExtraDataTriple { id: 0x3333_3333, flag: 0xAB, value: 0x4444_4444 });
            assert_eq!(chain_types(&list), vec![*data_type], "type {data_type}");
            assert_eq!(
                list.get_by_type(*data_type).unwrap().triple(),
                Some(ExtraDataTriple { id: 0x3333_3333, flag: 0xAB, value: 0x4444_4444 }),
                "type {data_type}"
            );
            setter(&mut list, ExtraDataTriple { id: 0x3333_3333, flag: 0xCD, value: 0x4444_4444 });
            assert_eq!(
                list.get_by_type(*data_type).unwrap().triple(),
                Some(ExtraDataTriple { id: 0x3333_3333, flag: 0xCD, value: 0x4444_4444 }),
                "type {data_type}"
            );
        }
    }

    #[test]
    fn every_triple_set_with_sentinel_removes_present_entry() {
        for (data_type, setter) in TRIPLE_SET_TABLE {
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraCellMusicType(ExtraCellMusicType::new(0)));
            list.add(triple_entry(*data_type, 1, 2, 3));
            setter(&mut list, ExtraDataTriple { id: -1, flag: 0, value: 0 });
            assert_eq!(chain_types(&list), vec![7], "type {data_type}");
            assert!(list.get_by_type(*data_type).is_none(), "type {data_type}");
            assert!(!list.has_type(*data_type), "type {data_type}");
        }
    }

    #[test]
    fn triple_set_then_read_round_trips_through_the_list() {
        for (i, (data_type, setter)) in TRIPLE_SET_TABLE.iter().enumerate() {
            let (_, read) = TRIPLE_READ_TABLE[i];
            assert_eq!(TRIPLE_READ_TABLE[i].0, *data_type);
            let mut list = ExtraDataList::new();
            let triple = ExtraDataTriple { id: 0x2468_ACE0, flag: 0xC3, value: 0x1357_9BDF };
            setter(&mut list, triple);
            assert_eq!(read(&list), triple, "type {data_type}");
        }
    }

    // ---------- direct cast-compares (6 rows) ----------
    type DirectCompareFn = fn(&ExtraData, Option<&ExtraData>) -> bool;
    const DIRECT_COMPARE_TABLE: &[(u8, DirectCompareFn)] = &[
        (59, ExtraData::differs_from_random_teleport_marker),
        (81, ExtraData::differs_from_linked_ref),
        (60, ExtraData::differs_from_merchant_container),
        (30, ExtraData::differs_from_levelled_creature_modifier),
        (63, ExtraData::differs_from_poison),
        (107, ExtraData::differs_from_primitive),
    ];

    fn direct_entry(data_type: u8, bits: u32) -> ExtraData {
        match data_type {
            59 => ExtraData::ExtraDataValue3B(ExtraDataValue3B::new(bits)),
            81 => ExtraData::ExtraDataValue51(ExtraDataValue51::new(bits)),
            60 => ExtraData::ExtraDataValue3C(ExtraDataValue3C::new(bits as i32)),
            30 => ExtraData::ExtraDataValue1E(ExtraDataValue1E::new(bits as i32)),
            63 => ExtraData::ExtraPoison(ExtraPoison::new(bits)),
            107 => ExtraData::ExtraPrimitive(ExtraPrimitive::new(bits)),
            _ => panic!("not a direct-compare kind: {data_type}"),
        }
    }

    #[test]
    fn direct_compare_table_covers_every_row() {
        assert_eq!(DIRECT_COMPARE_TABLE.len(), 6);
        let mut types: Vec<u8> = DIRECT_COMPARE_TABLE.iter().map(|e| e.0).collect();
        types.sort_unstable(); types.dedup();
        assert_eq!(types, vec![30, 59, 60, 63, 81, 107]);
        for (data_type, _) in DIRECT_COMPARE_TABLE {
            assert_eq!(direct_entry(*data_type, 0).type_id(), *data_type);
        }
    }

    #[test]
    fn every_direct_compare_matches_on_equal_payload() {
        for (data_type, compare) in DIRECT_COMPARE_TABLE {
            let entry = direct_entry(*data_type, 0xCAFE_BABE);
            let other = direct_entry(*data_type, 0xCAFE_BABE);
            assert!(!compare(&entry, Some(&other)), "type {data_type}");
        }
    }

    #[test]
    fn every_direct_compare_differs_on_unequal_payload() {
        for (data_type, compare) in DIRECT_COMPARE_TABLE {
            let entry = direct_entry(*data_type, 0xCAFE_BABE);
            let other = direct_entry(*data_type, 0xCAFE_BABF);
            assert!(compare(&entry, Some(&other)), "type {data_type}");
            let high_bit = direct_entry(*data_type, 0x4AFE_BABE);
            assert!(compare(&entry, Some(&high_bit)), "type {data_type}");
        }
    }

    #[test]
    fn every_direct_compare_differs_when_cast_fails() {
        for (data_type, compare) in DIRECT_COMPARE_TABLE {
            let entry = direct_entry(*data_type, 0xCAFE_BABE);
            assert!(compare(&entry, None), "type {data_type}");
            let wrong = ExtraData::ExtraDataValue20(ExtraDataValue20::new(0xCAFE_BABE_u32 as i32));
            assert!(compare(&entry, Some(&wrong)), "type {data_type}");
        }
    }

    #[test]
    fn every_direct_compare_ignores_receiver_type() {
        // The direct family has NO base comparison: a receiver of a
        // different type whose payload dword equals the kind
        // entry's does NOT differ. An implementation with a base
        // step (or delegating to the generic comparison) reports a
        // difference here and fails. The receiver is planted as a
        // non-kind entry that carries a payload dword (type 32).
        for (data_type, compare) in DIRECT_COMPARE_TABLE {
            let receiver = ExtraData::ExtraDataValue20(ExtraDataValue20::new(0xCAFE_BABE_u32 as i32));
            let other = direct_entry(*data_type, 0xCAFE_BABE);
            assert!(!compare(&receiver, Some(&other)), "type {data_type}");
            let other2 = direct_entry(*data_type, 0xCAFE_BABF);
            assert!(compare(&receiver, Some(&other2)), "type {data_type}");
        }
    }

    // ---------- new pins for this re-home ----------
    #[test]
    fn new_triple_variants_round_trip_through_list_paths() {
        for (data_type, ctor) in [(125u8, ExtraData::new_for_type_125 as fn(i32, u8, u32) -> ExtraData),
                                  (138u8, ExtraData::new_for_type_138 as fn(i32, u8, u32) -> ExtraData)] {
            let mut list = ExtraDataList::new();
            list.add(ctor(0x1020_3040, 0x7E, 0x5060_7080));
            assert!(list.has_type(data_type), "type {data_type}");
            let found = list.get_by_type(data_type).unwrap();
            assert_eq!(found.type_id(), data_type);
            assert_eq!(
                found.triple(),
                Some(ExtraDataTriple { id: 0x1020_3040, flag: 0x7E, value: 0x5060_7080 }),
                "type {data_type}"
            );
            let setter: fn(&mut ExtraDataList, ExtraDataTriple) = if data_type == 125 {
                ExtraDataList::set_or_remove_triple_for_type_125
            } else {
                ExtraDataList::set_or_remove_triple_for_type_138
            };
            setter(&mut list, ExtraDataTriple { id: -1, flag: 0, value: 0 });
            assert!(list.get_by_type(data_type).is_none(), "type {data_type}");
            assert!(!list.has_type(data_type), "type {data_type}");
        }
        // The typed getters resolve the new variants too.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_125(3, 4, 5));
        list.add(ExtraData::new_for_type_138(6, 7, 8));
        assert_eq!(list.get_extra_triple7_d().map(|v| (v.value, v.flag, v.extra)), Some((3, 4, 5)));
        assert_eq!(list.get_extra_triple8_a().map(|v| (v.value, v.flag, v.extra)), Some((6, 7, 8)));
    }

    #[test]
    fn lev_crea_payload_dword_projects_through_new_arm() {
        let negative = ExtraData::ExtraDataValue1E(ExtraDataValue1E::new(-1));
        assert_eq!(negative.payload_dword_at(0xC), Some(0xFFFF_FFFF));
        let high_bit = ExtraData::ExtraDataValue1E(ExtraDataValue1E::new(0x89AB_CDEF_u32 as i32));
        assert_eq!(high_bit.payload_dword_at(0xC), Some(0x89AB_CDEF));
    }

    #[test]
    fn excluded_triple_type_131_is_not_claimed() {
        // Type 131 is excluded from this re-home: it appears in no
        // triple read, set or construct table, and the three tables
        // between them cover exactly the five re-homed types.
        const EXCLUDED_TRIPLE_TYPES: &[u8] = &[131];
        for excluded in EXCLUDED_TRIPLE_TYPES {
            assert!(TRIPLE_READ_TABLE.iter().all(|(t, _)| t != excluded));
            assert!(TRIPLE_SET_TABLE.iter().all(|(t, _)| t != excluded));
            assert!(TRIPLE_CTOR_TABLE.iter().all(|(t, _)| t != excluded));
        }
        let mut covered: Vec<u8> = TRIPLE_READ_TABLE.iter().map(|e| e.0).collect();
        covered.sort_unstable(); covered.dedup();
        assert_eq!(covered, vec![79, 125, 134, 135, 138]);
    }

    #[test]
    fn triple_projection_is_none_for_non_triple_variants() {
        let count = ExtraData::ExtraCount(ExtraCount::new(9));
        assert_eq!(count.triple(), None);
        let mut count2 = count.clone();
        assert!(!count2.set_triple(ExtraDataTriple { id: 1, flag: 2, value: 3 }));
        // The excluded type 131 variant is not armed either.
        let idle = ExtraData::ExtraWeaponIdleSound(ExtraWeaponIdleSound::new(0xCAFE_BABE));
        assert_eq!(idle.triple(), None);
        let mut idle2 = idle.clone();
        assert!(!idle2.set_triple(ExtraDataTriple { id: 1, flag: 2, value: 3 }));
    }
}

#[cfg(test)]
mod strict_ctor_rehome_tests {
    use super::*;

    /// The float held at +0x0C by a float-payload entry, read from
    /// its typed field. Entries are keyed by type byte: the class
    /// names do not follow the type bytes in numeric order.
    fn float_field(entry: &ExtraData) -> f32 {
        match entry {
            ExtraData::ExtraHealthPercentage(v) => v.health,
            ExtraData::ExtraFloatValue27(v) => v.value,
            ExtraData::ExtraCharge(v) => v.charge,
            ExtraData::ExtraHealth(v) => v.health,
            ExtraData::ExtraFloatValue48(v) => v.value,
            _ => panic!("not a float-payload entry: type {}", entry.type_id()),
        }
    }

    /// The byte held at +0x0C by a byte-payload entry, read from
    /// its typed field.
    fn byte_field(entry: &ExtraData) -> u8 {
        match entry {
            ExtraData::ExtraByteValue26(v) => v.value,
            ExtraData::ExtraByteValue4A(v) => v.value,
            ExtraData::ExtraByteValue31(v) => v.value,
            ExtraData::ExtraByteData(v) => v.value,
            _ => panic!("not a byte-payload entry: type {}", entry.type_id()),
        }
    }

    #[test]
    fn strict_float_arg_ctors_store_argument_bits() {
        // A float argument lands at +0x0C with its exact bit
        // pattern; it must not be read back as an integer value.
        for (data_type, ctor) in [
            (37_u8, ExtraData::new_for_type_37 as fn(f32) -> ExtraData),
            (39, ExtraData::new_for_type_39),
            (40, ExtraData::new_for_type_40),
            (48, ExtraData::new_for_type_48),
            (72, ExtraData::new_for_type_72),
        ] {
            let entry = ctor(1.5);
            assert_eq!(entry.type_id(), data_type, "type {data_type}");
            assert_eq!(float_field(&entry).to_bits(), 1.5_f32.to_bits(), "type {data_type}");
            assert_eq!(ctor(-0.0).type_id(), data_type, "type {data_type}");
            assert_eq!(
                float_field(&ctor(-0.0)).to_bits(),
                (-0.0_f32).to_bits(),
                "type {data_type}"
            );
            assert_eq!(float_field(&ctor(0.0)).to_bits(), 0, "type {data_type}");
        }
        // The float projection exposes the same value where the
        // entry's class has an arm for it.
        for entry in [
            ExtraData::new_for_type_37(1.5),
            ExtraData::new_for_type_39(1.5),
            ExtraData::new_for_type_40(1.5),
            ExtraData::new_for_type_48(1.5),
        ] {
            assert_eq!(entry.payload_float_at(0xC), Some(1.5), "type {}", entry.type_id());
        }
    }

    #[test]
    fn strict_byte_arg_ctors_store_only_the_byte() {
        // A byte argument lands alone at +0x0C.
        for (data_type, ctor) in [
            (38_u8, ExtraData::new_for_type_38 as fn(u8) -> ExtraData),
            (74, ExtraData::new_for_type_74),
            (49, ExtraData::new_for_type_49),
            (78, ExtraData::new_for_type_78),
        ] {
            let entry = ctor(0xAB);
            assert_eq!(entry.type_id(), data_type, "type {data_type}");
            assert_eq!(byte_field(&entry), 0xAB, "type {data_type}");
            assert_eq!(byte_field(&ctor(0)), 0, "type {data_type}");
        }
    }

    #[test]
    fn strict_word_and_mixed_arg_ctors_route_arguments() {
        // The word argument keeps its full 16-bit pattern through
        // the signed count field, the top bit included.
        let entry = ExtraData::new_for_type_36(0xBEEF);
        assert_eq!(entry.type_id(), 36);
        match &entry {
            ExtraData::ExtraCount(v) => assert_eq!(v.count as u16, 0xBEEF),
            _ => panic!("type 36 entry holds another class"),
        }
        let entry = ExtraData::new_for_type_36(0x8000);
        match &entry {
            ExtraData::ExtraCount(v) => assert_eq!(v.count as u16, 0x8000),
            _ => panic!("type 36 entry holds another class"),
        }
        // Type 13 stores its argument at +0x0C and zero at +0x10.
        let entry = ExtraData::new_for_type_13(0xCAFE_F00D);
        assert_eq!(entry.type_id(), 13);
        assert_eq!(entry.payload_dword_at(0xC), Some(0xCAFE_F00D));
        assert_eq!(entry.payload_dword_at(0x10), Some(0));
        // Type 47 stores its argument at +0x0C and the flag byte 1
        // at +0x10.
        let entry = ExtraData::new_for_type_47(0x0BAD_F00D);
        assert_eq!(entry.type_id(), 47);
        match &entry {
            ExtraData::ExtraIntValue2F(v) => {
                assert_eq!(v.value as u32, 0x0BAD_F00D);
                assert_eq!(v.flag, 1);
            }
            _ => panic!("type 47 entry holds another class"),
        }
    }

    #[test]
    fn strict_noarg_ctors_store_their_immediates() {
        // Type 67: the payload float is 0.0.
        let entry = ExtraData::new_for_type_67();
        assert_eq!(entry.type_id(), 67);
        assert_eq!(entry.payload_float_at(0xC), Some(0.0));
        // Type 46: both payload fields are zero.
        let entry = ExtraData::new_for_type_46();
        assert_eq!(entry.type_id(), 46);
        assert_eq!(entry.payload_dword_at(0xC), Some(0));
        assert_eq!(entry.payload_dword_at(0x10), Some(0));
        // Type 14: the payload byte is 1, the second field zero.
        let entry = ExtraData::new_for_type_14();
        assert_eq!(entry.type_id(), 14);
        assert_eq!(entry.payload_dword_at(0xC), Some(1));
        assert_eq!(entry.payload_dword_at(0x10), Some(0));
        // Type 30: the payload value is 4.
        let entry = ExtraData::new_for_type_30();
        assert_eq!(entry.type_id(), 30);
        match &entry {
            ExtraData::ExtraDataValue1E(v) => assert_eq!(v.data, 4),
            _ => panic!("type 30 entry holds another class"),
        }
        // Type 19: the position triple is 0.0, 0.0 and the fixed
        // float constant of the original data.
        let entry = ExtraData::new_for_type_19();
        assert_eq!(entry.type_id(), 19);
        match &entry {
            ExtraData::ExtraDataValue13(v) => {
                assert_eq!(v.position[0].to_bits(), 0);
                assert_eq!(v.position[1].to_bits(), 0);
                assert_eq!(v.position[2].to_bits(), 0x3F78_51EC);
            }
            _ => panic!("type 19 entry holds another class"),
        }
        // Type 117: the payload value is zero.
        let entry = ExtraData::new_for_type_117();
        assert_eq!(entry.type_id(), 117);
        match &entry {
            ExtraData::ExtraDataValue75(v) => assert_eq!(v.value, 0),
            _ => panic!("type 117 entry holds another class"),
        }
        // Type 84: its only float field holds 0.0.
        let entry = ExtraData::new_for_type_84();
        assert_eq!(entry.type_id(), 84);
        match &entry {
            ExtraData::ExtraFloatValue54(v) => assert_eq!(v.value.to_bits(), 0),
            _ => panic!("type 84 entry holds another class"),
        }
        // Type 83: the constructor zeroes the record list head
        // and the flag byte, so the entry starts empty and clear.
        let entry = ExtraData::new_for_type_83();
        assert_eq!(entry.type_id(), 83);
        match &entry {
            ExtraData::ExtraActivateRef(v) => {
                assert!(v.entries.is_empty());
                assert!(!v.flag_14);
            }
            _ => panic!("type 83 entry holds another class"),
        }
        // Type 87: the record list starts empty.
        let entry = ExtraData::new_for_type_87();
        assert_eq!(entry.type_id(), 87);
        match &entry {
            ExtraData::ExtraDecalRefs(v) => assert!(v.records.is_empty()),
            _ => panic!("type 87 entry holds another class"),
        }
    }

    #[test]
    fn strict_package_ctors_store_their_elements() {
        // Default construction: only the second field is -1.
        let entry = ExtraData::new_package_entry_default();
        assert_eq!(entry.type_id(), 25);
        assert_eq!(entry.payload_dword_at(0xC), Some(0));
        assert_eq!(entry.payload_dword_at(0x10), Some(u32::MAX));
        assert_eq!(entry.payload_dword_at(0x14), Some(0));
        match &entry {
            ExtraData::ExtraPackage(v) => {
                assert_eq!(v.package_data, 0);
                assert_eq!(v.field_10, -1);
                assert_eq!(v.field_14, 0);
                assert!(!v.flag_18 && !v.flag_19 && !v.flag_1a);
            }
            _ => panic!("type 25 entry holds another class"),
        }
        // Six-element construction: the three dwords land in
        // order and each flag lands in its own byte position.
        let entry = ExtraData::new_package_entry(0xA0, 0xB1, 0xC2, true, false, true);
        assert_eq!(entry.type_id(), 25);
        assert_eq!(entry.payload_dword_at(0xC), Some(0xA0));
        assert_eq!(entry.payload_dword_at(0x10), Some(0xB1));
        assert_eq!(entry.payload_dword_at(0x14), Some(0xC2));
        match &entry {
            ExtraData::ExtraPackage(v) => {
                assert!(v.flag_18 && !v.flag_19 && v.flag_1a);
            }
            _ => panic!("type 25 entry holds another class"),
        }
        let entry = ExtraData::new_package_entry(0, 0, 0, false, true, false);
        match &entry {
            ExtraData::ExtraPackage(v) => {
                assert!(!v.flag_18 && v.flag_19 && !v.flag_1a);
            }
            _ => panic!("type 25 entry holds another class"),
        }
    }

    #[test]
    fn strict_package_start_location_selects_and_stores() {
        // A non-zero cell wins over the world space.
        let entry = ExtraData::new_package_start_location(0x1111, 0x2222, [1.0, 2.0, 3.0], 0.5);
        assert_eq!(entry.type_id(), 24);
        match &entry {
            ExtraData::ExtraPackageStartLocation(v) => {
                assert_eq!(v.location, 0x1111);
                assert_eq!(v.position[0].to_bits(), 1.0_f32.to_bits());
                assert_eq!(v.position[1].to_bits(), 2.0_f32.to_bits());
                assert_eq!(v.position[2].to_bits(), 3.0_f32.to_bits());
                assert_eq!(v.z_angle.to_bits(), 0.5_f32.to_bits());
            }
            _ => panic!("type 24 entry holds another class"),
        }
        // A zero cell falls back to the world space.
        let entry = ExtraData::new_package_start_location(0, 0x2222, [0.0; 3], 0.0);
        match &entry {
            ExtraData::ExtraPackageStartLocation(v) => assert_eq!(v.location, 0x2222),
            _ => panic!("type 24 entry holds another class"),
        }
    }

    #[test]
    fn strict_value_or_zero_ctors_follow_their_source() {
        // Type 117 with a payload: the argument lands at +0x0C.
        let entry = ExtraData::new_for_type_117_with_payload(0xFEED_FACE);
        assert_eq!(entry.type_id(), 117);
        match &entry {
            ExtraData::ExtraDataValue75(v) => assert_eq!(v.value as u32, 0xFEED_FACE),
            _ => panic!("type 117 entry holds another class"),
        }
        // Type 136: a supplied source value is stored; with no
        // source the stored value is 0.
        let entry = ExtraData::new_for_type_136(Some(0x1234_5678));
        assert_eq!(entry.type_id(), 136);
        match &entry {
            ExtraData::ExtraDataValue88(v) => assert_eq!(v.value, 0x1234_5678),
            _ => panic!("type 136 entry holds another class"),
        }
        let entry = ExtraData::new_for_type_136(None);
        assert_eq!(entry.type_id(), 136);
        match &entry {
            ExtraData::ExtraDataValue88(v) => assert_eq!(v.value, 0),
            _ => panic!("type 136 entry holds another class"),
        }
    }

    #[test]
    fn new_variant_type_43_round_trips_through_list() {
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_67());
        let found = list.get_by_type(0x43).expect("type 67 entry present");
        assert_eq!(found.type_id(), 0x43);
        assert_eq!(found.payload_float_at(0xC), Some(0.0));
        assert_eq!(
            list.get_extra_float_value43().map(|v| v.value.to_bits()),
            Some(0)
        );
        list.remove_by_type(0x43);
        assert!(list.get_by_type(0x43).is_none());
        assert!(!list.has_type(0x43));
    }

    #[test]
    fn nav_mesh_portal_ctor_row_is_not_claimed() {
        // The type 90 constructor row is not part of this family:
        // its second store is a caller-supplied word at +0x10, and
        // the type 90 class in this model holds only the +0x0C
        // portal dword, so no slot exists for that word. The
        // projection documents the missing slot.
        let entry = ExtraData::ExtraNavMeshPortal(ExtraNavMeshPortal::new(0));
        assert_eq!(entry.type_id(), 90);
        match &entry {
            ExtraData::ExtraNavMeshPortal(v) => assert_eq!(v.portal, 0),
            _ => panic!("type 90 entry holds another class"),
        }
        assert_eq!(entry.payload_dword_at(0x10), None);
    }

    #[test]
    fn constructed_entries_are_found_by_lookup() {
        // Every constructed entry of this family is stored by the
        // list and found again by its type byte, payload intact.
        // Types 13 and 14 are in the list's prepend set, so this
        // also exercises the original insertion order on
        // constructor-built entries.
        let entries: Vec<ExtraData> = vec![
            ExtraData::new_for_type_67(),
            ExtraData::new_for_type_46(),
            ExtraData::new_for_type_14(),
            ExtraData::new_for_type_36(0xBEEF),
            ExtraData::new_for_type_37(1.5),
            ExtraData::new_for_type_38(0xAB),
            ExtraData::new_for_type_39(1.5),
            ExtraData::new_for_type_40(1.5),
            ExtraData::new_for_type_13(0xCAFE_F00D),
            ExtraData::new_for_type_48(1.5),
            ExtraData::new_for_type_74(0xAB),
            ExtraData::new_for_type_49(0xAB),
            ExtraData::new_package_start_location(0x1111, 0x2222, [1.0, 2.0, 3.0], 0.5),
            ExtraData::new_package_entry(0xA0, 0xB1, 0xC2, true, false, true),
            ExtraData::new_for_type_47(0x0BAD_F00D),
            ExtraData::new_for_type_30(),
            ExtraData::new_for_type_19(),
            ExtraData::new_for_type_72(1.5),
            ExtraData::new_for_type_78(0xAB),
            ExtraData::new_for_type_117(),
            ExtraData::new_for_type_136(Some(0x1234_5678)),
            ExtraData::new_for_type_84(),
            ExtraData::new_for_type_83(),
            ExtraData::new_for_type_87(),
        ];
        assert_eq!(entries.len(), 24);
        let mut list = ExtraDataList::new();
        for entry in &entries {
            list.add(entry.clone());
        }
        for entry in &entries {
            let found = list
                .get_by_type(entry.type_id())
                .unwrap_or_else(|| panic!("type {} not found", entry.type_id()));
            assert_eq!(found, entry, "type {}", entry.type_id());
        }
        // The two remaining constructors build types already in
        // the list above; their entries are found the same way in
        // a fresh list.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_package_entry_default());
        list.add(ExtraData::new_for_type_117_with_payload(0xFEED_FACE));
        assert_eq!(
            list.get_by_type(25),
            Some(&ExtraData::new_package_entry_default())
        );
        assert_eq!(
            list.get_by_type(117),
            Some(&ExtraData::new_for_type_117_with_payload(0xFEED_FACE))
        );
    }
}

#[cfg(test)]
mod sl3_rehome_tests {
    use super::*;

    /// Entry type bytes in list order (head first).
    fn entry_types(list: &ExtraDataList) -> Vec<u8> {
        list.entries().iter().map(|e| e.type_id()).collect()
    }

    /// Build an entry of the given type holding `value` in its
    /// payload dword 0, for every type this re-home plants.
    fn planted_entry(data_type: u8, value: u32) -> ExtraData {
        match data_type {
            7 => ExtraData::ExtraCellMusicType(ExtraCellMusicType::new(value as i32)),
            129 => ExtraData::ExtraDataValue81(ExtraDataValue81::new(value)),
            8 => ExtraData::ExtraCellClimate(ExtraCellClimate::new(value)),
            89 => ExtraData::ExtraCellImageSpace(ExtraCellImageSpace::new(value)),
            33 => ExtraData::ExtraOwnership(ExtraOwnership::new(value)),
            34 => ExtraData::ExtraGlobal(ExtraGlobal::new(value)),
            12 => ExtraData::ExtraIntValue0C(ExtraIntValue0C::new(value as i32)),
            121 => ExtraData::ExtraRoom(ExtraRoom::new(value)),
            97 => ExtraData::ExtraDataValue61(ExtraDataValue61::new(value)),
            66 => ExtraData::ExtraSavedAnimation(ExtraSavedAnimation::new(value)),
            61 => ExtraData::ExtraSavedHavokData(ExtraSavedHavokData::new(value)),
            20 => ExtraData::ExtraRagDollData(ExtraRagDollData::new(value)),
            56 => ExtraData::ExtraDataValue38(ExtraDataValue38::new(value)),
            58 => ExtraData::ExtraDataValue3A(ExtraDataValue3A::new(value)),
            82 => ExtraData::ExtraDataValue52(ExtraDataValue52::new(value)),
            _ => panic!("not a planted kind: {data_type}"),
        }
    }

    fn payload_of(list: &ExtraDataList, data_type: u8) -> Option<u32> {
        list.get_by_type(data_type)
            .and_then(|e| e.payload_dword_at(0xC))
    }

    /// The value-first set-or-remove rows.
    const VALUE_FIRST_TABLE: &[(u8, fn(&mut ExtraDataList, u32))] = &[
        (7, ExtraDataList::set_or_remove_value_for_type_7),
        (129, ExtraDataList::set_or_remove_value_for_type_129),
        (8, ExtraDataList::set_or_remove_value_for_type_8),
        (89, ExtraDataList::set_or_remove_value_for_type_89),
    ];

    /// The lookup-first set-or-remove rows.
    const LOOKUP_FIRST_TABLE: &[(u8, fn(&mut ExtraDataList, u32))] = &[
        (33, ExtraDataList::set_or_remove_value_for_type_33),
        (34, ExtraDataList::set_or_remove_value_for_type_34),
        (12, ExtraDataList::set_or_remove_value_for_type_12),
    ];

    #[test]
    fn set_or_remove_tables_cover_every_row() {
        assert_eq!(VALUE_FIRST_TABLE.len(), 4);
        assert_eq!(LOOKUP_FIRST_TABLE.len(), 3);
        for table in [VALUE_FIRST_TABLE, LOOKUP_FIRST_TABLE] {
            for (i, a) in table.iter().enumerate() {
                for b in table.iter().skip(i + 1) {
                    assert_ne!(a.0, b.0);
                }
            }
        }
    }

    #[test]
    fn set_or_remove_creates_stores_and_removes() {
        // Both shapes: absent + non-zero constructs and stores,
        // absent + zero does nothing, present + non-zero stores
        // in place, present + zero removes. Only type 12 is
        // created at the head (the add body decides); the rest
        // are created at the tail.
        for &(data_type, setter) in VALUE_FIRST_TABLE
            .iter()
            .chain(LOOKUP_FIRST_TABLE.iter())
        {
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
            setter(&mut list, 0xABCD_1234);
            let expected_chain = if data_type == 12 {
                vec![12, 126]
            } else {
                vec![126, data_type]
            };
            assert_eq!(entry_types(&list), expected_chain, "type {data_type}");
            assert_eq!(payload_of(&list, data_type), Some(0xABCD_1234), "type {data_type}");
            setter(&mut list, 0x5555_6666);
            assert_eq!(entry_types(&list), expected_chain, "type {data_type}");
            assert_eq!(payload_of(&list, data_type), Some(0x5555_6666), "type {data_type}");
            setter(&mut list, 0);
            assert_eq!(list.get_by_type(data_type), None, "type {data_type}");
            assert_eq!(entry_types(&list), vec![126], "type {data_type}");
            let mut empty = ExtraDataList::new();
            setter(&mut empty, 0);
            assert_eq!(entry_types(&empty), Vec::<u8>::new(), "type {data_type}");
        }
    }

    #[test]
    fn set_or_remove_zero_keeps_entry_hidden_behind_flag_gate() {
        // Both shapes remove through the gated found-entry
        // removal: an entry in the list whose presence bit is
        // clear is not found by the lookup, so a zero value does
        // not remove it (a remove-by-type would: that is the
        // discriminating case).
        for &(data_type, setter) in VALUE_FIRST_TABLE
            .iter()
            .chain(LOOKUP_FIRST_TABLE.iter())
        {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0x2222_2222));
            list.mark_type(data_type, false);
            setter(&mut list, 0);
            assert_eq!(entry_types(&list), vec![data_type], "type {data_type}");
            assert_eq!(
                list.entries()[0].payload_dword_at(0xC),
                Some(0x2222_2222),
                "type {data_type}"
            );
        }
    }

    /// The container-pointer rows.
    const CONTAINER_TABLE: &[(u8, fn(&mut ExtraDataList, u32))] = &[
        (121, ExtraDataList::set_or_remove_container_pointer_for_type_121),
        (97, ExtraDataList::set_or_remove_container_pointer_for_type_97),
    ];

    #[test]
    fn container_pointer_set_or_remove() {
        assert_eq!(CONTAINER_TABLE.len(), 2);
        for &(data_type, setter) in CONTAINER_TABLE {
            // Absent + non-zero: created at the tail holding the
            // value as its single payload dword.
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
            setter(&mut list, 0xCAFE_0001);
            assert_eq!(entry_types(&list), vec![126, data_type], "type {data_type}");
            assert_eq!(payload_of(&list, data_type), Some(0xCAFE_0001), "type {data_type}");
            // Present + non-zero: only the value changes.
            setter(&mut list, 0xCAFE_0002);
            assert_eq!(entry_types(&list), vec![126, data_type], "type {data_type}");
            assert_eq!(payload_of(&list, data_type), Some(0xCAFE_0002), "type {data_type}");
            // Zero removes; absent + zero does nothing.
            setter(&mut list, 0);
            assert_eq!(list.get_by_type(data_type), None, "type {data_type}");
            setter(&mut list, 0);
            assert_eq!(entry_types(&list), vec![126], "type {data_type}");
            // The removal is by type: an entry hidden behind a
            // cleared presence bit is still removed, the contrast
            // with the gated removal above.
            let mut gated = ExtraDataList::new();
            gated.add(planted_entry(data_type, 0x2222_2222));
            gated.mark_type(data_type, false);
            setter(&mut gated, 0);
            assert_eq!(entry_types(&gated), Vec::<u8>::new(), "type {data_type}");
        }
    }

    /// The saved-pointer rows: (type, setter, take).
    const SAVED_TABLE: &[(
        u8,
        fn(&mut ExtraDataList, u32),
        fn(&mut ExtraDataList, u32) -> bool,
    )] = &[
        (
            66,
            ExtraDataList::set_or_remove_saved_pointer_for_type_66,
            ExtraDataList::take_saved_pointer_for_type_66,
        ),
        (
            61,
            ExtraDataList::set_or_remove_saved_pointer_for_type_61,
            ExtraDataList::take_saved_pointer_for_type_61,
        ),
    ];

    #[test]
    fn saved_pointer_set_remove_and_take() {
        assert_eq!(SAVED_TABLE.len(), 2);
        for &(data_type, setter, take) in SAVED_TABLE {
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
            // Absent + non-zero: created at the tail with the value.
            setter(&mut list, 0xD00D_0001);
            assert_eq!(entry_types(&list), vec![126, data_type], "type {data_type}");
            assert_eq!(payload_of(&list, data_type), Some(0xD00D_0001), "type {data_type}");
            // Present + non-zero: stored in place.
            setter(&mut list, 0xD00D_0002);
            assert_eq!(payload_of(&list, data_type), Some(0xD00D_0002), "type {data_type}");
            // Take: returns true and the entry is gone.
            assert!(take(&mut list, 0x0B1E_C700), "type {data_type}");
            assert_eq!(list.get_by_type(data_type), None, "type {data_type}");
            assert_eq!(entry_types(&list), vec![126], "type {data_type}");
            // Take when absent: false.
            assert!(!take(&mut list, 0x0B1E_C700), "type {data_type}");
            // A zero set removes by type: even an entry hidden
            // behind a cleared presence bit is unlinked, the
            // contrast with the gated removal.
            setter(&mut list, 0xD00D_0003);
            setter(&mut list, 0);
            assert_eq!(list.get_by_type(data_type), None, "type {data_type}");
            let mut gated = ExtraDataList::new();
            gated.add(planted_entry(data_type, 0x2222_2222));
            gated.mark_type(data_type, false);
            setter(&mut gated, 0);
            assert_eq!(entry_types(&gated), Vec::<u8>::new(), "type {data_type}");
        }
    }

    /// The paired-pointer rows: the two wrappers differ only in
    /// their outside-model assignment operation.
    const PAIRED_TABLE: &[fn(&mut ExtraDataList, u32)] = &[
        ExtraDataList::set_or_remove_paired_value_for_type_20,
        ExtraDataList::set_or_remove_paired_object_for_type_20,
    ];

    #[test]
    fn paired_pointer_set_or_remove() {
        assert_eq!(PAIRED_TABLE.len(), 2);
        for &setter in PAIRED_TABLE {
            let mut list = ExtraDataList::new();
            list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
            // Absent + zero: nothing. Absent + non-zero: created
            // at the tail with a zero payload dword (the modelled
            // sub-object pointer).
            setter(&mut list, 0);
            assert_eq!(entry_types(&list), vec![126]);
            setter(&mut list, 0xFACE_0001);
            assert_eq!(entry_types(&list), vec![126, 20]);
            assert_eq!(payload_of(&list, 20), Some(0));
            // Present + non-zero: the assignment writes only into
            // the pointee, so a planted payload value survives
            // untouched (a store into the payload would fail).
            let mut planted = ExtraDataList::new();
            planted.add(planted_entry(20, 0x5EED_0001));
            setter(&mut planted, 0xFACE_0002);
            assert_eq!(entry_types(&planted), vec![20]);
            assert_eq!(payload_of(&planted, 20), Some(0x5EED_0001));
            // Present + zero: removed.
            setter(&mut planted, 0);
            assert_eq!(planted.get_by_type(20), None);
            assert_eq!(entry_types(&planted), Vec::<u8>::new());
        }
    }

    #[test]
    fn set_arms_store_bit_exact_for_every_rehomed_type() {
        // Every new store arm: plant the type's entry, store the
        // bit pattern through the type's wrapper, and read the
        // identical bits back. The pattern has its high bit set,
        // so a signed field that did not round-trip bit-exactly
        // would fail, as would an arm writing a different field.
        const PATTERN: u32 = 0x89AB_CDEF;
        for &(data_type, setter) in VALUE_FIRST_TABLE
            .iter()
            .chain(LOOKUP_FIRST_TABLE.iter())
            .chain(CONTAINER_TABLE.iter())
        {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0));
            setter(&mut list, PATTERN);
            assert_eq!(payload_of(&list, data_type), Some(PATTERN), "type {data_type}");
        }
        for &(data_type, setter, _) in SAVED_TABLE {
            let mut list = ExtraDataList::new();
            list.add(planted_entry(data_type, 0));
            setter(&mut list, PATTERN);
            assert_eq!(payload_of(&list, data_type), Some(PATTERN), "type {data_type}");
        }
        // The arms also store directly on a planted entry,
        // including the paired type's neighbours: type 20 itself
        // has no store arm in this re-home (its wrapper never
        // stores into the entry).
        for &data_type in &[7u8, 129, 8, 89, 33, 34, 12, 121, 97, 66, 61] {
            let mut entry = planted_entry(data_type, 0);
            assert!(entry.set_payload_dword_at(0xC, PATTERN), "type {data_type}");
            assert_eq!(entry.payload_dword_at(0xC), Some(PATTERN), "type {data_type}");
        }
        let mut paired = planted_entry(20, 0x5EED_0001);
        assert!(!paired.set_payload_dword_at(0xC, PATTERN));
        assert_eq!(paired.payload_dword_at(0xC), Some(0x5EED_0001));
    }

    #[test]
    fn child_key_rows_are_not_claimed() {
        // No wrapper table in this re-home carries any of the
        // child-key types: their rows are not part of this
        // re-home.
        for &(data_type, _) in VALUE_FIRST_TABLE
            .iter()
            .chain(LOOKUP_FIRST_TABLE.iter())
            .chain(CONTAINER_TABLE.iter())
        {
            assert!(!matches!(data_type, 56 | 58 | 82), "type {data_type}");
        }
        for &(data_type, _, _) in SAVED_TABLE {
            assert!(!matches!(data_type, 56 | 58 | 82), "type {data_type}");
        }
        // The child-key types hold a single payload dword in
        // this model: there is no second-dword slot at the next
        // offset, for reading or for storing, which is the
        // missing storage that keeps those rows elsewhere.
        for &data_type in &[56u8, 58, 82] {
            let mut entry = planted_entry(data_type, 0x1111_2222);
            assert_eq!(entry.payload_dword_at(0xC), Some(0x1111_2222), "type {data_type}");
            assert_eq!(entry.payload_dword_at(0x10), None, "type {data_type}");
            assert!(!entry.set_payload_dword_at(0x10, 0x3333_4444), "type {data_type}");
            assert_eq!(entry.payload_dword_at(0xC), Some(0x1111_2222), "type {data_type}");
        }
    }
}

#[cfg(test)]
mod sl4_rehome_tests {
    use super::*;

    /// One cast-compare wrapper under test: the row's kind type
    /// byte paired with the wrapper as a function pointer.
    type CompareFn = fn(&ExtraData, Option<&ExtraData>) -> bool;

    /// Build the dword-kind entry for a type byte, storing `bits`
    /// in the payload dword at +0x0C (bit-reinterpreted into the
    /// signed field of the signed kind).
    fn dword_entry(data_type: u8, bits: u32) -> ExtraData {
        match data_type {
            7 => ExtraData::ExtraCellMusicType(ExtraCellMusicType::new(bits as i32)),
            129 => ExtraData::ExtraDataValue81(ExtraDataValue81::new(bits)),
            8 => ExtraData::ExtraCellClimate(ExtraCellClimate::new(bits)),
            89 => ExtraData::ExtraCellImageSpace(ExtraCellImageSpace::new(bits)),
            3 => ExtraData::ExtraDataValue03(ExtraDataValue03::new(bits)),
            _ => panic!("not a dword cast-compare kind: {data_type}"),
        }
    }

    /// Build the byte-kind entry for a type byte whose compared
    /// payload byte is `first_byte`. `rest` fills the rest of the
    /// payload the model holds for the kind: for the action kind it
    /// becomes the upper bytes of the first payload word and the
    /// trailing field; the single-byte kinds hold nothing else, so
    /// `rest` is inexpressible there and ignored.
    fn byte_entry(data_type: u8, first_byte: u8, rest: u32) -> ExtraData {
        match data_type {
            14 => ExtraData::ExtraIntValue0E(ExtraIntValue0E {
                value: (rest & 0xFFFF_FF00) | first_byte as u32,
                field_10: rest,
            }),
            38 => ExtraData::ExtraByteValue26(ExtraByteValue26::new(first_byte)),
            74 => ExtraData::ExtraByteValue4A(ExtraByteValue4A::new(first_byte)),
            49 => ExtraData::ExtraByteValue31(ExtraByteValue31::new(first_byte)),
            _ => panic!("not a byte cast-compare kind: {data_type}"),
        }
    }

    /// Build the direct-kind entry for a type byte, storing `bits`
    /// in the payload dword at +0x0C (bit-reinterpreted into the
    /// signed field of the signed kind).
    fn direct_entry(data_type: u8, bits: u32) -> ExtraData {
        match data_type {
            68 => ExtraData::ExtraDataValue44(ExtraDataValue44::new(bits)),
            103 => ExtraData::ExtraDataValue67(ExtraDataValue67::new(bits)),
            99 => ExtraData::ExtraDataValue63(ExtraDataValue63::new(bits as i32)),
            _ => panic!("not a direct cast-compare kind: {data_type}"),
        }
    }

    /// Build the range-kind entry for a type byte from its payload
    /// dwords in entry order: float fields take the dword as their
    /// bit pattern, so signed zeros and NaN patterns are planted
    /// exactly.
    fn range_entry(data_type: u8, dwords: &[u32]) -> ExtraData {
        match data_type {
            15 => {
                assert_eq!(dwords.len(), 6);
                ExtraData::ExtraStartingPosition(ExtraStartingPosition::new(
                    [
                        f32::from_bits(dwords[0]),
                        f32::from_bits(dwords[1]),
                        f32::from_bits(dwords[2]),
                    ],
                    [
                        f32::from_bits(dwords[3]),
                        f32::from_bits(dwords[4]),
                        f32::from_bits(dwords[5]),
                    ],
                ))
            }
            24 => {
                assert_eq!(dwords.len(), 5);
                ExtraData::ExtraPackageStartLocation(ExtraPackageStartLocation::new(
                    dwords[0],
                    [
                        f32::from_bits(dwords[1]),
                        f32::from_bits(dwords[2]),
                        f32::from_bits(dwords[3]),
                    ],
                    f32::from_bits(dwords[4]),
                ))
            }
            104 => {
                assert_eq!(dwords.len(), 4);
                ExtraData::ExtraTimedValue(ExtraTimedValue::new(TimedValueData {
                    words: [dwords[0], dwords[1], dwords[2], dwords[3]],
                }))
            }
            _ => panic!("not a range cast-compare kind: {data_type}"),
        }
    }

    /// An entry of a kind that is none of this re-home's kinds
    /// (type byte 36), planted holding the low word of `bits`. The
    /// cast rejects it on its type byte alone.
    fn wrong_kind_entry(bits: u32) -> ExtraData {
        ExtraData::ExtraCount(ExtraCount::new(bits as u16 as i16))
    }

    // ---------- cell dword rows ----------

    const COMPARE_CELL_DWORD_TABLE: &[(u8, CompareFn)] = &[
        (7, ExtraData::differs_from_cell_music_type),
        (129, ExtraData::differs_from_cell_acoustic_space),
        (8, ExtraData::differs_from_cell_climate),
        (89, ExtraData::differs_from_cell_image_space),
        (3, ExtraData::differs_from_cell_water_type),
    ];

    #[test]
    fn cell_dword_compare_table_covers_every_row() {
        assert_eq!(COMPARE_CELL_DWORD_TABLE.len(), 5);
        let mut types: Vec<u8> = COMPARE_CELL_DWORD_TABLE.iter().map(|e| e.0).collect();
        types.sort_unstable();
        types.dedup();
        assert_eq!(types, vec![3, 7, 8, 89, 129]);
        for (data_type, _) in COMPARE_CELL_DWORD_TABLE {
            assert_eq!(dword_entry(*data_type, 0).type_id(), *data_type);
        }
    }

    #[test]
    fn every_cell_dword_compare_matches_on_equal_payload() {
        for (data_type, compare) in COMPARE_CELL_DWORD_TABLE {
            let entry = dword_entry(*data_type, 0x89AB_CDEF);
            let other = dword_entry(*data_type, 0x89AB_CDEF);
            assert!(!compare(&entry, Some(&other)), "type {data_type}");
        }
    }

    #[test]
    fn every_cell_dword_compare_differs_on_unequal_payload() {
        for (data_type, compare) in COMPARE_CELL_DWORD_TABLE {
            let entry = dword_entry(*data_type, 0x89AB_CDEF);
            let other = dword_entry(*data_type, 0x89AB_CDEE);
            assert!(compare(&entry, Some(&other)), "type {data_type}");
            // A difference in the sign bit only also differs: the
            // comparison is over all 32 bits, not a byte compare.
            let other_sign = dword_entry(*data_type, 0x09AB_CDEF);
            assert!(compare(&entry, Some(&other_sign)), "type {data_type}");
        }
    }

    #[test]
    fn every_cell_dword_compare_differs_when_other_absent_or_wrong_kind() {
        for (data_type, compare) in COMPARE_CELL_DWORD_TABLE {
            let entry = dword_entry(*data_type, 0x89AB_CDEF);
            assert!(compare(&entry, None), "type {data_type}");
            let wrong = wrong_kind_entry(0x89AB_CDEF);
            assert!(compare(&entry, Some(&wrong)), "type {data_type}");
        }
    }

    #[test]
    fn every_cell_dword_compare_differs_when_receiver_type_differs() {
        // The base step: even with a successful cast and an equal
        // payload, a receiver whose type byte differs from the
        // other entry's differs.
        for (data_type, compare) in COMPARE_CELL_DWORD_TABLE {
            let receiver = wrong_kind_entry(0x89AB_CDEF);
            let other = dword_entry(*data_type, 0x89AB_CDEF);
            assert!(compare(&receiver, Some(&other)), "type {data_type}");
        }
    }

    // ---------- byte rows ----------

    const COMPARE_BYTE_TABLE: &[(u8, CompareFn)] = &[
        (14, ExtraData::differs_from_action),
        (38, ExtraData::differs_from_uses),
        (74, ExtraData::differs_from_hot_key),
        (49, ExtraData::differs_from_seed),
    ];

    #[test]
    fn byte_compare_table_covers_every_row() {
        assert_eq!(COMPARE_BYTE_TABLE.len(), 4);
        let mut types: Vec<u8> = COMPARE_BYTE_TABLE.iter().map(|e| e.0).collect();
        types.sort_unstable();
        types.dedup();
        assert_eq!(types, vec![14, 38, 49, 74]);
        for (data_type, _) in COMPARE_BYTE_TABLE {
            assert_eq!(byte_entry(*data_type, 0, 0).type_id(), *data_type);
        }
    }

    #[test]
    fn every_byte_compare_ignores_all_but_the_first_byte() {
        // With the first payload byte equal, differences in every
        // other payload byte (and in later payload fields) do not
        // differ. A dword-compare implementation differs here and
        // fails.
        for (data_type, compare) in COMPARE_BYTE_TABLE {
            let entry = byte_entry(*data_type, 0x44, 0x1122_3300);
            let other = byte_entry(*data_type, 0x44, 0x99AA_BB00);
            assert!(!compare(&entry, Some(&other)), "type {data_type}");
        }
    }

    #[test]
    fn every_byte_compare_differs_on_unequal_first_byte() {
        for (data_type, compare) in COMPARE_BYTE_TABLE {
            let entry = byte_entry(*data_type, 0x44, 0x1122_3300);
            let other = byte_entry(*data_type, 0x45, 0x1122_3300);
            assert!(compare(&entry, Some(&other)), "type {data_type}");
        }
    }

    #[test]
    fn every_byte_compare_differs_when_other_absent_or_wrong_kind() {
        for (data_type, compare) in COMPARE_BYTE_TABLE {
            let entry = byte_entry(*data_type, 0x44, 0x1122_3300);
            assert!(compare(&entry, None), "type {data_type}");
            let wrong = wrong_kind_entry(0x1122_3344);
            assert!(compare(&entry, Some(&wrong)), "type {data_type}");
        }
    }

    #[test]
    fn every_byte_compare_differs_when_receiver_type_differs() {
        for (data_type, compare) in COMPARE_BYTE_TABLE {
            let receiver = wrong_kind_entry(0x1122_3344);
            let other = byte_entry(*data_type, 0x44, 0x1122_3300);
            assert!(compare(&receiver, Some(&other)), "type {data_type}");
        }
    }

    // ---------- byte-range rows ----------

    const COMPARE_BYTES_TABLE: &[(u8, usize, CompareFn)] = &[
        (15, 24, ExtraData::differs_from_starting_position),
        (24, 20, ExtraData::differs_from_package_start_location),
        (104, 16, ExtraData::differs_from_radio_data),
    ];

    #[test]
    fn bytes_compare_table_covers_every_row() {
        assert_eq!(COMPARE_BYTES_TABLE.len(), 3);
        let mut types: Vec<u8> = COMPARE_BYTES_TABLE.iter().map(|e| e.0).collect();
        types.sort_unstable();
        types.dedup();
        assert_eq!(types, vec![15, 24, 104]);
        for (data_type, byte_count, _) in COMPARE_BYTES_TABLE {
            let dwords = vec![0u32; byte_count / 4];
            assert_eq!(range_entry(*data_type, &dwords).type_id(), *data_type);
        }
    }

    #[test]
    fn every_bytes_compare_matches_on_equal_range() {
        // Each range kind's modelled payload is exactly the
        // compared range, so a fully equal payload does not
        // differ; there are no modelled bytes outside the range.
        for (data_type, byte_count, compare) in COMPARE_BYTES_TABLE {
            let base = vec![0x1020_3040u32; byte_count / 4];
            let entry = range_entry(*data_type, &base);
            let other = range_entry(*data_type, &base);
            assert!(!compare(&entry, Some(&other)), "type {data_type}");
        }
    }

    #[test]
    fn every_bytes_compare_differs_on_first_and_last_byte_of_range() {
        for (data_type, byte_count, compare) in COMPARE_BYTES_TABLE {
            let dwords = byte_count / 4;
            let base = vec![0x1020_3040u32; dwords];
            let entry = range_entry(*data_type, &base);
            // First byte of the range (low bit of the first dword).
            let mut first = base.clone();
            first[0] ^= 0x01;
            let other = range_entry(*data_type, &first);
            assert!(compare(&entry, Some(&other)), "type {data_type} first");
            // Last byte of the range (high bit of the last dword).
            let mut last = base.clone();
            last[dwords - 1] ^= 0x8000_0000;
            let other = range_entry(*data_type, &last);
            assert!(compare(&entry, Some(&other)), "type {data_type} last");
            // A middle dword.
            let mut middle = base.clone();
            middle[dwords / 2] ^= 0x0000_0100;
            let other = range_entry(*data_type, &middle);
            assert!(compare(&entry, Some(&other)), "type {data_type} middle");
        }
    }

    #[test]
    fn every_bytes_compare_differs_when_other_absent_or_wrong_kind() {
        for (data_type, byte_count, compare) in COMPARE_BYTES_TABLE {
            let entry = range_entry(*data_type, &vec![0x1020_3040; byte_count / 4]);
            assert!(compare(&entry, None), "type {data_type}");
            let wrong = wrong_kind_entry(0x1020_3040);
            assert!(compare(&entry, Some(&wrong)), "type {data_type}");
        }
    }

    #[test]
    fn every_bytes_compare_differs_when_receiver_type_differs() {
        for (data_type, byte_count, compare) in COMPARE_BYTES_TABLE {
            let receiver = wrong_kind_entry(0x1020_3040);
            let other = range_entry(*data_type, &vec![0x1020_3040; byte_count / 4]);
            assert!(compare(&receiver, Some(&other)), "type {data_type}");
        }
    }

    // ---------- direct rows ----------

    const DIRECT_COMPARE_SL4_TABLE: &[(u8, CompareFn)] = &[
        (68, ExtraData::differs_from_x_target),
        (103, ExtraData::differs_from_emittance_source),
        (99, ExtraData::differs_from_multi_bound_ref),
    ];

    #[test]
    fn direct_compare_sl4_table_covers_every_row() {
        assert_eq!(DIRECT_COMPARE_SL4_TABLE.len(), 3);
        let mut types: Vec<u8> = DIRECT_COMPARE_SL4_TABLE.iter().map(|e| e.0).collect();
        types.sort_unstable();
        types.dedup();
        assert_eq!(types, vec![68, 99, 103]);
        for (data_type, _) in DIRECT_COMPARE_SL4_TABLE {
            assert_eq!(direct_entry(*data_type, 0).type_id(), *data_type);
        }
    }

    #[test]
    fn every_direct_compare_sl4_matches_on_equal_payload() {
        for (data_type, compare) in DIRECT_COMPARE_SL4_TABLE {
            let entry = direct_entry(*data_type, 0xCAFE_BABE);
            let other = direct_entry(*data_type, 0xCAFE_BABE);
            assert!(!compare(&entry, Some(&other)), "type {data_type}");
        }
    }

    #[test]
    fn every_direct_compare_sl4_differs_on_unequal_payload() {
        for (data_type, compare) in DIRECT_COMPARE_SL4_TABLE {
            let entry = direct_entry(*data_type, 0xCAFE_BABE);
            let other = direct_entry(*data_type, 0xCAFE_BABF);
            assert!(compare(&entry, Some(&other)), "type {data_type}");
        }
    }

    #[test]
    fn every_direct_compare_sl4_differs_when_cast_fails() {
        for (data_type, compare) in DIRECT_COMPARE_SL4_TABLE {
            let entry = direct_entry(*data_type, 0xCAFE_BABE);
            assert!(compare(&entry, None), "type {data_type}");
            let wrong = wrong_kind_entry(0xCAFE_BABE);
            assert!(compare(&entry, Some(&wrong)), "type {data_type}");
        }
    }

    #[test]
    fn every_direct_compare_sl4_ignores_receiver_type() {
        // The direct family has NO base comparison: a receiver of
        // a different type whose payload dword equals the kind
        // entry's does NOT differ. An implementation with a base
        // step reports a difference here and fails. The receiver is
        // planted as a non-kind entry that carries a payload dword
        // (type byte 32).
        for (data_type, compare) in DIRECT_COMPARE_SL4_TABLE {
            let receiver =
                ExtraData::ExtraDataValue20(ExtraDataValue20::new(0xCAFE_BABE_u32 as i32));
            let other = direct_entry(*data_type, 0xCAFE_BABE);
            assert!(!compare(&receiver, Some(&other)), "type {data_type}");
            let other2 = direct_entry(*data_type, 0xCAFE_BABF);
            assert!(compare(&receiver, Some(&other2)), "type {data_type}");
        }
    }

    // ---------- new pins for this re-home ----------

    #[test]
    fn range_compare_is_bit_exact_not_float() {
        // The range comparison is over bytes, not floats: two
        // entries differing only in a float field's zero sign
        // differ (a float comparison would call +0.0 and -0.0
        // equal and fail), and two entries carrying the identical
        // NaN bit pattern do not differ (a float comparison would
        // call NaN unequal to itself and fail).
        for (data_type, byte_count, compare) in COMPARE_BYTES_TABLE {
            let dwords = byte_count / 4;
            // Zero-sign: the first float field sits in dword 1
            // for the package-start-location kind (dword 0 is its
            // form reference) and in dword 0 for the starting
            // position kind; for the timed-value kind dword 0 is a
            // plain word whose sign-bit pattern plays the same
            // bit-exactness role.
            let zero_idx = if *data_type == 24 { 1 } else { 0 };
            let mut pos_zero = vec![0x1020_3040u32; dwords];
            pos_zero[zero_idx] = 0x0000_0000;
            let mut neg_zero = pos_zero.clone();
            neg_zero[zero_idx] = 0x8000_0000;
            let entry = range_entry(*data_type, &pos_zero);
            let other = range_entry(*data_type, &neg_zero);
            assert!(compare(&entry, Some(&other)), "type {data_type} zero sign");
            // Identical NaN pattern in the same field.
            let mut nan_a = vec![0x1020_3040u32; dwords];
            nan_a[zero_idx] = 0x7FC0_0000;
            let nan_b = nan_a.clone();
            let entry = range_entry(*data_type, &nan_a);
            let other = range_entry(*data_type, &nan_b);
            assert!(!compare(&entry, Some(&other)), "type {data_type} NaN pattern");
        }
    }

    #[test]
    fn byte_range_projection_covers_exactly_the_three_range_variants() {
        // Starting position: rotation bits then position bits,
        // little-endian, in entry order.
        let entry = range_entry(15, &[0x0000_0001, 0x0000_0002, 0x0000_0003, 0x0000_0004, 0x0000_0005, 0x0000_0006]);
        let bytes = entry.payload_byte_range(0xC, 24).expect("range");
        assert_eq!(bytes.len(), 24);
        assert_eq!(&bytes[0..4], &0x0000_0001u32.to_le_bytes());
        assert_eq!(&bytes[20..24], &0x0000_0006u32.to_le_bytes());
        // A shorter count truncates from the front of the range.
        assert_eq!(entry.payload_byte_range(0xC, 4).map(|b| b.len()), Some(4));
        // Package start location: form reference, position bits,
        // then the angle bits.
        let entry = range_entry(24, &[0x0A0B_0C0D, 0x0000_0002, 0x0000_0003, 0x0000_0004, 0x0000_0005]);
        let bytes = entry.payload_byte_range(0xC, 20).expect("range");
        assert_eq!(bytes.len(), 20);
        assert_eq!(&bytes[0..4], &0x0A0B_0C0Du32.to_le_bytes());
        assert_eq!(&bytes[16..20], &0x0000_0005u32.to_le_bytes());
        // Radio data (timed value): the four words in index order.
        let entry = range_entry(104, &[0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444]);
        let bytes = entry.payload_byte_range(0xC, 16).expect("range");
        assert_eq!(bytes.len(), 16);
        assert_eq!(&bytes[0..4], &0x1111_1111u32.to_le_bytes());
        assert_eq!(&bytes[12..16], &0x4444_4444u32.to_le_bytes());
        // No other variant is armed, and neither are counts past
        // a variant's width or other offsets.
        let other = wrong_kind_entry(0x1020_3040);
        assert_eq!(other.payload_byte_range(0xC, 16), None);
        let entry = range_entry(15, &[0; 6]);
        assert_eq!(entry.payload_byte_range(0xC, 25), None);
        assert_eq!(entry.payload_byte_range(0x10, 24), None);
        // The range kinds are NOT armed through the single-byte
        // projection.
        for (data_type, byte_count, _) in COMPARE_BYTES_TABLE {
            let entry = range_entry(*data_type, &vec![0x1020_3040; byte_count / 4]);
            assert_eq!(entry.payload_byte_at(0xC), None, "type {data_type}");
        }
    }
}

#[cfg(test)]
mod sl5_rehome_tests {
    use super::*;

    /// The member-allocating rows: decimal type byte paired with
    /// its constructor.
    const MEMBER_CTOR_TABLE: &[(u8, fn() -> ExtraData)] = &[
        (29, ExtraData::new_for_type_29),
        (53, ExtraData::new_for_type_53),
        (27, ExtraData::new_for_type_27),
        (94, ExtraData::new_for_type_94),
        (115, ExtraData::new_for_type_115),
    ];

    /// The container rows: decimal type byte paired with its
    /// constructor.
    const CONTAINER_CTOR_TABLE: &[(u8, fn() -> ExtraData)] = &[
        (120, ExtraData::new_for_type_120),
        (121, ExtraData::new_for_type_121),
    ];

    #[test]
    fn member_and_container_ctor_tables_cover_every_row() {
        assert_eq!(MEMBER_CTOR_TABLE.len(), 5);
        assert_eq!(CONTAINER_CTOR_TABLE.len(), 2);
        // The type bytes are pairwise distinct across both
        // tables. Type 120 is a different type from the
        // byte-argument type 78; confusing the decimal byte with
        // its hexadecimal spelling fails here.
        let mut types: Vec<u8> = MEMBER_CTOR_TABLE.iter().map(|e| e.0).collect();
        types.extend(CONTAINER_CTOR_TABLE.iter().map(|e| e.0));
        for (i, a) in types.iter().enumerate() {
            for b in types.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
        assert!(!types.contains(&78));
    }

    #[test]
    fn every_member_ctor_builds_single_dword_entry() {
        // The member-allocating constructors are split by
        // representation. The dword row (94) holds the member
        // pointer represented as 0 in the payload dword. The
        // list rows (29, 53, 27, 115) hold the allocated member
        // list inline, built empty.
        for &(data_type, ctor) in MEMBER_CTOR_TABLE {
            let entry = ctor();
            assert_eq!(entry.type_id(), data_type, "type {data_type}");
            match data_type {
                94 => {
                    assert_eq!(entry.payload_dword_at(0xC), Some(0), "type {data_type}");
                }
                53 => match &entry {
                    ExtraData::ExtraPlayerCrimeList(v) => assert!(v.items.is_empty()),
                    _ => panic!("type 53 must build the crime-list variant"),
                },
                29 => match &entry {
                    ExtraData::ExtraFollower(v) => assert!(v.followers.is_empty()),
                    _ => panic!("type 29 must build the follower variant"),
                },
                27 => match &entry {
                    ExtraData::ExtraRunOncePacks(v) => assert!(v.packs.is_empty()),
                    _ => panic!("type 27 must build the run-once-packs variant"),
                },
                115 => match &entry {
                    ExtraData::ExtraSayTopicInfoOnceADay(v) => assert!(v.pairs.is_empty()),
                    _ => panic!("type 115 must build the say-topic variant"),
                },
                _ => panic!("unexpected member type {data_type}"),
            }
        }
    }

    #[test]
    fn every_container_ctor_builds_empty_head_entry() {
        // The container constructors hold the container head,
        // payload dword 0, as the null handle: type 121 as the
        // represented 0, type 120 as an empty held array.
        // Swapping types 120 and 121 fails the type-byte check.
        for &(data_type, ctor) in CONTAINER_CTOR_TABLE {
            let entry = ctor();
            assert_eq!(entry.type_id(), data_type, "type {data_type}");
            match data_type {
                120 => match &entry {
                    ExtraData::ExtraDataValue78(v) => assert!(v.slots.is_empty()),
                    _ => panic!("type 120 must build the array variant"),
                },
                _ => assert_eq!(entry.payload_dword_at(0xC), Some(0), "type {data_type}"),
            }
        }
        assert_ne!(
            ExtraData::new_for_type_120().type_id(),
            ExtraData::new_for_type_121().type_id()
        );
    }

    #[test]
    fn member_ctor_names_are_keyed_by_decimal_type_byte() {
        // Constructor names carry the decimal type byte, while
        // most variant names carry the hexadecimal byte. Each
        // constructor must build the variant of its own decimal
        // type byte, not the variant whose name matches the
        // decimal number.
        let e29 = ExtraData::new_for_type_29();
        assert!(matches!(e29, ExtraData::ExtraFollower(_)));
        assert!(!matches!(e29, ExtraData::ExtraDataValue29(_)));
        assert_eq!(e29.type_id(), 29);
        let e53 = ExtraData::new_for_type_53();
        assert!(matches!(e53, ExtraData::ExtraPlayerCrimeList(_)));
        assert!(!matches!(e53, ExtraData::ExtraIntValue23(_)));
        assert_eq!(e53.type_id(), 53);
        let e27 = ExtraData::new_for_type_27();
        assert!(matches!(e27, ExtraData::ExtraRunOncePacks(_)));
        assert_eq!(e27.type_id(), 27);
        let e94 = ExtraData::new_for_type_94();
        assert!(matches!(e94, ExtraData::ExtraDataValue5E(_)));
        assert_eq!(e94.type_id(), 94);
        let e115 = ExtraData::new_for_type_115();
        assert!(matches!(e115, ExtraData::ExtraSayTopicInfoOnceADay(_)));
        assert_eq!(e115.type_id(), 115);
        let e120 = ExtraData::new_for_type_120();
        assert!(matches!(e120, ExtraData::ExtraDataValue78(_)));
        assert!(!matches!(e120, ExtraData::ExtraByteData(_)));
        assert_eq!(e120.type_id(), 120);
        let e121 = ExtraData::new_for_type_121();
        assert!(matches!(e121, ExtraData::ExtraRoom(_)));
        assert_eq!(e121.type_id(), 121);
    }

    #[test]
    fn member_alloc_list_entries_hold_no_pointer_dword() {
        // The two representations stay apart: the list rows
        // claim no pointer dword through the dword projection,
        // and their typed getters return the empty collection;
        // the dword rows read back the represented pointer, 0.
        for &(data_type, ctor) in MEMBER_CTOR_TABLE {
            let entry = ctor();
            match data_type {
                29 | 53 | 27 | 115 => {
                    assert_eq!(entry.payload_dword_at(0xC), None, "type {data_type}");
                }
                94 => {
                    assert_eq!(entry.payload_dword_at(0xC), Some(0), "type {data_type}");
                }
                _ => panic!("unexpected member type {data_type}"),
            }
        }
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_29());
        assert!(list.get_extra_follower().expect("follower").followers.is_empty());
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_27());
        assert!(list.get_extra_run_once_packs().expect("packs").packs.is_empty());
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_115());
        assert!(list
            .get_extra_say_topic_info_once_a_day()
            .expect("pairs")
            .pairs
            .is_empty());
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_53());
        assert!(list
            .get_extra_player_crime_list()
            .expect("items")
            .items
            .is_empty());
    }
}

#[cfg(test)]
mod sl6_rehome_tests {
    use super::*;

    /// Plant a type 15 entry whose six payload dwords are the
    /// given bit patterns: the first three are the rotation
    /// triple, the last three the position triple.
    fn starting_position_entry(dwords: [u32; 6]) -> ExtraData {
        ExtraData::ExtraStartingPosition(ExtraStartingPosition::new(
            [
                f32::from_bits(dwords[0]),
                f32::from_bits(dwords[1]),
                f32::from_bits(dwords[2]),
            ],
            [
                f32::from_bits(dwords[3]),
                f32::from_bits(dwords[4]),
                f32::from_bits(dwords[5]),
            ],
        ))
    }

    /// The six payload dwords of the list's type 15 entry, in
    /// entry order (rotation triple, then position triple).
    fn starting_position_dwords(list: &ExtraDataList) -> [u32; 6] {
        let entry = list.get_extra_starting_position().expect("type 15 entry");
        [
            entry.rotation[0].to_bits(),
            entry.rotation[1].to_bits(),
            entry.rotation[2].to_bits(),
            entry.position[0].to_bits(),
            entry.position[1].to_bits(),
            entry.position[2].to_bits(),
        ]
    }

    #[test]
    fn triple_window_reads_the_planted_window_of_each_row() {
        let mut list = ExtraDataList::new();
        list.add(starting_position_entry([10, 11, 12, 13, 14, 15]));
        // The two get rows read different windows of the same
        // entry; distinct planted values separate a swapped
        // window from the correct one.
        assert_eq!(list.triple_window_for_type_15_at_dword_0(0), [10, 11, 12]);
        assert_eq!(list.triple_window_for_type_15_at_dword_3(0), [13, 14, 15]);
        // A read does not change the entry.
        assert_eq!(starting_position_dwords(&list), [10, 11, 12, 13, 14, 15]);
    }

    #[test]
    fn triple_window_set_stores_only_its_window_and_returns_the_value() {
        let mut list = ExtraDataList::new();
        list.add(starting_position_entry([1, 2, 3, 4, 5, 6]));
        assert_eq!(
            list.set_triple_window_for_type_15_at_dword_3(0, [70, 80, 90]),
            [70, 80, 90]
        );
        assert_eq!(starting_position_dwords(&list), [1, 2, 3, 70, 80, 90]);
        assert_eq!(
            list.set_triple_window_for_type_15_at_dword_0(0, [7, 8, 9]),
            [7, 8, 9]
        );
        assert_eq!(starting_position_dwords(&list), [7, 8, 9, 70, 80, 90]);
    }

    #[test]
    fn triple_window_get_or_create_makes_a_zeroed_type_15_entry() {
        let mut list = ExtraDataList::new();
        // Absent, the entry is created. The values a creation
        // copies live on the reference object, outside this
        // model, so the window reads back zeroed (a disclosed
        // modelling); the entry itself is created with all six
        // dwords zero.
        assert_eq!(list.triple_window_for_type_15_at_dword_0(0x1234), [0, 0, 0]);
        let entry = list.get_by_type(0x0F).expect("type 15 entry");
        assert_eq!(entry.type_id(), 15);
        assert_eq!(starting_position_dwords(&list), [0, 0, 0, 0, 0, 0]);
        // A set on the created entry lands normally.
        assert_eq!(
            list.set_triple_window_for_type_15_at_dword_3(0x1234, [31, 32, 33]),
            [31, 32, 33]
        );
        assert_eq!(list.triple_window_for_type_15_at_dword_3(0x1234), [31, 32, 33]);
        assert_eq!(list.triple_window_for_type_15_at_dword_0(0x1234), [0, 0, 0]);
    }

    #[test]
    fn triple_window_create_births_both_windows_zero_and_lands_at_tail() {
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_3());
        // A window-3 get on an absent type 15 entry creates it.
        assert_eq!(list.triple_window_for_type_15_at_dword_3(0x5678), [0, 0, 0]);
        // The created entry lands at the tail, behind the
        // pre-existing entry, and both of its windows are zero.
        assert_eq!(list.entries().len(), 2);
        assert_eq!(list.entries()[0].type_id(), 3);
        assert_eq!(list.entries()[1].type_id(), 15);
        assert_eq!(list.triple_window_for_type_15_at_dword_0(0x5678), [0, 0, 0]);
        assert_eq!(starting_position_dwords(&list), [0, 0, 0, 0, 0, 0]);
    }
}

#[cfg(test)]
mod rehome_bespoke_xd_tests {
    use super::*;

    /// Entry type bytes in list order (head first).
    fn entry_types(list: &ExtraDataList) -> Vec<u8> {
        list.entries().iter().map(|e| e.type_id()).collect()
    }

    #[test]
    fn base_differs_reports_type_byte_difference() {
        let entry = ExtraData::new_for_type_26(0);
        // A missing other entry differs.
        assert!(entry.base_differs(None));
        // Same type byte: no difference, the payload is not read.
        assert!(!entry.base_differs(Some(&ExtraData::new_for_type_26(99))));
        // A different type byte differs.
        assert!(entry.base_differs(Some(&ExtraData::new_for_type_12(0))));
    }

    #[test]
    fn has_entry_for_type_128_follows_lookup() {
        let mut list = ExtraDataList::new();
        assert!(!list.has_entry_for_type_128());
        list.add(ExtraData::new_for_type_128());
        assert!(list.has_entry_for_type_128());
        // Another type alone does not make it true.
        let mut other = ExtraDataList::new();
        other.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()));
        assert!(!other.has_entry_for_type_128());
    }

    #[test]
    fn clear_field_for_type_13_at_dword_1_only_touches_that_dword() {
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraScript(ExtraScript::new(11, 22)));
        list.clear_field_for_type_13_at_dword_1();
        let entry = list.get_by_type(13).unwrap();
        assert_eq!(entry.payload_dword_at(0xC), Some(11));
        assert_eq!(entry.payload_dword_at(0x10), Some(0));
        // Absent: nothing happens.
        let mut empty = ExtraDataList::new();
        empty.clear_field_for_type_13_at_dword_1();
        assert!(empty.get_by_type(13).is_none());
    }

    #[test]
    fn field_for_type_113_defaults_to_zero() {
        let mut list = ExtraDataList::new();
        assert_eq!(list.field_for_type_113_at_dword_0(), 0);
        list.add(ExtraData::ExtraOcclusionPlane(ExtraOcclusionPlane::new(0xABCD)));
        assert_eq!(list.field_for_type_113_at_dword_0(), 0xABCD);
    }

    #[test]
    fn word_for_type_36_defaults_to_one_and_reads_signed_word() {
        let mut list = ExtraDataList::new();
        assert_eq!(list.word_for_type_36_at_word_0(), 1);
        list.add(ExtraData::ExtraCount(ExtraCount::new(-2)));
        assert_eq!(list.word_for_type_36_at_word_0(), -2);
        let mut other = ExtraDataList::new();
        other.add(ExtraData::ExtraCount(ExtraCount::new(5)));
        assert_eq!(other.word_for_type_36_at_word_0(), 5);
    }

    #[test]
    fn byte_for_type_14_defaults_to_one() {
        let mut list = ExtraDataList::new();
        assert_eq!(list.byte_for_type_14_at_byte_0_or_one(), 1);
        list.add(ExtraData::ExtraIntValue0E(ExtraIntValue0E::new(0x1234_5600)));
        assert_eq!(list.byte_for_type_14_at_byte_0_or_one(), 0);
        let mut low = ExtraDataList::new();
        low.add(ExtraData::ExtraIntValue0E(ExtraIntValue0E::new(0x1234_5678)));
        assert_eq!(low.byte_for_type_14_at_byte_0_or_one(), 0x78);
    }

    #[test]
    fn mask_matches_type_14_payload_byte_tests_the_stored_byte() {
        let mut list = ExtraDataList::new();
        // With no entry, the mask is tested against the constant 1,
        // so odd masks are true and even masks are false.
        assert!(list.mask_matches_type_14_payload_byte(0xFF));
        assert!(list.mask_matches_type_14_payload_byte(1));
        assert!(!list.mask_matches_type_14_payload_byte(0xFE));
        assert!(!list.mask_matches_type_14_payload_byte(0));
        list.add(ExtraData::ExtraIntValue0E(ExtraIntValue0E::new(0x12)));
        assert!(list.mask_matches_type_14_payload_byte(0x02));
        assert!(!list.mask_matches_type_14_payload_byte(0xED));
        assert!(!list.mask_matches_type_14_payload_byte(0));
    }

    #[test]
    fn key_present_in_type_29_linked_list_walks_the_keys() {
        let mut list = ExtraDataList::new();
        assert!(!list.key_present_in_type_29_linked_list(3));
        list.add(ExtraData::ExtraFollower(ExtraFollower::new(vec![])));
        assert!(!list.key_present_in_type_29_linked_list(3));
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraFollower(ExtraFollower::new(vec![3, 0, 7])));
        assert!(list.key_present_in_type_29_linked_list(3));
        assert!(list.key_present_in_type_29_linked_list(0));
        assert!(list.key_present_in_type_29_linked_list(7));
        assert!(!list.key_present_in_type_29_linked_list(4));
    }

    #[test]
    fn remove_effect_types_for_flag_source_removes_in_order_and_gates_type_18() {
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraSavedAnimation(ExtraSavedAnimation::new(0)));
        list.add(ExtraData::ExtraSavedHavokData(ExtraSavedHavokData::new(0)));
        list.add(ExtraData::ExtraLastFinishedSequence(ExtraLastFinishedSequence::new(
            String::new(),
        )));
        list.add(ExtraData::ExtraDataValue12(ExtraDataValue12::new(0)));
        list.add(ExtraData::ExtraRagDollData(ExtraRagDollData::new(0)));
        list.remove_effect_types_for_flag_source(0x0000_0001);
        assert!(list.get_by_type(66).is_none());
        assert!(list.get_by_type(61).is_none());
        assert!(list.get_by_type(65).is_none());
        assert!(list.get_by_type(18).is_some());
        assert!(list.get_by_type(20).is_some());
        list.remove_effect_types_for_flag_source(0x8000_0000);
        assert!(list.get_by_type(18).is_none());
        assert!(list.get_by_type(20).is_some());
    }

    #[test]
    fn flag_bit_0_for_type_55_reads_lowest_bit_of_byte_4() {
        let mut list = ExtraDataList::new();
        assert_eq!(list.flag_bit_0_for_type_55(), 0);
        list.add(ExtraData::ExtraEnableParentRef(ExtraEnableParentRef {
            reference: 0,
            flags: 0xFE,
        }));
        assert_eq!(list.flag_bit_0_for_type_55(), 0);
        let mut set = ExtraDataList::new();
        set.add(ExtraData::ExtraEnableParentRef(ExtraEnableParentRef {
            reference: 0,
            flags: 0x03,
        }));
        assert_eq!(set.flag_bit_0_for_type_55(), 1);
    }

    #[test]
    fn clear_field_for_type_26_requires_a_match() {
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraValue(ExtraValue::new(42)));
        list.clear_field_for_type_26_at_dword_0_if_matches(41);
        assert_eq!(list.field_for_type_26_at_dword_0(), 42);
        list.clear_field_for_type_26_at_dword_0_if_matches(42);
        assert_eq!(list.field_for_type_26_at_dword_0(), 0);
        // Absent: nothing happens.
        let mut empty = ExtraDataList::new();
        empty.clear_field_for_type_26_at_dword_0_if_matches(0);
        assert!(empty.get_by_type(26).is_none());
    }

    #[test]
    fn set_float_for_type_84_writes_dword_2_and_returns_entry() {
        let mut list = ExtraDataList::new();
        assert!(list
            .set_float_for_type_84_at_dword_2_returning_entry(2.5)
            .is_none());
        list.add(ExtraData::ExtraFloatValue54(ExtraFloatValue54::new(0.0)));
        {
            let entry = list
                .set_float_for_type_84_at_dword_2_returning_entry(2.5)
                .unwrap();
            assert_eq!(entry.payload_float_at(0x14), Some(2.5));
        }
        assert_eq!(list.float_for_type_84_at_dword_2(), 2.5);
    }

    #[test]
    fn remove_type_23_if_enabled_else_type_22_picks_by_flag() {
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_22());
        list.add(ExtraData::new_for_type_23());
        list.remove_type_23_if_enabled_else_type_22(true);
        // Enabled: only type 23 is gone, type 22 stays.
        assert_eq!(entry_types(&list), vec![22]);
        list.remove_type_23_if_enabled_else_type_22(false);
        assert_eq!(entry_types(&list), Vec::<u8>::new());
        // Neither type present: nothing happens.
        let mut empty = ExtraDataList::new();
        empty.remove_type_23_if_enabled_else_type_22(true);
        empty.remove_type_23_if_enabled_else_type_22(false);
        assert_eq!(entry_types(&empty), Vec::<u8>::new());
        // Ungated removal: an entry whose presence bit is clear is
        // still unlinked (a gated removal would leave it in place).
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_22());
        list.mark_type(22, false);
        list.remove_type_23_if_enabled_else_type_22(false);
        assert_eq!(entry_types(&list), Vec::<u8>::new());
        // Ungated removal: a presence bit set with no entry behind
        // it is still cleared by the call.
        let mut list = ExtraDataList::new();
        list.mark_type(23, true);
        assert!(list.has_type(23));
        list.remove_type_23_if_enabled_else_type_22(true);
        assert!(!list.has_type(23));
    }

    #[test]
    fn is_worn_reads_the_presence_bitmap() {
        // Type 23 only: true for both designations.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_23());
        assert!(list.is_worn(true));
        assert!(list.is_worn(false));
        // Type 22 only: false for the left designation, true otherwise.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_22());
        assert!(!list.is_worn(true));
        assert!(list.is_worn(false));
        // Neither type: false for both.
        let list = ExtraDataList::new();
        assert!(!list.is_worn(true));
        assert!(!list.is_worn(false));
        // Neighbouring types 21 and 24 set neither worn bit.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraIntValue15(ExtraIntValue15::new(0)));
        list.add(ExtraData::new_for_type_24());
        assert!(!list.is_worn(true));
        assert!(!list.is_worn(false));
        // The bitmap is read directly, not the chain: an entry whose
        // presence bit is clear does not count as worn.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_22());
        list.mark_type(22, false);
        assert!(!list.is_worn(false));
        // And a set presence bit counts even with no entry behind it.
        let mut list = ExtraDataList::new();
        list.mark_type(23, true);
        assert!(list.is_worn(true));
    }

    #[test]
    fn set_bit_0_for_type_55_touches_only_the_lowest_bit() {
        let mut list = ExtraDataList::new();
        list.set_bit_0_for_type_55_at_byte_4(true);
        assert!(list.get_by_type(55).is_none());
        list.add(ExtraData::ExtraEnableParentRef(ExtraEnableParentRef {
            reference: 0x1122_3300,
            flags: 0xFE,
        }));
        list.set_bit_0_for_type_55_at_byte_4(true);
        let entry = list.get_by_type(55).unwrap();
        assert_eq!(entry.payload_byte_at(0x10), Some(0xFF));
        assert_eq!(entry.payload_dword_at(0xC), Some(0x1122_3300));
        list.set_bit_0_for_type_55_at_byte_4(false);
        assert_eq!(list.get_by_type(55).unwrap().payload_byte_at(0x10), Some(0xFE));
    }

    #[test]
    fn byte_for_type_74_defaults_to_ff() {
        let mut list = ExtraDataList::new();
        assert_eq!(list.byte_for_type_74_at_byte_0_or_ff(), 0xFF);
        list.add(ExtraData::ExtraByteValue4A(ExtraByteValue4A::new(0xDD)));
        assert_eq!(list.byte_for_type_74_at_byte_0_or_ff(), 0xDD);
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraByteValue4A(ExtraByteValue4A::new(0x00)));
        assert_eq!(list.byte_for_type_74_at_byte_0_or_ff(), 0x00);
    }

    #[test]
    fn field_address_for_type_58_points_at_payload_dword_0() {
        let mut list = ExtraDataList::new();
        assert!(list.field_address_for_type_58_at_dword_0().is_none());
        list.add(ExtraData::ExtraDataValue3A(ExtraDataValue3A::new(0xCAFE)));
        assert_eq!(list.field_address_for_type_58_at_dword_0(), Some(&0xCAFE));
    }
}

#[cfg(test)]
mod rehome_bespoke4_xd_tests {
    use super::*;

    /// Plant a type 14 entry holding the two payload dwords.
    fn type_14_entry(value: u32, field_10: u32) -> ExtraData {
        ExtraData::ExtraIntValue0E(ExtraIntValue0E { value, field_10 })
    }

    #[test]
    fn state_outputs_for_type_30_default_then_follow_entry_state() {
        let mut list = ExtraDataList::new();
        let (mut out_float, mut out_code) = (0.0, -99);
        list.state_outputs_for_type_30(&mut out_float, &mut out_code);
        assert_eq!(out_float, 1.0);
        assert_eq!(out_code, 0);
        list.add(ExtraData::ExtraDataValue1E(ExtraDataValue1E::new(1)));
        list.state_outputs_for_type_30(&mut out_float, &mut out_code);
        assert_eq!(out_float, 0.5);
        assert_eq!(out_code, -1);
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue1E(ExtraDataValue1E::new(4)));
        list.state_outputs_for_type_30(&mut out_float, &mut out_code);
        assert_eq!(out_float, 1.0);
        assert_eq!(out_code, 0);
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue1E(ExtraDataValue1E::new(0)));
        list.state_outputs_for_type_30(&mut out_float, &mut out_code);
        assert_eq!(out_float, 0.25);
        assert_eq!(out_code, 1);
    }

    #[test]
    fn set_byte_for_type_14_stores_creates_and_removes() {
        // Absent with value 1: nothing happens.
        let mut list = ExtraDataList::new();
        list.set_byte_for_type_14(1);
        assert!(list.get_by_type(14).is_none());
        // Absent with any other value: construct and store.
        list.set_byte_for_type_14(0x42);
        assert_eq!(list.get_by_type(14).unwrap().payload_byte_at(0xC), Some(0x42));
        // Present: store in place (dword 1 is 0, but the value
        // is not 1, so no removal).
        list.set_byte_for_type_14(0x07);
        assert_eq!(list.get_by_type(14).unwrap().payload_byte_at(0xC), Some(0x07));
        // Value 1 with dword 1 equal to 0: remove.
        list.set_byte_for_type_14(1);
        assert!(list.get_by_type(14).is_none());
        // Value 1 with dword 1 nonzero: store, and the store
        // touches only the low byte of the first payload word.
        let mut list = ExtraDataList::new();
        list.add(type_14_entry(0x1234_5609, 0x55));
        list.set_byte_for_type_14(1);
        let entry = list.get_by_type(14).unwrap();
        assert_eq!(entry.payload_dword_at(0xC), Some(0x1234_5601));
        assert_eq!(entry.payload_dword_at(0x10), Some(0x55));
    }

    #[test]
    fn add_bits_to_byte_for_type_14_ors_with_default_one() {
        // Absent: the current byte is 1, so setting an even
        // bit constructs an entry holding 1 | bits.
        let mut list = ExtraDataList::new();
        list.add_bits_to_byte_for_type_14(0x40);
        assert_eq!(list.get_by_type(14).unwrap().payload_byte_at(0xC), Some(0x41));
        // Absent and the result stays 1: nothing happens.
        let mut list = ExtraDataList::new();
        list.add_bits_to_byte_for_type_14(0x01);
        assert!(list.get_by_type(14).is_none());
        // Present, result 1 and dword 1 equal to 0: remove.
        let mut list = ExtraDataList::new();
        list.add(type_14_entry(0x00, 0x00));
        list.add_bits_to_byte_for_type_14(0x01);
        assert!(list.get_by_type(14).is_none());
        // Dword 1 nonzero: store.
        let mut list = ExtraDataList::new();
        list.add(type_14_entry(0x00, 0x77));
        list.add_bits_to_byte_for_type_14(0x01);
        assert_eq!(list.get_by_type(14).unwrap().payload_byte_at(0xC), Some(0x01));
    }

    #[test]
    fn clear_bits_from_byte_for_type_14_ands_with_default_one() {
        // Absent: the current byte is 1, so clearing bit 0
        // constructs an entry holding 0.
        let mut list = ExtraDataList::new();
        list.clear_bits_from_byte_for_type_14(0x01);
        assert_eq!(list.get_by_type(14).unwrap().payload_byte_at(0xC), Some(0x00));
        // Absent and the result stays 1: nothing happens.
        let mut list = ExtraDataList::new();
        list.clear_bits_from_byte_for_type_14(0xFE);
        assert!(list.get_by_type(14).is_none());
        // Present, result 1 and dword 1 equal to 0: remove.
        let mut list = ExtraDataList::new();
        list.add(type_14_entry(0x03, 0x00));
        list.clear_bits_from_byte_for_type_14(0x02);
        assert!(list.get_by_type(14).is_none());
        // Otherwise store.
        let mut list = ExtraDataList::new();
        list.add(type_14_entry(0xFF, 0x00));
        list.clear_bits_from_byte_for_type_14(0x0F);
        assert_eq!(list.get_by_type(14).unwrap().payload_byte_at(0xC), Some(0xF0));
    }

    #[test]
    fn set_dword_at_1_for_type_14_stores_creates_and_removes() {
        // Absent with value 0: nothing happens.
        let mut list = ExtraDataList::new();
        list.set_dword_at_1_for_type_14(0);
        assert!(list.get_by_type(14).is_none());
        // Absent with a nonzero value: construct and store,
        // leaving the first payload word at its created value.
        list.set_dword_at_1_for_type_14(0x1234);
        let entry = list.get_by_type(14).unwrap();
        assert_eq!(entry.payload_dword_at(0x10), Some(0x1234));
        assert_eq!(entry.payload_dword_at(0xC), Some(1));
        // Byte 0 equal to 1 and value 0: remove.
        list.set_byte_for_type_14(0x05);
        list.set_dword_at_1_for_type_14(9);
        list.set_byte_for_type_14(1);
        list.set_dword_at_1_for_type_14(0);
        assert!(list.get_by_type(14).is_none());
        // Byte 0 not equal to 1: store 0, touching only the
        // second payload word.
        let mut list = ExtraDataList::new();
        list.add(type_14_entry(0x02, 0x99));
        list.set_dword_at_1_for_type_14(0);
        let entry = list.get_by_type(14).unwrap();
        assert_eq!(entry.payload_dword_at(0x10), Some(0));
        assert_eq!(entry.payload_dword_at(0xC), Some(0x02));
    }
}

#[cfg(test)]
mod health_percentage_setter_tests {
    use super::*;

    fn index_of_type(list: &ExtraDataList, type_id: u8) -> Option<usize> {
        list.entries().iter().position(|e| e.type_id() == type_id)
    }

    fn count_of_type(list: &ExtraDataList, type_id: u8) -> usize {
        list.entries().iter().filter(|e| e.type_id() == type_id).count()
    }

    #[test]
    fn set_health_percentage_stores_or_creates_when_absent() {
        // Absent on an empty list: the entry is created and the
        // value reads back through both getter seams.
        let mut list = ExtraDataList::new();
        assert!(!list.has_type(0x25));
        list.set_health_percentage(2.5);
        assert!(list.has_type(0x25));
        assert_eq!(list.get_extra_health_percentage().map(|h| h.health), Some(2.5));
        assert_eq!(list.float_for_type_37_at_dword_0(), 2.5);
        assert_eq!(count_of_type(&list, 0x25), 1);

        // Present: a second call overwrites in place; the total
        // entry count is unchanged and no duplicate is created.
        let total_before = list.count();
        list.set_health_percentage(-0.25);
        assert_eq!(list.count(), total_before);
        assert_eq!(count_of_type(&list, 0x25), 1);
        assert_eq!(list.get_extra_health_percentage().map(|h| h.health), Some(-0.25));
        assert_eq!(list.float_for_type_37_at_dword_0(), -0.25);

        // Create-on-absent lands at the tail: with another entry
        // already present, the created entry is the last one.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_36(7));
        list.set_health_percentage(0.5);
        assert_eq!(list.entries().last().map(|e| e.type_id()), Some(0x25));
        assert_eq!(index_of_type(&list, 0x25), Some(list.entries().len() - 1));

        // Present-branch position preservation: an entry that is
        // not last keeps its index when the setter overwrites it
        // (a recreate-on-present would move it to the tail).
        let mut list = ExtraDataList::new();
        list.add(ExtraData::new_for_type_36(1));
        list.add(ExtraData::new_for_type_37(9.0));
        list.add(ExtraData::new_for_type_38(3));
        assert_eq!(index_of_type(&list, 0x25), Some(1));
        let total_before = list.count();
        list.set_health_percentage(3.25);
        assert_eq!(index_of_type(&list, 0x25), Some(1));
        assert_eq!(list.count(), total_before);
        assert_eq!(count_of_type(&list, 0x25), 1);
        assert_eq!(list.get_extra_health_percentage().map(|h| h.health), Some(3.25));
    }
}

#[cfg(test)]
mod add_link_position_tests {
    use super::*;

    fn entry_types(list: &ExtraDataList) -> Vec<u8> {
        list.entries().iter().map(|e| e.type_id()).collect()
    }

    /// Build one entry of the given type byte with a zero payload.
    fn entry_for(type_id: u8) -> ExtraData {
        match type_id {
            0x0B => ExtraData::ExtraDataValue0B(ExtraDataValue0B::new(0)),
            0x0C => ExtraData::ExtraIntValue0C(ExtraIntValue0C::new(0)),
            0x0D => ExtraData::ExtraScript(ExtraScript::new(0, 0)),
            0x0E => ExtraData::ExtraIntValue0E(ExtraIntValue0E::new(0)),
            0x0F => ExtraData::ExtraStartingPosition(ExtraStartingPosition::new(
                [0.0; 3],
                [0.0; 3],
            )),
            0x10 => ExtraData::ExtraDataValue10(ExtraDataValue10::new(0)),
            0x15 => ExtraData::ExtraIntValue15(ExtraIntValue15::new(0)),
            0x19 => ExtraData::ExtraPackage(ExtraPackage::new(
                0, 0, 0, 0, false, false, false,
            )),
            0x2A => ExtraData::ExtraLock(ExtraLock::new(LockData::default())),
            0x2B => ExtraData::ExtraTeleport(ExtraTeleport::new(TeleportData::default())),
            0x2C => ExtraData::ExtraMapMarkerData(ExtraMapMarkerData::new(0)),
            0x89 => ExtraData::ExtraDataValue89(ExtraDataValue89::new(0)),
            0x7E => ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap::new()),
            _ => panic!("no constructor for type {type_id:#04x} in this test module"),
        }
    }

    #[test]
    fn add_prepends_each_prepend_set_type_at_head() {
        // Each of the five prepend-set type bytes, added after an
        // append-type sentinel entry, must land at the head.
        for type_id in [0x0C, 0x0D, 0x0E, 0x15, 0x2B] {
            let mut list = ExtraDataList::new();
            list.add(entry_for(0x7E));
            list.add(entry_for(type_id));
            assert_eq!(entry_types(&list), vec![type_id, 0x7E], "type {type_id:#04x}");
            assert_eq!(list.count(), 2, "type {type_id:#04x}");
            assert!(list.has_type(type_id), "type {type_id:#04x}");
            assert!(list.has_type(0x7E), "type {type_id:#04x}");
        }
    }

    #[test]
    fn add_appends_other_types_at_tail_including_range_edges() {
        // Type bytes outside the prepend set append at the tail:
        // 0x0B sits just below the selector range, 0x0F and 0x2A are
        // inside the range but not in the set, and 0x2C sits just
        // above the range.
        for type_id in [0x0B, 0x0F, 0x2A, 0x2C] {
            let mut list = ExtraDataList::new();
            list.add(entry_for(0x7E));
            list.add(entry_for(type_id));
            assert_eq!(entry_types(&list), vec![0x7E, type_id], "type {type_id:#04x}");
            assert_eq!(list.count(), 2, "type {type_id:#04x}");
            assert!(list.has_type(type_id), "type {type_id:#04x}");
            assert!(list.has_type(0x7E), "type {type_id:#04x}");
        }
    }

    #[test]
    fn add_mixed_sequence_orders_prepends_before_appends() {
        // Interleaved adds: each prepend lands ahead of everything
        // already linked, each append behind it.
        let mut list = ExtraDataList::new();
        list.add(entry_for(0x10));
        list.add(entry_for(0x0C));
        list.add(entry_for(0x19));
        list.add(entry_for(0x2B));
        assert_eq!(entry_types(&list), vec![0x2B, 0x0C, 0x10, 0x19]);
        assert_eq!(list.count(), 4);
        for type_id in [0x10, 0x0C, 0x19, 0x2B] {
            assert!(list.has_type(type_id), "type {type_id:#04x}");
        }
    }

    #[test]
    fn add_keeps_duplicate_types_on_both_sides() {
        // No deduplication on the prepend side: the second add of a
        // prepend type becomes the new head, ahead of the first.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraScript(ExtraScript::new(111, 0)));
        list.add(ExtraData::ExtraScript(ExtraScript::new(222, 0)));
        assert_eq!(list.count(), 2);
        assert_eq!(entry_types(&list), vec![0x0D, 0x0D]);
        assert_eq!(list.entries()[0].payload_dword_at(0xC), Some(222));
        assert_eq!(list.entries()[1].payload_dword_at(0xC), Some(111));
        assert!(list.has_type(0x0D));

        // No deduplication on the append side either: the first add
        // of the pair stays earlier in entry order.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue10(ExtraDataValue10::new(11)));
        list.add(ExtraData::ExtraDataValue10(ExtraDataValue10::new(22)));
        assert_eq!(list.count(), 2);
        assert_eq!(entry_types(&list), vec![0x10, 0x10]);
        assert_eq!(list.entries()[0].payload_dword_at(0xC), Some(11));
        assert_eq!(list.entries()[1].payload_dword_at(0xC), Some(22));
        assert!(list.has_type(0x10));
    }

    #[test]
    fn add_sets_presence_bit_for_highest_constructible_type_byte() {
        // 0x89 uses flag index 17, the last index below the presence
        // guard, so its bit must be set by the add. Type bytes at or
        // above 0x90 have no typed variant in this model, so the
        // skipped-bit state for them cannot be constructed through
        // the public API and is not exercised here.
        let mut list = ExtraDataList::new();
        assert!(!list.has_type(0x89));
        list.add(entry_for(0x89));
        assert!(list.has_type(0x89));
        assert_eq!(list.count(), 1);
        assert_eq!(entry_types(&list), vec![0x89]);
    }
}
#[cfg(test)]
mod bespoke_get_or_create_tests {
    use super::*;

    fn count_of_type(list: &ExtraDataList, type_id: u8) -> usize {
        list.entries().iter().filter(|e| e.type_id() == type_id).count()
    }

    #[test]
    fn starting_position_returns_existing_or_creates_entry() {
        let mut list = ExtraDataList::new();
        let created = list.set_starting_position([0.1, 0.2, 0.3], [4.0, 5.0, 6.0]).clone();
        assert_eq!(created.type_id(), 0x0F);
        assert_eq!(count_of_type(&list, 0x0F), 1);
        let stored = list.get_extra_starting_position().unwrap();
        assert_eq!(stored.rotation, [0.1, 0.2, 0.3]);
        assert_eq!(stored.position, [4.0, 5.0, 6.0]);
        // Present: the existing entry is returned unchanged.
        let again = list.set_starting_position([9.0, 9.0, 9.0], [8.0, 8.0, 8.0]).clone();
        assert_eq!(again, created);
        assert_eq!(count_of_type(&list, 0x0F), 1);
        let stored = list.get_extra_starting_position().unwrap();
        assert_eq!(stored.rotation, [0.1, 0.2, 0.3]);
        assert_eq!(stored.position, [4.0, 5.0, 6.0]);
    }

    #[test]
    fn lock_data_replaces_present_or_creates_absent() {
        let first = LockData { key: 7, field_04: 1, field_08: 2, field_0c: 3, field_10: 4 };
        let second = LockData { key: 8, field_04: 5, field_08: 6, field_0c: 7, field_10: 8 };
        let mut list = ExtraDataList::new();
        list.set_lock_data(first);
        assert_eq!(list.get_extra_lock().map(|l| l.data), Some(first));
        list.set_lock_data(second);
        assert_eq!(count_of_type(&list, 0x2A), 1);
        assert_eq!(list.get_extra_lock().map(|l| l.data), Some(second));
    }

    #[test]
    fn container_changes_value_zero_is_noop_and_nonzero_sets_or_creates() {
        let mut list = ExtraDataList::new();
        list.set_container_changes_value(0);
        assert!(!list.has_type(0x15));
        // Create path lands at the head (prepend type).
        list.add(ExtraData::new_for_type_36(7));
        list.set_container_changes_value(42);
        assert_eq!(list.entries().first().map(|e| e.type_id()), Some(0x15));
        assert_eq!(list.get_extra_int_value15().map(|v| v.value), Some(42));
        // Present path stores; a later zero call leaves it untouched.
        list.set_container_changes_value(-3);
        assert_eq!(list.get_extra_int_value15().map(|v| v.value), Some(-3));
        list.set_container_changes_value(0);
        assert_eq!(list.get_extra_int_value15().map(|v| v.value), Some(-3));
        assert_eq!(count_of_type(&list, 0x15), 1);
    }

    #[test]
    fn time_left_value_sets_present_or_creates_absent() {
        let mut list = ExtraDataList::new();
        list.set_float_value_27(1.5);
        assert_eq!(list.get_extra_float_value27().map(|v| v.value), Some(1.5));
        list.set_float_value_27(-0.5);
        assert_eq!(count_of_type(&list, 0x27), 1);
        assert_eq!(list.get_extra_float_value27().map(|v| v.value), Some(-0.5));
    }

    #[test]
    fn enable_parent_marker_adds_and_removes() {
        let mut list = ExtraDataList::new();
        list.set_enable_parent(true);
        assert!(list.has_type(0x1F));
        list.set_enable_parent(true);
        assert_eq!(count_of_type(&list, 0x1F), 1);
        list.set_enable_parent(false);
        assert!(!list.has_type(0x1F));
        list.set_enable_parent(false);
        assert!(!list.has_type(0x1F));
    }

    #[test]
    fn worn_markers_follow_persistent_flag() {
        let mut list = ExtraDataList::new();
        list.set_worn(true, true);
        assert!(list.has_type(0x17));
        assert!(!list.has_type(0x16));
        list.set_worn(true, false);
        assert!(list.has_type(0x16));
        list.set_worn(false, true);
        assert!(!list.has_type(0x17));
        assert!(list.has_type(0x16));
        list.set_worn(false, false);
        assert!(!list.has_type(0x16));
    }

    #[test]
    fn package_start_location_location_priority_and_angle_untouched_on_update() {
        let mut list = ExtraDataList::new();
        // Create with world == 0: location falls back to the cell.
        list.set_package_start_location(0, 55, [1.0, 2.0, 3.0], 0.25);
        let e = list.get_extra_package_start_location().unwrap();
        assert_eq!(e.location, 55);
        assert_eq!(e.position, [1.0, 2.0, 3.0]);
        assert_eq!(e.z_angle, 0.25);
        // Update: world wins when non-zero; the angle is not rewritten.
        list.set_package_start_location(77, 99, [4.0, 5.0, 6.0], 9.0);
        let e = list.get_extra_package_start_location().unwrap();
        assert_eq!(e.location, 77);
        assert_eq!(e.position, [4.0, 5.0, 6.0]);
        assert_eq!(e.z_angle, 0.25);
        // Update with world == 0: location falls back to the cell again.
        list.set_package_start_location(0, 66, [7.0, 8.0, 9.0], 1.0);
        let e = list.get_extra_package_start_location().unwrap();
        assert_eq!(e.location, 66);
        assert_eq!(e.z_angle, 0.25);
        assert_eq!(count_of_type(&list, 0x18), 1);
        // Create with world non-zero: location is the world.
        let mut list = ExtraDataList::new();
        list.set_package_start_location(12, 34, [0.0, 0.0, 0.0], 0.5);
        assert_eq!(list.get_extra_package_start_location().map(|e| e.location), Some(12));
    }

    #[test]
    fn float_56_value_sets_present_or_creates_absent() {
        let mut list = ExtraDataList::new();
        list.set_float_value_56(2.25);
        assert_eq!(list.get_extra_float_value56().map(|v| v.value), Some(2.25));
        list.set_float_value_56(-1.0);
        assert_eq!(count_of_type(&list, 0x56), 1);
        assert_eq!(list.get_extra_float_value56().map(|v| v.value), Some(-1.0));
    }

    #[test]
    fn reference_pointer_blocked_gate_and_set_or_create() {
        let mut list = ExtraDataList::new();
        list.set_reference_pointer(10, true);
        assert!(!list.has_type(0x1C));
        list.set_reference_pointer(10, false);
        assert_eq!(list.get_extra_data_value1_c().map(|v| v.value), Some(10));
        list.set_reference_pointer(20, true);
        assert_eq!(list.get_extra_data_value1_c().map(|v| v.value), Some(10));
        list.set_reference_pointer(20, false);
        assert_eq!(count_of_type(&list, 0x1C), 1);
        assert_eq!(list.get_extra_data_value1_c().map(|v| v.value), Some(20));
    }

    #[test]
    fn trespass_package_replaces_present_or_creates_absent() {
        let mut list = ExtraDataList::new();
        list.set_trespass_package(123);
        assert_eq!(list.get_extra_value().map(|v| v.value), Some(123));
        list.set_trespass_package(456);
        assert_eq!(count_of_type(&list, 0x1A), 1);
        assert_eq!(list.get_extra_value().map(|v| v.value), Some(456));
    }

    #[test]
    fn leveled_item_stores_value_and_clears_flag_on_both_paths() {
        let mut list = ExtraDataList::new();
        list.set_leveled_item(9);
        let e = list.get_extra_int_value2_f().unwrap();
        assert_eq!(e.value, 9);
        assert_eq!(e.flag, 0);
        // Present path: a set flag is cleared while the value updates.
        list.get_extra_int_value2_f_mut().unwrap().flag = 1;
        list.set_leveled_item(-2);
        let e = list.get_extra_int_value2_f().unwrap();
        assert_eq!(e.value, -2);
        assert_eq!(e.flag, 0);
        assert_eq!(count_of_type(&list, 0x2F), 1);
    }

    #[test]
    fn run_once_packs_creates_entry_and_adds_pack_once() {
        let mut list = ExtraDataList::new();
        list.add_run_once_pack(100, 1);
        assert_eq!(list.get_extra_run_once_packs().map(|p| p.packs.clone()), Some(vec![(100, 1)]));
        list.add_run_once_pack(100, 0);
        assert_eq!(list.get_extra_run_once_packs().map(|p| p.packs.clone()), Some(vec![(100, 0)]));
        list.add_run_once_pack(200, 0x1AB);
        assert_eq!(
            list.get_extra_run_once_packs().map(|p| p.packs.clone()),
            Some(vec![(200, 0xAB), (100, 0)])
        );
        assert_eq!(count_of_type(&list, 0x1B), 1);
    }

    #[test]
    fn item_dropper_data_sets_or_creates_and_zero_removes() {
        let mut list = ExtraDataList::new();
        list.set_item_dropper_data(0);
        assert!(!list.has_type(0x39));
        list.set_item_dropper_data(77);
        assert_eq!(list.get_extra_multi_bound_data().map(|v| v.data), Some(77));
        list.set_item_dropper_data(78);
        assert_eq!(count_of_type(&list, 0x39), 1);
        assert_eq!(list.get_extra_multi_bound_data().map(|v| v.data), Some(78));
        list.set_item_dropper_data(0);
        assert!(!list.has_type(0x39));
    }

    #[test]
    fn data_value_6c_sets_or_creates_and_zero_removes() {
        let mut list = ExtraDataList::new();
        list.set_data_value_6c(5);
        assert_eq!(list.get_extra_data_value6c().map(|v| v.value), Some(5));
        list.set_data_value_6c(6);
        assert_eq!(count_of_type(&list, 0x6C), 1);
        assert_eq!(list.get_extra_data_value6c().map(|v| v.value), Some(6));
        list.set_data_value_6c(0);
        assert!(!list.has_type(0x6C));
    }

    #[test]
    fn data_value_70_sets_present_or_creates_absent() {
        let mut list = ExtraDataList::new();
        list.set_data_value_70(-11);
        assert_eq!(list.get_extra_data_value70().map(|v| v.data), Some(-11));
        list.set_data_value_70(12);
        assert_eq!(count_of_type(&list, 0x70), 1);
        assert_eq!(list.get_extra_data_value70().map(|v| v.data), Some(12));
    }

    #[test]
    fn levelled_creature_modifier_value_four_removes_and_other_sets_or_creates() {
        let mut list = ExtraDataList::new();
        list.set_data_value_1e(2);
        assert_eq!(list.get_extra_data_value1_e().map(|v| v.data), Some(2));
        list.set_data_value_1e(3);
        assert_eq!(count_of_type(&list, 0x1E), 1);
        assert_eq!(list.get_extra_data_value1_e().map(|v| v.data), Some(3));
        list.set_data_value_1e(4);
        assert!(!list.has_type(0x1E));
    }

    #[test]
    fn leveled_creature_pair_sets_or_creates_and_missing_side_removes() {
        let mut list = ExtraDataList::new();
        list.set_leveled_creature_pair(10, 20);
        let e = list.get_extra_pair2_e().unwrap();
        assert_eq!(e.first, 10);
        assert_eq!(e.second, 20);
        list.set_leveled_creature_pair(30, 40);
        let e = list.get_extra_pair2_e().unwrap();
        assert_eq!(e.first, 30);
        assert_eq!(e.second, 40);
        assert_eq!(count_of_type(&list, 0x2E), 1);
        list.set_leveled_creature_pair(0, 40);
        assert!(!list.has_type(0x2E));
        list.set_leveled_creature_pair(10, 20);
        list.set_leveled_creature_pair(10, 0);
        assert!(!list.has_type(0x2E));
    }

    #[test]
    fn seen_data_sets_or_creates_and_zero_removes() {
        let mut list = ExtraDataList::new();
        list.set_seen_data(900);
        assert_eq!(list.get_extra_data_value05().map(|v| v.value), Some(900));
        list.set_seen_data(901);
        assert_eq!(count_of_type(&list, 0x05), 1);
        assert_eq!(list.get_extra_data_value05().map(|v| v.value), Some(901));
        list.set_seen_data(0);
        assert!(!list.has_type(0x05));
    }

    #[test]
    fn north_rotation_sets_or_creates_and_zero_removes() {
        let mut list = ExtraDataList::new();
        list.set_north_rotation(0.75);
        assert_eq!(list.get_extra_float_value43().map(|v| v.value), Some(0.75));
        list.set_north_rotation(-0.25);
        assert_eq!(count_of_type(&list, 0x43), 1);
        assert_eq!(list.get_extra_float_value43().map(|v| v.value), Some(-0.25));
        list.set_north_rotation(f32::NAN);
        assert_eq!(count_of_type(&list, 0x43), 1);
        assert!(list.get_extra_float_value43().map(|v| v.value.is_nan()).unwrap_or(false));
        list.set_north_rotation(0.0);
        assert!(!list.has_type(0x43));
        list.set_north_rotation(f32::NAN);
        assert!(list.get_extra_float_value43().map(|v| v.value.is_nan()).unwrap_or(false));
        list.set_north_rotation(-0.0);
        assert!(!list.has_type(0x43));
    }

    #[test]
    fn multi_bound_data_62_sets_or_creates_and_zero_removes() {
        let mut list = ExtraDataList::new();
        list.set_data_value_62(31);
        assert_eq!(list.get_extra_data_value62().map(|v| v.data), Some(31));
        list.set_data_value_62(32);
        assert_eq!(count_of_type(&list, 0x62), 1);
        assert_eq!(list.get_extra_data_value62().map(|v| v.data), Some(32));
        list.set_data_value_62(0);
        assert!(!list.has_type(0x62));
    }

    #[test]
    fn hot_key_stores_low_byte_on_both_paths() {
        let mut list = ExtraDataList::new();
        list.set_hot_key(0x1AB);
        assert_eq!(list.get_extra_byte_value4_a().map(|v| v.value), Some(0xAB));
        list.set_hot_key(0x207);
        assert_eq!(count_of_type(&list, 0x4A), 1);
        assert_eq!(list.get_extra_byte_value4_a().map(|v| v.value), Some(0x07));
    }

    #[test]
    fn info_general_topic_stores_value_on_both_paths() {
        let mut list = ExtraDataList::new();
        list.set_info_general_topic(64);
        let e = list.get_extra_info_general_topic().unwrap();
        assert_eq!(e.value, 64);
        assert_eq!(e.data_serialized_len, 0);
        list.set_info_general_topic(-64);
        assert_eq!(count_of_type(&list, 0x4D), 1);
        assert_eq!(list.get_extra_info_general_topic().map(|v| v.value), Some(-64));
    }

    #[test]
    fn pair_5b_stores_both_fields_on_both_paths() {
        let mut list = ExtraDataList::new();
        list.set_pair_5b(3, -4);
        let e = list.get_extra_pair5_b().unwrap();
        assert_eq!(e.first, 3);
        assert_eq!(e.second, -4);
        list.set_pair_5b(-5, 6);
        let e = list.get_extra_pair5_b().unwrap();
        assert_eq!(e.first, -5);
        assert_eq!(e.second, 6);
        assert_eq!(count_of_type(&list, 0x5B), 1);
    }

    #[test]
    fn faction_changes_entry_created_only_when_absent() {
        let mut list = ExtraDataList::new();
        list.ensure_faction_changes_entry();
        assert!(list.has_type(0x5E));
        assert_eq!(list.get_extra_data_value5_e().map(|v| v.value), Some(0));
        let total = list.count();
        list.ensure_faction_changes_entry();
        assert_eq!(list.count(), total);
        assert_eq!(count_of_type(&list, 0x5E), 1);
    }
}

#[cfg(test)]
mod bespoke7_get_or_create_tests {
    use super::*;

    fn count_of_type(list: &ExtraDataList, type_id: u8) -> usize {
        list.entries().iter().filter(|e| e.type_id() == type_id).count()
    }

    #[test]
    fn timed_value_none_removes_and_some_stores_or_creates() {
        let mut list = ExtraDataList::new();
        let data = TimedValueData { words: [11, 22, 33, 44] };
        list.set_timed_value(Some(data));
        assert_eq!(list.get_extra_timed_value().map(|v| v.timed.words), Some([11, 22, 33, 44]));
        list.set_timed_value(Some(TimedValueData { words: [55, 66, 77, 88] }));
        assert_eq!(count_of_type(&list, 0x68), 1);
        assert_eq!(list.get_extra_timed_value().map(|v| v.timed.words), Some([55, 66, 77, 88]));
        list.set_timed_value(None);
        assert!(!list.has_type(0x68));
        list.set_timed_value(None);
        assert_eq!(list.count(), 0);
    }

    #[test]
    fn value_20_writes_existing_then_still_appends_new_entry() {
        let mut list = ExtraDataList::new();
        let returned = list.add_value_20(7).clone();
        assert_eq!(returned.type_id(), 0x20);
        assert_eq!(count_of_type(&list, 0x20), 1);
        // Second call: the existing entry is overwritten AND a new
        // entry is appended, so two entries of the type coexist and
        // the getter (first match) reads the overwritten first one.
        list.add_value_20(9);
        assert_eq!(count_of_type(&list, 0x20), 2);
        assert_eq!(list.get_extra_data_value20().map(|v| v.value), Some(9));
        let values: Vec<i32> = list
            .entries()
            .iter()
            .filter_map(|e| match e {
                ExtraData::ExtraDataValue20(v) => Some(v.value),
                _ => None,
            })
            .collect();
        assert_eq!(values, vec![9, 9]);
    }

    #[test]
    fn position_13_stores_argument_triple_on_both_paths() {
        let mut list = ExtraDataList::new();
        list.set_position_13([1.0, 2.0, 3.0]);
        assert_eq!(list.get_extra_data_value13().map(|v| v.position), Some([1.0, 2.0, 3.0]));
        list.set_position_13([4.5, 5.5, 6.5]);
        assert_eq!(count_of_type(&list, 0x13), 1);
        assert_eq!(list.get_extra_data_value13().map(|v| v.position), Some([4.5, 5.5, 6.5]));
    }

    #[test]
    fn primitive_appends_only_for_nonzero_without_lookup() {
        let mut list = ExtraDataList::new();
        list.set_primitive(0);
        assert_eq!(list.count(), 0);
        list.set_primitive(111);
        list.set_primitive(222);
        assert_eq!(count_of_type(&list, 0x6B), 2);
        assert_eq!(list.get_extra_primitive().map(|v| v.primitive), Some(111));
    }

    #[test]
    fn data_value_69_zero_removes_by_type_and_nonzero_stores_or_creates() {
        let mut list = ExtraDataList::new();
        list.set_data_value_69(41);
        assert_eq!(list.get_extra_data_value69().map(|v| v.data), Some(41));
        list.set_data_value_69(42);
        assert_eq!(count_of_type(&list, 0x69), 1);
        assert_eq!(list.get_extra_data_value69().map(|v| v.data), Some(42));
        list.set_data_value_69(0);
        assert!(!list.has_type(0x69));
        list.set_data_value_69(0);
        assert_eq!(list.count(), 0);
    }

    #[test]
    fn ammo_zero_form_or_zero_count_removes_and_nonzero_stores_or_creates() {
        let mut list = ExtraDataList::new();
        list.set_ammo(500, 3);
        assert_eq!(list.get_extra_ammo().map(|a| (a.ammo, a.count)), Some((500, 3)));
        list.set_ammo(600, 4);
        assert_eq!(count_of_type(&list, 0x6E), 1);
        assert_eq!(list.get_extra_ammo().map(|a| (a.ammo, a.count)), Some((600, 4)));
        list.set_ammo(0, 4);
        assert!(!list.has_type(0x6E));
        list.set_ammo(700, 5);
        list.set_ammo(700, 0);
        assert!(!list.has_type(0x6E));
        list.set_ammo(0, 0);
        assert_eq!(list.count(), 0);
    }

    #[test]
    fn data_value_10_stores_or_creates_and_returns_entry_even_for_zero() {
        let mut list = ExtraDataList::new();
        let created = list.set_data_value_10(77).clone();
        assert_eq!(created.type_id(), 0x10);
        assert_eq!(list.get_extra_data_value10().map(|v| v.value), Some(77));
        let updated = list.set_data_value_10(78).clone();
        assert_eq!(updated.type_id(), 0x10);
        assert_eq!(count_of_type(&list, 0x10), 1);
        assert_eq!(list.get_extra_data_value10().map(|v| v.value), Some(78));
        let mut fresh = ExtraDataList::new();
        fresh.set_data_value_10(0);
        assert_eq!(fresh.get_extra_data_value10().map(|v| v.value), Some(0));
    }

    #[test]
    fn teleport_data_none_removes_and_some_stores_or_creates() {
        let mut list = ExtraDataList::new();
        assert!(list.set_teleport_data(None).is_none());
        let data = TeleportData { door: 900, ..TeleportData::default() };
        let created = list.set_teleport_data(Some(data)).map(|e| e.type_id());
        assert_eq!(created, Some(0x2B));
        assert_eq!(list.get_teleport_data().map(|d| d.door), Some(900));
        let data2 = TeleportData { door: 901, ..TeleportData::default() };
        assert!(list.set_teleport_data(Some(data2)).is_some());
        assert_eq!(count_of_type(&list, 0x2B), 1);
        assert_eq!(list.get_teleport_data().map(|d| d.door), Some(901));
        assert!(list.set_teleport_data(None).is_none());
        assert!(!list.has_type(0x2B));
    }

    #[test]
    fn map_marker_data_zero_removes_and_nonzero_stores_or_creates() {
        let mut list = ExtraDataList::new();
        assert_eq!(list.set_map_marker_data(0), None);
        assert_eq!(list.set_map_marker_data(321), Some(321));
        assert_eq!(list.get_map_marker_data(), 321);
        assert_eq!(list.set_map_marker_data(654), Some(654));
        assert_eq!(count_of_type(&list, 0x2C), 1);
        assert_eq!(list.set_map_marker_data(0), None);
        assert!(!list.has_type(0x2C));
    }

    #[test]
    fn rank_minus_one_removes_present_and_never_creates() {
        let mut list = ExtraDataList::new();
        list.set_rank(-1);
        assert_eq!(list.count(), 0);
        list.set_rank(5);
        assert_eq!(list.get_extra_int_value23().map(|v| v.value), Some(5));
        list.set_rank(6);
        assert_eq!(count_of_type(&list, 0x23), 1);
        list.set_rank(-1);
        assert!(!list.has_type(0x23));
    }

    #[test]
    fn count_zero_and_one_remove_and_other_counts_store_or_create() {
        let mut list = ExtraDataList::new();
        list.set_count(0);
        list.set_count(1);
        assert_eq!(list.count(), 0);
        list.set_count(300);
        assert_eq!(list.get_extra_count().map(|v| v.count), Some(300));
        list.set_count(-5);
        assert_eq!(count_of_type(&list, 0x24), 1);
        assert_eq!(list.get_extra_count().map(|v| v.count), Some(-5));
        list.set_count(1);
        assert!(!list.has_type(0x24));
        list.set_count(7);
        list.set_count(0);
        assert!(!list.has_type(0x24));
    }

    #[test]
    fn heading_target_null_removes_present_but_creates_when_absent() {
        let mut list = ExtraDataList::new();
        // Absent + null: the canon body still creates the entry,
        // holding zero.
        list.set_heading_target(0);
        assert_eq!(list.get_extra_heading_target().map(|v| v.target), Some(0));
        list.set_heading_target(4242);
        assert_eq!(count_of_type(&list, 0x46), 1);
        assert_eq!(list.get_extra_heading_target().map(|v| v.target), Some(4242));
        list.set_heading_target(0);
        assert!(!list.has_type(0x46));
        list.set_heading_target(5151);
        assert_eq!(list.get_extra_heading_target().map(|v| v.target), Some(5151));
    }

    #[test]
    fn health_exactly_one_removes_and_nan_is_stored() {
        let mut list = ExtraDataList::new();
        list.set_health(1.0);
        assert_eq!(list.count(), 0);
        list.set_health(0.75);
        assert_eq!(list.get_extra_health().map(|v| v.health), Some(0.75));
        list.set_health(f32::NAN);
        assert_eq!(count_of_type(&list, 0x30), 1);
        assert!(list.get_extra_health().map(|v| v.health.is_nan()).unwrap_or(false));
        list.set_health(1.0);
        assert!(!list.has_type(0x30));
        // NaN on the absent path creates the entry holding NaN.
        list.set_health(f32::NAN);
        assert!(list.get_extra_health().map(|v| v.health.is_nan()).unwrap_or(false));
    }

    #[test]
    fn seed_value_from_int_low_byte_ff_removes_and_other_low_bytes_store() {
        let mut list = ExtraDataList::new();
        list.set_seed_value_from_int(0x1AB);
        assert_eq!(list.get_extra_byte_value31().map(|v| v.value), Some(0xAB));
        list.set_seed_value_from_int(0x207);
        assert_eq!(count_of_type(&list, 0x31), 1);
        assert_eq!(list.get_extra_byte_value31().map(|v| v.value), Some(0x07));
        // Low byte 0xFF removes, whatever the high bytes are.
        list.set_seed_value_from_int(0x3FF);
        assert!(!list.has_type(0x31));
        list.set_seed_value_from_int(255);
        assert_eq!(list.count(), 0);
        list.set_seed_value_from_int(0x100);
        assert_eq!(list.get_extra_byte_value31().map(|v| v.value), Some(0));
    }

    #[test]
    fn data_value_49_zero_removes_by_type_and_nonzero_stores_or_creates() {
        let mut list = ExtraDataList::new();
        list.set_data_value_49(808);
        assert_eq!(list.get_extra_data_value49().map(|v| v.value), Some(808));
        list.set_data_value_49(909);
        assert_eq!(count_of_type(&list, 0x49), 1);
        assert_eq!(list.get_extra_data_value49().map(|v| v.value), Some(909));
        list.set_data_value_49(0);
        assert!(!list.has_type(0x49));
    }

    #[test]
    fn health_perc_exactly_one_removes_and_nan_is_stored() {
        let mut list = ExtraDataList::new();
        list.set_health_perc(1.0);
        assert_eq!(list.count(), 0);
        list.set_health_perc(0.4);
        assert_eq!(list.get_extra_health_perc().map(|v| v.health_perc), Some(0.4));
        list.set_health_perc(f32::NAN);
        assert_eq!(count_of_type(&list, 0x7A), 1);
        assert!(list.get_extra_health_perc().map(|v| v.health_perc.is_nan()).unwrap_or(false));
        list.set_health_perc(1.0);
        assert!(!list.has_type(0x7A));
        list.set_health_perc(f32::NAN);
        assert!(list.get_extra_health_perc().map(|v| v.health_perc.is_nan()).unwrap_or(false));
    }

    #[test]
    fn data_value_50_false_on_present_stores_zero_without_removing() {
        let mut list = ExtraDataList::new();
        list.set_data_value_50_flag(false);
        assert_eq!(list.count(), 0);
        list.set_data_value_50_flag(true);
        assert_eq!(list.get_extra_data_value50().map(|v| v.field_0d), Some(1));
        list.set_data_value_50_flag(false);
        assert!(list.has_type(0x50));
        assert_eq!(list.get_extra_data_value50().map(|v| v.field_0d), Some(0));
        list.set_data_value_50_flag(true);
        assert_eq!(count_of_type(&list, 0x50), 1);
        assert_eq!(list.get_extra_data_value50().map(|v| v.field_0d), Some(1));
    }

    #[test]
    fn data_value_8c_zero_removes_and_nonzero_stores_or_creates() {
        let mut list = ExtraDataList::new();
        list.set_data_value_8c(0);
        assert_eq!(list.count(), 0);
        list.set_data_value_8c(1234);
        assert_eq!(list.get_extra_data_value8_c().map(|v| v.value), Some(1234));
        list.set_data_value_8c(-2);
        assert_eq!(count_of_type(&list, 0x8C), 1);
        assert_eq!(list.get_extra_data_value8_c().map(|v| v.value), Some((-2i32) as u32));
        list.set_data_value_8c(0);
        assert!(!list.has_type(0x8C));
    }

    #[test]
    fn data_value_89_zero_removes_present_and_nonzero_stores_or_creates() {
        let mut list = ExtraDataList::new();
        list.set_data_value_89(0);
        assert_eq!(list.count(), 0);
        list.set_data_value_89(2222);
        assert_eq!(list.get_extra_data_value89().map(|v| v.value), Some(2222));
        list.set_data_value_89(3333);
        assert_eq!(count_of_type(&list, 0x89), 1);
        assert_eq!(list.get_extra_data_value89().map(|v| v.value), Some(3333));
        list.set_data_value_89(0);
        assert!(!list.has_type(0x89));
    }

    #[test]
    fn float_value_48_enabled_stores_or_creates_and_disabled_removes() {
        let mut list = ExtraDataList::new();
        list.set_float_value_48(false, 9.0);
        assert_eq!(list.count(), 0);
        list.set_float_value_48(true, 1.25);
        assert_eq!(list.get_extra_float_value48().map(|v| v.value), Some(1.25));
        list.set_float_value_48(true, 2.5);
        assert_eq!(count_of_type(&list, 0x48), 1);
        assert_eq!(list.get_extra_float_value48().map(|v| v.value), Some(2.5));
        list.set_float_value_48(false, 3.75);
        assert!(!list.has_type(0x48));
    }

    #[test]
    fn last_finished_sequence_replaces_existing_entry() {
        let mut list = ExtraDataList::new();
        list.set_last_finished_sequence(None);
        assert_eq!(list.count(), 0);
        list.set_last_finished_sequence(Some("first"));
        assert_eq!(
            list.get_extra_last_finished_sequence().map(|v| v.sequence.as_str()),
            Some("first")
        );
        // Replace: the old entry is removed first, so exactly one
        // entry remains holding the new text.
        list.set_last_finished_sequence(Some("second"));
        assert_eq!(count_of_type(&list, 0x41), 1);
        assert_eq!(
            list.get_extra_last_finished_sequence().map(|v| v.sequence.as_str()),
            Some("second")
        );
        list.set_last_finished_sequence(None);
        assert!(!list.has_type(0x41));
    }

    #[test]
    fn data_value_60_zero_removes_and_same_cause_is_no_op() {
        let mut list = ExtraDataList::new();
        list.set_data_value_60(0);
        assert_eq!(list.count(), 0);
        list.set_data_value_60(6001);
        assert_eq!(list.get_extra_data_value60().map(|v| v.value), Some(6001));
        let total = list.count();
        list.set_data_value_60(6001);
        assert_eq!(list.count(), total);
        assert_eq!(list.get_extra_data_value60().map(|v| v.value), Some(6001));
        list.set_data_value_60(6002);
        assert_eq!(count_of_type(&list, 0x60), 1);
        assert_eq!(list.get_extra_data_value60().map(|v| v.value), Some(6002));
        list.set_data_value_60(0);
        assert!(!list.has_type(0x60));
    }

    #[test]
    fn ignored_by_sandbox_creates_when_absent_and_removes_when_present() {
        let mut list = ExtraDataList::new();
        list.set_ignored_by_sandbox(false);
        assert_eq!(list.count(), 0);
        list.set_ignored_by_sandbox(true);
        assert!(list.has_type(0x80));
        list.set_ignored_by_sandbox(true);
        assert_eq!(count_of_type(&list, 0x80), 1);
        list.set_ignored_by_sandbox(false);
        assert!(!list.has_type(0x80));
    }

    #[test]
    fn data_value_88_present_with_data_is_no_op_and_null_removes() {
        let mut list = ExtraDataList::new();
        list.set_data_value_88(None);
        assert_eq!(list.count(), 0);
        // Create stores the field read from the argument object.
        list.set_data_value_88(Some(8801));
        assert_eq!(list.get_extra_data_value88().map(|v| v.value), Some(8801));
        // Present + non-null data: nothing changes, the field is
        // not re-read.
        list.set_data_value_88(Some(8802));
        assert_eq!(count_of_type(&list, 0x88), 1);
        assert_eq!(list.get_extra_data_value88().map(|v| v.value), Some(8801));
        list.set_data_value_88(None);
        assert!(!list.has_type(0x88));
    }

    #[test]
    fn data_value_40_created_entry_is_type_40_and_stores_on_both_paths() {
        let mut list = ExtraDataList::new();
        let created = list.set_data_value_40(4001).clone();
        assert_eq!(created.type_id(), 0x40);
        assert_eq!(list.get_extra_data_value40().map(|v| v.value), Some(4001));
        let updated = list.set_data_value_40(4002).clone();
        assert_eq!(updated.type_id(), 0x40);
        assert_eq!(count_of_type(&list, 0x40), 1);
        assert_eq!(list.get_extra_data_value40().map(|v| v.value), Some(4002));
    }

    #[test]
    fn follower_prepends_most_recent_first_and_sentinel_returns() {
        let mut list = ExtraDataList::new();
        list.add_follower(101, true);
        assert_eq!(list.count(), 0);
        list.add_follower(101, false);
        list.add_follower(102, false);
        list.add_follower(103, false);
        assert_eq!(
            list.get_extra_follower().map(|v| v.followers.clone()),
            Some(vec![103, 102, 101])
        );
        // Already recorded: no duplicate, order unchanged.
        list.add_follower(102, false);
        assert_eq!(
            list.get_extra_follower().map(|v| v.followers.clone()),
            Some(vec![103, 102, 101])
        );
        // Zero is never recorded.
        list.add_follower(0, false);
        assert_eq!(
            list.get_extra_follower().map(|v| v.followers.clone()),
            Some(vec![103, 102, 101])
        );
    }

    #[test]
    fn data_value_75_zero_removes_and_nonzero_stores_or_creates() {
        let mut list = ExtraDataList::new();
        list.set_data_value_75(0);
        assert_eq!(list.count(), 0);
        list.set_data_value_75(7501);
        assert_eq!(list.get_extra_data_value75().map(|v| v.value), Some(7501));
        list.set_data_value_75(-7502);
        assert_eq!(count_of_type(&list, 0x75), 1);
        assert_eq!(list.get_extra_data_value75().map(|v| v.value), Some(-7502));
        list.set_data_value_75(0);
        assert!(!list.has_type(0x75));
    }

    #[test]
    fn say_topic_info_prepends_with_duplicates_and_zero_removes() {
        let mut list = ExtraDataList::new();
        list.add_say_topic_info_once_a_day(0);
        assert_eq!(list.count(), 0);
        list.add_say_topic_info_once_a_day(201);
        list.add_say_topic_info_once_a_day(202);
        // Duplicates are allowed (no contains check) and the most
        // recent value is at the head.
        list.add_say_topic_info_once_a_day(201);
        assert_eq!(
            list.get_extra_say_topic_info_once_a_day().map(|v| v.pairs.clone()),
            Some(vec![(201, 0), (202, 0), (201, 0)])
        );
        list.add_say_topic_info_once_a_day(0);
        assert!(!list.has_type(0x73));
    }

    #[test]
    fn data_value_29_stores_or_creates_and_returns_entry() {
        let mut list = ExtraDataList::new();
        let created = list.set_data_value_29(2901).clone();
        assert_eq!(created.type_id(), 0x29);
        assert_eq!(list.get_extra_data_value29().map(|v| v.value), Some(2901));
        let updated = list.set_data_value_29(2902).clone();
        assert_eq!(updated.type_id(), 0x29);
        assert_eq!(count_of_type(&list, 0x29), 1);
        assert_eq!(list.get_extra_data_value29().map(|v| v.value), Some(2902));
    }

    #[test]
    fn lit_water_ref_prepends_and_remove_first_match_drops_empty_entry() {
        let mut list = ExtraDataList::new();
        list.update_lit_water_ref(301, false);
        assert_eq!(list.count(), 0);
        list.update_lit_water_ref(301, true);
        list.update_lit_water_ref(302, true);
        list.update_lit_water_ref(303, true);
        // Most recent first (prepend), not append order.
        assert_eq!(
            list.get_extra_lit_water_refs().map(|v| v.refs.clone()),
            Some(vec![303, 302, 301])
        );
        list.update_lit_water_ref(302, true);
        assert_eq!(
            list.get_extra_lit_water_refs().map(|v| v.refs.clone()),
            Some(vec![303, 302, 301])
        );
        list.update_lit_water_ref(302, false);
        assert_eq!(
            list.get_extra_lit_water_refs().map(|v| v.refs.clone()),
            Some(vec![303, 301])
        );
        list.update_lit_water_ref(303, false);
        list.update_lit_water_ref(301, false);
        assert!(!list.has_type(0x85));
    }
}

#[cfg(test)]
mod bespoke8a_get_or_create_tests {
    use super::*;

    fn count_of_type(list: &ExtraDataList, type_id: u8) -> usize {
        list.entries().iter().filter(|e| e.type_id() == type_id).count()
    }

    #[test]
    fn package_gate_first_check_with_non_one_type_leaves_list_untouched() {
        let mut list = ExtraDataList::new();
        list.set_package(0x1111, 10, 20, true, false, true, false, false, 0);
        assert_eq!(count_of_type(&list, 0x19), 1);
        // First check holds and the type byte is not 1: the call
        // returns before the lookup, so the entry keeps its values
        // and no new entry appears.
        list.set_package(0x2222, 30, 40, false, true, false, true, false, 2);
        assert_eq!(count_of_type(&list, 0x19), 1);
        let v = list.get_extra_package().unwrap();
        assert_eq!(v.package_data, 0x1111);
        assert_eq!(v.field_10, 10);
        assert_eq!(v.field_14, 20);
        assert!(v.flag_18 && !v.flag_19 && v.flag_1a);
    }

    #[test]
    fn package_gate_first_check_with_type_one_proceeds() {
        let mut list = ExtraDataList::new();
        list.set_package(0x1111, 10, 20, true, false, true, true, false, 1);
        assert_eq!(count_of_type(&list, 0x19), 1);
        assert_eq!(list.get_extra_package().map(|v| v.package_data), Some(0x1111));
    }

    #[test]
    fn package_gate_second_check_returns_without_creating() {
        let mut list = ExtraDataList::new();
        list.set_package(0x1111, 10, 20, true, false, true, false, true, 0);
        assert_eq!(list.count(), 0);
        assert!(!list.has_type(0x19));
    }

    #[test]
    fn package_gate_type_0x18_returns_without_creating() {
        let mut list = ExtraDataList::new();
        list.set_package(0x1111, 10, 20, true, false, true, false, false, 0x18);
        assert_eq!(list.count(), 0);
        assert!(!list.has_type(0x19));
    }

    #[test]
    fn package_gate_type_0x17_returns_without_creating() {
        let mut list = ExtraDataList::new();
        list.set_package(0x1111, 10, 20, true, false, true, false, false, 0x17);
        assert_eq!(list.count(), 0);
        assert!(!list.has_type(0x19));
    }

    #[test]
    fn package_absent_creates_entry_holding_all_six_fields() {
        let mut list = ExtraDataList::new();
        list.set_package(0xABCD, -7, 42, true, true, false, false, false, 0);
        assert_eq!(count_of_type(&list, 0x19), 1);
        let v = list.get_extra_package().unwrap();
        assert_eq!(v.package_data, 0xABCD);
        assert_eq!(v.field_10, -7);
        assert_eq!(v.field_14, 42);
        assert!(v.flag_18 && v.flag_19 && !v.flag_1a);
        assert_eq!(v.package_data_serialized_len, 0);
    }

    #[test]
    fn package_present_stores_all_six_fields() {
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraPackage(ExtraPackage::new(
            0x1111, 7, 1, 2, false, false, false,
        )));
        list.set_package(0x2222, -3, 99, true, false, true, false, false, 0);
        assert_eq!(count_of_type(&list, 0x19), 1);
        let v = list.get_extra_package().unwrap();
        assert_eq!(v.package_data, 0x2222);
        assert_eq!(v.field_10, -3);
        assert_eq!(v.field_14, 99);
        assert!(v.flag_18 && !v.flag_19 && v.flag_1a);
        // The serialized-length field is not one of the six stored
        // values, so the update path leaves it as it was.
        assert_eq!(v.package_data_serialized_len, 7);
    }

    #[test]
    fn package_null_removes_present_entry_and_ignores_gate_inputs() {
        let mut list = ExtraDataList::new();
        // Null package with no entry: a no-op.
        list.set_package(0, 10, 20, true, false, true, true, true, 0x18);
        assert_eq!(list.count(), 0);
        list.set_package(0x1111, 10, 20, true, false, true, false, false, 0);
        assert_eq!(count_of_type(&list, 0x19), 1);
        // The gate is skipped for a null package, so even inputs
        // that would block a non-null call still remove the entry.
        list.set_package(0, 30, 40, false, true, false, true, true, 0x17);
        assert!(!list.has_type(0x19));
        assert_eq!(list.count(), 0);
    }
}

#[cfg(test)]
mod bespoke8d1a_tests {
    use super::*;

    // ---------- type 0x3E cannot-wear marker ----------

    #[test]
    fn cannot_wear_creates_only_when_enabled_and_owner_flag_clear() {
        // Enable with the flag clear creates the payload-less entry.
        let mut list = ExtraDataList::new();
        list.set_cannot_wear(true, false);
        assert!(list.get_extra_cannot_wear().is_some());
        assert_eq!(
            list.get_by_type(0x3E).and_then(|e| e.payload_dword_at(0xC)),
            None
        );
        // Enable with the flag set does nothing (no second entry).
        list.set_cannot_wear(true, true);
        assert_eq!(list.entries().iter().filter(|e| e.type_id() == 0x3E).count(), 1);
        // The type-only constructor builds the same unit entry.
        assert_eq!(ExtraData::new_for_type_62().type_id(), 0x3E);
    }

    #[test]
    fn cannot_wear_removes_only_when_disabled_and_owner_flag_set() {
        let mut list = ExtraDataList::new();
        list.set_cannot_wear(true, false);
        // Disable with the flag clear does nothing.
        list.set_cannot_wear(false, false);
        assert!(list.get_extra_cannot_wear().is_some());
        // Disable with the flag set removes the entry.
        list.set_cannot_wear(false, true);
        assert!(list.get_extra_cannot_wear().is_none());
        assert!(!list.has_type(0x3E));
        // Disable with the flag set while absent is a no-op.
        list.set_cannot_wear(false, true);
        assert!(list.entries().is_empty());
    }

    // ---------- type 0x50 value byte ----------

    #[test]
    fn data_value_50_value_stores_byte_and_creates_with_ff_flag() {
        let mut list = ExtraDataList::new();
        list.set_data_value_50_value(0x42);
        let v = list.get_extra_data_value50().expect("entry created");
        assert_eq!(v.field_0c, 0x42);
        assert_eq!(v.field_0d, 0xFF);
        // Present path stores the new byte; the flag byte is untouched.
        list.set_data_value_50_value(0x07);
        let v = list.get_extra_data_value50().expect("entry present");
        assert_eq!(v.field_0c, 0x07);
        assert_eq!(v.field_0d, 0xFF);
    }

    #[test]
    fn data_value_50_zero_clears_and_removes_only_when_flag_is_ff() {
        // Flag byte 0xFF: a zero value clears the byte and removes.
        let mut list = ExtraDataList::new();
        list.set_data_value_50_value(0x42);
        list.set_data_value_50_value(0);
        assert!(list.get_extra_data_value50().is_none());
        // Flag byte not 0xFF: a zero value clears the byte and keeps
        // the entry.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue50(ExtraDataValue50 { field_0c: 0x42, field_0d: 0x10 }));
        list.set_data_value_50_value(0);
        let v = list.get_extra_data_value50().expect("entry kept");
        assert_eq!(v.field_0c, 0);
        assert_eq!(v.field_0d, 0x10);
        // Zero while absent does nothing.
        let mut list = ExtraDataList::new();
        list.set_data_value_50_value(0);
        assert!(list.entries().is_empty());
    }

    #[test]
    fn data_value_50_flag_setter_creates_with_zero_value_byte() {
        // The flipped flag setter's creation shape is unchanged by
        // the new field: the value byte starts at zero.
        let mut list = ExtraDataList::new();
        list.set_data_value_50_flag(true);
        let v = list.get_extra_data_value50().expect("entry created");
        assert_eq!(v.field_0c, 0);
        assert_eq!(v.field_0d, 1);
    }

    // ---------- type 0x5A nav-mesh portal ----------

    #[test]
    fn nav_mesh_portal_create_stores_both_fields_and_present_stores_nothing() {
        let mut list = ExtraDataList::new();
        list.add_nav_mesh_portal(0x1234_5678, 0x9ABC);
        let v = list.get_extra_nav_mesh_portal().expect("entry created");
        assert_eq!(v.portal, 0x1234_5678);
        assert_eq!(v.field_10, 0x9ABC);
        // Present: neither field is stored again.
        list.add_nav_mesh_portal(0xFFFF_FFFF, 0x1111);
        let v = list.get_extra_nav_mesh_portal().expect("entry present");
        assert_eq!(v.portal, 0x1234_5678);
        assert_eq!(v.field_10, 0x9ABC);
    }

    // ---------- type 0x75 topic reference ----------

    #[test]
    fn data_value_75_topic_stores_on_create_and_present() {
        let mut list = ExtraDataList::new();
        list.set_data_value_75_topic(0x00AB_CDEF);
        let v = list.get_extra_data_value75().expect("entry created");
        // Creation zeroes the +0x0C handle; the topic lands at +0x10.
        assert_eq!(v.value, 0);
        assert_eq!(v.topic_ref, 0x00AB_CDEF);
        assert_eq!(v.flag_14, 0);
        // Present path stores the new topic; the handle is untouched.
        list.set_data_value_75(0x1111_2222);
        list.set_data_value_75_topic(0x3333_4444);
        let v = list.get_extra_data_value75().expect("entry present");
        assert_eq!(v.value, 0x1111_2222);
        assert_eq!(v.topic_ref, 0x3333_4444);
    }

    #[test]
    fn data_value_75_zero_topic_removes_and_absent_is_noop() {
        let mut list = ExtraDataList::new();
        list.set_data_value_75_topic(0x00AB_CDEF);
        list.set_data_value_75_topic(0);
        assert!(list.get_extra_data_value75().is_none());
        assert!(!list.has_type(0x75));
        list.set_data_value_75_topic(0);
        assert!(list.entries().is_empty());
    }

    // ---------- type 0x54 key list ----------

    #[test]
    fn float_value_54_zero_key_returns_without_lookup_or_create() {
        let mut list = ExtraDataList::new();
        list.add_float_value_54_entry_key(0);
        assert!(list.get_extra_float_value54().is_none());
        assert!(list.entries().is_empty());
    }

    #[test]
    fn float_value_54_appends_missing_key_once_and_keeps_value() {
        let mut list = ExtraDataList::new();
        list.add_float_value_54_entry_key(7);
        let v = list.get_extra_float_value54().expect("entry created");
        assert_eq!(v.entries, vec![(7, 0.0)]);
        // The +0x14 value is not written by this row.
        assert_eq!(v.value, 0.0);
        // A duplicate key appends nothing; a new key appends in order.
        list.add_float_value_54_entry_key(7);
        list.add_float_value_54_entry_key(9);
        let v = list.get_extra_float_value54().expect("entry present");
        assert_eq!(v.entries, vec![(7, 0.0), (9, 0.0)]);
    }

    // ---------- type 0x45 friend hits ----------

    #[test]
    fn friend_hits_append_first_hit_and_return_count() {
        let mut list = ExtraDataList::new();
        let count = list.record_friend_hit(100.0);
        assert_eq!(count, 1);
        let v = list.get_extra_friend_hits().expect("entry created");
        assert_eq!(v.hits, vec![100.0]);
    }

    #[test]
    fn friend_hits_skip_within_min_interval_and_append_at_it() {
        let mut list = ExtraDataList::new();
        assert_eq!(list.record_friend_hit(100.0), 1);
        // 0.4 behind the newest hit: below the 0.5 interval, skipped.
        assert_eq!(list.record_friend_hit(100.4), 1);
        assert_eq!(list.get_extra_friend_hits().expect("entry").hits, vec![100.0]);
        // Exactly 0.5 behind: the interval is met, appended.
        assert_eq!(list.record_friend_hit(100.5), 2);
        assert_eq!(
            list.get_extra_friend_hits().expect("entry").hits,
            vec![100.0, 100.5]
        );
    }

    #[test]
    fn friend_hits_prune_entries_older_than_the_window() {
        // Both timestamps are more than 10.0 behind: both are pruned
        // (swap-remove re-examines the swapped-in element), then the
        // new time is appended to the empty array.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraFriendHits(ExtraFriendHits::new(vec![0.0, 9.0])));
        assert_eq!(list.record_friend_hit(20.0), 1);
        assert_eq!(list.get_extra_friend_hits().expect("entry").hits, vec![20.0]);
        // A fresh element survives pruning; an exactly-one-window-old
        // element is kept (the prune comparison is strict).
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraFriendHits(ExtraFriendHits::new(vec![10.0, 15.0])));
        assert_eq!(list.record_friend_hit(20.0), 3);
        assert_eq!(
            list.get_extra_friend_hits().expect("entry").hits,
            vec![10.0, 15.0, 20.0]
        );
    }

    // ---------- type 0x84 item list ----------

    #[test]
    fn item_list_84_add_append_remove_semantics() {
        let mut list = ExtraDataList::new();
        // Absent + remove: nothing happens.
        list.update_item_list_84(11, false);
        assert!(list.get_extra_item_list84().is_none());
        // Absent + add: creates the entry holding just the value.
        list.update_item_list_84(11, true);
        assert_eq!(list.get_extra_item_list84().expect("entry").items, vec![11]);
        // Present + add of a duplicate appends nothing; a new value
        // appends at the tail.
        list.update_item_list_84(11, true);
        list.update_item_list_84(22, true);
        assert_eq!(list.get_extra_item_list84().expect("entry").items, vec![11, 22]);
        // Present + remove deletes the value; the entry itself stays.
        list.update_item_list_84(11, false);
        assert_eq!(list.get_extra_item_list84().expect("entry").items, vec![22]);
        list.update_item_list_84(22, false);
        let v = list.get_extra_item_list84().expect("entry stays");
        assert!(v.items.is_empty());
    }

    // ---------- type 0x06 editor identifier ----------

    #[test]
    fn editor_id_set_create_present_and_none_removes() {
        let mut list = ExtraDataList::new();
        // None while absent is a no-op.
        list.set_editor_id(None);
        assert!(list.get_extra_editor_id().is_none());
        // Some creates the entry holding the text.
        list.set_editor_id(Some("FirstID"));
        assert_eq!(
            list.get_extra_editor_id().map(|v| v.editor_id.as_str()),
            Some("FirstID")
        );
        // Some on the present path replaces the text; an empty text
        // is still text and does not remove the entry.
        list.set_editor_id(Some(""));
        assert_eq!(
            list.get_extra_editor_id().map(|v| v.editor_id.as_str()),
            Some("")
        );
        // None removes the entry.
        list.set_editor_id(None);
        assert!(list.get_extra_editor_id().is_none());
        assert!(!list.has_type(0x06));
    }
}

#[cfg(test)]
mod bespoke8d1b_tests {
    use super::*;

    /// Entry type bytes in list order (head first).
    fn entry_types(list: &ExtraDataList) -> Vec<u8> {
        list.entries().iter().map(|e| e.type_id()).collect()
    }

    #[test]
    fn decal_ref_upsert_creates_and_updates_records() {
        let mut list = ExtraDataList::new();
        // A zero key does nothing, not even creating the entry.
        list.add_decal_ref(0, [1, 2, 3], [4, 5, 6]);
        assert_eq!(list.count(), 0);
        // The first registration creates the entry and the record.
        list.add_decal_ref(0x111, [1, 2, 3], [4, 5, 6]);
        assert_eq!(entry_types(&list), vec![0x57]);
        let v = list.get_extra_decal_refs().expect("decal entry");
        assert_eq!(v.records.len(), 1);
        assert_eq!(v.records[0].key, 0x111);
        assert_eq!(v.records[0].first, [1, 2, 3]);
        assert_eq!(v.records[0].second, [4, 5, 6]);
        // The same key overwrites both arrays in place.
        list.add_decal_ref(0x111, [7, 8, 9], [10, 11, 12]);
        let v = list.get_extra_decal_refs().expect("decal entry");
        assert_eq!(v.records.len(), 1);
        assert_eq!(v.records[0].first, [7, 8, 9]);
        assert_eq!(v.records[0].second, [10, 11, 12]);
        // A new key appends a second record.
        list.add_decal_ref(0x222, [13, 14, 15], [16, 17, 18]);
        let v = list.get_extra_decal_refs().expect("decal entry");
        assert_eq!(v.records.len(), 2);
        assert_eq!(v.records[1].key, 0x222);
        assert_eq!(v.records[1].first, [13, 14, 15]);
        assert_eq!(v.records[1].second, [16, 17, 18]);
    }

    #[test]
    fn room_refs_append_to_their_own_lists() {
        let mut list = ExtraDataList::new();
        // No entry and a zero item: nothing is created.
        list.add_room_ref(0);
        list.add_room_ref_at_8(0);
        assert_eq!(list.count(), 0);
        // The first-list registration creates the entry and lands
        // only in the first list.
        list.add_room_ref(0xAAAA);
        let v = list.get_extra_room_data().expect("room entry");
        assert_eq!(v.data.refs, vec![0xAAAA]);
        assert!(v.data.refs_at_8.is_empty());
        assert_eq!(v.data.field_10, 0);
        // The second-list registration lands only in its own list.
        list.add_room_ref_at_8(0xBBBB);
        let v = list.get_extra_room_data().expect("room entry");
        assert_eq!(v.data.refs, vec![0xAAAA]);
        assert_eq!(v.data.refs_at_8, vec![0xBBBB]);
        // Duplicates are not appended again, in either list.
        list.add_room_ref(0xAAAA);
        list.add_room_ref_at_8(0xBBBB);
        let v = list.get_extra_room_data().expect("room entry");
        assert_eq!(v.data.refs.len(), 1);
        assert_eq!(v.data.refs_at_8.len(), 1);
        // With an entry present, the contains check runs for zero
        // too: zero is appended when not already recorded.
        list.add_room_ref(0);
        let v = list.get_extra_room_data().expect("room entry");
        assert_eq!(v.data.refs, vec![0xAAAA, 0]);
    }

    #[test]
    fn room_data_whole_struct_setter_carries_the_new_fields() {
        let mut list = ExtraDataList::new();
        let data = RoomData {
            flags: 3,
            refs: vec![1, 2],
            refs_at_8: vec![4],
            field_10: 0xCAFE_F00D,
        };
        list.set_room_data(Some(data.clone()));
        assert_eq!(entry_types(&list), vec![0x7B]);
        let v = list.get_extra_room_data().expect("room entry");
        assert_eq!(v.data, data);
        // The comparator is whole-struct: a difference in any of
        // the fields, the new ones included, reports a difference.
        let mut other = data.clone();
        assert!(!list.get_by_type(0x7B).unwrap().is_not_equal(
            Some(&ExtraData::ExtraRoomData(ExtraRoomData::new(other.clone())))
        ));
        other.refs_at_8.push(9);
        assert!(list.get_by_type(0x7B).unwrap().is_not_equal(
            Some(&ExtraData::ExtraRoomData(ExtraRoomData::new(other)))
        ));
        // Clearing removes the entry.
        list.set_room_data(None);
        assert_eq!(list.count(), 0);
    }

    #[test]
    fn activate_ref_flag_set_and_clear() {
        let mut list = ExtraDataList::new();
        // Absent + clear: nothing is created.
        list.set_activate_ref_flag(false);
        assert_eq!(list.count(), 0);
        // Absent + set: the entry is created with the flag set.
        list.set_activate_ref_flag(true);
        let v = list.get_extra_activate_ref().expect("activate entry");
        assert!(v.flag_14);
        assert!(v.entries.is_empty());
        // Present + clear: the flag clears, records survive.
        list.add_activate_ref(0x777);
        list.set_activate_ref_flag(false);
        let v = list.get_extra_activate_ref().expect("activate entry");
        assert!(!v.flag_14);
        assert_eq!(v.entries.len(), 1);
        // Present + set: the flag sets again.
        list.set_activate_ref_flag(true);
        assert!(list.get_extra_activate_ref().expect("activate entry").flag_14);
    }

    #[test]
    fn activate_ref_add_appends_zero_time_once() {
        let mut list = ExtraDataList::new();
        // A zero reference does nothing.
        list.add_activate_ref(0);
        assert_eq!(list.count(), 0);
        // The first registration creates the entry and the record
        // with a zero time.
        list.add_activate_ref(0x777);
        let v = list.get_extra_activate_ref().expect("activate entry");
        assert_eq!(v.entries.len(), 1);
        assert_eq!(v.entries[0].form, 0x777);
        assert_eq!(v.entries[0].time, 0.0);
        assert!(!v.flag_14);
        // A duplicate registration leaves the record untouched,
        // even after its time was set by the timed row.
        list.add_activate_ref_timed(0x777, 2.5);
        list.add_activate_ref(0x777);
        let v = list.get_extra_activate_ref().expect("activate entry");
        assert_eq!(v.entries.len(), 1);
        assert_eq!(v.entries[0].time, 2.5);
    }

    #[test]
    fn activate_ref_timed_upserts_and_overwrites_time() {
        let mut list = ExtraDataList::new();
        // A zero reference does nothing.
        list.add_activate_ref_timed(0, 1.0);
        assert_eq!(list.count(), 0);
        // Creation path: the record is appended with its time.
        list.add_activate_ref_timed(0x888, 1.5);
        let v = list.get_extra_activate_ref().expect("activate entry");
        assert_eq!(v.entries.len(), 1);
        assert_eq!(v.entries[0].form, 0x888);
        assert_eq!(v.entries[0].time, 1.5);
        // Found path: the time is overwritten, no new record.
        list.add_activate_ref_timed(0x888, 4.25);
        let v = list.get_extra_activate_ref().expect("activate entry");
        assert_eq!(v.entries.len(), 1);
        assert_eq!(v.entries[0].time, 4.25);
        // A second reference appends after the first.
        list.add_activate_ref_timed(0x999, 0.5);
        let v = list.get_extra_activate_ref().expect("activate entry");
        assert_eq!(v.entries.len(), 2);
        assert_eq!(v.entries[1].form, 0x999);
    }

    #[test]
    fn water_zone_map_add_sets_count_one_and_current() {
        let mut list = ExtraDataList::new();
        // Add on an absent entry: created, count stored as one,
        // the key becomes current, and its dword field returns.
        let returned = list.update_water_zone_map(0xA1, true, &[(0xA1, 2.0, 0xD00D)]);
        assert_eq!(returned, 0xD00D);
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.entries, vec![(0xA1, 1)]);
        assert_eq!(v.current, 0xA1);
        // Adding a second key moves the current item to it.
        let returned = list.update_water_zone_map(
            0xB2,
            true,
            &[(0xA1, 2.0, 0xD00D), (0xB2, 3.0, 0xBEEF)],
        );
        assert_eq!(returned, 0xBEEF);
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.entries, vec![(0xA1, 1), (0xB2, 1)]);
        assert_eq!(v.current, 0xB2);
        // A key whose float field is the smallest finite value
        // does not become current; the previous current stands
        // and its field is what returns.
        let returned = list.update_water_zone_map(
            0xC3,
            true,
            &[(0xA1, 2.0, 0xD00D), (0xB2, 3.0, 0xBEEF), (0xC3, f32::MIN, 0x1234)],
        );
        assert_eq!(returned, 0xBEEF);
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.entries, vec![(0xA1, 1), (0xB2, 1), (0xC3, 1)]);
        assert_eq!(v.current, 0xB2);
        // Re-adding an existing key stores its count as one again
        // (it does not accumulate).
        list.update_water_zone_map(
            0xC3,
            true,
            &[(0xA1, 2.0, 0xD00D), (0xB2, 3.0, 0xBEEF), (0xC3, 9.0, 0x1234)],
        );
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.entries, vec![(0xA1, 1), (0xB2, 1), (0xC3, 1)]);
        assert_eq!(v.current, 0xC3);
    }

    #[test]
    fn water_zone_map_add_nan_reading_never_becomes_current() {
        let mut list = ExtraDataList::new();
        // A key whose float field is NaN is recorded with count
        // one but never becomes the current item: the canon
        // comparison is unordered for NaN, so the current-set is
        // skipped and the row returns zero while current is unset.
        let returned = list.update_water_zone_map(0xD4, true, &[(0xD4, f32::NAN, 0xFEED)]);
        assert_eq!(returned, 0);
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.entries, vec![(0xD4, 1)]);
        assert_eq!(v.current, 0);
        // A normal key becomes current.
        let returned = list.update_water_zone_map(
            0xA1,
            true,
            &[(0xD4, f32::NAN, 0xFEED), (0xA1, 2.0, 0xD00D)],
        );
        assert_eq!(returned, 0xD00D);
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.current, 0xA1);
        // Adding another NaN key leaves the current item standing
        // and its field is what returns.
        let returned = list.update_water_zone_map(
            0xE5,
            true,
            &[(0xD4, f32::NAN, 0xFEED), (0xA1, 2.0, 0xD00D), (0xE5, f32::NAN, 0x1234)],
        );
        assert_eq!(returned, 0xD00D);
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.entries, vec![(0xD4, 1), (0xA1, 1), (0xE5, 1)]);
        assert_eq!(v.current, 0xA1);
    }

    #[test]
    fn water_zone_map_remove_decrements_erases_and_rescans() {
        // A count above one decrements and nothing else changes.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap {
            entries: vec![(0xA1, 2), (0xB2, 1)],
            current: 0xB2,
        }));
        let returned = list.update_water_zone_map(
            0xA1,
            false,
            &[(0xA1, 5.0, 0xAAAA), (0xB2, 1.0, 0xBBBB)],
        );
        assert_eq!(returned, 0xBBBB);
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.entries, vec![(0xA1, 1), (0xB2, 1)]);
        assert_eq!(v.current, 0xB2);
        // A count of one erases the key and rescans: the remaining
        // item with the strictly greatest float field becomes
        // current (the first such item wins a tie).
        let returned = list.update_water_zone_map(
            0xB2,
            false,
            &[(0xA1, 5.0, 0xAAAA), (0xB2, 1.0, 0xBBBB)],
        );
        assert_eq!(returned, 0xAAAA);
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.entries, vec![(0xA1, 1)]);
        assert_eq!(v.current, 0xA1);
        // Erasing the last item removes the entry and returns 0.
        let returned = list.update_water_zone_map(0xA1, false, &[(0xA1, 5.0, 0xAAAA)]);
        assert_eq!(returned, 0);
        assert!(list.get_extra_water_zone_map().is_none());
        assert_eq!(list.count(), 0);
        // A rescan where no remaining item exceeds the smallest
        // finite float leaves the current item unchanged — here
        // the just-erased key — and its field still returns.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap {
            entries: vec![(0xA1, 1), (0xB2, 1)],
            current: 0xA1,
        }));
        let returned = list.update_water_zone_map(
            0xA1,
            false,
            &[(0xA1, 7.0, 0xAAAA), (0xB2, f32::MIN, 0xBBBB)],
        );
        assert_eq!(returned, 0xAAAA);
        let v = list.get_extra_water_zone_map().expect("water entry");
        assert_eq!(v.entries, vec![(0xB2, 1)]);
        assert_eq!(v.current, 0xA1);
    }

    #[test]
    fn player_crime_list_seeds_then_appends_unconditionally() {
        let mut list = ExtraDataList::new();
        // The first call creates the entry with the item seeded
        // by the constructor.
        list.add_player_crime(0x51);
        let v = list.get_extra_player_crime_list().expect("crime entry");
        assert_eq!(v.items, vec![0x51]);
        // Later calls append, duplicates included.
        list.add_player_crime(0x52);
        list.add_player_crime(0x51);
        let v = list.get_extra_player_crime_list().expect("crime entry");
        assert_eq!(v.items, vec![0x51, 0x52, 0x51]);
    }

    #[test]
    fn data_value_76_slot_write_and_install_pairing() {
        let mut list = ExtraDataList::new();
        // Absent + zero value: nothing is created.
        list.write_data_value_76_slot(0, 1);
        assert_eq!(list.count(), 0);
        // Absent + non-zero: a fresh four-slot zeroed array is
        // installed, then the indexed store lands.
        list.write_data_value_76_slot(0xFEED, 2);
        let v = list.get_extra_data_value76().expect("76 entry");
        assert_eq!(v.slots, vec![0, 0, 0xFEED, 0]);
        // Present: an in-bounds store lands, zero included.
        list.write_data_value_76_slot(0, 2);
        list.write_data_value_76_slot(0xBEEF, 0);
        let v = list.get_extra_data_value76().expect("76 entry");
        assert_eq!(v.slots, vec![0xBEEF, 0, 0, 0]);
        // An out-of-range index leaves the array unchanged.
        list.write_data_value_76_slot(0x1234, 4);
        let v = list.get_extra_data_value76().expect("76 entry");
        assert_eq!(v.slots, vec![0xBEEF, 0, 0, 0]);
        // The install setter: a non-empty array replaces any
        // existing entry; an empty array only removes.
        list.set_data_value_76(vec![9, 8]);
        let v = list.get_extra_data_value76().expect("76 entry");
        assert_eq!(v.slots, vec![9, 8]);
        list.set_data_value_76(Vec::new());
        assert!(list.get_extra_data_value76().is_none());
        // The replace-pointer form of the same install behaves
        // the same way.
        list.replace_pointer_for_type_118(vec![5, 6, 7]);
        let v = list.get_extra_data_value76().expect("76 entry");
        assert_eq!(v.slots, vec![5, 6, 7]);
        list.replace_pointer_for_type_118(Vec::new());
        assert!(list.get_extra_data_value76().is_none());
        assert_eq!(list.count(), 0);
    }

    #[test]
    fn portal_ref_row_full_trace() {
        // The value object's list, holding its type 0x79 scalar.
        let mut value_list = ExtraDataList::new();
        value_list.add(ExtraData::ExtraRoom(ExtraRoom::new(0x5CA1)));
        let mut list = ExtraDataList::new();
        // Index 0 with a value: the 0x77 entry is created with a
        // two-slot array and the value stored at slot 0; the 0x79
        // scalar is returned.
        let returned = list.update_portal_ref_data(0, 0xAAAA, Some(&value_list));
        assert_eq!(returned, 0x5CA1);
        let v = list.get_extra_portal_ref_data().expect("77 entry");
        assert_eq!(v.slots, vec![0xAAAA, 0]);
        // Index 1 stores at slot 1.
        let returned = list.update_portal_ref_data(1, 0xBBBB, Some(&value_list));
        assert_eq!(returned, 0x5CA1);
        let v = list.get_extra_portal_ref_data().expect("77 entry");
        assert_eq!(v.slots, vec![0xAAAA, 0xBBBB]);
        // A zero value creates nothing and returns zero, but the
        // zero result is still written into a present 0x78 array.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue78(ExtraDataValue78::new(vec![1])));
        let returned = list.update_portal_ref_data(0, 0, None);
        assert_eq!(returned, 0);
        assert!(list.get_extra_portal_ref_data().is_none());
        let v = list.get_extra_data_value78().expect("78 entry");
        assert_eq!(v.slots.len(), 64);
        assert_eq!(v.slots[63], 0);
        // With a 0x78 array present, index 0 writes the returned
        // scalar at slot 63 and index 1 at slot 64 (grown).
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDataValue78(ExtraDataValue78::new(vec![7, 7, 7])));
        let returned = list.update_portal_ref_data(1, 0xCCCC, Some(&value_list));
        assert_eq!(returned, 0x5CA1);
        let v = list.get_extra_data_value78().expect("78 entry");
        assert_eq!(v.slots.len(), 65);
        assert_eq!(v.slots[64], 0x5CA1);
        assert_eq!(v.slots[63], 0);
        // An index past the created array's end stores nothing in
        // the 0x77 array and nothing in the 0x78 array.
        let returned = list.update_portal_ref_data(5, 0xDDDD, Some(&value_list));
        assert_eq!(returned, 0x5CA1);
        let v = list.get_extra_portal_ref_data().expect("77 entry");
        assert_eq!(v.slots, vec![0, 0xCCCC]);
        // The install setters pair with the row: non-empty
        // installs, empty only removes.
        list.set_portal_ref_data(vec![3, 4]);
        assert_eq!(list.get_extra_portal_ref_data().expect("77 entry").slots, vec![3, 4]);
        list.replace_pointer_for_type_119(vec![8]);
        assert_eq!(list.get_extra_portal_ref_data().expect("77 entry").slots, vec![8]);
        list.set_portal_ref_data(Vec::new());
        assert!(list.get_extra_portal_ref_data().is_none());
    }

    #[test]
    fn data_value_78_container_install_replaces_slots() {
        let mut list = ExtraDataList::new();
        // Absent + non-empty: the entry is created holding the
        // array.
        list.set_or_remove_container_pointer_for_type_120(vec![1, 2, 3]);
        assert_eq!(entry_types(&list), vec![0x78]);
        let v = list.get_extra_data_value78().expect("78 entry");
        assert_eq!(v.slots, vec![1, 2, 3]);
        // Present + non-empty: the array is replaced in place.
        list.set_or_remove_container_pointer_for_type_120(vec![4, 5]);
        assert_eq!(entry_types(&list), vec![0x78]);
        let v = list.get_extra_data_value78().expect("78 entry");
        assert_eq!(v.slots, vec![4, 5]);
        // Empty: the entry is removed; empty again does nothing.
        list.set_or_remove_container_pointer_for_type_120(Vec::new());
        assert!(list.get_extra_data_value78().is_none());
        list.set_or_remove_container_pointer_for_type_120(Vec::new());
        assert_eq!(list.count(), 0);
    }

    #[test]
    fn pointer_word_payloads_have_no_dword_projection() {
        // The payload word of each of these types is a pointer
        // (a list head or an array handle) in the original layout;
        // held inline in this model, none of them projects as a
        // dword, and the by-type dword getters read the absent
        // value, 0, for present entries.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraDecalRefs(ExtraDecalRefs {
            records: vec![DecalRefRecord::new(1, [2; 3], [3; 3])],
        }));
        list.add(ExtraData::ExtraPlayerCrimeList(ExtraPlayerCrimeList::new(vec![4])));
        list.add(ExtraData::ExtraDataValue76(ExtraDataValue76::new(vec![5])));
        list.add(ExtraData::ExtraPortalRefData(ExtraPortalRefData::new(vec![6])));
        list.add(ExtraData::ExtraDataValue78(ExtraDataValue78::new(vec![7])));
        for entry in list.entries() {
            assert_eq!(entry.payload_dword_at(0xC), None, "type {:#x}", entry.type_id());
        }
        assert_eq!(list.field_for_type_53_at_dword_0(), 0);
        assert_eq!(list.field_for_type_118_at_dword_0(), 0);
        assert_eq!(list.field_for_type_119_at_dword_0(), 0);
        assert_eq!(list.field_for_type_120_at_dword_0(), 0);
        // The mutable projection and the scalar store arm are
        // likewise absent for the record-list entry.
        let mut entry = ExtraData::ExtraDecalRefs(ExtraDecalRefs::new());
        assert!(entry.payload_dword_mut(0xC).is_none());
        assert!(list.field_ref_for_type_87_at_dword_0().is_none());
        let mut entry78 = ExtraData::ExtraDataValue78(ExtraDataValue78::new(vec![7]));
        assert!(!entry78.set_payload_dword_at(0xC, 0xFFFF));
        assert_eq!(
            list.get_extra_data_value78().map(|v| v.slots.clone()),
            Some(vec![7])
        );
        // The water-zone map's address getter still reports the
        // entry through its stored current word.
        let mut list = ExtraDataList::new();
        list.add(ExtraData::ExtraWaterZoneMap(ExtraWaterZoneMap {
            entries: vec![(9, 1)],
            current: 9,
        }));
        assert_eq!(list.field_ref_shared_for_type_126_at_dword_0(), Some(&9));
    }
}

#[cfg(test)]
mod bespoke8d2_tests {
    use super::*;

    // ---- L430: type 0x7C guarded reference registration ----

    #[test]
    fn guarded_ref_creates_entry_and_appends() {
        let mut list = ExtraDataList::new();
        list.add_guarded_ref(0x1111);
        let v = list.get_extra_guarded_ref_data().expect("entry created");
        assert_eq!(v.entries, vec![0x1111]);
        assert_eq!(list.get_by_type(0x7C).map(|e| e.type_id()), Some(0x7C));
    }

    #[test]
    fn guarded_ref_appends_if_absent_only() {
        let mut list = ExtraDataList::new();
        list.add_guarded_ref(0x1111);
        list.add_guarded_ref(0x1111);
        list.add_guarded_ref(0x2222);
        list.add_guarded_ref(0x1111);
        let v = list.get_extra_guarded_ref_data().expect("entry present");
        assert_eq!(v.entries, vec![0x1111, 0x2222]);
        assert_eq!(list.count(), 1);
    }

    // ---- L548: type 0x02 cell 3D node setter ----

    #[test]
    fn cell3d_creates_and_stores_node() {
        let mut list = ExtraDataList::new();
        list.set_cell_3d_node(0xAAAA);
        let v = list.get_extra_cell3_d().expect("entry created");
        assert_eq!(v.cell_node, 0xAAAA);
        assert_eq!(list.get_by_type(0x02).map(|e| e.type_id()), Some(0x02));
    }

    #[test]
    fn cell3d_present_store_replaces_node() {
        let mut list = ExtraDataList::new();
        list.set_cell_3d_node(0xAAAA);
        list.set_cell_3d_node(0xBBBB);
        assert_eq!(list.get_extra_cell3_d().map(|v| v.cell_node), Some(0xBBBB));
        assert_eq!(list.count(), 1);
    }

    #[test]
    fn cell3d_zero_on_zero_stored_removes_entry() {
        let mut list = ExtraDataList::new();
        list.set_cell_3d_node(0xAAAA);
        // A zero store into an entry holding a non-zero node runs
        // the assign path: the entry stays, holding zero.
        list.set_cell_3d_node(0);
        assert_eq!(list.get_extra_cell3_d().map(|v| v.cell_node), Some(0));
        // A zero call with zero already stored removes the entry.
        list.set_cell_3d_node(0);
        assert!(list.get_extra_cell3_d().is_none());
        assert_eq!(list.count(), 0);
    }

    #[test]
    fn cell3d_zero_without_entry_does_nothing() {
        let mut list = ExtraDataList::new();
        list.set_cell_3d_node(0);
        assert!(list.get_extra_cell3_d().is_none());
        assert_eq!(list.count(), 0);
    }

    // ---- L549: type 0x01 Havok first-reference setter ----

    #[test]
    fn havok_first_ref_create_seeds_first_word() {
        let mut list = ExtraDataList::new();
        list.set_havok_first_ref(0x1234);
        let v = list.get_extra_havok().expect("entry created");
        assert_eq!(v.first_ref, 0x1234);
        assert_eq!(v.second_ref, 0);
        assert_eq!(list.get_by_type(0x01).map(|e| e.type_id()), Some(0x01));
    }

    #[test]
    fn havok_first_ref_present_store_keeps_second_word() {
        let mut list = ExtraDataList::new();
        list.set_havok_second_ref(0x9ABC);
        list.set_havok_first_ref(0x5678);
        let v = list.get_extra_havok().expect("entry present");
        assert_eq!(v.first_ref, 0x5678);
        assert_eq!(v.second_ref, 0x9ABC);
        assert_eq!(list.count(), 1);
    }

    #[test]
    fn havok_first_ref_null_removes_entry() {
        let mut list = ExtraDataList::new();
        list.set_havok_first_ref(0x1234);
        list.set_havok_first_ref(0);
        assert!(list.get_extra_havok().is_none());
        assert_eq!(list.count(), 0);
    }

    #[test]
    fn havok_first_ref_null_without_entry_does_nothing() {
        let mut list = ExtraDataList::new();
        list.set_havok_first_ref(0);
        assert!(list.get_extra_havok().is_none());
        assert_eq!(list.count(), 0);
    }

    // ---- L551: type 0x01 Havok second-reference setter ----

    #[test]
    fn havok_second_ref_create_seeds_second_word_only() {
        let mut list = ExtraDataList::new();
        list.set_havok_second_ref(0x9ABC);
        let v = list.get_extra_havok().expect("entry created");
        assert_eq!(v.first_ref, 0);
        assert_eq!(v.second_ref, 0x9ABC);
    }

    #[test]
    fn havok_second_ref_present_store_and_null_store() {
        let mut list = ExtraDataList::new();
        list.set_havok_first_ref(0x1234);
        list.set_havok_second_ref(0x9ABC);
        assert_eq!(list.get_extra_havok().map(|v| v.second_ref), Some(0x9ABC));
        // A null store into a present entry stores zero; the entry
        // and its first word are untouched.
        list.set_havok_second_ref(0);
        let v = list.get_extra_havok().expect("entry still present");
        assert_eq!(v.first_ref, 0x1234);
        assert_eq!(v.second_ref, 0);
    }

    #[test]
    fn havok_second_ref_null_without_entry_creates_nothing() {
        // The original code has no defined result on this path (it
        // writes through the missing entry); the port models the
        // defined paths only and leaves the list unchanged.
        let mut list = ExtraDataList::new();
        list.set_havok_second_ref(0);
        assert!(list.get_extra_havok().is_none());
        assert_eq!(list.count(), 0);
    }

    // ---- L560: type 0x0A cell canopy shadow mask setter ----

    #[test]
    fn canopy_create_stores_fields_and_hands_out_rect() {
        let mut list = ExtraDataList::new();
        let rect = list.set_cell_canopy_shadow_mask(3, 0x777).map(|r| *r);
        // The rectangle's second word is zero by the constructor's
        // own store (proven); the first word's zero is the port's
        // modelling choice for a word the constructor never
        // stores, not a proven default.
        assert_eq!(rect, Some([0, 0]));
        let v = list.get_extra_cell_canopy_shadow_mask().expect("entry created");
        assert_eq!(v.state, 3);
        assert_eq!(v.texture, 0x777);
        assert_eq!(list.get_by_type(0x0A).map(|e| e.type_id()), Some(0x0A));
    }

    #[test]
    fn canopy_present_store_updates_state_and_texture() {
        let mut list = ExtraDataList::new();
        assert!(list.set_cell_canopy_shadow_mask(3, 0x777).is_some());
        let rect = list.set_cell_canopy_shadow_mask(5, 0x888).map(|r| *r);
        assert_eq!(rect, Some([0, 0]));
        let v = list.get_extra_cell_canopy_shadow_mask().expect("entry present");
        assert_eq!(v.state, 5);
        assert_eq!(v.texture, 0x888);
        assert_eq!(list.count(), 1);
    }

    #[test]
    fn canopy_zero_state_removes_and_hands_out_nothing() {
        let mut list = ExtraDataList::new();
        assert!(list.set_cell_canopy_shadow_mask(3, 0x777).is_some());
        // Zero state removes the entry; the rectangle is not
        // handed out on this path.
        assert_eq!(list.set_cell_canopy_shadow_mask(0, 0x777), None);
        assert!(list.get_extra_cell_canopy_shadow_mask().is_none());
        assert_eq!(list.count(), 0);
        // Zero state with no entry likewise hands out nothing and
        // creates nothing.
        assert_eq!(list.set_cell_canopy_shadow_mask(0, 0x777), None);
        assert_eq!(list.count(), 0);
    }

    // ---- Type 0x0A accessor arms ----

    #[test]
    fn canopy_accessor_arms() {
        let mut list = ExtraDataList::new();
        assert!(list.set_cell_canopy_shadow_mask(3, 0x777).is_some());
        let entry = list.get_by_type(0x0A).expect("entry present").clone();
        assert_eq!(entry.payload_dword_at(0xC), Some(3));
        assert_eq!(entry.payload_dword_at(0x10), Some(0x777));
        // The rectangle region is not a dword projection; it is
        // handed out by reference at 0x14 only.
        assert_eq!(entry.payload_dword_at(0x14), None);
        assert_eq!(entry.payload_dword_ref(0x14), Some(&0));
        assert_eq!(entry.payload_dword_ref(0xC), None);
        assert_eq!(entry.payload_dword_ref(0x10), None);
    }
}
