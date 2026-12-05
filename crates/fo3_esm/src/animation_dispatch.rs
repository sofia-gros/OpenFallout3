//! Animation dispatch rows: the node match predicate, the
//! reference refresh, the paired-object refresh, the
//! recursive group-code resolution, the scene-object
//! transform reset, the animation record save, the slot
//! state save size, the form save dispatch, the sequence
//! dispatch, and the group entry play.
//!
//! Collaborators that live outside these rows (host
//! queries, the save stream, sequence objects, the blend
//! entry point) appear as traits or closures, declared and
//! called, not re-implemented. The keyed map lookup used
//! by several rows is the already-ported bucketed map.

use crate::keyed_maps::{KeyMapTraits, KeyedMap, TransformValues};

/// The bucket count of every map in this module.
pub const MAP_BUCKETS: usize = 64;

/// Direct key traits for the animation maps: the bucket is
/// the key modulo the bucket count and equality is exact.
#[derive(Clone, Copy, Debug, Default)]
pub struct DirectKeyTraits;

impl KeyMapTraits<u32> for DirectKeyTraits {
    fn bucket(&self, key: u32) -> usize {
        (key as usize) % MAP_BUCKETS
    }

    fn keys_equal(&self, key: u32, entry_key: u32) -> bool {
        key == entry_key
    }
}

/// The host environment the node match predicate reads:
/// the player's nodes and selected node, two global
/// presence values, a flag bit, and three query calls.
pub struct MatchEnvironment<'a> {
    /// Whether the host player object is present.
    pub player_present: bool,
    /// The player's node for an index (0 and 1 are read).
    pub player_node: &'a dyn Fn(u32) -> Option<u32>,
    /// Whether the second global object is present.
    pub extra_present: bool,
    /// The player's selected node token.
    pub selected_node: u32,
    /// The global flag bit that forces a non-match.
    pub flag_bit: bool,
    /// The thread-current reference value.
    pub current_reference: u32,
    /// The special-view query call.
    pub special_view: bool,
    /// The manager query call.
    pub manager_active: bool,
    /// The input query call, with its two arguments.
    pub input_query: &'a mut dyn FnMut(u32, u32) -> bool,
}

/// An owner with a node token and a reference token: the
/// match predicate compares the node against the player's
/// nodes and the reference against the thread-current one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeMatch {
    /// The reference token.
    pub reference: u32,
    /// The node token.
    pub node: u32,
}

impl NodeMatch {
    /// Decide the match. Without the player, its first
    /// node, or the second global, there is no match. A
    /// node equal to either player node or to the selected
    /// node defers to the input query (called with the
    /// fixed query code and zero). Otherwise the flag bit,
    /// an equal current reference, and the special-view
    /// query each force a non-match, and the result is the
    /// negation of the manager query.
    pub fn matches(&self, env: &mut MatchEnvironment<'_>) -> bool {
        if !env.player_present {
            return false;
        }
        let first_node = match (env.player_node)(0) {
            Some(node) => node,
            None => return false,
        };
        if !env.extra_present {
            return false;
        }
        if self.node == first_node
            || self.node == (env.player_node)(1).unwrap_or(0)
            || self.node == env.selected_node
        {
            return (env.input_query)(0x40c, 0);
        }
        if env.flag_bit {
            return false;
        }
        if self.reference == env.current_reference {
            return false;
        }
        if env.special_view {
            return false;
        }
        !env.manager_active
    }
}

/// The reference side of the refresh row: its form id, the
/// node/fade query, the flag setter, the manager block
/// test, the child translation read, and the header
/// update.
pub trait RefreshReference {
    /// The reference's form id, used as the manager key.
    fn form_id(&self) -> u32;
    /// The fade value of the reference's node, when it has
    /// a fade node.
    fn fade_value(&self) -> Option<f32>;
    /// Set one numbered flag on the reference.
    fn set_flag(&mut self, value: bool, flag: u32);
    /// Whether the manager blocks this form id.
    fn manager_blocks(&self, form_id: u32) -> bool;
    /// The first child's translation z on the node chain.
    fn child_translation_z(&self) -> f32;
    /// Update the header with the time and the old z.
    fn update_header(&mut self, time: f32, old_z: f32);
}

/// A refresher: a header presence, a node presence, the
/// updated bit, the stored translation z, and the time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimationRefresher {
    /// Whether the header object is present.
    pub header_present: bool,
    /// Whether the node object is present.
    pub node_present: bool,
    /// The updated bit: a set bit skips the refresh.
    pub updated: bool,
    /// The stored translation z delta.
    pub translation_z: f32,
    /// The current time.
    pub time: f32,
}

/// The fade threshold below which the fade flag is
/// cleared: the file-image constant of the comparison.
pub const FADE_THRESHOLD: f32 = 1e-5;

impl AnimationRefresher {
    /// Refresh the reference. Missing header or node, or
    /// an already-set updated bit, does nothing. The first
    /// flag is set; the second follows the manager block
    /// test on the form id; the fourth is cleared only
    /// when a fade node exists and its fade is below the
    /// threshold. The header then updates with the time
    /// and the old child z, the stored z becomes the new
    /// child z minus the old, and the updated bit is set.
    pub fn refresh(&mut self, reference: &mut dyn RefreshReference) {
        if !self.header_present || !self.node_present || self.updated {
            return;
        }
        let fade = reference.fade_value();
        reference.set_flag(true, 1);
        if reference.manager_blocks(reference.form_id()) {
            reference.set_flag(false, 2);
        } else {
            reference.set_flag(true, 2);
        }
        match fade {
            Some(value) if value < FADE_THRESHOLD => reference.set_flag(false, 4),
            _ => reference.set_flag(true, 4),
        }
        let old_z = reference.child_translation_z();
        reference.update_header(self.time, old_z);
        let new_z = reference.child_translation_z();
        self.translation_z = new_z - old_z;
        self.updated = true;
    }
}

/// The parameter block handed to the paired apply call:
/// one float and five flag bytes, the first of them set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefreshParams {
    /// The float field.
    pub value: f32,
    /// The five flag bytes, in storage order.
    pub flags: [bool; 5],
}

/// A shared inner object with its reference count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedInner {
    /// The inner object's token.
    pub token: u32,
    /// The reference count.
    pub count: i32,
}

