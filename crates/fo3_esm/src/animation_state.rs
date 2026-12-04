//! Animation state rows: the named-item search with its
//! direction suffixes, the intrusive-list index and key
//! searches, the recursive property scan, the map forwarding
//! and related-value lookups, the prefixed-text character
//! searches, the recursive sequence deactivation, the gated
//! reference replacement, the saved-item size, the small state
//! predicates, the recursive controller clearing, the extra
//! size addition, the position restore, the chain count, and
//! the deferred update flag.
//!
//! Casts and kind checks appear as optional views or boolean
//! queries, as in the other w01 modules: each carries exactly
//! the result the original branches on. Virtual slots and
//! host collaborators appear as traits: the call is declared
//! and made, not re-implemented.

/// Case-insensitive comparison of the first `length` bytes of
/// two strings, following the C library prefix comparison:
/// bytes are compared as unsigned values with ASCII letter
/// case folded.
fn prefix_matches_case_insensitive(text: &str, prefix: &str, length: usize) -> bool {
    let text = text.as_bytes();
    let prefix = prefix.as_bytes();
    if text.len() < length || prefix.len() < length {
        return false;
    }
    (0..length).all(|i| text[i].eq_ignore_ascii_case(&prefix[i]))
}

/// The C library `tolower` applied to a signed byte: ASCII
/// upper-case letters fold to lower case, every other value
/// passes through unchanged.
fn lower_of_signed_byte(byte: u8) -> i8 {
    let signed = byte as i8;
    if ('A' as i8..='Z' as i8).contains(&signed) {
        signed + ('a' as i8 - 'A' as i8)
    } else {
        signed
    }
}

/// One item of a named list: its name string sits at item+8.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedListItem {
    /// The name string at item+0x08.
    pub name: String,
}

/// A holder of a named-item list: the list head sits at
/// holder+4 and is modelled in traversal order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedItemList {
    /// The list items in traversal order.
    pub items: Vec<NamedListItem>,
}

impl NamedItemList {
    /// Find an item by name. The search name is the part of
    /// the source name from its last path separator; a missing
    /// separator finds nothing. Kind 5 appends the "up" suffix
    /// word and kind 6 the "down" suffix word: when the name
    /// contains an underscore, the suffix word replaces
    /// everything from the first underscore and the original
    /// text from that underscore is re-appended after it;
    /// without an underscore the suffix word is appended at
    /// the end. Items are compared by the part of their own
    /// name from its last separator, case-insensitively; the
    /// first match is returned.
    pub fn find_by_name(&self, source_name: &str, kind: i32) -> Option<&NamedListItem> {
        let name_start = source_name.rfind('\\')?;
        let name = &source_name[name_start..];
        let search_name = match kind {
            5 | 6 => {
                let suffix = if kind == 5 { "Up" } else { "Down" };
                match name.find('_') {
                    Some(index) => {
                        let mut built = String::with_capacity(name.len() + suffix.len());
                        built.push_str(&name[..index]);
                        built.push_str(suffix);
                        built.push_str(&name[index..]);
                        built
                    }
                    None => {
                        let mut built = String::with_capacity(name.len() + suffix.len());
                        built.push_str(name);
                        built.push_str(suffix);
                        built
                    }
                }
            }
            _ => name.to_string(),
        };
        for item in &self.items {
            if let Some(item_start) = item.name.rfind('\\') {
                if item.name[item_start..].eq_ignore_ascii_case(&search_name) {
                    return Some(item);
                }
            }
        }
        None
    }
}

/// A holder of a token list: the list head sits at holder+4,
/// each node's token sits at node+8. Modelled in traversal
/// order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TokenList {
    /// The node tokens in traversal order.
    pub tokens: Vec<usize>,
}

impl TokenList {
    /// The index of the node holding the given token, counted
    /// with a byte counter as in the original; -1 when no node
    /// holds it.
    pub fn index_of(&self, target: usize) -> i8 {
        let mut index: u8 = 0;
        for token in &self.tokens {
            if *token == target {
                return index as i8;
            }
            index = index.wrapping_add(1);
        }
        -1
    }
}

/// One item of a keyed list: the compared dword sits at
/// item+0x74.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyedListItem {
    /// The dword at item+0x74.
    pub value: u32,
}

