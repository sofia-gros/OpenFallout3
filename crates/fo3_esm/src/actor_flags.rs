//! Actor-base flag accessors, the dual sound resolve, the actor
//! effect resolve, the chunk-block save, the entry scan and rank
//! title helpers, the context-gated block load, and the AI form
//! byte accessors.

use crate::component_forms::ChunkSwapBlock;
use crate::form_core::RecordSaveBuffer;

/// A component whose state lives in one flags dword at +0x04:
/// several single-bit views of that dword.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormFlagBits {
    /// The flags dword at +0x04.
    pub flags_04: u32,
}

impl FormFlagBits {
    /// Bit 20 of the flags dword.
    pub fn bit_20_set(&self) -> u8 {
        ((self.flags_04 >> 20) & 1) as u8
    }

    /// Bit 21 of the flags dword.
    pub fn bit_21_set(&self) -> u8 {
        ((self.flags_04 >> 21) & 1) as u8
    }

    /// Bit 28 of the flags dword.
    pub fn bit_28_set(&self) -> u8 {
        ((self.flags_04 >> 28) & 1) as u8
    }

    /// Bit 29 of the flags dword.
    pub fn bit_29_set(&self) -> u8 {
        ((self.flags_04 >> 29) & 1) as u8
    }

    /// The top bit (bit 31) of the flags dword, as a boolean.
    pub fn top_bit_set(&self) -> bool {
        self.flags_04 & 0x8000_0000 != 0
    }

    /// Bit 22 of the flags dword.
    pub fn bit_22_set(&self) -> u8 {
        ((self.flags_04 >> 22) & 1) as u8
    }

    /// Bit 23 of the flags dword.
    pub fn bit_23_set(&self) -> u8 {
        ((self.flags_04 >> 23) & 1) as u8
    }
}

/// A component holding a flag word at +0x1a whose top bit is read
/// and written on its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TopBitWord {
    /// The flag word at +0x1a.
    pub word_1a: u16,
}

impl TopBitWord {
    /// The top bit of the word at +0x1a.
    pub fn top_bit_set(&self) -> u8 {
        ((self.word_1a >> 15) & 1) as u8
    }

    /// Set the word's top bit when `enabled`, clear it otherwise;
    /// the other bits are untouched.
    pub fn set_top_bit(&mut self, enabled: bool) {
        if enabled {
            self.word_1a |= 0x8000;
        } else {
            self.word_1a &= 0x7fff;
        }
    }
}

/// A component holding a form reference at +0x24; the referenced
/// form's kind byte (at the form's +0x04) decides membership.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReferencedFormKind {
    /// The kind byte of the form referenced at +0x24, or `None`
    /// when there is no referenced form.
    pub referenced_kind: Option<u8>,
}

impl ReferencedFormKind {
    /// Whether the referenced form's kind is 44 or 45.
    pub fn referenced_is_actor_form(&self) -> bool {
        match self.referenced_kind {
            None => false,
            Some(kind) => kind.wrapping_sub(44) <= 1,
        }
    }
}

/// One entry of a key-record list: the record it points at, whether
/// that record's third flag is set, and the entry's signed byte
/// value at +0x04.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyRecordEntry {
    /// The record token the entry points at.
    pub record: u32,
    /// Whether the record's flag bit 3 is set.
    pub record_flag_3_set: bool,
    /// The signed byte value stored at the entry's +0x04.
    pub value: i8,
}

/// A key-record list embedded at +0x2c: each chain node holds one
/// entry (or nothing, which ends a search) and the next node in
/// line. Modelled as the nodes in chain order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyRecordList {
    /// The chain nodes in order; a `None` node holds no entry.
    pub nodes: Vec<Option<KeyRecordEntry>>,
}

impl KeyRecordList {
    /// Find the value stored for a target record: nodes are walked
    /// in order and a node holding no entry ends the walk. When
    /// `check_flag` is set, entries whose record has its third
    /// flag set are skipped. Returns the matching entry's signed
    /// byte value, or -1 when no entry matches.
    pub fn find_value(&self, target: u32, check_flag: bool) -> i32 {
        for node in &self.nodes {
            let Some(entry) = node else {
                break;
            };
            if check_flag && entry.record_flag_3_set {
                continue;
            }
            if entry.record == target {
                return entry.value as i32;
            }
        }
        -1
    }
}

/// One node of an inner-flag list: whether the item it holds has
/// its inner record's flag bit 1 set. A node may hold no item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InnerFlagEntry {
    /// Whether the held item's inner flag bit 1 is set.
    pub inner_flag_1_set: bool,
}

