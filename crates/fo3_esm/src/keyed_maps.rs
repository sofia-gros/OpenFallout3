//! Keyed map and animation helper rows: the host-valued
//! transform block and its blend reset, the named-object
//! holder teardown, the child-tile priority test, the
//! recursive parent-walk minimum, the sequence timing
//! update, the bucketed key map insert and lookup, the
//! table advance step, the random selection, the actor
//! process value, and the group-index forward.
//!
//! The bucket and equality calls behind the key map are
//! virtual slots of a traits object: they appear here as a
//! trait, declared and called, not re-implemented. Host
//! runtime values (the default transform, the zero point,
//! the millisecond clock, the random draw) are supplied as
//! values or closures carrying exactly what each row reads.

/// A three-component translation, a four-component rotation
/// and a scale: the eight fields of the host transform
/// block, in storage order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformValues {
    /// The translation triple.
    pub translate: [f32; 3],
    /// The rotation quadruple.
    pub rotation: [f32; 4],
    /// The scale.
    pub scale: f32,
}

impl Default for TransformValues {
    fn default() -> Self {
        Self {
            translate: [0.0; 3],
            rotation: [0.0; 4],
            scale: 0.0,
        }
    }
}

/// A transform block built by copying the host's current
/// default transform values field by field: the three
/// translation words, the four rotation words, then the
/// scale float.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HostTransform {
    /// The copied transform values.
    pub values: TransformValues,
}

impl HostTransform {
    /// Copy the supplied host default transform.
    pub fn new(host: &TransformValues) -> Self {
        Self { values: *host }
    }
}

/// A blend holder: a mode byte, the transform it resets,
/// and the flag the reset raises.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendTransform {
    /// The mode byte: exactly one selects the host default
    /// transform for the reset.
    pub use_default: bool,
    /// The held transform.
    pub transform: TransformValues,
    /// The flag raised by every reset.
    pub transformed: bool,
}

impl BlendTransform {
    /// Reset the held transform. With the mode byte set the
    /// transform becomes a copy of the host default
    /// transform; otherwise the translation becomes the
    /// supplied zero point, the rotation the supplied
    /// identity rotation, and the scale one. The flag is
    /// raised either way.
    pub fn reset(
        &mut self,
        host_default: &TransformValues,
        zero_point: [f32; 3],
        identity_rotation: [f32; 4],
    ) {
        if self.use_default {
            self.transform = *host_default;
        } else {
            self.transform = TransformValues {
                translate: zero_point,
                rotation: identity_rotation,
                scale: 1.0,
            };
        }
        self.transformed = true;
    }
}

/// An object held by name with a reference count: the name
/// sits at object+8 and the count at object+4.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountedObject {
    /// The object's name string.
    pub name: String,
    /// The object's reference count.
    pub reference_count: i32,
}

/// A holder of one counted object, at holder+4.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedObjectHolder {
    /// The held object, when any.
    pub object: Option<CountedObject>,
}

impl NamedObjectHolder {
    /// Tear the holder down. With an object held: its name
    /// is bounded-copied first (the copy buffer holds 259
    /// characters plus the terminator), the count is then
    /// decremented and a count reaching zero destroys the
    /// object through the destroy seam, and finally the
    /// removal seam is called with the copied name and the
    /// value one.
    pub fn destroy(
        &mut self,
        destroy_object: &mut dyn FnMut(&CountedObject),
        remove_entry: &mut dyn FnMut(&str, u32),
    ) {
        if let Some(mut object) = self.object.take() {
            let copied_name: String = object.name.chars().take(259).collect();
            object.reference_count -= 1;
            if object.reference_count == 0 {
                destroy_object(&object);
            }
            remove_entry(&copied_name, 1);
        }
    }
}

/// A bone node: its name sits at node+8.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoneNode {
    /// The bone name string.
    pub name: String,
}