/// A holder of a keyed-item list: the list head sits at
/// holder+4, each node carries its item pointer at node+8.
/// Modelled in traversal order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyedItemList {
    /// The list items in traversal order.
    pub items: Vec<KeyedListItem>,
}

impl KeyedItemList {
    /// The first item whose key dword equals the given value,
    /// or none.
    pub fn find_by_value(&self, value: u32) -> Option<&KeyedListItem> {
        for item in &self.items {
            if item.value == value {
                return Some(item);
            }
        }
        None
    }
}

/// A scene object for the property scan: the properties view
/// and the node view are the two virtual queries the scan
/// makes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneObject {
    /// The properties object's marker dword (its +0xbc), or
    /// none when the object has no properties object.
    pub properties_marker: Option<u32>,
    /// The node's children, or none when the object is not a
    /// node. Empty slots are skipped, as in the original.
    pub node_children: Option<Vec<Option<SceneObject>>>,
}

/// Whether the given object or any object below it carries a
/// properties object with a non-zero marker. A missing object
/// is false; the object's own properties are tested first,
/// then its children are scanned in order and the scan stops
/// at the first true.
pub fn subtree_has_properties(object: Option<&SceneObject>) -> bool {
    let mut result = false;
    let object = match object {
        Some(object) => object,
        None => return false,
    };
    if let Some(marker) = object.properties_marker {
        if marker != 0 {
            return true;
        }
    }
    if let Some(children) = &object.node_children {
        for child in children {
            if let Some(child) = child {
                result = subtree_has_properties(Some(child));
                if result {
                    break;
                }
            }
        }
    }
    result
}

/// A value map behind an owner: the lookup takes a key and an
/// out slot and reports whether the key was found, writing
/// the found value into the slot.
pub trait ValueMapLookup {
    /// Look up `key`, writing the found value into `value`;
    /// returns whether the key was found.
    fn lookup_value(&mut self, key: usize, value: &mut usize) -> bool;
}

/// An owner holding a value map at owner+0xdc.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValueMapOwner<M> {
    /// The map at owner+0xdc.
    pub map: M,
}

impl<M: ValueMapLookup> ValueMapOwner<M> {
    /// Forward the item to the held map's lookup: the item
    /// itself seeds the out slot, and both the found flag and
    /// the resulting slot value are discarded.
    pub fn forward_lookup(&mut self, item: usize) {
        let mut slot = item;
        self.map.lookup_value(item, &mut slot);
    }
}

/// An object reached through a map lookup: its related object
/// is obtained through its virtual get slot.
pub trait RelatedSource {
    /// The related object for the given index, through the
    /// virtual get slot.
    fn related(&self, index: i32) -> &RelatedObject;
}

/// The object returned by a related get: the read dword sits
/// at its +0x74.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RelatedObject {
    /// The dword at related+0x74.
    pub value: i32,
}

/// An object map behind an owner: the lookup takes a key and
/// an out slot and reports whether the key was found, writing
/// the found object into the slot.
pub trait ObjectMapLookup {
    /// Look up `key`, writing the found object into `value`;
    /// returns whether the key was found.
    fn lookup_object<'a>(
        &'a mut self,
        key: usize,
        value: &mut Option<&'a dyn RelatedSource>,
    ) -> bool;
}

/// An owner holding an object map at owner+0xdc.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectMapOwner<M> {
    /// The map at owner+0xdc.
    pub map: M,
}

impl<M: ObjectMapLookup> ObjectMapOwner<M> {
    /// The related value for the given key: 0 when the map
    /// lookup misses; otherwise the found object's related
    /// object (fetched with index -1) supplies the returned
    /// dword.
    pub fn related_value(&mut self, key: usize) -> i32 {
        let mut slot: Option<&dyn RelatedSource> = None;
        if !self.map.lookup_object(key, &mut slot) {
            return 0;
        }
        slot.unwrap().related(-1).value
    }
}

/// One text entry of a text table: the entry stride is 8 and
/// the text pointer sits at entry+4.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextEntry {
    /// The text at entry+0x04, or none.
    pub text: Option<String>,
}

/// A text table: the entry count sits at table+0x0c and the
/// entry array at table+0x10. The count is the entries'
/// length in the model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextTable {
    /// The entries in order.
    pub entries: Vec<TextEntry>,
}

/// The data block behind a text holder: its table pointer
/// sits at data+0x20.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextData {
    /// The table at data+0x20.
    pub table: TextTable,
}