/// A list embedded at +0x2c whose items each carry an inner flag,
/// modelled as the chain nodes in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InnerFlagList {
    /// The chain nodes in order; a `None` node holds no item.
    pub nodes: Vec<Option<InnerFlagEntry>>,
}

impl InnerFlagList {
    /// Whether the list counts as fully flagged: the list must
    /// hold anything at all (the head node holds an item or has a
    /// successor), and every held item must have its inner flag
    /// bit 1 set.
    pub fn all_inner_flagged(&self) -> bool {
        let mut result = match self.nodes.first() {
            Some(first) => first.is_some() || self.nodes.len() > 1,
            None => false,
        };
        for node in &self.nodes {
            if !result {
                break;
            }
            if let Some(entry) = node {
                if !entry.inner_flag_1_set {
                    result = false;
                }
            }
        }
        result
    }
}

/// A key list embedded at +0x2c: each chain node holds one key (or
/// nothing) and the next node in line, modelled as the keys in
/// chain order with empty nodes kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyChainList {
    /// The chain nodes in order; a `None` node holds no key.
    pub nodes: Vec<Option<u32>>,
}

impl KeyChainList {
    /// Whether any node's key equals the given key.
    pub fn contains_key(&self, key: u32) -> bool {
        self.nodes.iter().any(|&node| node == Some(key))
    }
}

/// A combined object whose secondary base (at +0x30 into it) has a
/// value setter: the value lands at +0x34 of the combined object,
/// which is then told through its state-change slot (argument 2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SecondaryValueHolder {
    /// The value stored at +0x34.
    pub value_34: i32,
}

impl SecondaryValueHolder {
    /// Store the value, then run the state-change notification
    /// with argument 2 when a combined object is present (modelled
    /// as the optional closure).
    pub fn set_value(
        &mut self,
        value: i32,
        notify: Option<&mut dyn FnMut(i32)>,
    ) {
        self.value_34 = value;
        if let Some(notify) = notify {
            notify(2);
        }
    }
}

/// The form registry, ID fixup and diagnostics side of the dual
/// sound resolve.
pub trait DualSoundResolveHost {
    /// The file source of an owning form (its own source getter,
    /// called with the "any file" selector).
    fn owner_source(&mut self, owner: Option<u32>) -> u32;
    /// Fix a form ID up against a file source, in place.
    fn fixup_form_id(&mut self, form_id: &mut u32, source: u32);
    /// Look a form ID up in the form registry and cast it to the
    /// sound type; zero when there is no such form or the cast
    /// fails.
    fn lookup_form(&mut self, form_id: u32) -> u32;
    /// Whether an owning form has a name.
    fn owner_has_name(&mut self, owner: u32) -> bool;
    /// An owning form's name.
    fn owner_name(&mut self, owner: u32) -> String;
    /// An owning form's own form ID.
    fn owner_form_id(&mut self, owner: u32) -> u32;
    /// Hand a fully formatted diagnostic message to the
    /// diagnostics sink.
    fn report(&mut self, message: String);
}

/// Report one failed sound resolution: by owner name when the
/// owner has one, by the owner's own form ID when it does not, and
/// as an unknown owner when there is no owner. The named variant
/// has a single space before the ID; the other two have two.
fn report_missing_sound(
    host: &mut dyn DualSoundResolveHost,
    owner: Option<u32>,
    label: &str,
    form_id: u32,
) {
    match owner {
        None => host.report(format!(
            "MASTERFILE: Unable to find {label}  ({form_id:08X}) for unknown owner."
        )),
        Some(owner) if host.owner_has_name(owner) => {
            let name = host.owner_name(owner);
            host.report(format!(
                "MASTERFILE: Unable to find {label} ({form_id:08X}) for owner object \"{name}\"."
            ));
        }
        Some(owner) => {
            let owner_id = host.owner_form_id(owner);
            host.report(format!(
                "MASTERFILE: Unable to find {label}  ({form_id:08X}) for owner object ({owner_id:08X})."
            ));
        }
    }
}

/// A component holding two sound references at +0x04 and +0x08,
/// each starting as an unresolved form ID and replaced by the
/// resolved form during the resolve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualSoundComponent {
    /// The pickup sound token at +0x04.
    pub pickup_sound: u32,
    /// The putdown sound token at +0x08.
    pub putdown_sound: u32,
}