/// One side of the paired refresh: an optional shared
/// inner object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairedObject {
    /// The inner object, when any.
    pub inner: Option<SharedInner>,
}

/// The object calls of the paired refresh, recorded in
/// call order through this seam.
pub trait PairedCalls {
    /// Set the node's shared object (the token, or none
    /// for the clearing calls) on one side.
    fn set_node(&mut self, side: usize, inner: Option<u32>);
    /// The apply call, on the first side only, with the
    /// parameter block and a zero argument.
    fn apply(&mut self, params: &RefreshParams, argument: u32);
    /// Destroy a shared inner whose count reached zero.
    fn destroy_inner(&mut self, token: u32);
}

/// The gate values of the paired refresh: a counter, a
/// blocked byte, and a global flag bit, all host-supplied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairedGate {
    /// The global counter, compared greater than one.
    pub counter: i32,
    /// The blocked byte.
    pub blocked: bool,
    /// The global flag bit.
    pub flag_bit: bool,
}

/// The paired refresher: its flag byte, the float the
/// parameter block carries, and the two objects.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PairedRefresher {
    /// The flag byte: bit one is the gate's own flag.
    pub flags: u8,
    /// The float handed to the apply call.
    pub value: f32,
    /// The first object.
    pub first: Option<PairedObject>,
    /// The second object.
    pub second: Option<PairedObject>,
}

impl PairedRefresher {
    /// Refresh the pair. Both objects must be present.
    /// When the counter is above one, the blocked byte is
    /// clear, the own gate flag is clear, and the global
    /// flag bit is clear, the gate flag is set and nothing
    /// else happens. Otherwise both inners are counted up,
    /// both objects are cleared, the first object applies
    /// the parameter block, both objects are restored with
    /// their inners, and the inners are released — second
    /// first, then first — destroying each whose count
    /// reaches zero.
    pub fn refresh(&mut self, gate: &PairedGate, calls: &mut dyn PairedCalls) {
        let (Some(first), Some(second)) = (&self.first, &self.second) else {
            return;
        };
        if gate.counter > 1
            && !gate.blocked
            && self.flags & 2 == 0
            && !gate.flag_bit
        {
            self.flags |= 2;
            return;
        }
        let first_inner = first.inner;
        let second_inner = second.inner;
        if let Some(first) = &mut self.first {
            if let Some(inner) = &mut first.inner {
                inner.count += 1;
            }
        }
        if let Some(second) = &mut self.second {
            if let Some(inner) = &mut second.inner {
                inner.count += 1;
            }
        }
        let params = RefreshParams {
            value: self.value,
            flags: [true, false, false, false, false],
        };
        calls.set_node(0, None);
        calls.set_node(1, None);
        calls.apply(&params, 0);
        calls.set_node(0, first_inner.map(|inner| inner.token));
        calls.set_node(1, second_inner.map(|inner| inner.token));
        release(&mut self.second, calls);
        release(&mut self.first, calls);
    }
}

/// Release one side's inner: count it down and destroy it
/// through the seam when the count reaches zero.
fn release(side: &mut Option<PairedObject>, calls: &mut dyn PairedCalls) {
    if let Some(object) = side {
        if let Some(inner) = &mut object.inner {
            inner.count -= 1;
            if inner.count == 0 {
                let token = inner.token;
                calls.destroy_inner(token);
            }
        }
    }
}

/// One group entry of the animation maps: whether it has
/// a sequence to play.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupEntry {
    /// Whether the entry's sequence call is non-null.
    pub has_sequence: bool,
}

/// The group-code tables and helpers: the special-code
/// test, the index helper, the kind table (entry stride
/// nine dwords, kind in the first), and the section
/// helper.
pub trait GroupCodeTables {
    /// The special-code test for a code.
    fn is_special(&self, code: u32) -> bool;
    /// The index helper value for a code.
    fn group_index(&self, code: u32) -> u32;
    /// The kind stored at a table index.
    fn kind_at(&self, index: usize) -> u32;
    /// The section helper value for a code.
    fn section_of(&self, code: u32) -> u32;
}

/// The group-code resolver: whether this owner is the
/// player's animation context, and its group map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupCodeResolver {
    /// Whether the owner is the player's own context.
    pub is_player_context: bool,
    /// The group map, keyed by code.
    pub map: KeyedMap<u32, GroupEntry>,
}

impl Default for GroupCodeResolver {
    fn default() -> Self {
        Self {
            is_player_context: false,
            map: KeyedMap::new(MAP_BUCKETS),
        }
    }
}

impl GroupCodeResolver {
    /// Whether the map holds an entry for the key whose
    /// sequence call is non-null.
    fn entry_plays(&self, key: u32) -> bool {
        let mut out = GroupEntry::default();
        self.map.lookup(&DirectKeyTraits, key, &mut out) && out.has_sequence
    }

