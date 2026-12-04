//! Actor base data component: the per-actor-base values shared by creature
//! and character forms — base flags, level words, karma, faction ranks,
//! death item, voice type and template inheritance — together with their
//! change notification, save/load and master-file resolution behaviour.
//!
//! The component is plain data. Everything that belongs to the owning form,
//! the change manager, the save/load streams or the global form registry is
//! reached through the small host traits below, so the element-level
//! behaviour of the original component is preserved without depending on
//! those subsystems being ported first.

/// Source-file path reported in this component's save/load diagnostics.
const DIAGNOSTIC_SOURCE_FILE: &str =
    "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout Shared\\TESActorBaseData.cpp";

/// Line reported by the save-size diagnostic.
const SAVE_SIZE_DIAGNOSTIC_LINE: i32 = 3028;
/// Line reported by the save diagnostic.
const SAVE_DIAGNOSTIC_LINE: i32 = 3069;
/// Line reported by the block-header diagnostic during load.
const LOAD_HEADER_DIAGNOSTIC_LINE: i32 = 3078;
/// Line reported by the block overrun/underrun diagnostics during load.
const LOAD_SIZE_DIAGNOSTIC_LINE: i32 = 3112;

/// Change flag raised on the owning form when the "female" base flag (flag
/// bit 1) is toggled through the change manager.
const FEMALE_CHANGE_FLAG: u32 = 0x1000000;
/// Change flag passed to the owning form's change notification by every
/// field setter in this component.
const FIELD_CHANGE_FLAG: u32 = 2;

/// Karma clamp bounds applied by the karma setter.
const KARMA_MINIMUM: f32 = -1000.0;
const KARMA_MAXIMUM: f32 = 1000.0;

/// Karma values that name the five karma levels, in level order.
const KARMA_LEVEL_VALUES: [f32; 5] = [500.0, 0.0, -500.0, 900.0, -900.0];
/// Karma thresholds separating the levels: the level of a karma value is
/// decided against -750 / -250 / 250 / 750.
const KARMA_THRESHOLD_LOWEST: f32 = -750.0;
const KARMA_THRESHOLD_LOW: f32 = -250.0;
const KARMA_THRESHOLD_HIGH: f32 = 250.0;
const KARMA_THRESHOLD_HIGHEST: f32 = 750.0;
/// Tolerance of the near-equality test used by the karma fixup.
const KARMA_NEAR_TOLERANCE: f32 = 0.001;

/// One faction membership of an actor base: the faction (a form token; a
/// raw form ID before master-file resolution, the resolved form token
/// afterwards) and the member's rank within it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActorBaseFactionRank {
    /// Faction form token, or 0 for none.
    pub faction: u32,
    /// Rank within the faction.
    pub rank: i8,
}

/// The actor base data component. Field order follows the component's
/// stored layout: a 24-byte data block (flags through template flags),
/// followed by the death item, voice type and template form tokens and
/// the faction rank list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActorBaseData {
    /// Base flags word.
    pub flags: u32,
    /// Level word.
    pub level: u16,
    /// Stored word at offset 0x0A of the component.
    pub word_0a: i16,
    /// Stored word at offset 0x0C of the component.
    pub word_0c: u16,
    /// Stored word at offset 0x0E of the component.
    pub word_0e: i16,
    /// Stored word at offset 0x10 of the component.
    pub word_10: u16,
    /// Stored word at offset 0x12 of the component.
    pub word_12: u16,
    /// Karma, kept inside [-1000, 1000] by its setter.
    pub karma: f32,
    /// Stored word at offset 0x18 of the component.
    pub word_18: u16,
    /// Template inheritance flags word.
    pub template_flags: u16,
    /// Death item form token, or 0 for none.
    pub death_item: u32,
    /// Voice type form token, or 0 for none.
    pub voice_type: u32,
    /// Template form token, or 0 for none.
    pub template_form: u32,
    /// Faction memberships, in list order.
    pub factions: Vec<ActorBaseFactionRank>,
}