/// A holder whose data block sits at holder+0xf0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextHolder {
    /// The data block at holder+0xf0, or none.
    pub data: Option<TextData>,
}

impl TextHolder {
    /// The character following the shared prefix in the first
    /// entry text that starts with it. The prefix is the
    /// two-character drive prefix the original keeps as a
    /// global string. A missing data block, an empty prefix,
    /// or no matching entry yields 0; the comparison covers
    /// exactly the prefix length, case-insensitively, and the
    /// returned character is the signed byte right after the
    /// prefix, folded to lower case.
    pub fn prefixed_character(&self) -> i8 {
        let data = match &self.data {
            Some(data) => data,
            None => return 0,
        };
        let entries = &data.table.entries;
        let prefix = "a:";
        let length = prefix.len();
        if length == 0 {
            return 0;
        }
        for entry in entries {
            if let Some(text) = &entry.text {
                if prefix_matches_case_insensitive(text, prefix, length) {
                    return lower_of_signed_byte(text.as_bytes().get(length).copied().unwrap_or(0));
                }
            }
        }
        0
    }
}

/// One key of a key table: the entry stride is 8, the time
/// sits at entry+0 and the name pointer at entry+4.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyFrame {
    /// The time at entry+0x00.
    pub time: f32,
    /// The name at entry+0x04, or none.
    pub name: Option<String>,
}

/// A key table: the key count sits at table+0x0c and the key
/// array at table+0x10. The count is the keys' length in the
/// model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyTable {
    /// The keys in order.
    pub keys: Vec<KeyFrame>,
}

/// One sequence's timing data: the duration sits at
/// sequence+0x3c and the key table pointer at sequence+0x20.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SequenceTiming {
    /// The duration at sequence+0x3c.
    pub duration: f32,
    /// The key table at sequence+0x20.
    pub table: KeyTable,
}

/// A set of sequences: the sequence pointers sit in an array
/// at set+0xe0, indexed by four-byte steps.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SequenceSet {
    /// The sequence slots, read by direct indexing.
    pub sequences: Vec<Option<SequenceTiming>>,
}

impl SequenceSet {
    /// The character following the prefix in the first key
    /// name of the indexed sequence that starts with the
    /// prefix and whose time has reached the sequence
    /// duration. The output time, when given, is set to 0.0
    /// before anything else and receives the matching key's
    /// time on a match. A missing sequence or prefix, an
    /// empty prefix, or no matching key yields 0.
    pub fn prefixed_key_character(
        &self,
        index: u32,
        prefix: Option<&str>,
        time_out: Option<&mut f32>,
    ) -> i8 {
        let mut time_out = time_out;
        if let Some(out) = time_out.as_deref_mut() {
            *out = 0.0;
        }
        let sequence = match &self.sequences[index as usize] {
            Some(sequence) => sequence,
            None => return 0,
        };
        let prefix = match prefix {
            Some(prefix) => prefix,
            None => return 0,
        };
        let duration = sequence.duration;
        let keys = &sequence.table.keys;
        let length = prefix.len();
        if length == 0 {
            return 0;
        }
        for key in keys {
            if let Some(name) = &key.name {
                if prefix_matches_case_insensitive(name, prefix, length)
                    && key.time >= duration
                {
                    if let Some(out) = time_out.as_deref_mut() {
                        *out = key.time;
                    }
                    return lower_of_signed_byte(name.as_bytes().get(length).copied().unwrap_or(0));
                }
            }
        }
        0
    }
}

/// A sequence that can be deactivated: its active flag, its
/// controller and its identity are the values the
/// deactivation walk branches on, and the deactivate call is
/// its virtual slot.
pub trait DeactivatableSequence {
    /// Whether the sequence's active dword (its +0x44) is
    /// non-zero.
    fn is_active(&self) -> bool;
    /// The controller token at sequence+0x58, or none.
    fn controller_token(&self) -> Option<usize>;
    /// The sequence's own identity value.
    fn identity(&self) -> usize;
    /// The virtual deactivate slot, called with the time and
    /// a zero flag.
    fn deactivate(&mut self, time: f32, flag: u32);
}

/// The manager behind a slot set: it receives controller
/// updates for deactivating sequences.
pub trait ControllerUpdater {
    /// Update the given controller at the given time.
    fn update_controller(&mut self, controller_token: usize, time: f32);
}

