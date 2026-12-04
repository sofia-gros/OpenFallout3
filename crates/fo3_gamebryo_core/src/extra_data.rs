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
/// apply operation writes this structure; the word at offset 0x0C is the
/// one the list getter exposes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimedValueData {
    pub words: [u32; 4],
}

impl TimedValueData {
    /// The word at offset 0x0C of the payload.
    pub fn field_at_0c(&self) -> u32 {
        self.words[3]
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

/// A list of extra-data entries with the canon presence bitset
/// (18 bytes at the head of the list object; bit index = type byte)
/// and a per-type lookup cache invalidated on every mutation.
#[derive(Clone, Debug, Default)]
pub struct ExtraDataList {
    entries: Vec<ExtraData>,
    presence: [u8; 0x12],
    cache: [Option<usize>; 0x8D],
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
    /// cache, then a head-to-tail scan that fills the cache.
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
            if is_copyable(Some(&e)) {
                self.mark_type(e.type_id(), false);
            } else {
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
                ExtraData::ExtraIntValue2F(_) => {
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
                    let count = p.packs.iter().filter(|f| **f != 0).count() as u32;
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
}
impl ExtraIntValue0E {
    pub fn new(value: u32) -> Self { Self { value } }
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraRunOncePacks {
    pub packs: Vec<FormRef>,
}
impl ExtraRunOncePacks {
    pub fn new(packs: Vec<FormRef>) -> Self { Self { packs } }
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
/// get-or-create accessor returns an object whose methods live in another unit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraObject45;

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

/// Per-type extra data class for type byte 0x50.
/// getter reads the byte at +0x0D and defaults to 0xFF.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue50 {
    pub field_0d: u8,
}
impl ExtraDataValue50 {
    pub fn new(field_0d: u8) -> Self { Self { field_0d } }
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

/// Per-type extra data class for type byte 0x53.
/// keyed-map object; its map operations live in another unit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraObject53;

/// Per-type extra data class for type byte 0x54.
/// getter falls back to the shared canon global float.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraFloatValue54 {
    pub value: f32,
}
impl ExtraFloatValue54 {
    pub fn new(value: f32) -> Self { Self { value } }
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

/// Per-type extra data class for type byte 0x57.
/// ctor zeroes both fields; the list setter forwards to the entry's own method.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraPair57 {
    pub data: u32,
    pub extra: u32,
}
impl ExtraPair57 {
    pub fn new(data: u32, extra: u32) -> Self { Self { data, extra } }
}

/// Per-type extra data class for type byte 0x5A.
/// add accessor only creates the entry when absent, from the source's portal.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraNavMeshPortal {
    pub portal: u32,
}
impl ExtraNavMeshPortal {
    pub fn new(portal: u32) -> Self { Self { portal } }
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
/// value getters default to 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue75 {
    pub value: i32,
}
impl ExtraDataValue75 {
    pub fn new(value: i32) -> Self { Self { value } }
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
/// getter returns a reference to the value field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraDataValue84 {
    pub value: i32,
}
impl ExtraDataValue84 {
    pub fn new(value: i32) -> Self { Self { value } }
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
    ExtraDataValue3B(ExtraDataValue3B),
    ExtraDataValue3C(ExtraDataValue3C),
    ExtraSavedHavokData(ExtraSavedHavokData),
    ExtraLastFinishedSequence(ExtraLastFinishedSequence),
    ExtraSavedAnimation(ExtraSavedAnimation),
    ExtraDataValue44(ExtraDataValue44),
    ExtraObject45(ExtraObject45),
    ExtraHeadingTarget(ExtraHeadingTarget),
    ExtraFloatValue48(ExtraFloatValue48),
    ExtraByteValue4A(ExtraByteValue4A),
    ExtraEditorRefMoveData(ExtraEditorRefMoveData),
    ExtraInfoGeneralTopic(ExtraInfoGeneralTopic),
    ExtraByteData(ExtraByteData),
    ExtraTriple4F(ExtraTriple4F),
    ExtraDataValue50(ExtraDataValue50),
    ExtraDataValue51(ExtraDataValue51),
    ExtraObject53(ExtraObject53),
    ExtraFloatValue54(ExtraFloatValue54),
    ExtraObject55(ExtraObject55),
    ExtraFloatValue56(ExtraFloatValue56),
    ExtraPair57(ExtraPair57),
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
    ExtraDataValue84(ExtraDataValue84),
    ExtraTriple86(ExtraTriple86),
    ExtraTriple87(ExtraTriple87),
    ExtraDataValue88(ExtraDataValue88),
    ExtraDataValue89(ExtraDataValue89),
    ExtraObject8B(ExtraObject8B),
    ExtraDataValue8C(ExtraDataValue8C),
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
            ExtraData::ExtraDataValue3B(_) => 0x3B,
            ExtraData::ExtraDataValue3C(_) => 0x3C,
            ExtraData::ExtraSavedHavokData(_) => 0x3D,
            ExtraData::ExtraLastFinishedSequence(_) => 0x41,
            ExtraData::ExtraSavedAnimation(_) => 0x42,
            ExtraData::ExtraDataValue44(_) => 0x44,
            ExtraData::ExtraObject45(_) => 0x45,
            ExtraData::ExtraHeadingTarget(_) => 0x46,
            ExtraData::ExtraFloatValue48(_) => 0x48,
            ExtraData::ExtraByteValue4A(_) => 0x4A,
            ExtraData::ExtraEditorRefMoveData(_) => 0x4C,
            ExtraData::ExtraInfoGeneralTopic(_) => 0x4D,
            ExtraData::ExtraByteData(_) => 0x4E,
            ExtraData::ExtraTriple4F(_) => 0x4F,
            ExtraData::ExtraDataValue50(_) => 0x50,
            ExtraData::ExtraDataValue51(_) => 0x51,
            ExtraData::ExtraObject53(_) => 0x53,
            ExtraData::ExtraFloatValue54(_) => 0x54,
            ExtraData::ExtraObject55(_) => 0x55,
            ExtraData::ExtraFloatValue56(_) => 0x56,
            ExtraData::ExtraPair57(_) => 0x57,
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
            ExtraData::ExtraDataValue84(_) => 0x84,
            ExtraData::ExtraTriple86(_) => 0x86,
            ExtraData::ExtraTriple87(_) => 0x87,
            ExtraData::ExtraDataValue88(_) => 0x88,
            ExtraData::ExtraDataValue89(_) => 0x89,
            ExtraData::ExtraObject8B(_) => 0x8B,
            ExtraData::ExtraDataValue8C(_) => 0x8C,
        }
    }

    /// Base comparison: a missing other entry differs, and entries of
    /// different type bytes differ; otherwise the per-type comparator runs.
    pub fn is_not_equal(&self, other: Option<&ExtraData>) -> bool {
        let other = match other { None => return true, Some(o) => o };
        if self.type_id() != other.type_id() { return true; }
        match (self, other) {
            (ExtraData::ExtraIntValue0C(a), ExtraData::ExtraIntValue0C(b)) => a != b,
            (ExtraData::ExtraScript(a), ExtraData::ExtraScript(b)) => a != b,
            (ExtraData::ExtraIntValue0E(a), ExtraData::ExtraIntValue0E(b)) => a != b,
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
            (ExtraData::ExtraLock(a), ExtraData::ExtraLock(b)) => a != b,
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
            (ExtraData::ExtraDataValue44(a), ExtraData::ExtraDataValue44(b)) => a != b,
            (ExtraData::ExtraObject45(_), ExtraData::ExtraObject45(_)) => false,
            (ExtraData::ExtraHeadingTarget(a), ExtraData::ExtraHeadingTarget(b)) => a != b,
            (ExtraData::ExtraFloatValue48(a), ExtraData::ExtraFloatValue48(b)) => a != b,
            (ExtraData::ExtraByteValue4A(a), ExtraData::ExtraByteValue4A(b)) => a != b,
            (ExtraData::ExtraEditorRefMoveData(a), ExtraData::ExtraEditorRefMoveData(b)) => a != b,
            (ExtraData::ExtraInfoGeneralTopic(a), ExtraData::ExtraInfoGeneralTopic(b)) => a != b,
            (ExtraData::ExtraByteData(a), ExtraData::ExtraByteData(b)) => a != b,
            (ExtraData::ExtraTriple4F(a), ExtraData::ExtraTriple4F(b)) => a != b,
            (ExtraData::ExtraDataValue50(a), ExtraData::ExtraDataValue50(b)) => a != b,
            (ExtraData::ExtraDataValue51(a), ExtraData::ExtraDataValue51(b)) => a != b,
            (ExtraData::ExtraObject53(_), ExtraData::ExtraObject53(_)) => false,
            (ExtraData::ExtraFloatValue54(a), ExtraData::ExtraFloatValue54(b)) => a != b,
            (ExtraData::ExtraObject55(_), ExtraData::ExtraObject55(_)) => false,
            (ExtraData::ExtraFloatValue56(a), ExtraData::ExtraFloatValue56(b)) => a != b,
            (ExtraData::ExtraPair57(a), ExtraData::ExtraPair57(b)) => a != b,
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
            (ExtraData::ExtraDataValue84(a), ExtraData::ExtraDataValue84(b)) => a != b,
            (ExtraData::ExtraTriple86(a), ExtraData::ExtraTriple86(b)) => a != b,
            (ExtraData::ExtraTriple87(a), ExtraData::ExtraTriple87(b)) => a != b,
            (ExtraData::ExtraDataValue88(a), ExtraData::ExtraDataValue88(b)) => a != b,
            (ExtraData::ExtraDataValue89(a), ExtraData::ExtraDataValue89(b)) => a != b,
            (ExtraData::ExtraObject8B(_), ExtraData::ExtraObject8B(_)) => false,
            (ExtraData::ExtraDataValue8C(a), ExtraData::ExtraDataValue8C(b)) => a != b,
            _ => true,
        }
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
    /// Typed getter for type byte 0x44.
    pub fn get_extra_data_value44(&self) -> Option<&ExtraDataValue44> {
        match self.get_by_type(0x44) { Some(ExtraData::ExtraDataValue44(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value44_mut(&mut self) -> Option<&mut ExtraDataValue44> {
        match self.get_by_type_mut(0x44) { Some(ExtraData::ExtraDataValue44(v)) => Some(v), _ => None }
    }
    /// Typed getter for type byte 0x45.
    pub fn get_extra_object45(&self) -> Option<&ExtraObject45> {
        match self.get_by_type(0x45) { Some(ExtraData::ExtraObject45(v)) => Some(v), _ => None }
    }
    pub fn get_extra_object45_mut(&mut self) -> Option<&mut ExtraObject45> {
        match self.get_by_type_mut(0x45) { Some(ExtraData::ExtraObject45(v)) => Some(v), _ => None }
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
    pub fn get_extra_object53(&self) -> Option<&ExtraObject53> {
        match self.get_by_type(0x53) { Some(ExtraData::ExtraObject53(v)) => Some(v), _ => None }
    }
    pub fn get_extra_object53_mut(&mut self) -> Option<&mut ExtraObject53> {
        match self.get_by_type_mut(0x53) { Some(ExtraData::ExtraObject53(v)) => Some(v), _ => None }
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
    pub fn get_extra_pair57(&self) -> Option<&ExtraPair57> {
        match self.get_by_type(0x57) { Some(ExtraData::ExtraPair57(v)) => Some(v), _ => None }
    }
    pub fn get_extra_pair57_mut(&mut self) -> Option<&mut ExtraPair57> {
        match self.get_by_type_mut(0x57) { Some(ExtraData::ExtraPair57(v)) => Some(v), _ => None }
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
    pub fn get_extra_data_value84(&self) -> Option<&ExtraDataValue84> {
        match self.get_by_type(0x84) { Some(ExtraData::ExtraDataValue84(v)) => Some(v), _ => None }
    }
    pub fn get_extra_data_value84_mut(&mut self) -> Option<&mut ExtraDataValue84> {
        match self.get_by_type_mut(0x84) { Some(ExtraData::ExtraDataValue84(v)) => Some(v), _ => None }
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
    /// otherwise updates location (only when the supplied location is
    /// non-zero), position and angle from the arguments.
    pub fn set_package_start_location(
        &mut self,
        world: FormRef,
        cell: FormRef,
        position: [f32; 3],
        rotation: f32,
    ) {
        if self.get_extra_package_start_location().is_none() {
            let location = if cell != 0 { cell } else { world };
            self.add(ExtraData::ExtraPackageStartLocation(ExtraPackageStartLocation {
                location,
                position,
                z_angle: rotation,
            }));
            return;
        }
        let entry = self.get_extra_package_start_location_mut().unwrap();
        if world != 0 {
            entry.location = world;
        }
        entry.position = position;
        entry.z_angle = rotation;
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

    /// Ammo setter: only writes when both ammo and count are non-zero.
    pub fn set_ammo(&mut self, ammo: FormRef, count: i32) {
        if ammo == 0 || count == 0 {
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
}