impl DualSoundComponent {
    /// Resolve both sound references against an owning form. The
    /// owner's file source is fetched once, at entry, whenever an
    /// owner is present (zero when there is none); both references
    /// are fixed up against that same source, even when the first
    /// reference is zero. Each reference is fixed up, looked up,
    /// and replaced by the lookup result (zero on failure); a
    /// failure reports the matching pickup/putdown diagnostic for
    /// the owner. A zero reference is left alone.
    pub fn resolve(
        &mut self,
        owner: Option<u32>,
        host: &mut dyn DualSoundResolveHost,
    ) {
        let source = if owner.is_some() {
            host.owner_source(owner)
        } else {
            0
        };
        if self.pickup_sound != 0 {
            let mut form_id = self.pickup_sound;
            host.fixup_form_id(&mut form_id, source);
            self.pickup_sound = host.lookup_form(form_id);
            if self.pickup_sound == 0 {
                report_missing_sound(host, owner, "pickup sound", form_id);
            }
        }
        if self.putdown_sound != 0 {
            let mut form_id = self.putdown_sound;
            host.fixup_form_id(&mut form_id, source);
            self.putdown_sound = host.lookup_form(form_id);
            if self.putdown_sound == 0 {
                report_missing_sound(host, owner, "putdown sound", form_id);
            }
        }
    }
}

/// The form registry, ID fixup, diagnostics and enchantment side
/// of the actor effect resolve.
pub trait ActorEffectResolveHost {
    /// The file source of an owning form (its own source getter,
    /// called with the "any file" selector).
    fn owner_source(&mut self, owner: Option<u32>) -> u32;
    /// Fix a form ID up against a file source, in place.
    fn fixup_form_id(&mut self, form_id: &mut u32, source: u32);
    /// Look a form ID up in the form registry and cast it to the
    /// actor effect type; zero when there is no such form or the
    /// cast fails.
    fn lookup_form(&mut self, form_id: u32) -> u32;
    /// Whether an owning form has a name.
    fn owner_has_name(&mut self, owner: u32) -> bool;
    /// An owning form's name.
    fn owner_name(&mut self, owner: u32) -> String;
    /// An owning form's own form ID.
    fn owner_form_id(&mut self, owner: u32) -> u32;
    /// A resolved form's own form ID.
    fn form_id(&mut self, form: u32) -> u32;
    /// A resolved form's name.
    fn form_name(&mut self, form: u32) -> String;
    /// A resolved effect's trigger type (read through its type
    /// chain).
    fn effect_type(&mut self, form: u32) -> u32;
    /// Whether a resolved effect applies to the owning form.
    fn effect_applies_to_owner(&mut self, form: u32, owner: u32) -> bool;
    /// Hand a fully formatted diagnostic message to the
    /// diagnostics sink.
    fn report(&mut self, message: String);
}

/// A component holding one actor effect reference at +0x04, which
/// starts as an unresolved form ID and is replaced by the resolved
/// form during the resolve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActorEffectComponent {
    /// The effect form token at +0x04.
    pub effect_form: u32,
}

impl ActorEffectComponent {
    /// Resolve the held form ID against an owning form: with an
    /// owner, the ID is fixed up through the owner's file source
    /// (with no owner the ID is used unchanged); the ID is looked
    /// up in the form registry and the lookup result (zero on
    /// failure) replaces the held value. A failed resolution
    /// reports the actor-effect diagnostic for the owner. When the
    /// resolved effect's trigger type is 6 and there is an owner
    /// the effect does not apply to, the mismatch is reported and
    /// the held value is cleared. A zero held ID does nothing.
    pub fn resolve(
        &mut self,
        owner: Option<u32>,
        host: &mut dyn ActorEffectResolveHost,
    ) {
        let mut form_id = self.effect_form;
        if form_id == 0 {
            return;
        }
        if let Some(owner) = owner {
            let source = host.owner_source(Some(owner));
            host.fixup_form_id(&mut form_id, source);
        }
        self.effect_form = host.lookup_form(form_id);
        if self.effect_form == 0 {
            match owner {
                None => host.report(format!(
                    "MASTERFILE: Unable to find Actor Effect ({form_id:08X}) on unknown owner."
                )),
                Some(owner) if host.owner_has_name(owner) => {
                    let name = host.owner_name(owner);
                    host.report(format!(
                        "MASTERFILE: Unable to find Actor Effect ({form_id:08X}) on owner object \"{name}\"."
                    ));
                }
                Some(owner) => {
                    let owner_id = host.owner_form_id(owner);
                    host.report(format!(
                        "MASTERFILE: Unable to find Actor Effect ({form_id:08X}) on owner object ({owner_id:08X})."
                    ));
                }
            }
            return;
        }
        let item = self.effect_form;
        if host.effect_type(item) == 6 {
            if let Some(owner) = owner {
                if !host.effect_applies_to_owner(item, owner) {
                    let item_id = host.form_id(item);
                    let item_name = host.form_name(item);
                    let owner_id = host.owner_form_id(owner);
                    let owner_name = host.owner_name(owner);
                    host.report(format!(
                        "MASTERFILE: Enchanting ({item_id:08X}) '{item_name}' has invalid effect trigger type or effect for object ({owner_id:08X}) '{owner_name}'."
                    ));
                    self.effect_form = 0;
                }
            }
        }
    }
}

