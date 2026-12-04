//! Small form-component bodies: paired spell and repair-item save
//! forwarders, cast copy/compare components, the repair item list
//! resolve, the item-chain containment checks, the thirty-eight
//! entry slot arrays, the form cast cache, the chunk byte-swap
//! helpers, and the small flag-word accessors.

use crate::form_core::RecordSaveBuffer;

/// A component holding two spell form references at +0x04 and
/// +0x08, each written on save as a chunk value holding the
/// referenced form's ID (the ID stored at +0x0c of the referenced
/// form). A missing reference writes nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualSpellComponent {
    /// Form ID of the first referenced spell, when present.
    pub first_spell_form_id: Option<u32>,
    /// Form ID of the second referenced spell, when present.
    pub second_spell_form_id: Option<u32>,
}

impl DualSpellComponent {
    /// Save both spells: the first under its tag, then the second
    /// under its own tag, skipping missing references.
    pub fn save_spells(&self, buffer: &mut RecordSaveBuffer) {
        if let Some(form_id) = self.first_spell_form_id {
            buffer.write_chunk_value(0x4d41_4e59, form_id);
        }
        if let Some(form_id) = self.second_spell_form_id {
            buffer.write_chunk_value(0x4d41_4e5a, form_id);
        }
    }
}

/// A component holding two dwords at +0x04 and +0x08, copied from
/// and compared against the same component reached through a
/// runtime cast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairValueComponent {
    /// The dword at +0x04.
    pub value_04: u32,
    /// The dword at +0x08.
    pub value_08: u32,
}

impl PairValueComponent {
    /// Copy both dwords from a cast source; a failed cast copies
    /// nothing.
    pub fn copy_from_component(&mut self, casted: Option<&PairValueComponent>) {
        if let Some(casted) = casted {
            self.value_04 = casted.value_04;
            self.value_08 = casted.value_08;
        }
    }

    /// Whether this component differs from a cast source: a failed
    /// cast counts as differing; otherwise either dword differing
    /// counts.
    pub fn differs_from_component(&self, casted: Option<&PairValueComponent>) -> bool {
        match casted {
            None => true,
            Some(casted) => {
                self.value_04 != casted.value_04 || self.value_08 != casted.value_08
            }
        }
    }
}

/// A component holding two dwords at +0x04 and +0x08, both zeroed
/// by its constructor (the constructor also installs the class
/// table, which the port does not carry).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoDwordComponent {
    /// The dword at +0x04.
    pub value_04: u32,
    /// The dword at +0x08.
    pub value_08: u32,
}

impl TwoDwordComponent {
    /// Construct: both dwords start at zero.
    pub fn new() -> Self {
        Self {
            value_04: 0,
            value_08: 0,
        }
    }
}

/// A component holding one repair item reference at +0x04, written
/// on save as a chunk value holding the referenced form's ID (the
/// ID stored at +0x0c of the referenced form). A missing reference
/// writes nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RepairItemComponent {
    /// Form ID of the referenced repair item, when present.
    pub repair_item_form_id: Option<u32>,
}

impl RepairItemComponent {
    /// Save the repair item under the 'REPL' tag.
    pub fn save_repair_item(&self, buffer: &mut RecordSaveBuffer) {
        if let Some(form_id) = self.repair_item_form_id {
            buffer.write_chunk_value(0x4c50_4552, form_id);
        }
    }
}

/// The form registry, ID fixup and diagnostics side of the repair
/// item list resolve.
pub trait RepairListResolveHost {
    /// The file source of an owning form (its own source getter,
    /// called with the "any file" selector).
    fn owner_source(&mut self, owner: Option<u32>) -> u32;
    /// Fix a form ID up against a file source, in place.
    fn fixup_form_id(&mut self, form_id: &mut u32, source: u32);
    /// Look a form ID up in the form registry and cast it to the
    /// repair item list type; zero when there is no such form or
    /// the cast fails.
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

/// A repair item list component: the list form token at +0x04,
/// which starts as an unresolved form ID and is replaced by the
/// resolved form during the resolve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RepairItemList {
    /// The form token at +0x04.
    pub list_form: u32,
}

