//! Script-command handlers from the 0x52xxxx command block,
//! second wave: the small bodies that the first wave held back
//! only because their worker callees, global state, or the
//! runtime reference-cast helper had not landed yet. Following
//! the first wave's convention, every such callee is reached
//! through a seam closure and every global through a state
//! parameter, while the control flow inside each handler —
//! argument selection, the null checks that are present (and
//! the ones that are absent), constants, and return values —
//! follows the original bodies element for element.
//!
//! The shared argument evaluator and the reference-cast helper
//! are separate work rows in other files; they stay behind
//! seams here exactly as in the first wave.
//!
//! S12-4 identification pass (2026-12-15, Step 12 continuation):
//! every handler was matched against the canon (f3_decomp
//! verified models in f3blk_00520000_o2.cpp /
//! f3blk_00500000_o2.cpp, the exe's ScriptFunction table at VA
//! 0xF54B78 and the console / block-type table region from VA
//! 0xF525D0, read directly from Fallout3.exe). Adapter bodies
//! are identified through their worker callee, which is the
//! owning command's CTDA body (table +0x20). Anchors:
//! - `flush_reference` = DeleteReference (console 418, "zap"),
//!   FUN_0052c000, anchored by the exe strings "No reference
//!   to flush" / "Deleting reference %s"; the mode-1 release
//!   returning false is in the original body.
//! - `toggle_reference_sub_state` = ToggleGrabIK (console
//!   423, "tgik"), FUN_00520030: null input flips the global
//!   byte DAT_010f2c94; otherwise the +0xa4 sub-object's byte
//!   at 0x21d becomes `unk21c && (unk21d ^ 1)`, exact.
//! - `toggle_reference_ai_state` matches NO original body:
//!   ToggleAI (console 262, FUN_00520c70) flips the actor's
//!   own enabled flag and calls FUN_006f4d30, and
//!   ToggleActorsAI (script, FUN_00520b70) flips
//!   owner->enabled plainly. The XOR-gated formula exists
//!   only in ToggleGrabIK's sub-object. Kept unwired as a
//!   generation conflation; see the report.
//! - `toggle_byte_against_one` = ToggleShadowVolumes
//!   (console 300), FUN_00522360 (`byte = (byte != 1)`).
//! - `flip_global_flag` = the no-log console toggles
//!   ToggleEOFImageSpace (446) FUN_00520a00 and
//!   ToggleGrassUpdate (290) FUN_00522340; logged variants
//!   (ToggleDetection FUN_00520b20) share the flip core.
//! - `set_flag_then_run_worker` = DumpNiUpdates (console
//!   448), FUN_0052fd00; `run_worker_when_flag_set` =
//!   ClearAdaptedLight (console 389), FUN_0052c2b0;
//!   `set_second_flag_when_first_set` = the ToggleWaterRadius
//!   (console 372) body FUN_0052bae0;
//!   `run_player_worker_unchecked` = ResetAllTerminals
//!   (console 433), FUN_0052e530.
//! - `run_numbered_worker_when_player_present` =
//!   ShowBarberMenu (script 497) FUN_0052a1f0 and
//!   ShowPlasticSurgeonMenu (498) FUN_0052a210, calling the
//!   menu worker FUN_00619df0 with 2 / 3; ShowRaceMenu (218)
//!   FUN_0052a1b0 is the debug-branch variant (0 / 1).
//! - `run_worker_when_player_present` = Autosave (script
//!   350), FUN_00524230 (game-manager pointer gate);
//!   ForceSave (535) FUN_00524250 adds an inner condition.
//! - `run_worker_with_one_and_succeed` =
//!   ForceRadioStationUpdate (script 556), FUN_0052e0e0
//!   (FUN_006c41f0(1)).
//! - Subject adapters (worker = CTDA body of the command):
//!   `apply_two_subjects_with_result_slot` = GetLocked (5)
//!   FUN_00523ed0 and GetLockLevel (65) FUN_00523ef0, both
//!   (ref, locals, 0, result), dispatched since Step 13;
//!   `get_value_of_object_or_fail` = GetWalkSpeed (142)
//!   FUN_00528200 -> FUN_0050f1f0, dispatched;
//!   `get_value_of_object_or_succeed` and
//!   `apply_subject_with_value` are two projections of the
//!   same bodies, e.g. IsWeaponOut (101) FUN_00527c80 ->
//!   FUN_00510e50, dispatched;
//!   `apply_subject_with_result_slot_or_fail` = IsGuard
//!   (125) FUN_005281c0 -> FUN_00511420, dispatched;
//!   `apply_subject_with_value_or_fail` = IsSwimming (185)
//!   FUN_00529000 -> worker FUN_00511e90 (verified model:
//!   result = object && vf100() && byte at +0x141);
//!   `get_value_of_object_with_argument` = GetDisabled (35)
//!   FUN_00523eb0 -> FUN_0050f2f0, dispatched;
//!   `run_zeroed_worker_with_seventh` = GetAmountSoldStolen
//!   (190) FUN_005293e0 (void worker FUN_00511f00);
//!   `run_reference_worker_with_zero` = ResetInventory (493)
//!   FUN_0052f830 (owner->Apply(0));
//!   `run_subject_worker_for_effect` = the void adapters
//!   GetDialogueEmotion (435) FUN_0052e420 and GetDestroyed
//!   (203) FUN_005297e0.
//! - No instance in the 0x52 population matches
//!   `forward_object_to_worker` (single-argument worker),
//!   `apply_subject_as_byte_result` (byte-truncated return),
//!   `clear_current_target_field` (zeroing a +0x1c field of a
//!   getter-obtained target; closest is
//!   EvaluateSpellConditions FUN_0052da50, a method call),
//!   `query_flag_bit_with_level_gate` (level >= 3 + bit
//!   0x10), or `write_unity_when_query_and_flag_clear`
//!   (1.0 iff a no-arg query fails and a flag is clear).
//! Nothing in this file is wired into dispatch: identified
//! script commands are either already dispatched by name or
//! act on state ScriptVm does not hold (actor process state,
//! inventory, sold/stolen statistics, save and menu systems),
//! and console commands have no console subsystem to attach
//! to. Full table: STEP12-BLK52-REPORT.md, SEAMS.md S12-4.