    /// Resolve a group code to the code that should play,
    /// or zero. The walk restarts whenever the special
    /// step rewrites the code and at the final masking
    /// step; recursion resolves the masked variants.
    pub fn resolve(&self, code: u32, fallback: bool, tables: &dyn GroupCodeTables) -> u16 {
        let mut code = code;
        let mut fallback = fallback;
        loop {
            if self.entry_plays(code) {
                return code as u16;
            }
            let high = code & 0x8000;
            if high != 0 {
                let result = self.resolve(code & 0x7fff, true, tables);
                if (code as u8) ^ (result as u8) == 0 {
                    return result;
                }
                if tables.is_special(code)
                    && ((result as u32 ^ code.wrapping_sub(3)) & 0xff) == 0
                {
                    return result;
                }
            }
            if self.is_player_context && code & 0x7000 != 0 {
                let kind = tables.kind_at((code & 0xff) as usize);
                if (4..=6).contains(&kind) {
                    let result = self.resolve(code & 0xfff, true, tables);
                    if (code as u8) ^ (result as u8) == 0 {
                        return result;
                    }
                    if tables.is_special(code)
                        && ((result as u32 ^ code.wrapping_sub(3)) & 0xff) == 0
                    {
                        return result;
                    }
                }
            }
            if tables.is_special(code) {
                fallback = true;
                code = code.wrapping_add(0xfffd);
                continue;
            }
            let kind = tables.kind_at(tables.group_index(code) as usize);
            if (5..=6).contains(&kind) {
                return 0;
            }
            if code & 0xf00 != 0 {
                match tables.section_of(code) {
                    3 => {
                        if self.entry_plays((code & 0xf2ff) | 0x200) {
                            return ((code & 0xf0ff) | 0x200) as u16;
                        }
                    }
                    2 | 4 => {}
                    _ => {
                        if self.entry_plays((code & 0xf4ff) | 0x400) {
                            return ((code & 0xf0ff) | 0x400) as u16;
                        }
                    }
                }
                if self.entry_plays(code & 0xf0ff) {
                    return (code & 0xf0ff) as u16;
                }
            }
            if high != 0 {
                let result = self.resolve(code & 0x7fff, true, tables);
                if (code as u8) ^ (result as u8) == 0 {
                    return result;
                }
            }
            if (code as u16) != 0 {
                let other = match tables.group_index(code) {
                    7 => (code & 0x7f00) | 3,
                    8 => (code & 0x7f00) | 4,
                    9 => (code & 0x7f00) | 5,
                    10 => (code & 0x7f00) | 6,
                    _ => 0xff,
                };
                if other != 0xff {
                    let result = self.resolve(other, true, tables);
                    if (result as u8) ^ (other as u8) == 0 {
                        return result;
                    }
                }
            }
            if fallback {
                return 0;
            }
            if code & 0x7000 != 0 {
                let result = self.resolve(code & 0xfff, true, tables);
                if (code as u8) ^ (result as u8) == 0 {
                    return result;
                }
            }
            if (code as u8) == 0 {
                return 0;
            }
            fallback = false;
            code &= 0x7f00;
        }
    }
}

/// The identity rotation matrix of the file image, in
/// storage order: nine values, ones on the diagonal.
pub const IDENTITY_MATRIX: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// One controller in a chain: its kind flag, its optional
/// interpolator, and the next controller's index.
#[derive(Clone, Debug, PartialEq)]
pub struct ResetController {
    /// Whether the controller is of the reset kind.
    pub is_reset_kind: bool,
    /// The interpolator token, when the controller has
    /// one.
    pub interpolator: Option<ResetInterpolator>,
    /// The next controller in the chain.
    pub next: Option<usize>,
}

/// An interpolator reached from a controller: its kind
/// flag and the blend transform the reset writes.
#[derive(Clone, Debug, PartialEq)]
pub struct ResetInterpolator {
    /// Whether the interpolator is of the reset kind.
    pub is_reset_kind: bool,
    /// The blend transform reset by the matching call.
    pub blend: crate::keyed_maps::BlendTransform,
}

/// A scene object for the transform reset: its position,
/// its rotation matrix, and its controller chain.
#[derive(Clone, Debug, PartialEq)]
pub struct ResetSceneObject {
    /// The object position.
    pub position: [f32; 3],
    /// The rotation matrix, nine values.
    pub rotation: [f32; 9],
    /// The controllers, in chain storage order.
    pub controllers: Vec<ResetController>,
    /// The first controller's index.
    pub first_controller: Option<usize>,
}

/// The transform reset owner: its own position and its
/// optional scene object.
#[derive(Clone, Debug, PartialEq)]
pub struct TransformResetter {
    /// The owner's own position.
    pub position: [f32; 3],
    /// The scene object, when any.
    pub object: Option<ResetSceneObject>,
}

impl TransformResetter {
    /// Reset the transform. Without an object nothing
    /// happens. The owner's position becomes the supplied
    /// zero point, the object's rotation becomes the
    /// file-image identity matrix, the object's position
    /// becomes the zero point, and every controller of
    /// the reset kind whose interpolator is also of the
    /// reset kind has its blend transform reset.
    pub fn reset(
        &mut self,
        zero_point: [f32; 3],
        host_default: &TransformValues,
        identity_rotation: [f32; 4],
    ) {
        let Some(object) = &mut self.object else {
            return;
        };
        self.position = zero_point;
        object.rotation = IDENTITY_MATRIX;
        object.position = zero_point;
        let mut current = object.first_controller;
        while let Some(index) = current {
            let controller = &mut object.controllers[index];
            current = controller.next;
            if controller.is_reset_kind {
                if let Some(interpolator) = &mut controller.interpolator {
                    if interpolator.is_reset_kind {
                        interpolator
                            .blend
                            .reset(host_default, zero_point, identity_rotation);
                    }
                }
            }
        }
    }
}

/// The save sink: the ordered writes of the save stream,
/// one call per value with its size fixed by the type.
pub trait SaveSink {
    /// Write a four-byte value.
    fn write_u32(&mut self, value: u32);
    /// Write a two-byte value.
    fn write_u16(&mut self, value: u16);
    /// Write a one-byte value.
    fn write_u8(&mut self, value: u8);
}

/// The base object of a saved record: the source of the
/// group key through its key call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordBase {
    /// The group key the key call returns.
    pub group_key: u32,
}

/// A checker entry of the context map: its token, handed
/// to the check call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckerEntry {
    /// The checker token.
    pub token: u32,
}

/// A saved animation record: three stored dwords, the
/// base, and the optional target token.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimationRecord {
    /// The first stored dword.
    pub first: u32,
    /// The second stored dword.
    pub second: u32,
    /// The third stored dword.
    pub extra: u32,
    /// The base object, dereferenced when a target is
    /// present.
    pub base: Option<RecordBase>,
    /// The target token, when any.
    pub target: Option<u32>,
}

impl AnimationRecord {
    /// Save the record into the sink. The three dwords
    /// are written in order, then the has-target byte.
    /// With a target, the context map is looked up with
    /// the base's group key: a hit sets the result byte
    /// from the check call (checker token, target), the
    /// result byte (starting at all-ones) is written, and
    /// the target's save call runs with the time.
    pub fn save(
        &self,
        time: f32,
        map: &KeyedMap<u32, CheckerEntry>,
        sink: &mut dyn SaveSink,
        check: &dyn Fn(u32, u32) -> u8,
        save_target: &mut dyn FnMut(u32, f32),
    ) {
        sink.write_u32(self.first);
        sink.write_u32(self.second);
        sink.write_u32(self.extra);
        sink.write_u8(u8::from(self.target.is_some()));
        if let Some(target) = self.target {
            let base = self.base.expect("record base");
            let mut result: u8 = 0xff;
            let mut checker = CheckerEntry::default();
            if map.lookup(&DirectKeyTraits, base.group_key, &mut checker) {
                result = check(checker.token, target);
            }
            sink.write_u8(result);
            save_target(target, time);
        }
    }
}