impl RepairItemList {
    /// Resolve the held form ID against an owning form: the ID is
    /// fixed up through the owner's file source, the fixed-up ID
    /// is looked up in the form registry, and the lookup result
    /// (zero on failure) replaces the held value. A failed
    /// resolution reports the repair-item-list diagnostic for the
    /// owner — by name when the owner has one, by the owner's own
    /// form ID when it does not, and as an unknown owner when
    /// there is no owner. A zero held ID does nothing at all.
    pub fn resolve(&mut self, owner: Option<u32>, host: &mut dyn RepairListResolveHost) {
        let mut form_id = self.list_form;
        if form_id == 0 {
            return;
        }
        let source = host.owner_source(owner);
        host.fixup_form_id(&mut form_id, source);
        self.list_form = host.lookup_form(form_id);
        if self.list_form == 0 {
            match owner {
                None => host.report(format!(
                    "MASTERFILE: Unable to find repair item list ({form_id:08X}) for unknown owner."
                )),
                Some(owner) if host.owner_has_name(owner) => {
                    let name = host.owner_name(owner);
                    host.report(format!(
                        "MASTERFILE: Unable to find repair item list ({form_id:08X}) for owner object \"{name}\"."
                    ));
                }
                Some(owner) => {
                    let owner_id = host.owner_form_id(owner);
                    host.report(format!(
                        "MASTERFILE: Unable to find repair item list ({form_id:08X}) for owner object ({owner_id:08X})."
                    ));
                }
            }
        }
    }

    /// Copy the list form token from a cast source; a failed cast
    /// copies nothing.
    pub fn copy_from_component(&mut self, casted: Option<&RepairItemList>) {
        if let Some(casted) = casted {
            self.list_form = casted.list_form;
        }
    }

    /// Whether this list differs from a cast source: a failed cast
    /// counts as differing; otherwise the list form tokens are
    /// compared.
    pub fn differs_from_component(&self, casted: Option<&RepairItemList>) -> bool {
        match casted {
            None => true,
            Some(casted) => self.list_form != casted.list_form,
        }
    }
}

/// A component holding one dword at +0x04, zeroed by its
/// constructor (the constructor also installs the class table,
/// which the port does not carry).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SingleDwordComponent {
    /// The dword at +0x04.
    pub value_04: u32,
}

impl SingleDwordComponent {
    /// Construct: the dword at +0x04 starts at zero.
    pub fn new() -> Self {
        Self { value_04: 0 }
    }
}

/// A component whose owner object (reached through the pointer at
/// +0x04) carries an item chain: the chain's head node is embedded
/// in the owner, each node holding one item token and the next
/// node in line. The chain is modelled as the item tokens in
/// chain order; a missing owner is modelled as no chain.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemChainComponent {
    /// The chain's item tokens in order, or `None` when there is
    /// no owner object.
    pub owner_chain: Option<Vec<u32>>,
}

impl ItemChainComponent {
    /// Whether the chain contains the given item token: the chain
    /// is walked from its head until the item matches or the
    /// chain ends.
    pub fn contains_item(&self, item: u32) -> bool {
        match &self.owner_chain {
            None => false,
            Some(chain) => chain.iter().any(|&entry| entry == item),
        }
    }
}

/// The parts of a container form the containment check reads: its
/// identity, its kind byte at +0x04, and the item-chain components
/// embedded at the two kind-specific offsets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContainerFormView {
    /// The container's own identity token.
    pub identity: u32,
    /// The kind byte at +0x04.
    pub kind: u8,
    /// The item-chain component used when the kind is 0x18.
    pub kind_18_chain: ItemChainComponent,
    /// The item-chain component used when the kind is 0x28.
    pub kind_28_chain: ItemChainComponent,
}