/// An owner of eight child tiles and a bone: the tiles sit
/// in an array, the bone pointer and the group word beside
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TilePriorityOwner {
    /// Which of the eight child tiles are present, in
    /// section order.
    pub child_tiles: [bool; 8],
    /// The bone, when any.
    pub bone: Option<BoneNode>,
    /// The group word the kind call maps.
    pub group: u16,
}

impl TilePriorityOwner {
    /// Test whether the bone belongs to the second child
    /// tile. Without the second tile or without a bone the
    /// answer is false. The group kind must fall in the
    /// handled range (the kind call's result, minus three,
    /// at most eleven); then every present tile is asked
    /// its priority for the bone name: a strictly greater
    /// priority takes the lead, an equal priority takes it
    /// only from section one. The answer is whether the
    /// leading tile is the second tile.
    pub fn bone_is_primary(
        &self,
        group_kind: &dyn Fn(u16) -> u32,
        tile_priority: &dyn Fn(usize, &str) -> u8,
    ) -> bool {
        if !self.child_tiles[1] {
            return false;
        }
        let bone = match &self.bone {
            Some(bone) => bone,
            None => return false,
        };
        let kind = group_kind(self.group).wrapping_sub(3);
        if kind > 11 {
            return false;
        }
        let mut best: Option<usize> = None;
        let mut max_priority: u8 = 0;
        for section in 0..8 {
            if self.child_tiles[section] {
                let priority = tile_priority(section, &bone.name);
                if priority > max_priority {
                    best = Some(section);
                    max_priority = priority;
                } else if priority == max_priority && section == 1 {
                    best = Some(1);
                    max_priority = priority;
                }
            }
        }
        best == Some(1)
    }
}

/// One node of a parent chain: the parent link sits at
/// node+0x18 and is an index into the chain's node list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParentChainNode {
    /// The parent node index, when any.
    pub parent: Option<usize>,
}

/// A parent chain plus the owner node the walk stops at:
/// the object node sits at owner+0x0c.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParentChain {
    /// The chain nodes.
    pub nodes: Vec<ParentChainNode>,
    /// The object node index, when any.
    pub object_node: Option<usize>,
}

impl ParentChain {
    /// The minimum value along the chain from the start
    /// node upward. The minimum starts at one; each node's
    /// own value (from the value seam, called with the node
    /// index) lowers it when smaller, and unless the node
    /// is the object node the walk recurses on its parent —
    /// a missing node, including a missing parent, yields
    /// one.
    pub fn minimum_value(
        &self,
        start: Option<usize>,
        value_of: &dyn Fn(usize) -> f32,
    ) -> f32 {
        let mut minimum = 1.0f32;
        if let Some(node) = start {
            let value = value_of(node);
            if value < minimum {
                minimum = value;
            }
            if Some(node) != self.object_node {
                let parent = self.nodes[node].parent;
                let value = self.minimum_value(parent, value_of);
                if value < minimum {
                    minimum = value;
                }
            }
        }
        minimum
    }
}

/// The sequence collaborator of the timing update: its
/// state, start and end fields and the three calls the
/// update makes, as a seam trait.
pub trait SequenceTiming {
    /// The sequence state field.
    fn state(&self) -> i32;
    /// The sequence start field.
    fn start(&self) -> f32;
    /// The sequence end field.
    fn end(&self) -> f32;
    /// The elapsed-time call: a time and a flag.
    fn apply_elapsed_time(&mut self, value: f32, flag: bool);
    /// The clock-time call: a time and a flag.
    fn apply_clock_time(&mut self, value: f32, flag: bool);
    /// The begin call with its six arguments.
    fn begin(&mut self, a: i32, b: bool, c: f32, d: f32, e: i32, f: bool);
}

/// A timed target: its flag word sits at target+8.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimedTarget {
    /// The target flag word.
    pub flags: u16,
}