use std::collections::HashMap;

// ----------------------------------------------------------------
// Global-flag toggles and gated worker calls (no command subject)
// ----------------------------------------------------------------

/// Flips the stored flag and always succeeds.
pub fn flip_global_flag(flag: &mut bool) -> bool {
    *flag = !*flag;
    true
}

/// Sets the stored byte to the negation of "byte equals 1" and
/// always succeeds.
pub fn toggle_byte_against_one(byte: &mut u8) -> bool {
    *byte = (*byte != 1) as u8;
    true
}

/// Calls the worker with the constant 1 and always succeeds.
pub fn run_worker_with_one_and_succeed(worker: &mut dyn FnMut(i32)) -> bool {
    worker(1);
    true
}

/// Calls the worker with a caller-chosen constant, but only
/// when the global player object exists. Always succeeds.
pub fn run_numbered_worker_when_player_present(
    player_present: bool,
    constant: u32,
    worker: &mut dyn FnMut(u32),
) -> bool {
    if player_present {
        worker(constant);
    }
    true
}

/// Sets the second flag when the first flag is set. Always
/// succeeds.
pub fn set_second_flag_when_first_set(first: bool, second: &mut bool) -> bool {
    if first {
        *second = true;
    }
    true
}

/// Calls the worker only when the gate flag is set. Always
/// succeeds.
pub fn run_worker_when_flag_set(flag: bool, worker: &mut dyn FnMut()) -> bool {
    if flag {
        worker();
    }
    true
}

/// Calls the player worker unconditionally — the original body
/// dereferences the global player pointer without a null check.
/// Always succeeds.
pub fn run_player_worker_unchecked(worker: &mut dyn FnMut()) -> bool {
    worker();
    true
}

/// Sets the flag, then calls the worker. Always succeeds.
pub fn set_flag_then_run_worker(flag: &mut bool, worker: &mut dyn FnMut()) -> bool {
    *flag = true;
    worker();
    true
}

/// When the global player object exists, the worker's result is
/// returned; otherwise the command succeeds without calling it.
pub fn run_worker_when_player_present(
    player_present: bool,
    worker: &mut dyn FnMut() -> bool,
) -> bool {
    if player_present {
        return worker();
    }
    true
}