/// A component saved as one chunk block plus three reference
/// values: the block at +0x04 (0x18 bytes), and the form
/// references at +0x1c, +0x20 and +0x24, each written as a chunk
/// value holding the referenced form's ID (the ID stored at
/// +0x0c of the referenced form).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChunkSaveComponent {
    /// The chunk block at +0x04.
    pub chunk: ChunkSwapBlock,
    /// Form ID of the reference at +0x1c, when present.
    pub first_ref_form_id: Option<u32>,
    /// Form ID of the reference at +0x20, when present.
    pub second_ref_form_id: Option<u32>,
    /// Form ID of the reference at +0x24, when present.
    pub third_ref_form_id: Option<u32>,
}

impl ChunkSaveComponent {
    /// Save the component: when the global byte-swap flag is set
    /// (modelled as `swap_enabled`), the block's fields are
    /// byte-swapped, the block is written as one chunk, and the
    /// fields are swapped back; then each present reference is
    /// written as a chunk value under its own tag, in order.
    pub fn save(&mut self, swap_enabled: bool, buffer: &mut RecordSaveBuffer) {
        if swap_enabled {
            self.chunk.swap_all_fields();
        }
        buffer.write_chunk(0x5342_4341, &self.chunk.data);
        if swap_enabled {
            self.chunk.swap_all_fields();
        }
        if let Some(form_id) = self.first_ref_form_id {
            buffer.write_chunk_value(0x4d41_4e49, form_id);
        }
        if let Some(form_id) = self.second_ref_form_id {
            buffer.write_chunk_value(0x4b43_5456, form_id);
        }
        if let Some(form_id) = self.third_ref_form_id {
            buffer.write_chunk_value(0x544c_5054, form_id);
        }
    }
}

/// One entry of the linked scan: whether the entry passes its
/// check (its virtual slot check), and the mask word it carries
/// at +0x4a.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanEntry {
    /// Whether the entry passes its check.
    pub passes: bool,
    /// The mask word at the entry's +0x4a.
    pub mask_word: u16,
}

/// Scan a chain of entries for the first one that fails its
/// check: the mask out-value starts at 0xffff unconditionally and
/// accumulates the mask words of the passing entries (bitwise
/// AND). Returns the index of the first failing entry, or `None`
/// when every entry passes (or the chain is empty).
pub fn first_failing_entry(entries: &[ScanEntry], mask: &mut u16) -> Option<usize> {
    *mask = 0xffff;
    for (index, entry) in entries.iter().enumerate() {
        if !entry.passes {
            return Some(index);
        }
        *mask &= entry.mask_word;
    }
    None
}

/// Classify a karma-like value into one of five bands using the
/// fixed thresholds -750, -250, 250 and 750: at most -750 gives
/// 4, up to -250 gives 2, the middle band gives 1, at least 250
/// gives 0, and at least 750 gives 3. An unordered value falls in
/// the middle band.
pub fn karma_band(value: f32) -> i32 {
    if value <= -750.0 {
        4
    } else if value <= -250.0 {
        2
    } else if value >= 750.0 {
        3
    } else if value >= 250.0 {
        0
    } else {
        1
    }
}

/// Look up an actor's rank title: the actor's level (modelled as
/// the raw level value) minus one, clamped to 0..=29, selects the
/// column; the band of the actor's skill value (modelled as the
/// raw integer, converted to float) selects the row of thirty,
/// with bands above 2 folded back (3 to 0, 4 to 2). The table is
/// modelled as the ninety title slots in row order; a missing
/// actor, a missing slot, or an empty slot all yield the empty
/// title.
pub fn rank_title<'a>(actor: Option<(u16, i32)>, table: &[Option<&'a str>]) -> &'a str {
    let Some((raw_level, skill_value)) = actor else {
        return "";
    };
    let level = (raw_level as i32 - 1).clamp(0, 29) as usize;
    let band = karma_band(skill_value as f32);
    let band = if band > 2 {
        if band == 3 {
            0
        } else {
            2
        }
    } else {
        band
    } as usize;
    table
        .get(band * 30 + level)
        .copied()
        .flatten()
        .unwrap_or("")
}

/// A component holding a 24-byte value block at +0x04, loaded from
/// a load context only when the context's flag is set (the flag
/// is bit 1 of the dword at the context's +0x17).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContextLoadBlock {
    /// The value block at +0x04.
    pub data: [u8; 24],
}