/// Drive a sequence by a normalised time. A missing target
/// or sequence does nothing. At time zero a playing
/// sequence (state one) receives both time calls with zero
/// and the flag set, and nothing else happens. From state
/// zero the target's flag word gains the eight bit, the
/// begin call runs, and the clock time — the supplied
/// unsigned millisecond count divided by one thousand in double
/// precision, plus the start — goes to the clock-time
/// call. Finally, with the state re-read (the begin call
/// may have changed it), a playing sequence receives the
/// elapsed-time call with the interpolated value minus the
/// clock time, the interpolation and the clock division
/// following the original's extended-precision steps.
pub fn update_sequence_timing<S: SequenceTiming>(
    time: f32,
    target: Option<&mut TimedTarget>,
    sequence: Option<&mut S>,
    clock_ms: u32,
) {
    let (target, sequence) = match (target, sequence) {
        (Some(target), Some(sequence)) => (target, sequence),
        _ => return,
    };
    if time == 0.0 {
        if sequence.state() == 1 {
            sequence.apply_elapsed_time(0.0, true);
            sequence.apply_clock_time(0.0, true);
        }
        return;
    }
    if sequence.state() == 0 {
        target.flags |= 8;
        sequence.begin(0, false, 1.0, 0.0, 0, false);
        let clock_time = ((clock_ms as f64) / 1000.0 + sequence.start() as f64) as f32;
        sequence.apply_clock_time(clock_time, true);
    }
    if sequence.state() == 1 {
        let range = sequence.end() - sequence.start();
        let value = (range as f64 * time as f64 + sequence.start() as f64) as f32;
        let elapsed = (value as f64 - (clock_ms as f64) / 1000.0) as f32;
        sequence.apply_elapsed_time(elapsed, true);
    }
}

/// The traits object behind the bucketed key map: the
/// bucket call maps a key to a bucket index and the
/// equality call compares a sought key with an entry key.
pub trait KeyMapTraits<K> {
    /// The bucket index for a key.
    fn bucket(&self, key: K) -> usize;
    /// Whether two keys are equal.
    fn keys_equal(&self, key: K, entry_key: K) -> bool;
}

/// One entry of the key map: the next entry link, the key
/// word and the value dword, modelled as a chain element.
#[derive(Clone, Debug, PartialEq, Eq)]
struct MapEntry<K, V> {
    key: K,
    value: V,
}

/// A bucketed key map: the bucket array and the entry
/// count. Each bucket chain is modelled in traversal
/// order, head first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyedMap<K, V> {
    buckets: Vec<Vec<MapEntry<K, V>>>,
    count: usize,
}

impl<K, V> Default for KeyedMap<K, V> {
    fn default() -> Self {
        Self {
            buckets: Vec::new(),
            count: 0,
        }
    }
}

impl<K: Copy, V: Clone> KeyedMap<K, V> {
    /// An empty map with the given bucket array.
    pub fn new(bucket_count: usize) -> Self {
        Self {
            buckets: vec![Vec::new(); bucket_count],
            count: 0,
        }
    }

    /// The number of entries in the map.
    pub fn count(&self) -> usize {
        self.count
    }

    /// Look a key up: the bucket call selects the chain and
    /// the equality call is tried per entry in chain order.
    /// A hit writes the entry value into the out slot and
    /// returns true; a miss leaves the out slot untouched
    /// and returns false.
    pub fn lookup<T: KeyMapTraits<K>>(&self, traits: &T, key: K, out: &mut V) -> bool {
        let bucket = traits.bucket(key);
        for entry in &self.buckets[bucket] {
            if traits.keys_equal(key, entry.key) {
                *out = entry.value.clone();
                return true;
            }
        }
        false
    }

    /// Insert or assign: an entry whose key compares equal
    /// takes the new value; otherwise a new entry is
    /// created at the head of its bucket chain and the
    /// count grows by one.
    pub fn insert<T: KeyMapTraits<K>>(&mut self, traits: &T, key: K, value: V) {
        let bucket = traits.bucket(key);
        for entry in &mut self.buckets[bucket] {
            if traits.keys_equal(key, entry.key) {
                entry.value = value;
                return;
            }
        }
        self.buckets[bucket].insert(0, MapEntry { key, value });
        self.count += 1;
    }
}