/// A target record with a single pointer field at offset 0x1c.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CurrentTarget {
    pub field_1c: usize,
}

/// Stores 0 into the current target's field at offset 0x1c and
/// always succeeds. The target itself comes from a getter
/// callee; the caller supplies the resolved target.
pub fn clear_current_target_field(target: &mut CurrentTarget) -> bool {
    target.field_1c = 0;
    true
}

/// Level-gated flag query: below level 3 the result is 0; at
/// level 3 or more it is 1 exactly when bit 0x10 of the flags
/// byte is set. This command returns an integer, not a bool.
pub fn query_flag_bit_with_level_gate(level: i32, flags: u8) -> i32 {
    if level >= 3 {
        return ((flags & 0x10) > 0) as i32;
    }
    0
}

/// Writes 1.0 into the result slot when both the worker query
/// and the global flag are clear, and 0.0 otherwise. Always
/// succeeds.
pub fn write_unity_when_query_and_flag_clear(
    query: &mut dyn FnMut() -> bool,
    global_flag: bool,
    result: &mut f64,
) -> bool {
    if !query() && !global_flag {
        *result = 1.0;
    } else {
        *result = 0.0;
    }
    true
}

// ----------------------------------------------------------------
// Subject-worker shapes: the third command argument is the
// subject; the worker receives it with two zero arguments and
// the seventh argument (result slot, context, or value).
// ----------------------------------------------------------------

/// When the subject is non-null, the worker is called with
/// (subject, 0, 0, seventh) and its result returned. A null
/// subject succeeds without a call.
pub fn apply_subject_with_result_slot(
    subject: usize,
    seventh: usize,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    if subject != 0 {
        return worker(subject, 0, 0, seventh);
    }
    true
}

/// Same shape, but a null subject fails instead of succeeding.
pub fn apply_subject_with_result_slot_or_fail(
    subject: usize,
    seventh: usize,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    if subject == 0 {
        return false;
    }
    worker(subject, 0, 0, seventh)
}

/// The worker is called unconditionally with (0, 0, 0, seventh)
/// and its result returned.
pub fn run_zeroed_worker_with_seventh(
    seventh: usize,
    worker: &mut dyn FnMut(i32, i32, i32, usize) -> bool,
) -> bool {
    worker(0, 0, 0, seventh)
}

/// The worker is called unconditionally with (subject, 0, 0,
/// result) for its side effects; the command always succeeds.
pub fn run_subject_worker_for_effect(
    subject: usize,
    result: usize,
    worker: &mut dyn FnMut(usize, i32, i32, usize),
) -> bool {
    worker(subject, 0, 0, result);
    true
}

/// The worker is called unconditionally with (third, 0, 0,
/// seventh) using integer arguments throughout; the command
/// always succeeds.
pub fn run_integer_worker_with_third_and_seventh(
    third: i32,
    seventh: i32,
    worker: &mut dyn FnMut(i32, i32, i32, i32),
) -> bool {
    worker(third, 0, 0, seventh);
    true
}

/// Two subjects: the worker is called with (third, sixth, 0,
/// seventh) and its result returned, unconditionally.
pub fn apply_two_subjects_with_result_slot(
    third: usize,
    sixth: usize,
    seventh: usize,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    worker(third, sixth, 0, seventh)
}

/// When the subject is non-null, the worker is called with
/// (subject, 0, 0, value) and its result returned. A null
/// subject succeeds without a call.
pub fn apply_subject_with_value(
    subject: usize,
    value: u32,
    worker: &mut dyn FnMut(usize, i32, i32, u32) -> bool,
) -> bool {
    if subject != 0 {
        return worker(subject, 0, 0, value);
    }
    true
}

/// Same shape, but a null subject fails instead of succeeding.
pub fn apply_subject_with_value_or_fail(
    subject: usize,
    value: u32,
    worker: &mut dyn FnMut(usize, i32, i32, u32) -> bool,
) -> bool {
    if subject == 0 {
        return false;
    }
    worker(subject, 0, 0, value)
}