impl ContextLoadBlock {
    /// Load the block from the context when its flag is set; the
    /// read itself is the context seam. With the flag clear,
    /// nothing is read and the block is untouched.
    pub fn load_from_context(
        &mut self,
        context_flag_set: bool,
        read: &mut dyn FnMut(&mut [u8; 24]),
    ) {
        if context_flag_set {
            read(&mut self.data);
        }
    }
}

/// The karma scale table: five fixed scale values read by index.
pub const KARMA_SCALE_TABLE: [f32; 5] = [1000.0, 2.0, 1.0, 0.5, 0.0];

/// Read a karma scale value by index: an index of five or more
/// reads as 0.0.
pub fn karma_scale(index: u8) -> f32 {
    if index >= 5 {
        0.0
    } else {
        KARMA_SCALE_TABLE[index as usize]
    }
}

/// An AI form's byte fields and its mask dword, read through
/// single-field accessors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AiFormBytes {
    /// The byte at +0x05.
    pub byte_05: u8,
    /// The byte at +0x06.
    pub byte_06: u8,
    /// The byte at +0x07.
    pub byte_07: u8,
    /// The byte at +0x12.
    pub byte_12: u8,
    /// The byte at +0x13.
    pub byte_13: u8,
    /// The dword at +0x0c.
    pub dword_0c: u32,
}

impl AiFormBytes {
    /// The byte at +0x12.
    pub fn byte_at_12(&self) -> u8 {
        self.byte_12
    }

    /// The byte at +0x13.
    pub fn byte_at_13(&self) -> u8 {
        self.byte_13
    }

    /// The byte at +0x05.
    pub fn byte_at_05(&self) -> u8 {
        self.byte_05
    }

    /// The byte at +0x06.
    pub fn byte_at_06(&self) -> u8 {
        self.byte_06
    }

    /// The byte at +0x07.
    pub fn byte_at_07(&self) -> u8 {
        self.byte_07
    }