/// One entry of the advance table: the link at entry+0,
/// the key word at entry+4 and the data dword at entry+8.
/// The link is an index into the table's slot array.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdvanceEntry {
    /// The linked entry's slot index, when any.
    pub next_entry: Option<usize>,
    /// The entry key word.
    pub key: u16,
    /// The entry data dword.
    pub data: u32,
}

/// An advance table: the slot array and its count. Slots
/// hold entry indices into the shared entry list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AdvanceTable {
    /// The slots, each an entry index or empty.
    pub slots: Vec<Option<usize>>,
}

impl AdvanceTable {
    /// Advance from the current entry, reporting its key
    /// and data through the return value. The current entry
    /// is dereferenced unconditionally. When it carries a
    /// link the link becomes the next entry; otherwise the
    /// index call maps its key to an index, the search
    /// starts one past it, and the first occupied slot
    /// becomes the next entry — or none when the slots run
    /// out.
    pub fn advance(
        &self,
        entries: &[AdvanceEntry],
        current: &mut Option<usize>,
        index_of_key: &dyn Fn(u16) -> u32,
    ) -> (u16, u32) {
        let entry = &entries[current.expect("advance entry")];
        let key = entry.key;
        let data = entry.data;
        if let Some(next) = entry.next_entry {
            *current = Some(next);
            return (key, data);
        }
        let mut index = (index_of_key(key) + 1) as usize;
        while index < self.slots.len() {
            if let Some(found) = self.slots[index] {
                *current = Some(found);
                return (key, data);
            }
            index += 1;
        }
        *current = None;
        (key, data)
    }
}

/// A selection list: the values in traversal order, with
/// their count.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectionValues<T> {
    /// The values in traversal order.
    pub values: Vec<T>,
}

impl<T: Clone> SelectionValues<T> {
    /// Select a value. The signed-char index selects
    /// directly when it is not minus one and lies below
    /// the count; otherwise a random position is drawn —
    /// the draw seam is called with minus one and the
    /// position is the draw modulo the count, the count
    /// being divided into unconditionally, as in the
    /// original. A position past the modelled chain yields
    /// nothing.
    pub fn select(&self, index: i8, random_draw: &mut dyn FnMut(i32) -> u32) -> Option<T> {
        let count = self.values.len() as u32;
        let position = if index != -1 && (index as i32 as u32) < count {
            index as i32 as usize
        } else {
            (random_draw(-1) % count) as usize
        };
        self.values.get(position).cloned()
    }
}

/// An owner of the actor key map, the map sitting at
/// owner+0xdc.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActorMapOwner {
    /// The actor map: actor tokens to actor tokens.
    pub map: KeyedMap<u32, u32>,
}

impl ActorMapOwner {
    /// The actor's process value as a short. The actor
    /// argument is the lookup key and its slot the out
    /// slot, so the found actor replaces it. A miss yields
    /// zero, as do an invalid found actor and a missing
    /// process. The process seam is consulted twice, as in
    /// the original — once for the presence test, once for
    /// the value — and the value seam's float is converted
    /// to an integer and truncated to a short.
    pub fn process_value<T: KeyMapTraits<u32>>(
        &self,
        traits: &T,
        actor: u32,
        is_valid: &dyn Fn(u32) -> bool,
        process_of: &dyn Fn(u32) -> Option<u32>,
        process_value: &dyn Fn(u32) -> f32,
    ) -> i16 {
        let mut found = actor;
        if !self.map.lookup(traits, actor, &mut found) {
            return 0;
        }
        if !is_valid(found) {
            return 0;
        }
        if process_of(found).is_none() {
            return 0;
        }
        let process = process_of(found).expect("process checked present");
        (process_value(process) as i32) as i16
    }
}

/// An owner of two group index words: the first at
/// owner+0x4e and the second at owner+0x9e.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupIndexOwner {
    /// The first index word.
    pub first_index: u16,
    /// The second index word.
    pub second_index: u16,
}