/// The owning form and change-manager side of the flag setter: whether a
/// change flag is already recorded for the form, and setting or clearing
/// recorded change flags on it.
pub trait ActorBaseFlagHost {
    /// Whether `change_flags` is already recorded for the owning form.
    fn change_recorded(&mut self, change_flags: u32) -> bool;
    /// Record `change_flags` on the owning form.
    fn set_changed(&mut self, change_flags: u32);
    /// Remove `change_flags` from the owning form's recorded changes.
    fn clear_changed(&mut self, change_flags: u32);
}

/// Information about the form currently being saved, as the save stream
/// exposes it to component save code for diagnostics.
#[derive(Clone, Debug)]
pub struct SaveFormInfo {
    /// Form ID of the form being saved.
    pub form_id: u32,
    /// Display name of the form being saved.
    pub form_name: String,
    /// Flags of the form being saved.
    pub flags: u32,
}

/// The save stream as this component uses it: optional block headers,
/// plain byte writes, form-ID writes, absolute-position patching of the
/// two-byte counts written earlier, and the save diagnostic channel.
pub trait ActorBaseSaveStream {
    /// Whether block headers ('BLOK' tag + block size) are written.
    fn block_headers_enabled(&self) -> bool;
    /// Append raw bytes at the current position.
    fn write_bytes(&mut self, bytes: &[u8]);
    /// Append one form ID, applying the stream's ID translation.
    fn write_form_id(&mut self, form_id: u32);
    /// Current write position, as recorded for later patching.
    fn position(&self) -> u32;
    /// Overwrite the two bytes at a previously recorded position.
    fn patch_u16_at(&mut self, position: u32, value: u16);
    /// Whether save diagnostics are enabled globally.
    fn diagnostics_enabled(&self) -> bool;
    /// The form currently being saved, if the stream tracks one.
    fn save_info(&self) -> Option<SaveFormInfo>;
    /// Emit one save diagnostic message.
    fn report_save_diagnostic(&mut self, message: String);
}

/// Information about the form currently being loaded, as the load stream
/// exposes it to component load code for diagnostics.
#[derive(Clone, Debug)]
pub struct LoadFormInfo {
    /// Form ID of the form being loaded.
    pub form_id: u32,
    /// Display name of the form being loaded.
    pub form_name: String,
    /// Version of the form being loaded.
    pub version: u32,
    /// Flags of the form being loaded.
    pub flags: u32,
}

/// The load stream as this component uses it: optional block headers,
/// plain byte reads, form-ID reads with the stream's ID translation, and
/// the load diagnostic channel.
pub trait ActorBaseLoadStream {
    /// Whether block headers ('BLOK' tag + block size) are present.
    fn block_headers_enabled(&self) -> bool;
    /// Fill `out` with bytes read at the current position.
    fn read_bytes(&mut self, out: &mut [u8]);
    /// Read one form ID, applying the stream's ID translation.
    fn read_form_id(&mut self) -> u32;
    /// Current read position.
    fn position(&self) -> u32;
    /// The form currently being loaded, if the stream tracks one.
    fn load_info(&self) -> Option<LoadFormInfo>;
    /// Version of the stream being loaded.
    fn stream_version(&self) -> u32;
    /// Emit one load diagnostic message.
    fn report_diagnostic(&mut self, message: String);
}

/// A source that can hand this component its 24-byte data block: the
/// owning form, when the form carries the block in its own storage.
pub trait ActorBaseBlockSource {
    /// Whether the source form's data block is authoritative (the form's
    /// "block present" flag).
    fn block_is_authoritative(&self) -> bool;
    /// Copy the source's 24-byte data block into `out`.
    fn read_data_block(&self, out: &mut [u8; 24]);
}

/// The owning form as master-file resolution sees it.
#[derive(Clone, Debug)]
pub struct ActorBaseResolveOwner {
    /// Token of the file the owner was loaded from, if any.
    pub file_token: Option<u32>,
    /// Form ID of the owner, for diagnostics.
    pub form_id: u32,
    /// Editor name of the owner, for diagnostics.
    pub editor_name: String,
}

/// Runtime state of the one-time karma table validation and fixup: the
/// validation state (-1 = not yet validated, 0 = table sound, 1 = table
/// broken, fixup active) and the three spans computed when the table is
/// found broken.
#[derive(Clone, Copy, Debug)]
pub struct KarmaFixupState {
    /// Validation state: -1 unchecked, 0 sound, 1 broken.
    pub table_state: i32,
    /// Span between the highest karma threshold and the high threshold.
    pub span_above_high: f32,
    /// Span between the high and low karma thresholds.
    pub span_high_to_low: f32,
    /// Span between the lowest karma threshold and the low threshold.
    pub span_lowest_to_low: f32,
}