/// Add a word-sized value into the low word of a size
/// accumulator, leaving the high word untouched.
fn word_add(size: u32, value: u16) -> u32 {
    (size & 0xffff_0000) | ((size as u16).wrapping_add(value) as u32)
}

/// The diagnostics report of the save-size row: the
/// values handed to the formatting call, in argument
/// order, with the line number constant of the call
/// site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SizeDiagnostic {
    /// The computed size.
    pub size: u16,
    /// The form id from the stream info.
    pub form_id: u32,
    /// The looked-up form name.
    pub name: String,
    /// The flags dword from the stream info.
    pub flags: u32,
    /// The line number constant of the call site.
    pub line: u32,
}

/// The environment of the save-size row: the stream's
/// block test and version, the record-size call, the
/// actor chain for the extra size, and the diagnostics
/// inputs.
pub trait SaveSizeEnvironment {
    /// Whether the stream writes block headers.
    fn block_open(&self) -> bool;
    /// The stream version byte.
    fn version(&self) -> u8;
    /// The size call of one slot object.
    fn object_size(&self, object: u32) -> u16;
    /// Whether the actor argument passes its actor test.
    fn actor_passes(&self, actor: u32) -> bool;
    /// The record size call for (actor, record).
    fn record_size(&self, actor: u32, record: u32) -> u16;
    /// The extra size found through the actor chain, when
    /// every gate of the chain passes.
    fn actor_extra_size(&self, actor: u32) -> Option<u16>;
    /// Whether the diagnostics output is enabled.
    fn diagnostics_enabled(&self) -> bool;
    /// The stream info (form id and flags), when present.
    fn stream_info(&self) -> Option<(u32, u32)>;
    /// The form name lookup for a form id.
    fn form_name(&self, form_id: u32) -> String;
    /// Emit one diagnostics report.
    fn report(&mut self, diagnostic: &SizeDiagnostic);
}

/// A slot state for the save size: eight key words, the
/// eight slot objects, and the two record tokens.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotState {
    /// The eight key words.
    pub keys: [u16; 8],
    /// The eight slot objects, by token.
    pub objects: [Option<u32>; 8],
    /// The base record token.
    pub base_record: Option<u32>,
    /// The override record token.
    pub override_record: Option<u32>,
}

impl SlotState {
    /// Compute the saved size. The base is 0x1a, plus six
    /// when the stream writes block headers. Each slot
    /// whose key is neither sentinel adds 0x11 and, with
    /// an object present, its size as a word add. The
    /// record size (override record when present, else
    /// the base record) is added as a word add, then one
    /// more, and one more when the stream version reaches
    /// 0x40. The actor chain's extra, when found, adds
    /// its size plus four into the low word. The actor
    /// argument must pass its actor test; the original
    /// dereferences the failed case, so the port expects
    /// it. The result is the low 16 bits; a diagnostics
    /// report is emitted first when enabled and the
    /// stream info is present.
    pub fn save_size(
        &self,
        actor: Option<u32>,
        env: &mut dyn SaveSizeEnvironment,
    ) -> u16 {
        let mut size: u32 = 0;
        if env.block_open() {
            size += 6;
        }
        size += 0x1a;
        for index in 0..8 {
            if self.keys[index] != 0xff && self.keys[index] != 0xffff {
                size += 0x11;
                if let Some(object) = self.objects[index] {
                    size = word_add(size, env.object_size(object));
                }
            }
        }
        let actor = actor.expect("size actor");
        if !env.actor_passes(actor) {
            panic!("size actor test failed");
        }
        let record = self.override_record.or(self.base_record).unwrap_or(0);
        size = word_add(size, env.record_size(actor, record));
        size += 1;
        if env.version() >= 0x40 {
            size += 1;
        }
        if let Some(extra) = env.actor_extra_size(actor) {
            size = (size & 0xffff_0000)
                | (((size as u16).wrapping_add(extra.wrapping_add(4))) as u32);
        }
        let result = size as u16;
        if env.diagnostics_enabled() {
            if let Some((form_id, flags)) = env.stream_info() {
                let name = env.form_name(form_id);
                env.report(&SizeDiagnostic {
                    size: result,
                    form_id,
                    name,
                    flags,
                    line: 0x155f,
                });
            }
        }
        result
    }
}

/// A form for the save dispatch: its token; the exclusion
/// test is a virtual call on it, supplied as a closure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DispatchForm {
    /// The form token.
    pub token: u32,
}

/// Save one form through a reference: when the reference
/// is present and the form's exclusion test (argument
/// zero) is false, the size is the reference's save-size
/// row; the size is written as two bytes; the same gate,
/// tested again, then runs the reference's save-state
/// seam.
pub fn save_form(
    form: &DispatchForm,
    reference: Option<&SlotState>,
    actor: Option<u32>,
    env: &mut dyn SaveSizeEnvironment,
    excluded: &dyn Fn(&DispatchForm, i32) -> bool,
    save_state: &mut dyn FnMut(&SlotState, &DispatchForm),
    sink: &mut dyn SaveSink,
) {
    let mut size: u16 = 0;
    if let Some(reference) = reference {
        if !excluded(form, 0) {
            size = reference.save_size(actor, env);
        }
    }
    sink.write_u16(size);
    if let Some(reference) = reference {
        if !excluded(form, 0) {
            save_state(reference, form);
        }
    }
}

/// A sequence group entry for the dispatch rows: its
/// token, with the sequence fetch as a seam closure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SequenceGroup {
    /// The group entry token.
    pub token: u32,
}

/// The sequence calls of the dispatch row.
pub trait SequenceCalls {
    /// The stop call for a type, with its factor.
    fn stop(&mut self, kind: i32, factor: f32);
    /// Fetch a group's sequence at an index.
    fn sequence_at(&self, group: u32, index: i32) -> Option<u32>;
    /// Activate a sequence with the fixed argument set
    /// (zero, false, one, zero, zero, false).
    fn activate(&mut self, sequence: u32);
    /// The blend entry call: (sequence, group, type).
    fn blend(&mut self, sequence: Option<u32>, group: u16, kind: i32) -> i32;
}