    /// Whether the dword at +0x0c shares any bit with `mask`.
    pub fn mask_matches(&self, mask: u32) -> bool {
        self.dword_0c & mask != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn flag_bits_read_their_positions() {
        let flags = FormFlagBits {
            flags_04: (1 << 20) | (1 << 22) | (1 << 29),
        };
        assert_eq!(flags.bit_20_set(), 1);
        assert_eq!(flags.bit_21_set(), 0);
        assert_eq!(flags.bit_28_set(), 0);
        assert_eq!(flags.bit_29_set(), 1);
        assert_eq!(flags.bit_22_set(), 1);
        assert_eq!(flags.bit_23_set(), 0);
        assert!(!flags.top_bit_set());
        let top = FormFlagBits {
            flags_04: 0x8000_0000,
        };
        assert!(top.top_bit_set());
        assert_eq!(top.bit_20_set(), 0);
    }

    #[test]
    fn top_bit_word_reads_and_writes_only_the_top_bit() {
        let mut word = TopBitWord { word_1a: 0x7fff };
        assert_eq!(word.top_bit_set(), 0);
        word.set_top_bit(true);
        assert_eq!(word.word_1a, 0xffff);
        assert_eq!(word.top_bit_set(), 1);
        word.set_top_bit(false);
        assert_eq!(word.word_1a, 0x7fff);
    }

    #[test]
    fn referenced_kind_accepts_only_44_and_45() {
        assert!(ReferencedFormKind {
            referenced_kind: Some(44)
        }
        .referenced_is_actor_form());
        assert!(ReferencedFormKind {
            referenced_kind: Some(45)
        }
        .referenced_is_actor_form());
        assert!(!ReferencedFormKind {
            referenced_kind: Some(43)
        }
        .referenced_is_actor_form());
        assert!(!ReferencedFormKind {
            referenced_kind: Some(46)
        }
        .referenced_is_actor_form());
        assert!(!ReferencedFormKind {
            referenced_kind: None
        }
        .referenced_is_actor_form());
    }

    #[test]
    fn key_record_search_skips_flagged_and_stops_at_empty_node() {
        let list = KeyRecordList {
            nodes: vec![
                Some(KeyRecordEntry {
                    record: 7,
                    record_flag_3_set: true,
                    value: -5,
                }),
                Some(KeyRecordEntry {
                    record: 7,
                    record_flag_3_set: false,
                    value: 3,
                }),
                None,
                Some(KeyRecordEntry {
                    record: 9,
                    record_flag_3_set: false,
                    value: 8,
                }),
            ],
        };
        assert_eq!(list.find_value(7, false), -5);
        assert_eq!(list.find_value(7, true), 3);
        assert_eq!(list.find_value(9, false), -1);
        assert_eq!(list.find_value(42, false), -1);
    }

    #[test]
    fn inner_flag_list_needs_items_and_all_flags() {
        assert!(!InnerFlagList { nodes: vec![] }.all_inner_flagged());
        assert!(!InnerFlagList { nodes: vec![None] }.all_inner_flagged());
        assert!(InnerFlagList {
            nodes: vec![None, Some(InnerFlagEntry {
                inner_flag_1_set: true
            })]
        }
        .all_inner_flagged());
        assert!(!InnerFlagList {
            nodes: vec![
                Some(InnerFlagEntry {
                    inner_flag_1_set: true
                }),
                Some(InnerFlagEntry {
                    inner_flag_1_set: false
                }),
            ]
        }
        .all_inner_flagged());
    }

    #[test]
    fn key_chain_contains_searches_all_nodes() {
        let list = KeyChainList {
            nodes: vec![Some(1), None, Some(3)],
        };
        assert!(list.contains_key(3));
        assert!(list.contains_key(1));
        assert!(!list.contains_key(2));
    }

    #[test]
    fn secondary_value_stores_then_notifies_with_two() {
        let mut holder = SecondaryValueHolder::default();
        let seen = RefCell::new(Vec::new());
        holder.set_value(17, Some(&mut |arg| seen.borrow_mut().push(arg)));
        assert_eq!(holder.value_34, 17);
        assert_eq!(*seen.borrow(), vec![2]);
        holder.set_value(-3, None);
        assert_eq!(holder.value_34, -3);
    }

    struct SoundHost {
        reports: Vec<String>,
        source_calls: Vec<Option<u32>>,
        fixup_sources: Vec<u32>,
        lookups: Vec<u32>,
    }

    impl DualSoundResolveHost for SoundHost {
        fn owner_source(&mut self, owner: Option<u32>) -> u32 {
            self.source_calls.push(owner);
            0x5eed
        }
        fn fixup_form_id(&mut self, form_id: &mut u32, source: u32) {
            self.fixup_sources.push(source);
            *form_id += 1;
        }
        fn lookup_form(&mut self, form_id: u32) -> u32 {
            self.lookups.push(form_id);
            if form_id == 0x100 {
                0x900
            } else {
                0
            }
        }
        fn owner_has_name(&mut self, _owner: u32) -> bool {
            true
        }
        fn owner_name(&mut self, _owner: u32) -> String {
            "OwnerName".to_string()
        }
        fn owner_form_id(&mut self, _owner: u32) -> u32 {
            0xabc
        }
        fn report(&mut self, message: String) {
            self.reports.push(message);
        }
    }

    #[test]
    fn dual_sound_resolve_reports_named_owner() {
        let mut component = DualSoundComponent {
            pickup_sound: 0xff,
            putdown_sound: 0x200,
        };
        let mut host = SoundHost {
            reports: Vec::new(),
            source_calls: Vec::new(),
            fixup_sources: Vec::new(),
            lookups: Vec::new(),
        };
        component.resolve(Some(0x77), &mut host);
        assert_eq!(component.pickup_sound, 0x900);
        assert_eq!(component.putdown_sound, 0);
        assert_eq!(host.source_calls, vec![Some(0x77)]);
        assert_eq!(host.fixup_sources, vec![0x5eed, 0x5eed]);
        assert_eq!(host.lookups, vec![0x100, 0x201]);
        assert_eq!(
            host.reports,
            vec![
                "MASTERFILE: Unable to find putdown sound (00000201) for owner object \"OwnerName\"."
                    .to_string()
            ]
        );
    }

    #[test]
    fn dual_sound_resolve_unknown_owner_and_zero_first() {
        let mut component = DualSoundComponent {
            pickup_sound: 0,
            putdown_sound: 0x200,
        };
        let mut host = SoundHost {
            reports: Vec::new(),
            source_calls: Vec::new(),
            fixup_sources: Vec::new(),
            lookups: Vec::new(),
        };
        component.resolve(None, &mut host);
        // There is no owner, so the source is zero and the
        // owner's source getter is never called; the second
        // fixup receives source zero.
        assert!(host.source_calls.is_empty());
        assert_eq!(host.fixup_sources, vec![0]);
        assert_eq!(component.putdown_sound, 0);
        assert_eq!(
            host.reports,
            vec![
                "MASTERFILE: Unable to find putdown sound  (00000201) for unknown owner."
                    .to_string()
            ]
        );
    }

    #[test]
    fn dual_sound_resolve_zero_first_with_owner_uses_owner_source() {
        let mut component = DualSoundComponent {
            pickup_sound: 0,
            putdown_sound: 0x200,
        };
        let mut host = SoundHost {
            reports: Vec::new(),
            source_calls: Vec::new(),
            fixup_sources: Vec::new(),
            lookups: Vec::new(),
        };
        component.resolve(Some(0x77), &mut host);
        // The source is fetched once at entry because an owner is
        // present, even though the first reference is zero, so the
        // putdown fixup runs against the owner's source.
        assert_eq!(host.source_calls, vec![Some(0x77)]);
        assert_eq!(host.fixup_sources, vec![0x5eed]);
        assert_eq!(host.lookups, vec![0x201]);
        assert_eq!(component.putdown_sound, 0);
        assert_eq!(
            host.reports,
            vec![
                "MASTERFILE: Unable to find putdown sound (00000201) for owner object \"OwnerName\"."
                    .to_string()
            ]
        );
    }

    struct EffectHost {
        reports: Vec<String>,
        fixups: Vec<u32>,
    }

    impl ActorEffectResolveHost for EffectHost {
        fn owner_source(&mut self, _owner: Option<u32>) -> u32 {
            0x5eed
        }
        fn fixup_form_id(&mut self, form_id: &mut u32, _source: u32) {
            self.fixups.push(*form_id);
            *form_id += 1;
        }
        fn lookup_form(&mut self, form_id: u32) -> u32 {
            if form_id == 0x100 {
                0x900
            } else {
                0
            }
        }
        fn owner_has_name(&mut self, _owner: u32) -> bool {
            false
        }
        fn owner_name(&mut self, _owner: u32) -> String {
            "OwnerName".to_string()
        }
        fn owner_form_id(&mut self, _owner: u32) -> u32 {
            0xabc
        }
        fn form_id(&mut self, _form: u32) -> u32 {
            0x900
        }
        fn form_name(&mut self, _form: u32) -> String {
            "EffectName".to_string()
        }
        fn effect_type(&mut self, _form: u32) -> u32 {
            6
        }
        fn effect_applies_to_owner(&mut self, _form: u32, _owner: u32) -> bool {
            false
        }
        fn report(&mut self, message: String) {
            self.reports.push(message);
        }
    }

    #[test]
    fn actor_effect_incompatible_enchant_is_reported_and_cleared() {
        let mut component = ActorEffectComponent {
            effect_form: 0xff,
        };
        let mut host = EffectHost {
            reports: Vec::new(),
            fixups: Vec::new(),
        };
        component.resolve(Some(0x77), &mut host);
        assert_eq!(component.effect_form, 0);
        assert_eq!(
            host.reports,
            vec![
                "MASTERFILE: Enchanting (00000900) 'EffectName' has invalid effect trigger type or effect for object (00000ABC) 'OwnerName'."
                    .to_string()
            ]
        );
    }

    #[test]
    fn actor_effect_without_owner_skips_fixup() {
        let mut component = ActorEffectComponent {
            effect_form: 0xff,
        };
        let mut host = EffectHost {
            reports: Vec::new(),
            fixups: Vec::new(),
        };
        component.resolve(None, &mut host);
        assert!(host.fixups.is_empty());
        // No owner: the lookup ran on the raw ID and failed, and
        // the unknown-owner diagnostic was reported.
        assert_eq!(component.effect_form, 0);
        assert_eq!(
            host.reports,
            vec![
                "MASTERFILE: Unable to find Actor Effect (000000FF) on unknown owner."
                    .to_string()
            ]
        );
    }

    #[test]
    fn chunk_save_swaps_writes_and_restores() {
        let data: [u8; 0x18] = [
            0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18,
        ];
        let mut component = ChunkSaveComponent {
            chunk: ChunkSwapBlock { data },
            first_ref_form_id: Some(0x111),
            second_ref_form_id: None,
            third_ref_form_id: Some(0x333),
        };
        let mut buffer = RecordSaveBuffer::default();
        component.save(true, &mut buffer);
        // The in-memory block is restored by the second swap.
        assert_eq!(component.chunk.data, data);
        // Chunk header: tag then word size, then the swapped data.
        assert_eq!(&buffer.data[0..4], &0x5342_4341u32.to_le_bytes());
        assert_eq!(
            &buffer.data[6..30],
            &[
                0x04, 0x03, 0x02, 0x01, 0x06, 0x05, 0x08, 0x07, 0x0a, 0x09, 0x0c, 0x0b,
                0x0e, 0x0d, 0x10, 0x0f, 0x14, 0x13, 0x12, 0x11, 0x16, 0x15, 0x18, 0x17,
            ]
        );
        assert_eq!(&buffer.data[30..34], &0x4d41_4e49u32.to_le_bytes());
        assert_eq!(&buffer.data[36..40], &0x111u32.to_le_bytes());
        assert_eq!(&buffer.data[40..44], &0x544c_5054u32.to_le_bytes());
        assert_eq!(&buffer.data[46..50], &0x333u32.to_le_bytes());
        assert_eq!(buffer.data.len(), 50);
    }

    #[test]
    fn chunk_save_without_swap_writes_the_block_verbatim() {
        let mut component = ChunkSaveComponent {
            chunk: ChunkSwapBlock { data: [9; 0x18] },
            first_ref_form_id: None,
            second_ref_form_id: None,
            third_ref_form_id: None,
        };
        let mut buffer = RecordSaveBuffer::default();
        component.save(false, &mut buffer);
        assert_eq!(&buffer.data[6..30], &[9u8; 0x18]);
        assert_eq!(buffer.data.len(), 30);
    }

    #[test]
    fn entry_scan_accumulates_mask_until_first_failure() {
        let entries = [
            ScanEntry {
                passes: true,
                mask_word: 0xff0f,
            },
            ScanEntry {
                passes: true,
                mask_word: 0x0fff,
            },
            ScanEntry {
                passes: false,
                mask_word: 0x0000,
            },
            ScanEntry {
                passes: true,
                mask_word: 0x0000,
            },
        ];
        let mut mask = 0;
        assert_eq!(first_failing_entry(&entries, &mut mask), Some(2));
        assert_eq!(mask, 0x0f0f);
        let mut mask = 0;
        assert_eq!(first_failing_entry(&entries[..2], &mut mask), None);
        assert_eq!(mask, 0x0f0f);
        let mut mask = 0;
        assert_eq!(first_failing_entry(&[], &mut mask), None);
        assert_eq!(mask, 0xffff);
    }

    #[test]
    fn karma_band_boundaries() {
        assert_eq!(karma_band(-800.0), 4);
        assert_eq!(karma_band(-750.0), 4);
        assert_eq!(karma_band(-749.0), 2);
        assert_eq!(karma_band(-250.0), 2);
        assert_eq!(karma_band(-249.0), 1);
        assert_eq!(karma_band(0.0), 1);
        assert_eq!(karma_band(249.0), 1);
        assert_eq!(karma_band(250.0), 0);
        assert_eq!(karma_band(749.0), 0);
        assert_eq!(karma_band(750.0), 3);
        assert_eq!(karma_band(800.0), 3);
        assert_eq!(karma_band(f32::NAN), 1);
    }

    #[test]
    fn rank_title_uses_band_rows_and_level_columns() {
        let mut table: Vec<Option<&str>> = vec![None; 90];
        table[0] = Some("band0-level0");
        table[2 * 30 + 29] = Some("band2-level29");
        table[1 * 30 + 5] = Some("band1-level5");
        // Band 3 folds to row 0; level 1 -> column 0.
        assert_eq!(rank_title(Some((1, 800)), &table), "band0-level0");
        // Band 4 folds to row 2; level 40 clamps to column 29.
        assert_eq!(rank_title(Some((40, -800)), &table), "band2-level29");
        // Middle band, level 6 -> column 5.
        assert_eq!(rank_title(Some((6, 0)), &table), "band1-level5");
        // Missing actor and missing slot both give the empty title.
        assert_eq!(rank_title(None, &table), "");
        assert_eq!(rank_title(Some((6, 300)), &table), "");
    }

    #[test]
    fn context_load_only_reads_when_the_flag_is_set() {
        let mut block = ContextLoadBlock::default();
        block.load_from_context(false, &mut |data| {
            data.copy_from_slice(&[7; 24]);
        });
        assert_eq!(block.data, [0; 24]);
        block.load_from_context(true, &mut |data| {
            data.copy_from_slice(&[7; 24]);
        });
        assert_eq!(block.data, [7; 24]);
    }

    #[test]
    fn karma_scale_reads_the_table_and_zero_beyond() {
        assert_eq!(karma_scale(0), 1000.0);
        assert_eq!(karma_scale(1), 2.0);
        assert_eq!(karma_scale(2), 1.0);
        assert_eq!(karma_scale(3), 0.5);
        assert_eq!(karma_scale(4), 0.0);
        assert_eq!(karma_scale(5), 0.0);
        assert_eq!(karma_scale(200), 0.0);
    }

    #[test]
    fn ai_form_bytes_accessors() {
        let bytes = AiFormBytes {
            byte_05: 5,
            byte_06: 6,
            byte_07: 7,
            byte_12: 0x12,
            byte_13: 0x13,
            dword_0c: 0b1010,
        };
        assert_eq!(bytes.byte_at_05(), 5);
        assert_eq!(bytes.byte_at_06(), 6);
        assert_eq!(bytes.byte_at_07(), 7);
        assert_eq!(bytes.byte_at_12(), 0x12);
        assert_eq!(bytes.byte_at_13(), 0x13);
        assert!(bytes.mask_matches(0b1000));
        assert!(!bytes.mask_matches(0b0101));
    }
}