impl Default for KarmaFixupState {
    fn default() -> Self {
        KarmaFixupState {
            table_state: -1,
            span_above_high: 0.0,
            span_high_to_low: 0.0,
            span_lowest_to_low: 0.0,
        }
    }
}

/// The karma level (0..4) of a karma value, decided by the level
/// thresholds: at or below -750 is level 4, at or below -250 is level 2,
/// at or above 750 is level 3, at or above 250 is level 0, anything in
/// between is level 1.
fn karma_level_of(karma: f32) -> i32 {
    let mut level = 1;
    if karma <= KARMA_THRESHOLD_LOW {
        level = if karma <= KARMA_THRESHOLD_LOWEST { 4 } else { 2 };
    } else if karma >= KARMA_THRESHOLD_HIGH {
        level = if karma >= KARMA_THRESHOLD_HIGHEST { 3 } else { 0 };
    }
    level
}

/// Whether two karma values are near each other (difference strictly
/// below the karma tolerance, in either direction).
fn karma_near(a: f32, b: f32) -> bool {
    if a > b {
        a - b < KARMA_NEAR_TOLERANCE
    } else {
        b - a < KARMA_NEAR_TOLERANCE
    }
}

/// Whether two floats are near each other within `epsilon`; a negative
/// epsilon never matches.
fn float_near(a: f32, b: f32, epsilon: f32) -> bool {
    if epsilon < 0.0 {
        return false;
    }
    (if a > b { a - b } else { b - a }) < epsilon
}

impl ActorBaseData {
    /// The component's 24-byte stored data block, in layout order:
    /// flags, level, the six stored words, karma, the offset-0x18 word
    /// and the template flags.
    pub fn data_block_bytes(&self) -> [u8; 24] {
        let mut block = [0u8; 24];
        block[0..4].copy_from_slice(&self.flags.to_le_bytes());
        block[4..6].copy_from_slice(&self.level.to_le_bytes());
        block[6..8].copy_from_slice(&self.word_0a.to_le_bytes());
        block[8..10].copy_from_slice(&self.word_0c.to_le_bytes());
        block[10..12].copy_from_slice(&self.word_0e.to_le_bytes());
        block[12..14].copy_from_slice(&self.word_10.to_le_bytes());
        block[14..16].copy_from_slice(&self.word_12.to_le_bytes());
        block[16..20].copy_from_slice(&self.karma.to_le_bytes());
        block[20..22].copy_from_slice(&self.word_18.to_le_bytes());
        block[22..24].copy_from_slice(&self.template_flags.to_le_bytes());
        block
    }

    /// Replace the fields covered by the 24-byte stored data block.
    pub fn set_data_block_bytes(&mut self, block: &[u8; 24]) {
        self.flags = u32::from_le_bytes(block[0..4].try_into().unwrap());
        self.level = u16::from_le_bytes(block[4..6].try_into().unwrap());
        self.word_0a = i16::from_le_bytes(block[6..8].try_into().unwrap());
        self.word_0c = u16::from_le_bytes(block[8..10].try_into().unwrap());
        self.word_0e = i16::from_le_bytes(block[10..12].try_into().unwrap());
        self.word_10 = u16::from_le_bytes(block[12..14].try_into().unwrap());
        self.word_12 = u16::from_le_bytes(block[14..16].try_into().unwrap());
        self.karma = f32::from_le_bytes(block[16..20].try_into().unwrap());
        self.word_18 = u16::from_le_bytes(block[20..22].try_into().unwrap());
        self.template_flags = u16::from_le_bytes(block[22..24].try_into().unwrap());
    }

    /// The level value other code reads from this component.
    pub fn level_value(&self) -> u16 {
        self.level
    }

    /// The voice type value other code reads from this component.
    pub fn voice_type_value(&self) -> u32 {
        self.voice_type
    }