/// Whether a form is contained in a container form: a missing
/// form or container is never contained; a form is always
/// contained in itself; otherwise the container's kind selects
/// which embedded item chain is searched — kind 0x18 searches one
/// chain, kind 0x28 the other, and any other kind contains
/// nothing.
pub fn form_is_contained(form: u32, container: Option<&ContainerFormView>) -> bool {
    let container = match container {
        Some(container) if form != 0 => container,
        _ => return false,
    };
    if form == container.identity {
        return true;
    }
    match container.kind {
        0x18 => container.kind_18_chain.contains_item(form),
        0x28 => container.kind_28_chain.contains_item(form),
        _ => false,
    }
}

/// A component holding a dword at +0x04 and a word at +0x08 whose
/// resting state is a zero dword and a 0xff word: its constructor
/// installs that state (along with the class table, which the
/// port does not carry) and its reset restores it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SentinelWordComponent {
    /// The dword at +0x04.
    pub value_04: u32,
    /// The word at +0x08.
    pub word_08: u16,
}

impl SentinelWordComponent {
    /// Construct: the dword starts at zero and the word at 0xff.
    pub fn new() -> Self {
        Self {
            value_04: 0,
            word_08: 0xff,
        }
    }

    /// Reset: the dword is zeroed and the word set back to 0xff.
    pub fn reset_fields(&mut self) {
        self.value_04 = 0;
        self.word_08 = 0xff;
    }
}

/// A component holding a dword at +0x04 and a word at +0x08,
/// copied from and compared against the same component reached
/// through a runtime cast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MixedValueComponent {
    /// The dword at +0x04.
    pub value_04: u32,
    /// The word at +0x08.
    pub word_08: u16,
}

impl MixedValueComponent {
    /// Copy the dword and the word from a cast source; a failed
    /// cast copies nothing.
    pub fn copy_from_component(&mut self, casted: Option<&MixedValueComponent>) {
        if let Some(casted) = casted {
            self.value_04 = casted.value_04;
            self.word_08 = casted.word_08;
        }
    }

    /// Whether this component differs from a cast source: a failed
    /// cast counts as differing; otherwise the dword differing, or
    /// the words differing, counts.
    pub fn differs_from_component(&self, casted: Option<&MixedValueComponent>) -> bool {
        match casted {
            None => true,
            Some(casted) => {
                self.value_04 != casted.value_04 || self.word_08 != casted.word_08
            }
        }
    }
}

/// Thirty-eight entry slots in a row, each holding one entry
/// token (zero for an empty slot). The entries' own virtual calls
/// are supplied by the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntrySlotArray {
    /// The thirty-eight entry tokens, in slot order.
    pub slots: [u32; 38],
}

impl Default for EntrySlotArray {
    fn default() -> Self {
        Self { slots: [0; 38] }
    }
}

impl EntrySlotArray {
    /// Call each non-empty entry's first virtual slot, in slot
    /// order.
    pub fn call_entry_first_virtual(&self, call: &mut dyn FnMut(u32)) {
        for &entry in &self.slots {
            if entry != 0 {
                call(entry);
            }
        }
    }

    /// Call each non-empty entry's second virtual slot (its clear
    /// entry point), in slot order.
    pub fn call_entry_clear(&self, call: &mut dyn FnMut(u32)) {
        for &entry in &self.slots {
            if entry != 0 {
                call(entry);
            }
        }
    }

    /// Copy each entry from a source array through the entries'
    /// third virtual slot: only slots where both this array and
    /// the source hold an entry are called, with the source entry
    /// as the argument. A missing source array does nothing.
    pub fn copy_entries_from(
        &self,
        source: Option<&EntrySlotArray>,
        copy: &mut dyn FnMut(u32, u32),
    ) {
        let source = match source {
            Some(source) => source,
            None => return,
        };
        for (index, &entry) in self.slots.iter().enumerate() {
            let source_entry = source.slots[index];
            if entry != 0 && source_entry != 0 {
                copy(entry, source_entry);
            }
        }
    }