/// The sequence dispatch owner: the sequence slots, the
/// action slots, the group words, the time, and the
/// group map.
#[derive(Clone, Debug, PartialEq)]
pub struct SequenceDispatcher {
    /// The stored sequences, by slot.
    pub sequences: [Option<u32>; 8],
    /// The stored actions, by slot.
    pub actions: [i32; 8],
    /// The stored group words, by slot.
    pub groups: [u16; 8],
    /// The stored time.
    pub time: f32,
    /// The group map, keyed by group word.
    pub map: KeyedMap<u32, SequenceGroup>,
}

impl Default for SequenceDispatcher {
    fn default() -> Self {
        Self {
            sequences: [None; 8],
            actions: [0; 8],
            groups: [0; 8],
            time: 0.0,
            map: KeyedMap::new(MAP_BUCKETS),
        }
    }
}

impl SequenceDispatcher {
    /// Map a type to its slot: the two remapped types
    /// land on slots one and four; every other type is
    /// its own slot.
    fn slot_of(kind: i32) -> usize {
        match kind {
            0x14 => 1,
            0x15 => 4,
            _ => kind as usize,
        }
    }

    /// Look a group word up in the map.
    fn group_of(&self, group: u16) -> Option<SequenceGroup> {
        let mut out = SequenceGroup::default();
        if self.map.lookup(&DirectKeyTraits, group as u32, &mut out) {
            Some(out)
        } else {
            None
        }
    }

    /// Dispatch a sequence request. With action -1 the
    /// stop call runs for the original type; a group other
    /// than the sentinel whose map entry exists then has
    /// its sequence fetched twice — the first fetch gates
    /// the store, the second is stored and activated.
    /// With any other action, a first map hit gates the
    /// rest: a second hit's sequence goes to the blend
    /// call, and the action is stored. Both paths finish
    /// by storing the group word and the time.
    pub fn dispatch(
        &mut self,
        kind: i32,
        group: u16,
        action: i32,
        time: f32,
        index: i32,
        calls: &mut dyn SequenceCalls,
    ) {
        let slot = Self::slot_of(kind);
        if action == -1 {
            calls.stop(kind, 0.0);
            if group != 0xff {
                if let Some(entry) = self.group_of(group) {
                    if calls.sequence_at(entry.token, index).is_some() {
                        let sequence = calls
                            .sequence_at(entry.token, index)
                            .expect("sequence fetch");
                        self.sequences[slot] = Some(sequence);
                        calls.activate(sequence);
                    }
                }
            }
        } else if self.group_of(group).is_some() {
            if let Some(entry) = self.group_of(group) {
                let sequence = calls.sequence_at(entry.token, index);
                calls.blend(sequence, group, kind);
            }
            self.actions[slot] = action;
        }
        self.groups[slot] = group;
        self.time = time;
    }
}

/// The entry calls of the play row.
pub trait EntryCalls {
    /// The found item's test call.
    fn item_blocked(&self, item: u32) -> bool;
    /// The found item's entry call, with the key and the
    /// fixed -1 argument.
    fn entry_for(&self, item: u32, key: u32) -> Option<u32>;
    /// The blend entry call: (entry, index, -1).
    fn blend(&mut self, entry: u32, index: u16) -> i32;
}

/// The play owner: its group map, keyed by index word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupPlayer {
    /// The group map.
    pub map: KeyedMap<u32, SequenceGroup>,
}

impl Default for GroupPlayer {
    fn default() -> Self {
        Self {
            map: KeyedMap::new(MAP_BUCKETS),
        }
    }
}