    /// Set or clear one base flag. When the flag actually changes and the
    /// flag is bit 1, the change is reconciled with the change manager:
    /// the female change flag is recorded on the owning form when it is
    /// not already recorded, and removed when it is. For any other flag,
    /// a change records the field change flag when `mark_modified` is
    /// set. The flag itself is updated last, in both cases. `host` is
    /// the owning form side; pass `None` when this component is not part
    /// of a form.
    pub fn set_flag(
        &mut self,
        flag: u32,
        set: bool,
        mark_modified: bool,
        host: Option<&mut dyn ActorBaseFlagHost>,
    ) {
        let current = self.flags & flag != 0;
        if current != set {
            if let Some(host) = host {
                if flag == 1 {
                    if !host.change_recorded(FEMALE_CHANGE_FLAG) {
                        host.set_changed(FEMALE_CHANGE_FLAG);
                    } else {
                        host.clear_changed(FEMALE_CHANGE_FLAG);
                    }
                } else if mark_modified {
                    host.set_changed(FIELD_CHANGE_FLAG);
                }
            }
        }
        if set {
            self.flags |= flag;
        } else {
            self.flags &= !flag;
        }
    }

    /// Set the level word and notify the owning form of the change.
    pub fn set_level(&mut self, value: u16, mark_changed: &mut dyn FnMut(u32)) {
        self.level = value;
        mark_changed(FIELD_CHANGE_FLAG);
    }

    /// Set the stored word at offset 0x0A and notify the owning form.
    pub fn set_word_0a(&mut self, value: i16, mark_changed: &mut dyn FnMut(u32)) {
        self.word_0a = value;
        mark_changed(FIELD_CHANGE_FLAG);
    }

    /// Set the stored word at offset 0x0C and notify the owning form.
    pub fn set_word_0c(&mut self, value: u16, mark_changed: &mut dyn FnMut(u32)) {
        self.word_0c = value;
        mark_changed(FIELD_CHANGE_FLAG);
    }

    /// Set the stored word at offset 0x0E and notify the owning form.
    pub fn set_word_0e(&mut self, value: i16, mark_changed: &mut dyn FnMut(u32)) {
        self.word_0e = value;
        mark_changed(FIELD_CHANGE_FLAG);
    }

    /// Set the stored word at offset 0x10 and notify the owning form.
    pub fn set_word_10(&mut self, value: u16, mark_changed: &mut dyn FnMut(u32)) {
        self.word_10 = value;
        mark_changed(FIELD_CHANGE_FLAG);
    }

    /// Set the stored word at offset 0x12 and notify the owning form.
    pub fn set_word_12(&mut self, value: u16, mark_changed: &mut dyn FnMut(u32)) {
        self.word_12 = value;
        mark_changed(FIELD_CHANGE_FLAG);
    }

    /// Set the stored word at offset 0x18 and notify the owning form.
    pub fn set_word_18(&mut self, value: u16, mark_changed: &mut dyn FnMut(u32)) {
        self.word_18 = value;
        mark_changed(FIELD_CHANGE_FLAG);
    }

    /// Set karma, clamped to [-1000, 1000]: a value above the maximum
    /// becomes the maximum, otherwise a value below the minimum becomes
    /// the minimum. Notifies the owning form of the change afterwards.
    pub fn set_karma(&mut self, value: f32, mark_changed: &mut dyn FnMut(u32)) {
        self.karma = value;
        if KARMA_MAXIMUM < value {
            self.karma = KARMA_MAXIMUM;
        } else if KARMA_MINIMUM > value {
            self.karma = KARMA_MINIMUM;
        }
        mark_changed(FIELD_CHANGE_FLAG);
    }

    /// The rank this component records for `faction`, or -1 when the
    /// faction is not in the list.
    pub fn faction_rank(&self, faction: u32) -> i8 {
        for entry in &self.factions {
            if entry.faction == faction {
                return entry.rank;
            }
        }
        -1
    }

    /// Set the rank for a faction: an existing entry is updated, a rank
    /// of -1 removes the entry, and a new faction is appended. A null
    /// faction does nothing.
    pub fn set_faction_rank(&mut self, faction: u32, rank: i8) {
        if faction == 0 {
            return;
        }
        for index in 0..self.factions.len() {
            if self.factions[index].faction == faction {
                if rank == -1 {
                    self.factions.remove(index);
                } else {
                    self.factions[index].rank = rank;
                }
                return;
            }
        }
        self.factions.push(ActorBaseFactionRank { faction, rank });
    }