/// A set of sequence slots: the manager sits at set+0xd8,
/// the sequence array at set+0xe0 (four-byte steps), the two
/// group arrays at set+0x4c and set+0x9c (two-byte steps),
/// the identifier array at set+0x5c (four-byte steps), the
/// slot-one mirror at set+0x100, and the secondary-present
/// byte at set+0x114.
pub struct SequenceSlotSet<'a, S> {
    /// The manager at set+0xd8, or none.
    pub manager: Option<&'a mut dyn ControllerUpdater>,
    /// The sequence slots, read and written by direct
    /// indexing.
    pub sequences: Vec<Option<S>>,
    /// The first group array (two-byte entries).
    pub group_first: Vec<u16>,
    /// The second group array (two-byte entries).
    pub group_second: Vec<u16>,
    /// The identifier array (four-byte entries).
    pub identifiers: Vec<i32>,
    /// The slot-one mirror at set+0x100: the identity of the
    /// sequence in slot 1, or none.
    pub first_sequence_mirror: Option<usize>,
    /// The secondary-present byte at set+0x114.
    pub secondary_present: bool,
}

impl<'a, S: DeactivatableSequence> SequenceSlotSet<'a, S> {
    /// Deactivate a slot, recursing into the related slots
    /// first. Kind 20 runs its own block, then the kind-21
    /// block, then the kind-4 block — the original's switch
    /// falls through all three — and ends with slot 4. The
    /// gate is consulted fresh in the kind-20 and kind-21
    /// blocks; only a gate value other than 1 runs the gated
    /// recursions, and the kind-20 recursion into slot 0 runs
    /// only while the secondary byte is clear. After the
    /// recursions, when a manager is present and the slot is
    /// below 8, a present and active sequence has its
    /// controller updated through the manager (when it has
    /// one) and is then deactivated with a zero flag; slot 1
    /// additionally mirrors its sequence's identity. In all
    /// cases the slot is then cleared: the sequence slot is
    /// emptied, both group entries become 0xff and the
    /// identifier becomes -1.
    pub fn deactivate(&mut self, gate: &mut dyn FnMut() -> i32, kind: i32, time: f32) {
        let mut slot = kind;
        if kind == 20 {
            if gate() != 1 {
                self.deactivate(gate, 7, time);
                if !self.secondary_present {
                    self.deactivate(gate, 0, time);
                }
            }
            self.deactivate(gate, 1, time);
        }
        if kind == 20 || kind == 21 {
            if gate() != 1 {
                self.deactivate(gate, 2, time);
            }
            self.deactivate(gate, 3, time);
        }
        if kind == 20 || kind == 21 || kind == 4 {
            self.deactivate(gate, 5, time);
            self.deactivate(gate, 6, time);
            slot = 4;
        }
        if self.manager.is_some() && slot < 8 {
            let index = slot as usize;
            let active = match &self.sequences[index] {
                Some(sequence) => sequence.is_active(),
                None => false,
            };
            if active {
                let controller = self.sequences[index]
                    .as_ref()
                    .unwrap()
                    .controller_token();
                if let Some(controller) = controller {
                    if let Some(manager) = self.manager.as_deref_mut() {
                        manager.update_controller(controller, time);
                    }
                }
                self.sequences[index]
                    .as_mut()
                    .unwrap()
                    .deactivate(time, 0);
                if slot == 1 {
                    self.first_sequence_mirror =
                        self.sequences[1].as_ref().map(|sequence| sequence.identity());
                }
            }
        }
        let index = slot as usize;
        self.sequences[index] = None;
        self.group_first[index] = 0xff;
        self.group_second[index] = 0xff;
        self.identifiers[index] = -1;
    }
}

/// An object with a reference count at object+0x04 and a
/// virtual destroy slot: the operations the gated replacement
/// performs on the objects it holds.
pub trait RefCountedObject {
    /// Atomically decrement the reference count; returns the
    /// new count.
    fn decrement_ref_count(&mut self) -> u32;
    /// Atomically increment the reference count.
    fn increment_ref_count(&mut self);
    /// The virtual destroy slot.
    fn destroy(&mut self);
}