    /// Whether this array differs from another: a missing other
    /// array counts as differing. Per slot, a held entry is
    /// compared through its fourth virtual slot (the comparison
    /// reports whether the entries differ), and an empty slot
    /// differs exactly when the other slot is filled. All
    /// thirty-eight slots matching means the arrays do not
    /// differ.
    pub fn entries_differ(
        &self,
        other: Option<&EntrySlotArray>,
        differs: &mut dyn FnMut(u32, u32) -> bool,
    ) -> bool {
        let other = match other {
            Some(other) => other,
            None => return true,
        };
        for (index, &entry) in self.slots.iter().enumerate() {
            let other_entry = other.slots[index];
            if entry != 0 {
                if differs(entry, other_entry) {
                    return true;
                }
            } else if other_entry != 0 {
                return true;
            }
        }
        false
    }
}

/// A cache of the forms a single form can be reached as through
/// runtime casts: thirty-eight dwords (0x98 bytes), the form
/// itself in the first slot and one cast result per remaining
/// slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormCastCache {
    /// The thirty-eight slots, in offset order.
    pub slots: [u32; 38],
}

impl Default for FormCastCache {
    fn default() -> Self {
        Self { slots: [0; 38] }
    }
}

/// The order the cast results are stored in, as slot indices:
/// the casts run in this order and each result lands in the slot
/// named here. Every slot except the first (the form itself) is
/// written exactly once.
const CAST_STORE_SLOTS: [usize; 37] = [
    1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 2, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37,
];

impl FormCastCache {
    /// Construct an empty cache: every slot starts at zero.
    pub fn new_empty() -> Self {
        Self { slots: [0; 38] }
    }

    /// Fill the cache for a form: the whole cache is zeroed
    /// first, the form itself is stored in the first slot, and
    /// each cast result is stored in the slot its cast writes to,
    /// in cast order.
    pub fn fill(&mut self, form: u32, cast_results: &[u32; 37]) {
        self.slots = [0; 38];
        self.slots[0] = form;
        for (index, &slot) in CAST_STORE_SLOTS.iter().enumerate() {
            self.slots[slot] = cast_results[index];
        }
    }
}

/// A single dword field, byte-swapped in place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwappableDword {
    /// The held dword.
    pub value: u32,
}

impl SwappableDword {
    /// Swap the held dword's byte order.
    pub fn swap_bytes_in_place(&mut self) {
        self.value = self.value.swap_bytes();
    }
}

/// A twenty-four-byte chunk block whose fields are byte-swapped
/// in place: a dword at +0x00, words at +0x04 through +0x0e, a
/// dword at +0x10, and words at +0x14 and +0x16.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChunkSwapBlock {
    /// The block's raw bytes.
    pub data: [u8; 0x18],
}

impl ChunkSwapBlock {
    fn swap_word_at(&mut self, offset: usize) {
        self.data.swap(offset, offset + 1);
    }

    fn swap_dword_at(&mut self, offset: usize) {
        let value = u32::from_le_bytes(
            self.data[offset..offset + 4].try_into().unwrap(),
        );
        self.data[offset..offset + 4].copy_from_slice(&value.swap_bytes().to_le_bytes());
    }

    /// Swap every field's byte order, in field order.
    pub fn swap_all_fields(&mut self) {
        self.swap_dword_at(0x00);
        for offset in [0x04, 0x06, 0x08, 0x0a, 0x0c, 0x0e] {
            self.swap_word_at(offset);
        }
        self.swap_dword_at(0x10);
        self.swap_word_at(0x14);
        self.swap_word_at(0x16);
    }
}

/// A component holding a flag word at +0x1a: individual bits are
/// tested by index, and the whole word can be stored at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexedFlagWord {
    /// The flag word at +0x1a.
    pub word_1a: u16,
}

impl IndexedFlagWord {
    /// Whether the bit at the given index is set: an index above
    /// fifteen always reads as set; otherwise the word's bit
    /// (one shifted by the index) is tested.
    pub fn flag_at(&self, index: u32) -> bool {
        if index > 15 {
            return true;
        }
        self.word_1a & (1u16 << index) != 0
    }

    /// Store a whole new flag word.
    pub fn set_word(&mut self, value: u16) {
        self.word_1a = value;
    }
}

/// A component holding a flag dword at +0x28, adjusted by adding
/// and clearing bit sets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagBitHolder {
    /// The flag dword at +0x28.
    pub bits_28: u32,
}