    /// Remove every faction entry.
    pub fn clear_factions(&mut self) {
        self.factions.clear();
    }

    /// Replace this component's faction list with a copy of `other`'s,
    /// entry by entry, in list order.
    pub fn copy_factions(&mut self, other: &ActorBaseData) {
        self.clear_factions();
        let copied: Vec<ActorBaseFactionRank> = other.factions.clone();
        self.factions.extend(copied);
    }

    /// Copy every value from another actor base data component. Each
    /// stored field assignment notifies the owning form of the change,
    /// in field order; the faction list is copied wholesale, and the
    /// death item, voice type, template form and template flags are
    /// assigned without notification. A source that is not an actor base
    /// data component (modelled as `None`) copies nothing.
    pub fn copy_from(
        &mut self,
        source: Option<&ActorBaseData>,
        mark_changed: &mut dyn FnMut(u32),
    ) {
        let Some(source) = source else {
            return;
        };
        self.flags = source.flags;
        mark_changed(FIELD_CHANGE_FLAG);
        self.level = source.level_value();
        mark_changed(FIELD_CHANGE_FLAG);
        self.set_karma(source.karma, mark_changed);
        self.word_0a = source.word_0a;
        mark_changed(FIELD_CHANGE_FLAG);
        self.word_0c = source.word_0c;
        mark_changed(FIELD_CHANGE_FLAG);
        self.word_0e = source.word_0e;
        mark_changed(FIELD_CHANGE_FLAG);
        self.word_10 = source.word_10;
        mark_changed(FIELD_CHANGE_FLAG);
        self.word_12 = source.word_12;
        mark_changed(FIELD_CHANGE_FLAG);
        self.word_18 = source.word_18;
        mark_changed(FIELD_CHANGE_FLAG);
        self.copy_factions(source);
        self.death_item = source.death_item;
        self.voice_type = source.voice_type_value();
        self.template_form = source.template_form;
        self.template_flags = source.template_flags;
    }

    /// Whether this component differs from another actor base data
    /// component, comparing in field order: flags, level, karma, the
    /// stored words in offset order (with the death item compared
    /// between the offset-0x10 and offset-0x12 words), the faction list
    /// (count first, then each entry's rank as recorded by the other
    /// component), voice type, template form and template flags. A
    /// source that is not an actor base data component (modelled as
    /// `None`) always differs.
    pub fn differs_from(&self, source: Option<&ActorBaseData>) -> bool {
        let Some(other) = source else {
            return true;
        };
        if self.flags != other.flags {
            return true;
        }
        if self.level_value() != other.level_value() {
            return true;
        }
        if self.karma != other.karma {
            return true;
        }
        if self.word_0a != other.word_0a {
            return true;
        }
        if self.word_0c != other.word_0c {
            return true;
        }
        if self.word_0e != other.word_0e {
            return true;
        }
        if self.word_10 != other.word_10 {
            return true;
        }
        if self.death_item != other.death_item {
            return true;
        }
        if self.word_12 != other.word_12 {
            return true;
        }
        if self.word_18 != other.word_18 {
            return true;
        }
        if self.factions.len() != other.factions.len() {
            return true;
        }
        for entry in &self.factions {
            if other.faction_rank(entry.faction) != entry.rank {
                return true;
            }
        }
        if self.voice_type_value() != other.voice_type_value() {
            return true;
        }
        if self.template_form != other.template_form {
            return true;
        }
        if self.template_flags != other.template_flags {
            return true;
        }
        false
    }

    /// Pull this component's data block from the owning form when the
    /// form's own block is authoritative, then re-apply the previous
    /// value of flag bit 1 through the flag setter (with modification
    /// marking) so the change manager stays consistent.
    pub fn sync_from_form_block(
        &mut self,
        source: &dyn ActorBaseBlockSource,
        host: Option<&mut dyn ActorBaseFlagHost>,
    ) {
        if !source.block_is_authoritative() {
            return;
        }
        let previous = self.flags & 1 != 0;
        let mut block = [0u8; 24];
        source.read_data_block(&mut block);
        self.set_data_block_bytes(&block);
        self.set_flag(1, previous, true, host);
    }