/// A notifier behind a gated holder: it receives the change
/// code and the currently held object.
pub trait ChangeNotifier {
    /// Notify with the given code and held object.
    fn notify(&mut self, code: u32, held: Option<&dyn RefCountedObject>);
}

/// An object identity used for the pointer-equality test in
/// the gated replacement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountedObject {
    /// The object's identity value.
    pub identity: usize,
    /// The reference count at object+0x04.
    pub ref_count: u32,
    /// How often the destroy slot has been called.
    pub destroy_calls: u32,
}

impl RefCountedObject for CountedObject {
    fn decrement_ref_count(&mut self) -> u32 {
        self.ref_count = self.ref_count.wrapping_sub(1);
        self.ref_count
    }

    fn increment_ref_count(&mut self) {
        self.ref_count = self.ref_count.wrapping_add(1);
    }

    fn destroy(&mut self) {
        self.destroy_calls += 1;
    }
}

/// A holder with a state dword at holder+0x08, a mode dword
/// at holder+0x0c, the held object at holder+0x18, and a
/// notifier at holder+0x34.
#[derive(Default)]
pub struct GatedRefHolder<N> {
    /// The state dword at holder+0x08.
    pub state: u32,
    /// The mode dword at holder+0x0c.
    pub mode: u32,
    /// The held object at holder+0x18, or none.
    pub held: Option<Box<CountedObject>>,
    /// The notifier at holder+0x34.
    pub notifier: N,
}

impl<N: ChangeNotifier> GatedRefHolder<N> {
    /// Replace the held object. Unless the state is 1 nothing
    /// happens and the result is false. On a change of object,
    /// the old object is decremented and destroyed when its
    /// count reaches zero, the new object is stored, and a
    /// present new object is incremented. The mode is read
    /// before the state is set to 2; when the mode is 3 the
    /// notifier is called with code 0xd and the now-held
    /// object. The result is true.
    pub fn replace(&mut self, new: Option<Box<CountedObject>>) -> bool {
        if self.state != 1 {
            return false;
        }
        let changed = match (&self.held, &new) {
            (Some(old), Some(new)) => old.identity != new.identity,
            (None, None) => false,
            _ => true,
        };
        if changed {
            if let Some(mut old) = self.held.take() {
                if old.decrement_ref_count() == 0 {
                    old.destroy();
                }
            }
            self.held = new;
            if let Some(new_object) = &mut self.held {
                new_object.increment_ref_count();
            }
        }
        let mode_is_three = self.mode == 3;
        self.state = 2;
        if mode_is_three {
            let held_ref: Option<&dyn RefCountedObject> = match &self.held {
                Some(held) => Some(held.as_ref() as &dyn RefCountedObject),
                None => None,
            };
            self.notifier.notify(0xd, held_ref);
        }
        true
    }
}

/// An item whose saved size is measured: its extra dword
/// sits at item+0x2c and its sub-object at item+0x18.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SizedItem {
    /// The dword at item+0x2c.
    pub extra: u32,
    /// The sub-object at item+0x18, or none.
    pub sub: Option<SizedSubObject>,
}

/// A sub-object whose saved size comes from a call.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SizedSubObject {
    /// The size the sub-object's call returns.
    pub saved_size: i32,
}

/// The diagnostics seam behind the saved-size measurement:
/// the global stream's state and the report sink.
pub trait SaveDiagnostics {
    /// Whether the global stream is in saving mode.
    fn is_saving(&self) -> bool;
    /// Whether the diagnostics output is enabled.
    fn diagnostics_enabled(&self) -> bool;
    /// The stream's info block, or none.
    fn info(&self) -> Option<SaveInfo>;
    /// The label value of the form looked up by key, through
    /// its virtual label slot.
    fn lookup_label(&self, key: u32) -> u32;
    /// Report a measured size. The sink's own format and
    /// source-path constants are part of the sink and are not
    /// carried here.
    fn report(&mut self, size: u16, key: u32, label: u32, packed: u32, line: u32);
}

/// The stream info block: its key sits at info+0 and an
/// unaligned packed dword at info+5.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveInfo {
    /// The key dword at info+0x00.
    pub key: u32,
    /// The packed dword read at info+0x05.
    pub packed: u32,
}