impl GroupPlayer {
    /// Play a group entry by key. A sentinel index or a
    /// map miss returns zero; a blocked item returns
    /// zero; a missing entry returns zero; otherwise the
    /// blend call's result is returned.
    pub fn play(&self, key: u32, index: u16, calls: &mut dyn EntryCalls) -> i32 {
        if index == 0xff {
            return 0;
        }
        let mut out = SequenceGroup::default();
        if !self.map.lookup(&DirectKeyTraits, index as u32, &mut out) {
            return 0;
        }
        if calls.item_blocked(out.token) {
            return 0;
        }
        let Some(entry) = calls.entry_for(out.token, key) else {
            return 0;
        };
        calls.blend(entry, index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keyed_maps::BlendTransform;
    use std::cell::RefCell;

    fn map_with<V: Clone>(entries: &[(u32, V)]) -> KeyedMap<u32, V> {
        let mut map = KeyedMap::new(MAP_BUCKETS);
        for (key, value) in entries {
            map.insert(&DirectKeyTraits, *key, value.clone());
        }
        map
    }

    #[test]
    fn match_requires_player_and_first_node() {
        let owner = NodeMatch {
            reference: 1,
            node: 9,
        };
        let mut query = |_: u32, _: u32| true;
        let nodes = |_: u32| None;
        let mut env = MatchEnvironment {
            player_present: false,
            player_node: &nodes,
            extra_present: true,
            selected_node: 0,
            flag_bit: false,
            current_reference: 0,
            special_view: false,
            manager_active: false,
            input_query: &mut query,
        };
        assert!(!owner.matches(&mut env));
        env.player_present = true;
        assert!(!owner.matches(&mut env));
    }

    #[test]
    fn match_node_defers_to_input_query() {
        let owner = NodeMatch {
            reference: 1,
            node: 7,
        };
        let seen = RefCell::new(Vec::new());
        let mut query = |a: u32, b: u32| {
            seen.borrow_mut().push((a, b));
            false
        };
        let nodes = |i: u32| match i {
            0 => Some(7),
            _ => Some(8),
        };
        let mut env = MatchEnvironment {
            player_present: true,
            player_node: &nodes,
            extra_present: true,
            selected_node: 3,
            flag_bit: false,
            current_reference: 0,
            special_view: false,
            manager_active: false,
            input_query: &mut query,
        };
        assert!(!owner.matches(&mut env));
        assert_eq!(*seen.borrow(), vec![(0x40c, 0)]);
    }

    #[test]
    fn match_zero_node_equals_missing_second_node() {
        // The second-node comparison is on the raw token: a
        // zero own token equals a missing (null) second node,
        // so the match defers to the input query instead of
        // falling through. The fall-through would return the
        // negated manager query (true here), while the query
        // returns false, so the branch taken is observable.
        let owner = NodeMatch {
            reference: 1,
            node: 0,
        };
        let seen = RefCell::new(Vec::new());
        let mut query = |a: u32, b: u32| {
            seen.borrow_mut().push((a, b));
            false
        };
        let nodes = |i: u32| match i {
            0 => Some(7),
            _ => None,
        };
        let mut env = MatchEnvironment {
            player_present: true,
            player_node: &nodes,
            extra_present: true,
            selected_node: 3,
            flag_bit: false,
            current_reference: 9,
            special_view: false,
            manager_active: false,
            input_query: &mut query,
        };
        assert!(!owner.matches(&mut env));
        assert_eq!(*seen.borrow(), vec![(0x40c, 0)]);
    }

    #[test]
    fn match_fallthrough_gates() {
        let owner = NodeMatch {
            reference: 5,
            node: 42,
        };
        let mut query = |_: u32, _: u32| true;
        let nodes = |i: u32| match i {
            0 => Some(1),
            _ => Some(2),
        };
        let mut env = MatchEnvironment {
            player_present: true,
            player_node: &nodes,
            extra_present: true,
            selected_node: 3,
            flag_bit: false,
            current_reference: 9,
            special_view: false,
            manager_active: false,
            input_query: &mut query,
        };
        assert!(owner.matches(&mut env));
        env.manager_active = true;
        assert!(!owner.matches(&mut env));
        env.manager_active = false;
        env.current_reference = 5;
        assert!(!owner.matches(&mut env));
        env.current_reference = 9;
        env.flag_bit = true;
        assert!(!owner.matches(&mut env));
    }

    struct FakeReference {
        form: u32,
        fade: Option<f32>,
        blocked: bool,
        z: RefCell<Vec<f32>>,
        flags: RefCell<Vec<(bool, u32)>>,
        header: RefCell<Vec<(f32, f32)>>,
    }

    impl RefreshReference for FakeReference {
        fn form_id(&self) -> u32 {
            self.form
        }
        fn fade_value(&self) -> Option<f32> {
            self.fade
        }
        fn set_flag(&mut self, value: bool, flag: u32) {
            self.flags.borrow_mut().push((value, flag));
        }
        fn manager_blocks(&self, form_id: u32) -> bool {
            self.blocked && form_id == self.form
        }
        fn child_translation_z(&self) -> f32 {
            self.z.borrow_mut().remove(0)
        }
        fn update_header(&mut self, time: f32, old_z: f32) {
            self.header.borrow_mut().push((time, old_z));
        }
    }

    #[test]
    fn refresh_sets_flags_and_delta() {
        let mut refresher = AnimationRefresher {
            header_present: true,
            node_present: true,
            updated: false,
            translation_z: 0.0,
            time: 2.5,
        };
        let mut reference = FakeReference {
            form: 11,
            fade: Some(0.0),
            blocked: true,
            z: RefCell::new(vec![3.0, 7.5]),
            flags: RefCell::new(Vec::new()),
            header: RefCell::new(Vec::new()),
        };
        refresher.refresh(&mut reference);
        assert_eq!(
            *reference.flags.borrow(),
            vec![(true, 1), (false, 2), (false, 4)]
        );
        assert_eq!(*reference.header.borrow(), vec![(2.5, 3.0)]);
        assert_eq!(refresher.translation_z, 4.5);
        assert!(refresher.updated);
        refresher.refresh(&mut reference);
        assert_eq!(reference.flags.borrow().len(), 3);
    }

    #[test]
    fn refresh_fade_above_threshold_sets_flag() {
        let mut refresher = AnimationRefresher {
            header_present: true,
            node_present: true,
            updated: false,
            translation_z: 0.0,
            time: 0.0,
        };
        let mut reference = FakeReference {
            form: 1,
            fade: Some(0.5),
            blocked: false,
            z: RefCell::new(vec![0.0, 0.0]),
            flags: RefCell::new(Vec::new()),
            header: RefCell::new(Vec::new()),
        };
        refresher.refresh(&mut reference);
        assert_eq!(
            *reference.flags.borrow(),
            vec![(true, 1), (true, 2), (true, 4)]
        );
    }

    #[derive(Default)]
    struct FakePaired {
        log: Vec<String>,
    }

    impl PairedCalls for FakePaired {
        fn set_node(&mut self, side: usize, inner: Option<u32>) {
            self.log.push(format!("set{side}:{inner:?}"));
        }
        fn apply(&mut self, params: &RefreshParams, argument: u32) {
            self.log
                .push(format!("apply:{}:{:?}:{}", params.value, params.flags, argument));
        }
        fn destroy_inner(&mut self, token: u32) {
            self.log.push(format!("destroy:{token}"));
        }
    }

    #[test]
    fn paired_gate_sets_flag_only() {
        let mut refresher = PairedRefresher {
            flags: 0,
            value: 1.0,
            first: Some(PairedObject::default()),
            second: Some(PairedObject::default()),
        };
        let gate = PairedGate {
            counter: 2,
            blocked: false,
            flag_bit: false,
        };
        let mut calls = FakePaired::default();
        refresher.refresh(&gate, &mut calls);
        assert_eq!(refresher.flags, 2);
        assert!(calls.log.is_empty());
    }

    #[test]
    fn paired_refresh_sequence_and_release() {
        let mut refresher = PairedRefresher {
            flags: 0,
            value: 3.25,
            first: Some(PairedObject {
                inner: Some(SharedInner { token: 10, count: 0 }),
            }),
            second: Some(PairedObject {
                inner: Some(SharedInner { token: 20, count: 2 }),
            }),
        };
        let gate = PairedGate {
            counter: 1,
            blocked: false,
            flag_bit: false,
        };
        let mut calls = FakePaired::default();
        refresher.refresh(&gate, &mut calls);
        assert_eq!(
            calls.log,
            vec![
                "set0:None",
                "set1:None",
                "apply:3.25:[true, false, false, false, false]:0",
                "set0:Some(10)",
                "set1:Some(20)",
                "destroy:10",
            ]
        );
        assert_eq!(
            refresher.second.as_ref().unwrap().inner.unwrap().count,
            2
        );
    }

    struct FakeTables {
        special: Vec<u32>,
        indices: Vec<(u32, u32)>,
        kinds: Vec<u32>,
        sections: Vec<(u32, u32)>,
    }

    impl GroupCodeTables for FakeTables {
        fn is_special(&self, code: u32) -> bool {
            self.special.contains(&code)
        }
        fn group_index(&self, code: u32) -> u32 {
            self.indices
                .iter()
                .find(|(c, _)| *c == code)
                .map(|(_, v)| *v)
                .unwrap_or(0)
        }
        fn kind_at(&self, index: usize) -> u32 {
            self.kinds.get(index).copied().unwrap_or(0)
        }
        fn section_of(&self, code: u32) -> u32 {
            self.sections
                .iter()
                .find(|(c, _)| *c == code)
                .map(|(_, v)| *v)
                .unwrap_or(0)
        }
    }

    fn empty_tables() -> FakeTables {
        FakeTables {
            special: Vec::new(),
            indices: Vec::new(),
            kinds: vec![0; 512],
            sections: Vec::new(),
        }
    }

    #[test]
    fn resolve_direct_hit_and_kind_stop() {
        let mut resolver = GroupCodeResolver::default();
        resolver.map = map_with(&[(0x123, GroupEntry { has_sequence: true })]);
        let tables = empty_tables();
        assert_eq!(resolver.resolve(0x123, false, &tables), 0x123);
        let mut kinds = vec![0; 512];
        kinds[0] = 5;
        let tables = FakeTables {
            kinds,
            ..empty_tables()
        };
        assert_eq!(resolver.resolve(0x124, false, &tables), 0);
    }

    #[test]
    fn resolve_variant_lookup() {
        let mut resolver = GroupCodeResolver::default();
        resolver.map = map_with(&[(0x400, GroupEntry { has_sequence: true })]);
        let tables = empty_tables();
        // The default section branch tries (code & 0xf4ff) | 0x400
        // = 0x400 first and returns (code & 0xf0ff) | 0x400 = 0x400
        // (the mask clears the whole variant nibble).
        assert_eq!(resolver.resolve(0x900, false, &tables), 0x400);
    }

    #[test]
    fn resolve_special_step_restarts() {
        let mut resolver = GroupCodeResolver::default();
        resolver.map = map_with(&[(0x400, GroupEntry { has_sequence: true })]);
        let tables = FakeTables {
            special: vec![0x503],
            ..empty_tables()
        };
        // The special step subtracts three and restarts; on
        // the next pass the variant lookup finds the entry.
        assert_eq!(resolver.resolve(0x503, false, &tables), 0x400);
    }

    #[test]
    fn reset_walks_matching_controllers() {
        let blend = BlendTransform {
            use_default: false,
            transform: TransformValues::default(),
            transformed: false,
        };
        let mut resetter = TransformResetter {
            position: [9.0; 3],
            object: Some(ResetSceneObject {
                position: [8.0; 3],
                rotation: [7.0; 9],
                controllers: vec![
                    ResetController {
                        is_reset_kind: true,
                        interpolator: Some(ResetInterpolator {
                            is_reset_kind: true,
                            blend,
                        }),
                        next: Some(1),
                    },
                    ResetController {
                        is_reset_kind: false,
                        interpolator: None,
                        next: None,
                    },
                ],
                first_controller: Some(0),
            }),
        };
        let host = TransformValues {
            translate: [1.0; 3],
            rotation: [2.0; 4],
            scale: 3.0,
        };
        resetter.reset([0.0; 3], &host, [1.0, 0.0, 0.0, 0.0]);
        let object = resetter.object.as_ref().unwrap();
        assert_eq!(resetter.position, [0.0; 3]);
        assert_eq!(object.rotation, IDENTITY_MATRIX);
        assert_eq!(object.position, [0.0; 3]);
        let blend = &object.controllers[0]
            .interpolator
            .as_ref()
            .unwrap()
            .blend;
        assert!(blend.transformed);
        assert_eq!(blend.transform.scale, 1.0);
    }

    #[derive(Default)]
    struct VecSink {
        log: Vec<String>,
    }

    impl SaveSink for VecSink {
        fn write_u32(&mut self, value: u32) {
            self.log.push(format!("d{value}"));
        }
        fn write_u16(&mut self, value: u16) {
            self.log.push(format!("w{value}"));
        }
        fn write_u8(&mut self, value: u8) {
            self.log.push(format!("b{value}"));
        }
    }

    #[test]
    fn record_save_order_and_target() {
        let record = AnimationRecord {
            first: 1,
            second: 2,
            extra: 3,
            base: Some(RecordBase { group_key: 9 }),
            target: Some(77),
        };
        let map = map_with(&[(9, CheckerEntry { token: 5 })]);
        let mut sink = VecSink::default();
        let mut saved: Vec<(u32, f32)> = Vec::new();
        record.save(
            1.5,
            &map,
            &mut sink,
            &|checker, target| {
                assert_eq!((checker, target), (5, 77));
                3
            },
            &mut |target, time| saved.push((target, time)),
        );
        assert_eq!(sink.log, vec!["d1", "d2", "d3", "b1", "b3"]);
        assert_eq!(saved, vec![(77, 1.5)]);
    }

    #[test]
    fn record_save_without_target() {
        let record = AnimationRecord {
            first: 4,
            second: 5,
            extra: 6,
            base: None,
            target: None,
        };
        let map: KeyedMap<u32, CheckerEntry> = KeyedMap::new(MAP_BUCKETS);
        let mut sink = VecSink::default();
        record.save(0.0, &map, &mut sink, &|_, _| 0, &mut |_, _| {});
        assert_eq!(sink.log, vec!["d4", "d5", "d6", "b0"]);
    }

    struct FakeSizeEnv {
        block: bool,
        version: u8,
        extra: Option<u16>,
        reports: Vec<SizeDiagnostic>,
    }

    impl SaveSizeEnvironment for FakeSizeEnv {
        fn block_open(&self) -> bool {
            self.block
        }
        fn version(&self) -> u8 {
            self.version
        }
        fn object_size(&self, _object: u32) -> u16 {
            0x10
        }
        fn actor_passes(&self, _actor: u32) -> bool {
            true
        }
        fn record_size(&self, _actor: u32, _record: u32) -> u16 {
            0x20
        }
        fn actor_extra_size(&self, _actor: u32) -> Option<u16> {
            self.extra
        }
        fn diagnostics_enabled(&self) -> bool {
            false
        }
        fn stream_info(&self) -> Option<(u32, u32)> {
            None
        }
        fn form_name(&self, _form_id: u32) -> String {
            String::new()
        }
        fn report(&mut self, diagnostic: &SizeDiagnostic) {
            self.reports.push(diagnostic.clone());
        }
    }

    #[test]
    fn save_size_accumulates() {
        let mut state = SlotState::default();
        state.keys = [0xffff; 8];
        state.keys[0] = 3;
        state.objects[0] = Some(9);
        state.keys[1] = 0xff;
        state.keys[2] = 0xffff;
        let mut env = FakeSizeEnv {
            block: true,
            version: 0x40,
            extra: Some(0x100),
            reports: Vec::new(),
        };
        // 6 + 0x1a + 0x11 + 0x10 + 0x20 + 1 + 1 = 0x63, then
        // the extra adds 0x104 into the low word: 0x167.
        assert_eq!(state.save_size(Some(1), &mut env), 0x167);
    }

    #[test]
    fn save_form_gates_on_exclusion() {
        let mut state = SlotState::default();
        state.keys = [0xffff; 8];
        state.keys[0] = 1;
        let form = DispatchForm { token: 2 };
        let mut env = FakeSizeEnv {
            block: false,
            version: 0,
            extra: None,
            reports: Vec::new(),
        };
        let mut sink = VecSink::default();
        let mut states = 0;
        save_form(
            &form,
            Some(&state),
            Some(1),
            &mut env,
            &|_, _| false,
            &mut |_, _| states += 1,
            &mut sink,
        );
        // 0x1a + 0x11 + 0x20 + 1 = 0x4c.
        assert_eq!(sink.log, vec!["w76"]);
        assert_eq!(states, 1);
        let mut sink = VecSink::default();
        save_form(
            &form,
            Some(&state),
            Some(1),
            &mut env,
            &|_, _| true,
            &mut |_, _| states += 1,
            &mut sink,
        );
        assert_eq!(sink.log, vec!["w0"]);
        assert_eq!(states, 1);
    }

    struct FakeSequenceCalls {
        sequences: Vec<(u32, i32, Option<u32>)>,
        stops: Vec<(i32, f32)>,
        activations: Vec<u32>,
        blends: Vec<(Option<u32>, u16, i32)>,
    }

    impl SequenceCalls for FakeSequenceCalls {
        fn stop(&mut self, kind: i32, factor: f32) {
            self.stops.push((kind, factor));
        }
        fn sequence_at(&self, group: u32, index: i32) -> Option<u32> {
            self.sequences
                .iter()
                .find(|(g, i, _)| *g == group && *i == index)
                .and_then(|(_, _, s)| *s)
        }
        fn activate(&mut self, sequence: u32) {
            self.activations.push(sequence);
        }
        fn blend(&mut self, sequence: Option<u32>, group: u16, kind: i32) -> i32 {
            self.blends.push((sequence, group, kind));
            0
        }
    }

    #[test]
    fn dispatch_minus_one_stores_and_activates() {
        let mut dispatcher = SequenceDispatcher::default();
        dispatcher.map = map_with(&[(4, SequenceGroup { token: 40 })]);
        let mut calls = FakeSequenceCalls {
            sequences: vec![(40, 2, Some(99))],
            stops: Vec::new(),
            activations: Vec::new(),
            blends: Vec::new(),
        };
        dispatcher.dispatch(0x14, 4, -1, 2.0, 2, &mut calls);
        assert_eq!(calls.stops, vec![(0x14, 0.0)]);
        assert_eq!(dispatcher.sequences[1], Some(99));
        assert_eq!(calls.activations, vec![99]);
        assert_eq!(dispatcher.groups[1], 4);
        assert_eq!(dispatcher.time, 2.0);
    }

    #[test]
    fn dispatch_action_blends_and_stores() {
        let mut dispatcher = SequenceDispatcher::default();
        dispatcher.map = map_with(&[(7, SequenceGroup { token: 70 })]);
        let mut calls = FakeSequenceCalls {
            sequences: vec![(70, 0, Some(55))],
            stops: Vec::new(),
            activations: Vec::new(),
            blends: Vec::new(),
        };
        dispatcher.dispatch(3, 7, 12, 1.0, 0, &mut calls);
        assert_eq!(calls.blends, vec![(Some(55), 7, 3)]);
        assert_eq!(dispatcher.actions[3], 12);
        // A map miss stores neither the blend nor the action,
        // but still stores group and time.
        dispatcher.dispatch(3, 8, 13, 4.0, 0, &mut calls);
        assert_eq!(calls.blends.len(), 1);
        assert_eq!(dispatcher.actions[3], 12);
        assert_eq!(dispatcher.groups[3], 8);
        assert_eq!(dispatcher.time, 4.0);
    }

    struct FakeEntryCalls {
        blocked: bool,
        entry: Option<u32>,
    }

    impl EntryCalls for FakeEntryCalls {
        fn item_blocked(&self, _item: u32) -> bool {
            self.blocked
        }
        fn entry_for(&self, _item: u32, _key: u32) -> Option<u32> {
            self.entry
        }
        fn blend(&mut self, entry: u32, index: u16) -> i32 {
            (entry + index as u32) as i32
        }
    }

    #[test]
    fn play_gates_and_result() {
        let mut player = GroupPlayer::default();
        player.map = map_with(&[(3, SequenceGroup { token: 30 })]);
        let mut calls = FakeEntryCalls {
            blocked: false,
            entry: Some(100),
        };
        assert_eq!(player.play(1, 0xff, &mut calls), 0);
        assert_eq!(player.play(1, 4, &mut calls), 0);
        assert_eq!(player.play(1, 3, &mut calls), 103);
        calls.blocked = true;
        assert_eq!(player.play(1, 3, &mut calls), 0);
        calls.blocked = false;
        calls.entry = None;
        assert_eq!(player.play(1, 3, &mut calls), 0);
    }
}