    /// The size this component occupies in a save, under the given save
    /// flags: 6 bytes of block framing when block headers are enabled,
    /// 24 bytes of data block when flag bit 1 of `flags` is set, 2 bytes
    /// of faction count, and 5 bytes per faction entry. When save
    /// diagnostics are enabled and the stream tracks a form, the size is
    /// reported through the stream's diagnostic channel.
    pub fn save_size(&self, flags: u32, stream: &mut dyn ActorBaseSaveStream) -> u16 {
        let mut size: u16 = 0;
        if stream.block_headers_enabled() {
            size = 6;
        }
        if flags & 2 != 0 {
            size = size.wrapping_add(0x18);
        }
        size = size.wrapping_add(2);
        let mut count: u16 = 0;
        for _entry in &self.factions {
            count += 1;
        }
        size = size.wrapping_add(count.wrapping_mul(5));
        if stream.diagnostics_enabled() {
            if let Some(info) = stream.save_info() {
                stream.report_save_diagnostic(format!(
                    "GetSaveSize(): {:<5} for form {:08X} {} with flags {:08X} ending at line {} in file {}",
                    size, info.form_id, info.form_name, info.flags,
                    SAVE_SIZE_DIAGNOSTIC_LINE, DIAGNOSTIC_SOURCE_FILE
                ));
            }
        }
        size
    }

    /// Save this component: with block headers enabled, a 'BLOK' tag and
    /// a placeholder block size are written first; then the 24-byte data
    /// block when flag bit 1 of `flags` is set; then the faction count
    /// placeholder, each faction's form ID (through the stream's ID
    /// translation) and rank byte, and finally both counts are patched
    /// to the number of bytes actually written. When save diagnostics
    /// are enabled and the stream tracks a form, the byte count is
    /// reported through the diagnostic channel.
    pub fn save(&self, flags: u32, stream: &mut dyn ActorBaseSaveStream) {
        let header_count: u16 = 0;
        let start = stream.position();
        let mut header_position: u32 = 0;
        if stream.block_headers_enabled() {
            stream.write_bytes(&0x424c4f4bu32.to_le_bytes());
            header_position = stream.position();
            stream.write_bytes(&header_count.to_le_bytes());
        }
        if flags & 2 != 0 {
            stream.write_bytes(&self.data_block_bytes());
        }
        let mut count: u16 = 0;
        let list_position = stream.position();
        stream.write_bytes(&count.to_le_bytes());
        for entry in &self.factions {
            stream.write_form_id(entry.faction);
            stream.write_bytes(&entry.rank.to_le_bytes());
            count += 1;
        }
        stream.patch_u16_at(list_position, count);
        if stream.diagnostics_enabled() {
            if let Some(info) = stream.save_info() {
                let end = stream.position();
                stream.report_save_diagnostic(format!(
                    "SaveGame(): {:<5} for form {:08X} {} with flags {:08X} ending at line {} in file {}",
                    end - start,
                    info.form_id,
                    info.form_name,
                    info.flags,
                    SAVE_DIAGNOSTIC_LINE,
                    DIAGNOSTIC_SOURCE_FILE
                ));
            }
        }
        if stream.block_headers_enabled() {
            let written = (stream.position() - header_position) as u16;
            stream.patch_u16_at(header_position, written);
        }
    }