/// The saved size of an item. (The original's first argument
/// is never read and is not carried.) The size starts at 6
/// when the stream is saving, plus 4; a present item with a
/// non-zero extra dword adds 2 plus an inner size of 0xd,
/// replaced by the sub-object's size plus 0xe (truncated
/// through a signed short) when a sub-object is present.
/// Afterwards, when diagnostics are enabled and the stream
/// has an info block, the size is reported with the info
/// key, the looked-up form's label, the packed dword and
/// line 0x119d. The result is the low 16 bits, zero-extended.
pub fn saved_item_size(item: Option<&SizedItem>, diagnostics: &mut dyn SaveDiagnostics) -> u16 {
    let mut size: i32 = 0;
    if diagnostics.is_saving() {
        size = 6;
    }
    size += 4;
    if let Some(item) = item {
        if item.extra != 0 {
            size += 2;
            let mut inner: u32 = 0xd;
            if let Some(sub) = &item.sub {
                inner = ((sub.saved_size + 0xe) as i16) as u16 as u32;
            }
            size += inner as i32;
        }
    }
    if diagnostics.diagnostics_enabled() {
        if let Some(info) = diagnostics.info() {
            let label = diagnostics.lookup_label(info.key);
            diagnostics.report(size as u16, info.key, label, info.packed, 0x119d);
        }
    }
    size as u16
}

/// A state object: its kind dword sits at state+0x08.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KindState {
    /// The kind dword at state+0x08.
    pub kind: u32,
}

/// A holder whose state object sits at holder+0x118.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KindStateHolder {
    /// The state object at holder+0x118, or none.
    pub state: Option<KindState>,
}

impl KindStateHolder {
    /// Whether a state object is present with kind 1.
    pub fn state_is_one(&self) -> bool {
        match &self.state {
            None => false,
            Some(state) => state.kind == 1,
        }
    }

    /// Whether a state object is present with kind 2.
    pub fn state_is_two(&self) -> bool {
        match &self.state {
            None => false,
            Some(state) => state.kind == 2,
        }
    }
}

/// A state object with a value: its kind dword sits at
/// state+0x08 and its value dword at state+0x18.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValuedState {
    /// The kind dword at state+0x08.
    pub kind: u32,
    /// The value dword at state+0x18.
    pub value: u32,
}

/// A holder with a blocked dword at holder+0x11c and a state
/// object at holder+0x118.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockedStateHolder {
    /// The state object at holder+0x118, or none.
    pub state: Option<ValuedState>,
    /// The blocked dword at holder+0x11c.
    pub blocked: u32,
}

impl BlockedStateHolder {
    /// Whether the holder is in the kind-3 state: a set
    /// blocked dword is false; a missing state object is
    /// true; a state object with a zero value is false;
    /// otherwise the state's kind must be 3.
    pub fn is_kind_three_state(&self) -> bool {
        if self.blocked != 0 {
            return false;
        }
        let state = match &self.state {
            Some(state) => state,
            None => return true,
        };
        if state.value == 0 {
            return false;
        }
        state.kind == 3
    }
}

/// A holder whose state object sits at holder+0x118, for the
/// current-value read: the state's value dword sits at
/// state+0x18.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CurrentValueHolder {
    /// The state object at holder+0x118, or none.
    pub state: Option<ValuedState>,
}

impl CurrentValueHolder {
    /// The current value: 0 when no state object is present,
    /// otherwise the state's value dword.
    pub fn current_value(&self) -> i32 {
        match &self.state {
            None => 0,
            Some(state) => state.value as i32,
        }
    }
}

/// A keyed state object: its kind dword sits at state+0x08,
/// its value dword at state+0x18, and its key dword at
/// state+0x2c.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyedState {
    /// The kind dword at state+0x08.
    pub kind: u32,
    /// The value dword at state+0x18.
    pub value: u32,
    /// The key dword at state+0x2c.
    pub key: i32,
}

/// A holder with four keyed state slots at holder+0x118,
/// +0x11c, +0x120 and +0x124.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyedStateSlots {
    /// The slot at holder+0x118, or none.
    pub first: Option<KeyedState>,
    /// The slot at holder+0x11c, or none.
    pub second: Option<KeyedState>,
    /// The slot at holder+0x120, or none.
    pub third: Option<KeyedState>,
    /// The slot at holder+0x124, or none.
    pub fourth: Option<KeyedState>,
}