/// When the subject is non-null, the worker is called with
/// (subject, 0, 0, seventh) and its integer result is returned
/// as an unsigned byte. A null subject yields 1.
pub fn apply_subject_as_byte_result(
    subject: i32,
    seventh: i32,
    worker: &mut dyn FnMut(i32, i32, i32, i32) -> i32,
) -> u8 {
    if subject != 0 {
        return worker(subject, 0, 0, seventh) as u8;
    }
    1
}

/// When the object is non-null, the getter worker is called
/// with (object, 0, 0, out) and its result returned. A null
/// object fails without a call.
pub fn get_value_of_object_or_fail(
    object: usize,
    out: &mut f64,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> i32,
) -> bool {
    if object == 0 {
        return false;
    }
    worker(object, 0, 0, out) != 0
}

/// When the object is non-null, the getter worker is called
/// with (object, 0, 0, out) and its result returned. A null
/// object succeeds without a call.
pub fn get_value_of_object_or_succeed(
    object: usize,
    out: &mut f64,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    if object != 0 {
        return worker(object, 0, 0, out);
    }
    true
}

/// The getter worker is called unconditionally with (object,
/// argument, 0, result) and its integer result returned. Note
/// the argument order: the sixth command argument sits between
/// the object and the zero.
pub fn get_value_of_object_with_argument(
    object: usize,
    argument: i32,
    result: &mut f64,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> i32,
) -> i32 {
    worker(object, argument, 0, result)
}

/// The worker is called unconditionally with (reference, 0, 0,
/// result) for its side effects; the command always succeeds.
pub fn run_reference_worker_for_effect(
    reference: usize,
    result: &mut f64,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64),
) -> bool {
    worker(reference, 0, 0, result);
    true
}

/// Calls the reference's own worker with the constant 0,
/// unconditionally — the original body performs no null check
/// on the reference. Always succeeds.
pub fn run_reference_worker_with_zero(reference: usize, worker: &mut dyn FnMut(usize, u32)) -> bool {
    worker(reference, 0);
    true
}

/// Forwards the object argument to the worker and always
/// succeeds.
pub fn forward_object_to_worker(object: usize, worker: &mut dyn FnMut(usize)) -> bool {
    worker(object);
    true
}

// ----------------------------------------------------------------
// Reference flush and the two cast-dependent toggles
// ----------------------------------------------------------------

/// What the flush command logs, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlushLog {
    /// The "deleting reference" message, carrying the
    /// reference's name.
    Deleting(String),
    /// The "no reference" message.
    NoReference,
}

/// Flushes a reference: when the flush-enabled flag is set, the
/// command logs the deletion (with the reference's name) or, for
/// a null reference, logs the no-reference message and succeeds
/// at once. A non-null reference is then released through its
/// vtable slot at byte offset 0x10 with mode 1 and the command
/// fails; a null reference succeeds.
pub fn flush_reference(
    reference: usize,
    flush_enabled: bool,
    name_of: &mut dyn FnMut(usize) -> String,
    release: &mut dyn FnMut(usize, i32),
    log: &mut dyn FnMut(FlushLog),
) -> bool {
    if flush_enabled {
        if reference != 0 {
            let name = name_of(reference);
            log(FlushLog::Deleting(name));
        } else {
            log(FlushLog::NoReference);
            return true;
        }
    }
    if reference != 0 {
        release(reference, 1);
        return false;
    }
    true
}

/// The enabled/active flag pair toggled by the cast-dependent
/// commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AiStateFlags {
    pub enabled: bool,
    pub active: bool,
}

impl AiStateFlags {
    /// active := enabled AND (active XOR 1)
    pub fn toggle(&mut self) {
        self.active = self.enabled && (self.active ^ true);
    }
}

/// A cast target for the AI toggle command: the state flags
/// (absent when the cast produced an object without state) and
/// the reference's display name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiToggleTarget {
    pub state: Option<AiStateFlags>,
    pub name: String,
}

/// Globals for the AI toggle command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AiToggleGlobals {
    pub flag: u8,
    pub debug_enabled: bool,
}