    /// Load this component from a stream: with block headers enabled,
    /// the 'BLOK' tag is checked (a mismatch is reported through the
    /// diagnostic channel, with or without a tracked form) and the
    /// block size is read; then the 24-byte data block when flag bit 1
    /// of `flags` is set; then the faction list is cleared and rebuilt
    /// from the stored count, each entry read as a translated form ID
    /// and a rank byte and prepended when the ID resolves through
    /// `lookup_form`. With block headers enabled, a block overrun or
    /// underrun against the recorded block size is reported through the
    /// diagnostic channel.
    pub fn load(
        &mut self,
        flags: u32,
        stream: &mut dyn ActorBaseLoadStream,
        lookup_form: &mut dyn FnMut(u32) -> Option<u32>,
    ) {
        let mut block_size: u16 = 0;
        let mut start: u32 = 0;
        if stream.block_headers_enabled() {
            let mut tag_bytes = [0u8; 4];
            stream.read_bytes(&mut tag_bytes);
            let tag = u32::from_le_bytes(tag_bytes);
            if tag != 0x424c4f4b {
                if let Some(info) = stream.load_info() {
                    stream.report_diagnostic(format!(
                        "SAVELOAD: (LoadGame Buffer error) Block Header is incorrect in file {} on line {}.  Currently loading form is {:08X} {} with version {} and flags {:08X}",
                        DIAGNOSTIC_SOURCE_FILE,
                        LOAD_HEADER_DIAGNOSTIC_LINE,
                        info.form_id,
                        info.form_name,
                        info.version,
                        info.flags
                    ));
                } else {
                    stream.report_diagnostic(format!(
                        "SAVELOAD: (LoadGame Buffer error) Block Header is incorrect in file {} on line {}.  Current version is {}",
                        DIAGNOSTIC_SOURCE_FILE,
                        LOAD_HEADER_DIAGNOSTIC_LINE,
                        stream.stream_version()
                    ));
                }
            }
            start = stream.position();
            let mut size_bytes = [0u8; 2];
            stream.read_bytes(&mut size_bytes);
            block_size = u16::from_le_bytes(size_bytes);
        }
        if flags & 2 != 0 {
            let mut block = [0u8; 24];
            stream.read_bytes(&mut block);
            self.set_data_block_bytes(&block);
        }
        self.clear_factions();
        let mut count_bytes = [0u8; 2];
        stream.read_bytes(&mut count_bytes);
        let count = u16::from_le_bytes(count_bytes);
        for _ in 0..count {
            let id = stream.read_form_id();
            let mut rank_bytes = [0u8; 1];
            stream.read_bytes(&mut rank_bytes);
            let rank = i8::from_le_bytes(rank_bytes);
            if let Some(faction) = lookup_form(id) {
                self.factions.insert(
                    0,
                    ActorBaseFactionRank { faction, rank },
                );
            }
        }
        if stream.block_headers_enabled() {
            let end = stream.position();
            let block_end = block_size as u32 + start;
            if let Some(info) = stream.load_info() {
                if end > block_end {
                    stream.report_diagnostic(format!(
                        "SAVELOAD: LoadGame Buffer overrun of {} bytes in file {} on line {}.  Currently loading form is {:08X} {} with version {} and flags {:08X}",
                        end - block_end,
                        DIAGNOSTIC_SOURCE_FILE,
                        LOAD_SIZE_DIAGNOSTIC_LINE,
                        info.form_id,
                        info.form_name,
                        info.version,
                        info.flags
                    ));
                } else if end < block_end {
                    stream.report_diagnostic(format!(
                        "SAVELOAD: LoadGame Buffer underrun of {} bytes in file {} on line {}.  Currently loading form is {:08X} {} with version {} and flags {:08X}",
                        block_size as u32 - end + start,
                        DIAGNOSTIC_SOURCE_FILE,
                        LOAD_SIZE_DIAGNOSTIC_LINE,
                        info.form_id,
                        info.form_name,
                        info.version,
                        info.flags
                    ));
                }
            } else {
                let version = stream.stream_version();
                if end > block_end {
                    stream.report_diagnostic(format!(
                        "SAVELOAD: LoadGame Buffer overrun of {} bytes in file {} on line {}.  Current version is {}",
                        end - block_end,
                        DIAGNOSTIC_SOURCE_FILE,
                        LOAD_SIZE_DIAGNOSTIC_LINE,
                        version
                    ));
                } else if end < block_end {
                    stream.report_diagnostic(format!(
                        "SAVELOAD: LoadGame Buffer underrun of {} bytes in file {} on line {}.  Current version is {}",
                        block_size as u32 - end + start,
                        DIAGNOSTIC_SOURCE_FILE,
                        LOAD_SIZE_DIAGNOSTIC_LINE,
                        version
                    ));
                }
            }
        }
    }