impl FlagBitHolder {
    /// Set every bit in the given set.
    pub fn add_flags(&mut self, bits: u32) {
        self.bits_28 |= bits;
    }

    /// Clear every bit in the given set.
    pub fn remove_flags(&mut self, bits: u32) {
        self.bits_28 &= !bits;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn dual_spell_save_writes_present_spells_in_order() {
        let component = DualSpellComponent {
            first_spell_form_id: Some(0x111),
            second_spell_form_id: Some(0x222),
        };
        let mut buffer = RecordSaveBuffer::default();
        component.save_spells(&mut buffer);
        assert_eq!(&buffer.data[0..4], &0x4d41_4e59u32.to_le_bytes());
        assert_eq!(&buffer.data[6..10], &0x111u32.to_le_bytes());
        assert_eq!(&buffer.data[10..14], &0x4d41_4e5au32.to_le_bytes());
        assert_eq!(&buffer.data[16..20], &0x222u32.to_le_bytes());
    }

    #[test]
    fn dual_spell_save_skips_missing_references() {
        let component = DualSpellComponent {
            first_spell_form_id: None,
            second_spell_form_id: Some(0x222),
        };
        let mut buffer = RecordSaveBuffer::default();
        component.save_spells(&mut buffer);
        assert_eq!(buffer.data.len(), 10);
        assert_eq!(&buffer.data[0..4], &0x4d41_4e5au32.to_le_bytes());

        let empty = DualSpellComponent::default();
        let mut buffer = RecordSaveBuffer::default();
        empty.save_spells(&mut buffer);
        assert!(buffer.data.is_empty());
    }

    #[test]
    fn pair_value_copy_and_compare() {
        let mut component = PairValueComponent {
            value_04: 1,
            value_08: 2,
        };
        component.copy_from_component(None);
        assert_eq!(
            component,
            PairValueComponent {
                value_04: 1,
                value_08: 2
            }
        );
        component.copy_from_component(Some(&PairValueComponent {
            value_04: 9,
            value_08: 8,
        }));
        assert_eq!(
            component,
            PairValueComponent {
                value_04: 9,
                value_08: 8
            }
        );

        assert!(component.differs_from_component(None));
        assert!(!component.differs_from_component(Some(&PairValueComponent {
            value_04: 9,
            value_08: 8,
        })));
        assert!(component.differs_from_component(Some(&PairValueComponent {
            value_04: 9,
            value_08: 7,
        })));
        assert!(component.differs_from_component(Some(&PairValueComponent {
            value_04: 8,
            value_08: 8,
        })));
    }

    #[test]
    fn two_dword_component_starts_zeroed() {
        let component = TwoDwordComponent::new();
        assert_eq!(component.value_04, 0);
        assert_eq!(component.value_08, 0);
    }

    #[test]
    fn repair_item_save_writes_tag_and_id() {
        let component = RepairItemComponent {
            repair_item_form_id: Some(0xabc),
        };
        let mut buffer = RecordSaveBuffer::default();
        component.save_repair_item(&mut buffer);
        assert_eq!(&buffer.data[0..4], &0x4c50_4552u32.to_le_bytes());
        assert_eq!(&buffer.data[6..10], &0xabcu32.to_le_bytes());

        let missing = RepairItemComponent {
            repair_item_form_id: None,
        };
        let mut buffer = RecordSaveBuffer::default();
        missing.save_repair_item(&mut buffer);
        assert!(buffer.data.is_empty());
    }

    struct RecordingResolveHost {
        source: u32,
        fixup_add: u32,
        lookup_result: u32,
        has_name: bool,
        name: String,
        owner_id: u32,
        reports: Vec<String>,
        fixups: Vec<(u32, u32)>,
    }

    impl RepairListResolveHost for RecordingResolveHost {
        fn owner_source(&mut self, _owner: Option<u32>) -> u32 {
            self.source
        }
        fn fixup_form_id(&mut self, form_id: &mut u32, source: u32) {
            self.fixups.push((*form_id, source));
            *form_id = form_id.wrapping_add(self.fixup_add);
        }
        fn lookup_form(&mut self, _form_id: u32) -> u32 {
            self.lookup_result
        }
        fn owner_has_name(&mut self, _owner: u32) -> bool {
            self.has_name
        }
        fn owner_name(&mut self, _owner: u32) -> String {
            self.name.clone()
        }
        fn owner_form_id(&mut self, _owner: u32) -> u32 {
            self.owner_id
        }
        fn report(&mut self, message: String) {
            self.reports.push(message);
        }
    }

    fn resolve_host(lookup_result: u32) -> RecordingResolveHost {
        RecordingResolveHost {
            source: 0x55,
            fixup_add: 0x100,
            lookup_result,
            has_name: false,
            name: String::new(),
            owner_id: 0,
            reports: Vec::new(),
            fixups: Vec::new(),
        }
    }

    #[test]
    fn repair_list_resolve_success_stores_lookup_result() {
        let mut list = RepairItemList { list_form: 0x10 };
        let mut host = resolve_host(0x777);
        list.resolve(Some(0x99), &mut host);
        assert_eq!(list.list_form, 0x777);
        assert_eq!(host.fixups, vec![(0x10, 0x55)]);
        assert!(host.reports.is_empty());
    }

    #[test]
    fn repair_list_resolve_zero_id_does_nothing() {
        let mut list = RepairItemList { list_form: 0 };
        let mut host = resolve_host(0x777);
        list.resolve(Some(0x99), &mut host);
        assert_eq!(list.list_form, 0);
        assert!(host.fixups.is_empty());
        assert!(host.reports.is_empty());
    }

    #[test]
    fn repair_list_resolve_failure_reports_by_owner_kind() {
        // No owner.
        let mut list = RepairItemList { list_form: 0x10 };
        let mut host = resolve_host(0);
        list.resolve(None, &mut host);
        assert_eq!(list.list_form, 0);
        assert_eq!(
            host.reports,
            vec![
                "MASTERFILE: Unable to find repair item list (00000110) for unknown owner."
                    .to_string()
            ]
        );

        // Owner with a name.
        let mut list = RepairItemList { list_form: 0x10 };
        let mut host = resolve_host(0);
        host.has_name = true;
        host.name = "OwnerName".to_string();
        list.resolve(Some(0x99), &mut host);
        assert_eq!(
            host.reports,
            vec![
                "MASTERFILE: Unable to find repair item list (00000110) for owner object \"OwnerName\"."
                    .to_string()
            ]
        );

        // Owner without a name falls back to its own form ID.
        let mut list = RepairItemList { list_form: 0x10 };
        let mut host = resolve_host(0);
        host.owner_id = 0x4242;
        list.resolve(Some(0x99), &mut host);
        assert_eq!(
            host.reports,
            vec![
                "MASTERFILE: Unable to find repair item list (00000110) for owner object (00004242)."
                    .to_string()
            ]
        );
    }

    #[test]
    fn repair_list_copy_and_compare() {
        let mut list = RepairItemList { list_form: 5 };
        list.copy_from_component(None);
        assert_eq!(list.list_form, 5);
        list.copy_from_component(Some(&RepairItemList { list_form: 6 }));
        assert_eq!(list.list_form, 6);
        assert!(list.differs_from_component(None));
        assert!(!list.differs_from_component(Some(&RepairItemList { list_form: 6 })));
        assert!(list.differs_from_component(Some(&RepairItemList { list_form: 7 })));
    }

    #[test]
    fn single_dword_component_starts_zeroed() {
        assert_eq!(SingleDwordComponent::new().value_04, 0);
    }

    #[test]
    fn item_chain_contains_walks_the_chain() {
        let no_owner = ItemChainComponent { owner_chain: None };
        assert!(!no_owner.contains_item(3));

        let chain = ItemChainComponent {
            owner_chain: Some(vec![10, 20, 30]),
        };
        assert!(chain.contains_item(10));
        assert!(chain.contains_item(30));
        assert!(!chain.contains_item(40));
    }

    #[test]
    fn form_containment_rules() {
        let container = ContainerFormView {
            identity: 0x50,
            kind: 0x18,
            kind_18_chain: ItemChainComponent {
                owner_chain: Some(vec![0x60]),
            },
            kind_28_chain: ItemChainComponent {
                owner_chain: Some(vec![0x70]),
            },
        };
        assert!(!form_is_contained(0, Some(&container)));
        assert!(!form_is_contained(0x60, None));
        assert!(form_is_contained(0x50, Some(&container)));
        assert!(form_is_contained(0x60, Some(&container)));
        assert!(!form_is_contained(0x70, Some(&container)));

        let mut other_kind = container.clone();
        other_kind.kind = 0x28;
        assert!(form_is_contained(0x70, Some(&other_kind)));
        assert!(!form_is_contained(0x60, Some(&other_kind)));

        let mut unknown_kind = container.clone();
        unknown_kind.kind = 0x30;
        assert!(!form_is_contained(0x60, Some(&unknown_kind)));
        // Identity still counts before the kind is consulted.
        assert!(form_is_contained(0x50, Some(&unknown_kind)));
    }

    #[test]
    fn sentinel_word_component_state() {
        let mut component = SentinelWordComponent::new();
        assert_eq!(component.value_04, 0);
        assert_eq!(component.word_08, 0xff);
        component.value_04 = 12;
        component.word_08 = 3;
        component.reset_fields();
        assert_eq!(component.value_04, 0);
        assert_eq!(component.word_08, 0xff);
    }

    #[test]
    fn mixed_value_copy_and_compare() {
        let mut component = MixedValueComponent {
            value_04: 1,
            word_08: 2,
        };
        component.copy_from_component(None);
        assert_eq!(
            component,
            MixedValueComponent {
                value_04: 1,
                word_08: 2
            }
        );
        component.copy_from_component(Some(&MixedValueComponent {
            value_04: 9,
            word_08: 8,
        }));
        assert_eq!(
            component,
            MixedValueComponent {
                value_04: 9,
                word_08: 8
            }
        );
        assert!(component.differs_from_component(None));
        assert!(!component.differs_from_component(Some(&MixedValueComponent {
            value_04: 9,
            word_08: 8,
        })));
        assert!(component.differs_from_component(Some(&MixedValueComponent {
            value_04: 9,
            word_08: 7,
        })));
    }

    #[test]
    fn slot_array_calls_skip_empty_slots_in_order() {
        let mut slots = [0u32; 38];
        slots[0] = 11;
        slots[5] = 22;
        slots[37] = 33;
        let array = EntrySlotArray { slots };

        let calls = RefCell::new(Vec::new());
        array.call_entry_first_virtual(&mut |entry| calls.borrow_mut().push(entry));
        assert_eq!(*calls.borrow(), vec![11, 22, 33]);

        let calls = RefCell::new(Vec::new());
        array.call_entry_clear(&mut |entry| calls.borrow_mut().push(entry));
        assert_eq!(*calls.borrow(), vec![11, 22, 33]);
    }

    #[test]
    fn slot_array_copy_requires_both_sides_filled() {
        let mut slots = [0u32; 38];
        slots[0] = 11;
        slots[1] = 12;
        slots[2] = 13;
        let array = EntrySlotArray { slots };
        let mut source_slots = [0u32; 38];
        source_slots[0] = 21;
        source_slots[2] = 23;
        let source = EntrySlotArray {
            slots: source_slots,
        };

        let calls = RefCell::new(Vec::new());
        array.copy_entries_from(Some(&source), &mut |entry, source_entry| {
            calls.borrow_mut().push((entry, source_entry));
        });
        assert_eq!(*calls.borrow(), vec![(11, 21), (13, 23)]);

        let calls = RefCell::new(Vec::new());
        array.copy_entries_from(None, &mut |entry, source_entry| {
            calls.borrow_mut().push((entry, source_entry));
        });
        assert!(calls.borrow().is_empty());
    }

    #[test]
    fn slot_array_differ_rules() {
        let mut slots = [0u32; 38];
        slots[0] = 11;
        slots[3] = 14;
        let array = EntrySlotArray { slots };

        assert!(array.entries_differ(None, &mut |_, _| false));

        // Identical layout and every entry comparison reporting
        // "same" means no difference.
        let same = array;
        assert!(!array.entries_differ(Some(&same), &mut |_, _| false));

        // An entry comparison reporting a difference decides it.
        assert!(array.entries_differ(Some(&same), &mut |entry, _| entry == 14));

        // An empty slot here against a filled slot there differs,
        // without any entry comparison for that slot.
        let mut other_slots = [0u32; 38];
        other_slots[0] = 11;
        other_slots[3] = 14;
        other_slots[9] = 99;
        let other = EntrySlotArray {
            slots: other_slots,
        };
        assert!(array.entries_differ(Some(&other), &mut |_, _| false));
    }

    #[test]
    fn cast_cache_fill_places_results_by_store_order() {
        let mut cache = FormCastCache::new_empty();
        assert!(cache.slots.iter().all(|&slot| slot == 0));

        let mut results = [0u32; 37];
        for (index, result) in results.iter_mut().enumerate() {
            *result = 100 + index as u32;
        }
        cache.fill(0x777, &results);
        assert_eq!(cache.slots[0], 0x777);
        // The first cast lands in slot 1, the second in slot 3,
        // and the twenty-fourth cast is the one stored in slot 2.
        assert_eq!(cache.slots[1], 100);
        assert_eq!(cache.slots[3], 101);
        assert_eq!(cache.slots[2], 123);
        assert_eq!(cache.slots[24], 122);
        assert_eq!(cache.slots[25], 124);
        assert_eq!(cache.slots[37], 136);
        // Every slot was written exactly once.
        let mut seen: Vec<u32> = cache.slots.to_vec();
        seen.sort_unstable();
        let mut expected: Vec<u32> = vec![0x777];
        expected.extend(100..=136);
        expected.sort_unstable();
        assert_eq!(seen, expected);
    }

    #[test]
    fn swappable_dword_swaps_bytes() {
        let mut field = SwappableDword {
            value: 0x1122_3344,
        };
        field.swap_bytes_in_place();
        assert_eq!(field.value, 0x4433_2211);
    }

    #[test]
    fn chunk_swap_block_swaps_each_field() {
        let mut block = ChunkSwapBlock {
            data: [
                0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
                0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18,
            ],
        };
        block.swap_all_fields();
        assert_eq!(
            block.data,
            [
                0x04, 0x03, 0x02, 0x01, 0x06, 0x05, 0x08, 0x07, 0x0a, 0x09, 0x0c, 0x0b, 0x0e,
                0x0d, 0x10, 0x0f, 0x14, 0x13, 0x12, 0x11, 0x16, 0x15, 0x18, 0x17,
            ]
        );
        // Swapping twice restores the block.
        block.swap_all_fields();
        assert_eq!(block.data[0], 0x01);
        assert_eq!(block.data[0x17], 0x18);
    }

    #[test]
    fn indexed_flag_word_tests_bits() {
        let mut flags = IndexedFlagWord { word_1a: 0 };
        assert!(!flags.flag_at(0));
        assert!(flags.flag_at(16));
        assert!(flags.flag_at(1000));
        flags.set_word(0b1010);
        assert_eq!(flags.word_1a, 0b1010);
        assert!(flags.flag_at(1));
        assert!(flags.flag_at(3));
        assert!(!flags.flag_at(0));
        assert!(!flags.flag_at(15));
        flags.set_word(0x8000);
        assert!(flags.flag_at(15));
    }

    #[test]
    fn flag_bit_holder_adds_and_removes_bits() {
        let mut holder = FlagBitHolder { bits_28: 0b0101 };
        holder.add_flags(0b0010);
        assert_eq!(holder.bits_28, 0b0111);
        holder.remove_flags(0b0101);
        assert_eq!(holder.bits_28, 0b0010);
        holder.remove_flags(0b1000);
        assert_eq!(holder.bits_28, 0b0010);
    }
}