impl KeyedStateSlots {
    /// Whether any slot matches the key. The first two slots
    /// match on an equal key with a kind other than 1. The
    /// last two slots match on an equal key alone, or — when
    /// the supplied global mode is 4 — on a non-zero value.
    /// Slots are examined in order.
    pub fn contains_key(&self, key: i32, global_mode: u32) -> bool {
        if let Some(slot) = &self.first {
            if slot.key == key && slot.kind != 1 {
                return true;
            }
        }
        if let Some(slot) = &self.second {
            if slot.key == key && slot.kind != 1 {
                return true;
            }
        }
        if let Some(slot) = &self.third {
            if slot.key == key {
                return true;
            }
            if global_mode == 4 && slot.value != 0 {
                return true;
            }
        }
        if let Some(slot) = &self.fourth {
            if slot.key == key {
                return true;
            }
            if global_mode == 4 && slot.value != 0 {
                return true;
            }
        }
        false
    }
}

/// A leaf object: its kind dword sits at leaf+0x44.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeafKind {
    /// The kind dword at leaf+0x44.
    pub kind: u32,
}

/// A state object with a leaf: its kind dword sits at
/// state+0x08 and its leaf pointer at state+0x18.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeafState {
    /// The kind dword at state+0x08.
    pub kind: u32,
    /// The leaf at state+0x18, or none.
    pub leaf: Option<LeafKind>,
}

/// A holder with two leaf state slots at holder+0x118 and
/// holder+0x11c.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeafStateSlots {
    /// The slot at holder+0x118, or none.
    pub first: Option<LeafState>,
    /// The slot at holder+0x11c, or none.
    pub second: Option<LeafState>,
}

impl LeafStateSlots {
    /// The active test over the two slots. The first slot,
    /// when present, answers directly when it has no leaf
    /// (its kind is not 3), and answers 1 when its leaf kind
    /// is 2 or 5. The second slot, when present, answers 1
    /// when it has no leaf, and 1 when its leaf kind is 2 or
    /// 5. Anything else is 0.
    pub fn active_flag(&self) -> u8 {
        if let Some(first) = &self.first {
            match &first.leaf {
                None => return (first.kind != 3) as u8,
                Some(leaf) => {
                    if leaf.kind == 2 || leaf.kind == 5 {
                        return 1;
                    }
                }
            }
        }
        if let Some(second) = &self.second {
            match &second.leaf {
                None => return 1,
                Some(leaf) => {
                    if leaf.kind == 2 || leaf.kind == 5 {
                        return 1;
                    }
                }
            }
        }
        0
    }
}

/// A controller in a scene object's controller chain: the
/// two kind queries walk its type chain.
pub trait SceneController {
    /// Whether the controller's type chain contains the
    /// first controller type.
    fn is_first_kind(&self) -> bool;
    /// Whether the controller's type chain contains the
    /// second controller type.
    fn is_second_kind(&self) -> bool;
    /// The virtual set-interpolator slot.
    fn set_interpolator(&mut self, index: u32, value: u32);
    /// The secondary reset call.
    fn reset_secondary(&mut self);
}

/// A scene object for the controller clearing walk: its
/// controller chain head sits at object+0x0c (the chain's
/// next links sit at controller+0x30 and are modelled in
/// traversal order), and its node view supplies the child
/// objects.
#[derive(Default)]
pub struct SceneObjectGraph {
    /// The controllers in chain order.
    pub controllers: Vec<Box<dyn SceneController>>,
    /// The child objects when the object is a node, or none
    /// when it is not.
    pub node_children: Option<Vec<SceneObjectGraph>>,
}

/// Clear the interpolators of every controller in the
/// object's chain, then recurse into every child object.
/// First-kind controllers get their interpolator set with
/// two zero arguments; other controllers that are of the
/// second kind get their secondary reset. A missing object
/// does nothing. Children are visited unconditionally, in
/// order.
pub fn clear_controller_interpolators(object: Option<&mut SceneObjectGraph>) {
    let object = match object {
        Some(object) => object,
        None => return,
    };
    for controller in &mut object.controllers {
        if controller.is_first_kind() {
            controller.set_interpolator(0, 0);
        } else if controller.is_second_kind() {
            controller.reset_secondary();
        }
    }
    if let Some(children) = &mut object.node_children {
        for child in children {
            clear_controller_interpolators(Some(child));
        }
    }
}