/// Toggles an actor's AI state. With a null reference, the
/// global flag flips and, when debug output is enabled, the new
/// flag state is logged. Otherwise the reference is resolved
/// through the runtime cast (a seam: the caller supplies the
/// target table); when the cast succeeds and the target has
/// state, the state toggles and, with debug enabled, the
/// reference name and new state are logged. Always succeeds.
/// The log seam receives (name when known, resulting state).
pub fn toggle_reference_ai_state(
    reference: usize,
    globals: &mut AiToggleGlobals,
    targets: &mut HashMap<usize, AiToggleTarget>,
    log: &mut dyn FnMut(Option<&str>, bool),
) -> bool {
    if reference == 0 {
        globals.flag ^= 1;
        if globals.debug_enabled {
            log(None, globals.flag != 0);
        }
        return true;
    }
    if let Some(target) = targets.get_mut(&reference) {
        if let Some(state) = &mut target.state {
            state.toggle();
            if globals.debug_enabled {
                let active = state.active;
                let name = target.name.clone();
                log(Some(&name), active);
            }
        }
    }
    true
}

/// The sub-state toggled by the second cast-dependent command:
/// two bytes at offsets 0x21c and 0x21d of the sub-object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SubToggleFlags {
    pub source: bool,
    pub active: bool,
}

/// A cast target for the sub-state toggle: the sub-object's
/// flags, absent when the object has no sub-object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubToggleTarget {
    pub sub: Option<SubToggleFlags>,
    pub name: String,
}

/// Globals for the sub-state toggle command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SubToggleGlobals {
    pub flag: u8,
    pub debug_enabled: bool,
}