impl GroupIndexOwner {
    /// Forward an entry to the large forward seam. Without
    /// an entry nothing happens at all. When both index
    /// words are the all-ones sentinel and the entry's
    /// group call returns zero, the second index takes the
    /// group call's result — the call is made again for the
    /// store, as in the original. The forward call runs
    /// whenever an entry was given.
    pub fn forward_entry<T>(
        &mut self,
        entry: Option<&T>,
        group_of: &dyn Fn(&T) -> u16,
        forward: &mut dyn FnMut(&T),
    ) {
        let entry = match entry {
            Some(entry) => entry,
            None => return,
        };
        if self.first_index == 0xff && self.second_index == 0xff && group_of(entry) == 0 {
            self.second_index = group_of(entry);
        }
        forward(entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct ModTraits;
    impl KeyMapTraits<u16> for ModTraits {
        fn bucket(&self, key: u16) -> usize {
            (key % 4) as usize
        }
        fn keys_equal(&self, key: u16, entry_key: u16) -> bool {
            key == entry_key
        }
    }
    impl KeyMapTraits<u32> for ModTraits {
        fn bucket(&self, key: u32) -> usize {
            (key % 4) as usize
        }
        fn keys_equal(&self, key: u32, entry_key: u32) -> bool {
            key == entry_key
        }
    }

    #[test]
    fn host_transform_copies_all_fields() {
        let host = TransformValues {
            translate: [1.0, 2.0, 3.0],
            rotation: [4.0, 5.0, 6.0, 7.0],
            scale: 8.0,
        };
        let built = HostTransform::new(&host);
        assert_eq!(built.values, host);
    }

    #[test]
    fn blend_reset_uses_default_or_identity() {
        let host = TransformValues {
            translate: [9.0; 3],
            rotation: [8.0; 4],
            scale: 7.0,
        };
        let mut blend = BlendTransform {
            use_default: true,
            ..Default::default()
        };
        blend.reset(&host, [0.0; 3], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(blend.transform, host);
        assert!(blend.transformed);

        let mut blend = BlendTransform::default();
        blend.reset(&host, [0.0; 3], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(blend.transform.translate, [0.0; 3]);
        assert_eq!(blend.transform.rotation, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(blend.transform.scale, 1.0);
        assert!(blend.transformed);
    }

    #[test]
    fn holder_destroy_decrements_destroys_and_removes() {
        let log = RefCell::new(Vec::new());
        let mut holder = NamedObjectHolder {
            object: Some(CountedObject {
                name: "abc".to_string(),
                reference_count: 1,
            }),
        };
        holder.destroy(
            &mut |object| log.borrow_mut().push(format!("destroy:{}", object.name)),
            &mut |name, flag| log.borrow_mut().push(format!("remove:{name}:{flag}")),
        );
        assert_eq!(
            log.borrow().as_slice(),
            ["destroy:abc".to_string(), "remove:abc:1".to_string()]
        );
        assert!(holder.object.is_none());

        // A count above zero skips the destroy but still removes.
        let log = RefCell::new(Vec::new());
        let mut holder = NamedObjectHolder {
            object: Some(CountedObject {
                name: "xy".to_string(),
                reference_count: 3,
            }),
        };
        holder.destroy(
            &mut |object| log.borrow_mut().push(format!("destroy:{}", object.name)),
            &mut |name, flag| log.borrow_mut().push(format!("remove:{name}:{flag}")),
        );
        assert_eq!(log.borrow().as_slice(), ["remove:xy:1".to_string()]);

        // No object: no calls at all.
        let mut holder = NamedObjectHolder::default();
        let calls = RefCell::new(0);
        holder.destroy(
            &mut |_| *calls.borrow_mut() += 1,
            &mut |_, _| *calls.borrow_mut() += 1,
        );
        assert_eq!(*calls.borrow(), 0);
    }

    #[test]
    fn tile_priority_rules() {
        let mut tiles = [false; 8];
        tiles[1] = true;
        tiles[3] = true;
        let owner = TilePriorityOwner {
            child_tiles: tiles,
            bone: Some(BoneNode {
                name: "bone".to_string(),
            }),
            group: 0,
        };
        // Kind outside 3..=14 -> false.
        assert!(!owner.bone_is_primary(&|_| 2, &|_, _| 9));
        // Tile 3 outranks tile 1 -> false.
        assert!(!owner.bone_is_primary(
            &|_| 5,
            &|section, _| if section == 1 { 2 } else { 7 }
        ));
        // Equal priorities: section 1 wins the tie -> true.
        assert!(owner.bone_is_primary(&|_| 5, &|_, _| 4));
        // All zero with tile 1 present: the section-1 tie
        // still makes it primary.
        assert!(owner.bone_is_primary(&|_| 5, &|_, _| 0));
        // Missing second tile or bone -> false.
        let owner2 = TilePriorityOwner {
            child_tiles: [true; 8],
            bone: None,
            ..owner.clone()
        };
        assert!(!owner2.bone_is_primary(&|_| 5, &|_, _| 4));
        let mut tiles = [true; 8];
        tiles[1] = false;
        let owner3 = TilePriorityOwner {
            child_tiles: tiles,
            ..owner
        };
        assert!(!owner3.bone_is_primary(&|_| 5, &|_, _| 4));
    }

    #[test]
    fn parent_chain_minimum() {
        let chain = ParentChain {
            nodes: vec![
                ParentChainNode { parent: Some(1) },
                ParentChainNode { parent: Some(2) },
                ParentChainNode { parent: None },
            ],
            object_node: Some(2),
        };
        let values = [0.5f32, 0.25, 0.75];
        // Walks 0 -> 1 -> 2 (the object node), taking the min.
        assert_eq!(chain.minimum_value(Some(0), &|i| values[i]), 0.25);
        // Starting at the object node: no recursion.
        assert_eq!(chain.minimum_value(Some(2), &|i| values[i]), 0.75);
        // Missing start yields one.
        assert_eq!(chain.minimum_value(None, &|i| values[i]), 1.0);
        // A chain not reaching the object node recurses past
        // the end (the null parent yields one).
        let chain2 = ParentChain {
            nodes: vec![ParentChainNode { parent: None }],
            object_node: None,
        };
        assert_eq!(chain2.minimum_value(Some(0), &|_| 0.5), 0.5);
    }

    #[derive(Default)]
    struct FakeSequence {
        state: i32,
        calls: Vec<String>,
    }
    impl SequenceTiming for FakeSequence {
        fn state(&self) -> i32 {
            self.state
        }
        fn start(&self) -> f32 {
            2.0
        }
        fn end(&self) -> f32 {
            6.0
        }
        fn apply_elapsed_time(&mut self, value: f32, flag: bool) {
            self.calls.push(format!("elapsed:{value}:{flag}"));
        }
        fn apply_clock_time(&mut self, value: f32, flag: bool) {
            self.calls.push(format!("clock:{value}:{flag}"));
        }
        fn begin(&mut self, a: i32, b: bool, c: f32, d: f32, e: i32, f: bool) {
            self.calls.push(format!("begin:{a}:{b}:{c}:{d}:{e}:{f}"));
            self.state = 1;
        }
    }

    #[test]
    fn sequence_timing_paths() {
        // Time zero on a playing sequence: two zero calls.
        let mut seq = FakeSequence {
            state: 1,
            calls: Vec::new(),
        };
        let mut target = TimedTarget::default();
        update_sequence_timing(0.0, Some(&mut target), Some(&mut seq), 1500);
        assert_eq!(
            seq.calls,
            ["elapsed:0:true".to_string(), "clock:0:true".to_string()]
        );
        assert_eq!(target.flags, 0);

        // State zero: flag, begin, clock time; the begin
        // flips the state so the elapsed call follows.
        let mut seq = FakeSequence::default();
        let mut target = TimedTarget::default();
        update_sequence_timing(0.5, Some(&mut target), Some(&mut seq), 1500);
        assert_eq!(target.flags, 8);
        assert_eq!(
            seq.calls,
            [
                "begin:0:false:1:0:0:false".to_string(),
                "clock:3.5:true".to_string(),
                "elapsed:2.5:true".to_string()
            ]
        );

        // Missing pieces: nothing happens.
        let mut seq = FakeSequence::default();
        update_sequence_timing(0.5, None, Some(&mut seq), 0);
        assert!(seq.calls.is_empty());
    }

    #[test]
    fn sequence_timing_precision() {
        // A sequence with settable start and end, recording
        // the raw values it receives.
        #[derive(Default)]
        struct SetSequence {
            state: i32,
            start: f32,
            end: f32,
            clock_values: Vec<f32>,
            elapsed_values: Vec<f32>,
        }
        impl SequenceTiming for SetSequence {
            fn state(&self) -> i32 {
                self.state
            }
            fn start(&self) -> f32 {
                self.start
            }
            fn end(&self) -> f32 {
                self.end
            }
            fn apply_elapsed_time(&mut self, value: f32, _flag: bool) {
                self.elapsed_values.push(value);
            }
            fn apply_clock_time(&mut self, value: f32, _flag: bool) {
                self.clock_values.push(value);
            }
            fn begin(&mut self, _a: i32, _b: bool, _c: f32, _d: f32, _e: i32, _f: bool) {
                self.state = 1;
            }
        }

        // The millisecond count is unsigned: a count with
        // the top bit set is a large positive count, so the
        // clock time is three million seconds plus the start
        // and the elapsed time is the interpolated value
        // minus those three million seconds.
        let mut seq = SetSequence {
            start: 2.0,
            end: 6.0,
            ..SetSequence::default()
        };
        let mut target = TimedTarget::default();
        update_sequence_timing(0.5, Some(&mut target), Some(&mut seq), 3_000_000_000);
        assert_eq!(seq.clock_values, [3_000_002.0]);
        assert_eq!(seq.elapsed_values, [-2_999_996.0]);

        // The same unsigned conversion on the playing path:
        // the largest count is 4294967.295 seconds, and the
        // interpolated value here is four.
        let mut seq = SetSequence {
            state: 1,
            start: 2.0,
            end: 6.0,
            ..SetSequence::default()
        };
        let mut target = TimedTarget::default();
        update_sequence_timing(0.5, Some(&mut target), Some(&mut seq), u32::MAX);
        assert_eq!(seq.elapsed_values, [-4_294_963.5]);

        // The interpolation rounds once at the end: with
        // these start, end and time values, rounding the
        // product to single precision first would give
        // 1.4106764793395996 instead of the single-rounded
        // 1.41067636013031.
        let mut seq = SetSequence {
            state: 1,
            start: -5.53578519821167,
            end: 4.729424476623535,
            ..SetSequence::default()
        };
        let mut target = TimedTarget::default();
        update_sequence_timing(0.6766994595527649, Some(&mut target), Some(&mut seq), 0);
        assert_eq!(seq.elapsed_values, [1.41067636013031]);
    }

    #[test]
    fn keyed_map_insert_and_lookup() {
        let traits = ModTraits;
        let mut map: KeyedMap<u16, u32> = KeyedMap::new(4);
        map.insert(&traits, 5, 50);
        map.insert(&traits, 9, 90);
        map.insert(&traits, 1, 10);
        assert_eq!(map.count(), 3);
        // Assign replaces without growing.
        map.insert(&traits, 5, 55);
        assert_eq!(map.count(), 3);
        let mut out = 0u32;
        assert!(map.lookup(&traits, 9, &mut out));
        assert_eq!(out, 90);
        assert!(map.lookup(&traits, 5, &mut out));
        assert_eq!(out, 55);
        // A miss leaves the out slot untouched.
        out = 777;
        assert!(!map.lookup(&traits, 3, &mut out));
        assert_eq!(out, 777);
    }

    #[test]
    fn advance_table_steps() {
        let entries = vec![
            AdvanceEntry {
                next_entry: Some(1),
                key: 10,
                data: 100,
            },
            AdvanceEntry {
                next_entry: None,
                key: 20,
                data: 200,
            },
            AdvanceEntry {
                next_entry: None,
                key: 30,
                data: 300,
            },
        ];
        let table = AdvanceTable {
            slots: vec![None, Some(2), None],
        };
        // Linked entry: the link wins.
        let mut current = Some(0);
        let (key, data) = table.advance(&entries, &mut current, &|_| 0);
        assert_eq!((key, data, current), (10, 100, Some(1)));
        // Unlinked: index call gives 0, search starts at 1
        // and finds slot 1.
        let (key, data) = table.advance(&entries, &mut current, &|_| 0);
        assert_eq!((key, data, current), (20, 200, Some(2)));
        // Past the end: no next entry.
        let (key, data) = table.advance(&entries, &mut current, &|_| 5);
        assert_eq!((key, data, current), (30, 300, None));
    }

    #[test]
    fn selection_direct_and_random() {
        let values = SelectionValues {
            values: vec![10u32, 20, 30],
        };
        let mut draw = |_: i32| -> u32 { 7 };
        assert_eq!(values.select(1, &mut draw), Some(20));
        // Minus one and out-of-range both take the draw:
        // 7 % 3 = 1.
        assert_eq!(values.select(-1, &mut draw), Some(20));
        assert_eq!(values.select(3, &mut draw), Some(20));
        let mut draw = |_: i32| -> u32 { 6 };
        assert_eq!(values.select(-1, &mut draw), Some(10));
    }

    #[test]
    fn actor_process_value_paths() {
        let traits = ModTraits;
        let mut owner = ActorMapOwner {
            map: KeyedMap::new(4),
        };
        owner.map.insert(&traits, 8u32, 12u32);
        // Miss -> 0.
        assert_eq!(
            owner.process_value(&traits, 4, &|_| true, &|_| Some(1), &|_| 1.0),
            0
        );
        // Invalid found actor -> 0.
        assert_eq!(
            owner.process_value(&traits, 8, &|_| false, &|_| Some(1), &|_| 1.0),
            0
        );
        // Missing process -> 0.
        assert_eq!(
            owner.process_value(&traits, 8, &|_| true, &|_| None, &|_| 1.0),
            0
        );
        // Value converts and truncates to a short.
        assert_eq!(
            owner.process_value(&traits, 8, &|a| a == 12, &|_| Some(99), &|p| {
                assert_eq!(p, 99);
                70000.9
            }),
            (70000i32) as i16
        );
    }

    #[test]
    fn group_index_forward_rules() {
        let mut owner = GroupIndexOwner {
            first_index: 0xff,
            second_index: 0xff,
        };
        let mut forwarded = Vec::new();
        owner.forward_entry(Some(&7u16), &|_| 0, &mut |entry| forwarded.push(*entry));
        assert_eq!(owner.second_index, 0);
        assert_eq!(forwarded, [7]);

        // Non-zero group: no store, still forwards.
        let mut owner = GroupIndexOwner {
            first_index: 0xff,
            second_index: 0xff,
        };
        owner.forward_entry(Some(&7u16), &|_| 3, &mut |entry| forwarded.push(*entry));
        assert_eq!(owner.second_index, 0xff);

        // Indices not both sentinel: no store.
        let mut owner = GroupIndexOwner {
            first_index: 1,
            second_index: 0xff,
        };
        owner.forward_entry(Some(&7u16), &|_| 0, &mut |entry| forwarded.push(*entry));
        assert_eq!(owner.second_index, 0xff);

        // No entry: no forward at all.
        let before = forwarded.len();
        owner.forward_entry(None::<&u16>, &|_| 0, &mut |entry| forwarded.push(*entry));
        assert_eq!(forwarded.len(), before);
    }
}