/// An actor for the extra-size addition: its exclusion test
/// is a virtual slot taking a zero argument.
pub trait SizedActor {
    /// The virtual exclusion test, called with the given
    /// flag.
    fn is_excluded(&self, flag: i32) -> bool;
}

/// A source of an extra saved size: the size call takes the
/// actor.
pub trait ExtraSizeSource {
    /// The extra saved size for the given actor.
    fn extra_size(&mut self, actor: &dyn SizedActor) -> u16;
}

/// The saved size with an extra: 2, plus the other object's
/// extra size for the actor — but only when the other object
/// is present and the actor's exclusion test (called with 0)
/// is false. The actor is dereferenced unconditionally when
/// the other object is present, hence a reference. The
/// result is the low 16 bits, zero-extended.
pub fn saved_size_with_extra(
    actor: &dyn SizedActor,
    other: Option<&mut dyn ExtraSizeSource>,
) -> u16 {
    let mut result: u16 = 2;
    if let Some(other) = other {
        if !actor.is_excluded(0) {
            result = result.wrapping_add(other.extra_size(actor));
        }
    }
    result
}

/// An object with a position: the three position dwords sit
/// at object+0x58.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PositionedObject {
    /// The position at object+0x58.
    pub position: [f32; 3],
}

/// The updater behind a position restore: it is called with
/// the time and the object.
pub trait PositionUpdater {
    /// Update the given object at the given time.
    fn update(&mut self, time: f32, object: Option<&mut PositionedObject>);
}

/// A position restore holder: the updater sits at
/// holder+0x08, the object at holder+0x0c, and the saved
/// position triple at holder+0x1c, +0x20 and +0x24.
pub struct PositionRestore<'a> {
    /// The updater at holder+0x08.
    pub updater: &'a mut dyn PositionUpdater,
    /// The object at holder+0x0c, or none.
    pub object: Option<PositionedObject>,
    /// The saved position at holder+0x1c.
    pub saved_position: [f32; 3],
}

impl<'a> PositionRestore<'a> {
    /// Restore and update. When the object is present its
    /// position is first overwritten with the saved position.
    /// The updater is then called with the time and the
    /// object, unconditionally. When the object is present,
    /// the output (when given) receives the object's updated
    /// position, and the object's position is then
    /// overwritten with the supplied global reset position
    /// (a runtime global triple, supplied by the host).
    pub fn restore_and_update(
        &mut self,
        time: f32,
        output: Option<&mut [f32; 3]>,
        reset_position: [f32; 3],
    ) {
        if let Some(object) = &mut self.object {
            object.position = self.saved_position;
        }
        let Self {
            updater, object, ..
        } = self;
        updater.update(time, object.as_mut());
        if let Some(object) = object {
            if let Some(output) = output {
                *output = object.position;
            }
            object.position = reset_position;
        }
    }
}

/// One node of an intrusive chain: the next link sits at
/// node+0x04.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChainNode {
    /// Whether the node's own slot dword is set.
    pub present: bool,
    /// The next node at node+0x04, or none.
    pub next: Option<Box<ChainNode>>,
}

impl ChainNode {
    /// The length of the chain starting at this node, which
    /// is itself the embedded head of its holder's list (at
    /// holder+0x104): 0 when both the node's own slot and its
    /// next link are empty, otherwise 1 plus the number of
    /// next links.
    pub fn chain_length(&self) -> u32 {
        if !self.present && self.next.is_none() {
            return 0;
        }
        let mut count = 1;
        let mut current = self;
        while let Some(next) = &current.next {
            count += 1;
            current = next;
        }
        count
    }
}

/// The deferred-update operation behind a flag holder: the
/// operation the flag gates.
pub trait DeferredUpdateHost {
    /// Run the deferred update.
    fn run_deferred_update(&mut self);
}

/// A holder whose flag byte sits at holder+0x00.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeferredFlagHolder {
    /// The flag byte at holder+0x00.
    pub flags: u8,
}

impl DeferredFlagHolder {
    /// Take the deferred update: when flag 2 is set, the
    /// deferred operation (a host seam) runs, the flag is
    /// cleared, and the result is true; otherwise false.
    pub fn take_deferred_update(&mut self, host: &mut dyn DeferredUpdateHost) -> bool {
        if self.flags & 2 != 0 {
            host.run_deferred_update();
            self.flags &= 0xfd;
            return true;
        }
        false
    }
}