/// Toggles a sub-object state byte. With a null input, the
/// global flag flips and, when debug output is enabled, the new
/// flag state is logged. Otherwise the input is resolved
/// through the runtime cast (a seam: the caller supplies the
/// target table); a failed cast or a missing sub-object ends
/// the command. The sub-object's second byte becomes
/// `source AND (active XOR 1)`; with debug enabled, the input's
/// name (read through its vtable slot at byte offset 0x130, a
/// seam here) and the new byte are logged. Always succeeds.
pub fn toggle_reference_sub_state(
    input: usize,
    globals: &mut SubToggleGlobals,
    targets: &mut HashMap<usize, SubToggleTarget>,
    name_of: &mut dyn FnMut(usize) -> String,
    log: &mut dyn FnMut(Option<&str>, bool),
) -> bool {
    if input == 0 {
        globals.flag ^= 1;
        if globals.debug_enabled {
            log(None, globals.flag != 0);
        }
        return true;
    }
    if let Some(target) = targets.get_mut(&input) {
        if let Some(sub) = &mut target.sub {
            sub.active = sub.source && (sub.active ^ true);
            if globals.debug_enabled {
                let active = sub.active;
                let name = name_of(input);
                log(Some(&name), active);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subject_shapes_respect_null_rules() {
        let mut calls = Vec::new();
        assert!(apply_subject_with_result_slot(0, 9, &mut |s, a, b, c| {
            calls.push((s, a, b, c));
            false
        }));
        assert!(calls.is_empty());
        assert!(!apply_subject_with_result_slot(3, 9, &mut |s, a, b, c| {
            calls.push((s, a, b, c));
            false
        }));
        assert_eq!(calls, vec![(3, 0, 0, 9)]);
        assert!(!apply_subject_with_result_slot_or_fail(0, 9, &mut |_, _, _, _| true));
        assert!(!apply_subject_with_value_or_fail(0, 5, &mut |_, _, _, _| true));
        assert!(apply_subject_with_value(0, 5, &mut |_, _, _, _| false));
    }

    #[test]
    fn byte_result_shape() {
        assert_eq!(apply_subject_as_byte_result(0, 7, &mut |_, _, _, _| 0), 1);
        assert_eq!(apply_subject_as_byte_result(4, 7, &mut |s, a, b, c| {
            assert_eq!((s, a, b, c), (4, 0, 0, 7));
            0x1_02
        }), 2);
    }

    #[test]
    fn getter_shapes() {
        let mut out = 0.0;
        assert!(!get_value_of_object_or_fail(0, &mut out, &mut |_, _, _, _| 1));
        assert!(get_value_of_object_or_fail(2, &mut out, &mut |_, _, _, o| {
            *o = 3.5;
            1
        }));
        assert_eq!(out, 3.5);
        assert!(get_value_of_object_or_succeed(0, &mut out, &mut |_, _, _, _| false));
        assert_eq!(
            get_value_of_object_with_argument(8, 6, &mut out, &mut |o, a, z, _| {
                assert_eq!((o, a, z), (8, 6, 0));
                42
            }),
            42
        );
    }

    #[test]
    fn global_shapes() {
        let mut flag = false;
        assert!(flip_global_flag(&mut flag));
        assert!(flag);
        let mut byte = 1u8;
        assert!(toggle_byte_against_one(&mut byte));
        assert_eq!(byte, 0);
        assert!(toggle_byte_against_one(&mut byte));
        assert_eq!(byte, 1);
        assert_eq!(query_flag_bit_with_level_gate(2, 0x10), 0);
        assert_eq!(query_flag_bit_with_level_gate(3, 0x10), 1);
        assert_eq!(query_flag_bit_with_level_gate(3, 0x00), 0);
        let mut result = 9.0;
        assert!(write_unity_when_query_and_flag_clear(&mut || false, false, &mut result));
        assert_eq!(result, 1.0);
        assert!(write_unity_when_query_and_flag_clear(&mut || true, false, &mut result));
        assert_eq!(result, 0.0);
    }

    #[test]
    fn flush_reference_paths() {
        let mut logs = Vec::new();
        let mut released = Vec::new();
        // enabled + null: logs NoReference, succeeds, no release
        assert!(flush_reference(0, true, &mut |_| "x".into(), &mut |r, m| released.push((r, m)), &mut |l| logs.push(l)));
        assert_eq!(logs, vec![FlushLog::NoReference]);
        assert!(released.is_empty());
        // enabled + present: logs Deleting, releases with mode 1, fails
        logs.clear();
        assert!(!flush_reference(7, true, &mut |_| "refname".into(), &mut |r, m| released.push((r, m)), &mut |l| logs.push(l)));
        assert_eq!(logs, vec![FlushLog::Deleting("refname".into())]);
        assert_eq!(released, vec![(7, 1)]);
        // disabled + null: succeeds silently
        logs.clear();
        released.clear();
        assert!(flush_reference(0, false, &mut |_| "x".into(), &mut |r, m| released.push((r, m)), &mut |l| logs.push(l)));
        assert!(logs.is_empty() && released.is_empty());
    }

    #[test]
    fn ai_toggle_paths() {
        let mut globals = AiToggleGlobals { flag: 0, debug_enabled: true };
        let mut targets = HashMap::new();
        let mut logs: Vec<(Option<String>, bool)> = Vec::new();
        assert!(toggle_reference_ai_state(0, &mut globals, &mut targets, &mut |n, s| {
            logs.push((n.map(|x| x.to_string()), s))
        }));
        assert_eq!(globals.flag, 1);
        assert_eq!(logs, vec![(None, true)]);
        targets.insert(5usize, AiToggleTarget {
            state: Some(AiStateFlags { enabled: true, active: false }),
            name: "actor".into(),
        });
        logs.clear();
        assert!(toggle_reference_ai_state(5, &mut globals, &mut targets, &mut |n, s| {
            logs.push((n.map(|x| x.to_string()), s))
        }));
        assert_eq!(targets[&5].state.unwrap().active, true);
        assert_eq!(logs, vec![(Some("actor".to_string()), true)]);
        // cast failure: no state change, no log
        logs.clear();
        assert!(toggle_reference_ai_state(99, &mut globals, &mut targets, &mut |n, s| {
            logs.push((n.map(|x| x.to_string()), s))
        }));
        assert!(logs.is_empty());
    }

    #[test]
    fn sub_toggle_paths() {
        let mut globals = SubToggleGlobals { flag: 1, debug_enabled: false };
        let mut targets = HashMap::new();
        targets.insert(3usize, SubToggleTarget {
            sub: Some(SubToggleFlags { source: true, active: true }),
            name: "obj".into(),
        });
        assert!(toggle_reference_sub_state(3, &mut globals, &mut targets, &mut |_| "obj".into(), &mut |_, _| {}));
        assert_eq!(targets[&3].sub.unwrap().active, false);
        assert!(toggle_reference_sub_state(0, &mut globals, &mut targets, &mut |_| "obj".into(), &mut |_, _| {}));
        assert_eq!(globals.flag, 0);
    }
}