    /// Resolve this component's form references after master files are
    /// known: every faction entry's stored ID is translated through
    /// `fixup_id` for the owner's file and replaced by the form found
    /// through `lookup_form` (entries that do not resolve are removed),
    /// then the voice type, death item and template form are translated
    /// and resolved the same way (the death item and template form
    /// report through `report` when they cannot be found). Finally, when
    /// the component does not inherit from a template (no template form,
    /// or template flag bit 0 clear), the one-time karma table
    /// validation runs and, if the table was found broken, the karma
    /// value is snapped to the nearest representable level value.
    pub fn resolve(
        &mut self,
        owner: Option<&ActorBaseResolveOwner>,
        karma_state: &mut KarmaFixupState,
        fixup_id: &mut dyn FnMut(u32, Option<u32>) -> u32,
        lookup_form: &mut dyn FnMut(u32) -> Option<u32>,
        report: &mut dyn FnMut(String),
    ) {
        let file_token = owner.and_then(|owner| owner.file_token);
        let mut index = 0;
        while index < self.factions.len() {
            let stored = self.factions[index].faction;
            if stored != 0 {
                let fixed = fixup_id(stored, file_token);
                match lookup_form(fixed) {
                    Some(faction) => {
                        self.factions[index].faction = faction;
                        index += 1;
                    }
                    None => {
                        self.factions.remove(index);
                    }
                }
            } else {
                self.factions.remove(index);
            }
        }
        if self.voice_type != 0 {
            let fixed = fixup_id(self.voice_type, file_token);
            self.voice_type = lookup_form(fixed).unwrap_or(0);
        }
        if self.death_item != 0 {
            let fixed = fixup_id(self.death_item, file_token);
            self.death_item = lookup_form(fixed).unwrap_or(0);
            if self.death_item == 0 {
                if let Some(owner) = owner {
                    report(format!(
                        "MASTERFILE: Unable to find death item ({:08X}) on ActorBase ({:08X}) '{}'.",
                        fixed, owner.form_id, owner.editor_name
                    ));
                }
            }
        }
        if self.template_form != 0 {
            let fixed = fixup_id(self.template_form, file_token);
            self.template_form = lookup_form(fixed).unwrap_or(0);
            if self.template_form == 0 {
                if let Some(owner) = owner {
                    report(format!(
                        "MASTERFILE: Unable to find template form ({:08X}) on ActorBase ({:08X}) '{}'.",
                        fixed, owner.form_id, owner.editor_name
                    ));
                }
            }
        }
        if self.template_form != 0 && self.template_flags & 1 != 0 {
            return;
        }
        if karma_state.table_state == -1 {
            let mut broken = false;
            for (level, value) in KARMA_LEVEL_VALUES.iter().enumerate() {
                if karma_level_of(*value) != level as i32 {
                    broken = true;
                    break;
                }
            }
            if !broken {
                karma_state.table_state = 0;
                return;
            }
            karma_state.table_state = 1;
            karma_state.span_above_high = KARMA_THRESHOLD_HIGHEST - KARMA_THRESHOLD_HIGH;
            karma_state.span_high_to_low = KARMA_THRESHOLD_HIGH - KARMA_THRESHOLD_LOW;
            karma_state.span_lowest_to_low = KARMA_THRESHOLD_LOWEST - KARMA_THRESHOLD_LOW;
        } else if karma_state.table_state != 1 {
            return;
        }
        if karma_near(self.karma, KARMA_LEVEL_VALUES[1]) {
            self.karma = KARMA_THRESHOLD_HIGH - karma_state.span_high_to_low * 0.5;
        } else if karma_near(self.karma, KARMA_LEVEL_VALUES[0]) {
            self.karma = KARMA_THRESHOLD_HIGH + karma_state.span_above_high * 0.5;
        } else if karma_near(self.karma, KARMA_LEVEL_VALUES[2]) {
            self.karma = KARMA_THRESHOLD_LOW + karma_state.span_lowest_to_low * 0.5;
        } else if float_near(self.karma, KARMA_LEVEL_VALUES[3], 0.001) {
            self.karma = KARMA_THRESHOLD_HIGHEST + 100.0;
        } else if float_near(self.karma, KARMA_LEVEL_VALUES[4], 0.001) {
            self.karma = KARMA_THRESHOLD_LOWEST - 100.0;
        } else {
            report("Invalid karma value found. Unable to fix.".to_string());
        }
    }
}
