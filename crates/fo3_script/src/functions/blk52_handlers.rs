//! Script-command handlers from the 0x52xxxx command block:
//! small console/script commands whose bodies follow a handful
//! of recurring shapes. Every handler takes its eight command
//! arguments as a fixed array and reaches the shared argument
//! evaluator and its per-command worker through seam closures,
//! because both of those callees are separate work rows that
//! have not landed yet. The control flow inside each handler —
//! the order of the parse, the early return on parse failure,
//! the null checks that are present (and the ones that are
//! absent), the constants handed to the worker, and the value
//! returned — follows the original bodies element for element.
//!
//! S12-4 identification pass (2026-12-15, Step 12 continuation):
//! every handler in this file was matched against the canon
//! (f3_decomp verified models in f3blk_00520000_o2.cpp, the
//! exe's ScriptFunction table at VA 0xF54B78 and the console /
//! block-type table region starting at VA 0xF525D0, both read
//! directly from Fallout3.exe). The handlers are shape
//! templates: each shape is shared by several original bodies,
//! and an adapter body is identified through its worker callee,
//! which is the owning command's CTDA body (table +0x20).
//! Anchors for this file:
//! - `toggle_debug_flag_when_ready` = ToggleRefractionDebug
//!   (console 355), FUN_00520310: master enable + level >= 2
//!   gate, exact.
//! - `toggle_tree_culling` = ToggleTrees (console 311),
//!   FUN_005244a0, anchored by the exe string "All trees are
//!   now %s." (NOT CULLED / CULLED).
//! - `enable_parsed_target` = StartQuest (script 54),
//!   FUN_00525000 (worker FUN_0055c690(1)); the same shape with
//!   baked `false` is StopQuest (55) FUN_00525050, and with
//!   FUN_0055c6b0(true) CompleteQuest (113) FUN_005250a0. All
//!   three are already dispatched in quest.rs.
//! - `activate_parsed_reference` = CompleteAllObjectives
//!   (script 429), FUN_00526760 (reference->FUN_0055c810(1),
//!   no null check); already dispatched.
//! - `store_parsed_pointer_as_pending_result` =
//!   SetPCSleepHours (script 189), FUN_00529380: the parsed
//!   value is stored into the player context's result field
//!   and its pending flag set to 1, element for element.
//! - `set_target_flag_from_parsed_integer` =
//!   SetPCFactionAttack (script 200), FUN_00529760: the flag
//!   worker is FUN_005512f0 with the bit baked to 32.
//! - `set_parsed_target_enabled_from_integer` =
//!   SetCellPublicFlag (script 187), FUN_00525470
//!   (target->FUN_004d3340(value > 0)).
//! - `apply_parsed_pointer_with_subject` /
//!   `get_value_of_parsed_pointer` = the GetActorValue
//!   (script 14) adapter FUN_00521760 -> worker FUN_0050ef90;
//!   `apply_parsed_reference_pair` = GetPermanentActorValue
//!   (495) FUN_005217c0 -> FUN_0050f0a0;
//!   `apply_parsed_integer_with_subject` = GetBaseActorValue
//!   (277) FUN_005221c0 -> FUN_0050f020 and IsLimbGone (398)
//!   FUN_00522240 -> FUN_00512f50;
//!   `apply_parsed_byte_with_subject` = the signed-char
//!   adapters GetPos (6) FUN_005228b0, GetStartingPos (10)
//!   FUN_00522a30, GetAngle (8) FUN_00522a90,
//!   GetStartingAngle (11) FUN_00522af0;
//!   `call_worker_with_parsed_integer_and_succeed` =
//!   GetPCExpelled (193) adapter FUN_00529450 (void worker
//!   FUN_00511f50). All of these commands are already
//!   dispatched by name elsewhere in functions/.
//! - `query_flag_into_output` /
//!   `query_zero_value_flag_into_output` = the block-type
//!   table's FUN_00518430 flag-query bodies (parsed variant:
//!   OnHit FUN_005271b0, bit 0x80; zero variant: OnReset
//!   FUN_00527630, bit 0x80000000; 16 bodies in the family,
//!   bits 4..0x40000000). These are script block handlers,
//!   not commands; block dispatch lives outside this module.
//! - `forward_first_argument_to_console_sink` matches no
//!   registered handler; the closest original is the
//!   unregistered print helper FUN_00524510 installed as a
//!   callback by RefreshShaders (console 315, FUN_00524520).
//!   The eight-word argument-block framing is not present in
//!   the original (the helper takes one `const char*`).
//! - `forward_subject_to_worker_or_succeed` and
//!   `apply_value_to_object_or_succeed` are covered by the
//!   second wave's identical adapter families (see
//!   blk52_handlers2.rs); `forward_object_to_worker` has no
//!   instance in the 0x52 body population (every original
//!   forward is four-argument: object, 0, 0, result).
//! Nothing in this file is wired into dispatch: the script
//! commands above are already dispatched, the console commands
//! have no console subsystem to attach to, and the remaining
//! identified commands (SetPCSleepHours, SetPCFactionAttack,
//! SetCellPublicFlag) act on engine state ScriptVm does not
//! hold. Full table: STEP12-BLK52-REPORT.md, SEAMS.md S12-4.

/// The eight command arguments, in the order the command
/// dispatcher passes them. Pointer-shaped arguments are carried
/// as addresses, with 0 standing for a null pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CommandArgs {
    pub slots: [usize; 8],
}

impl CommandArgs {
    pub fn new(slots: [usize; 8]) -> Self {
        Self { slots }
    }
}

/// Global debug-toggle state read and written by
/// `toggle_debug_flag_when_ready`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DebugToggleState {
    /// Master enable for the toggle.
    pub master_enabled: bool,
    /// Verbosity level; the toggle only fires at level 2 or more.
    pub level: i32,
    /// The flag being flipped.
    pub flag: bool,
}

/// If the master enable is set and the level is at least 2, the
/// stored flag is inverted. The command always succeeds.
pub fn toggle_debug_flag_when_ready(state: &mut DebugToggleState) -> bool {
    if state.master_enabled && state.level >= 2 {
        state.flag = !state.flag;
    }
    true
}

/// Forwards only the first of its eight unsigned arguments to
/// the console output sink; the other seven are unused. It
/// returns nothing.
pub fn forward_first_argument_to_console_sink(
    args: &[u32; 8],
    sink: &mut dyn FnMut(u32),
) {
    sink(args[0]);
}

/// Calls its worker once with the constant 0 and always
/// succeeds.
pub fn run_worker_with_zero_and_succeed(worker: &mut dyn FnMut(u32)) -> bool {
    worker(0);
    true
}

/// Parses one pointer argument; on parse failure the command
/// fails. Otherwise the worker is called with the third
/// argument as subject, the parsed pointer, the constant 0 and
/// the seventh argument, and the worker's result is returned.
pub fn apply_parsed_pointer_with_subject(
    args: &CommandArgs,
    parse_pointer: &mut dyn FnMut(&CommandArgs) -> Option<usize>,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    let result = match parse_pointer(args) {
        Some(value) => value,
        None => return false,
    };
    worker(args.slots[2], result, 0, args.slots[6])
}

/// Parses one pointer argument; on parse failure the command
/// fails. Otherwise a getter worker is called with the third
/// argument (the reference), the parsed pointer, the constant
/// 0 and the result slot, and the worker's result is returned.
pub fn get_value_of_parsed_pointer(
    args: &CommandArgs,
    parse_pointer: &mut dyn FnMut(&CommandArgs) -> Option<usize>,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    let target = match parse_pointer(args) {
        Some(value) => value,
        None => return false,
    };
    worker(args.slots[2], target, 0, result)
}

/// Parses one integer argument; on parse failure the command
/// fails. Otherwise the worker is called with the third
/// argument as subject, the parsed value, the constant 0 and
/// the seventh argument, and the worker's result is returned.
pub fn apply_parsed_integer_with_subject(
    args: &CommandArgs,
    parse_integer: &mut dyn FnMut(&CommandArgs) -> Option<i32>,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    let value = match parse_integer(args) {
        Some(value) => value,
        None => return false,
    };
    worker(args.slots[2], value, 0, args.slots[6])
}

/// Parses one signed-byte argument; on parse failure the
/// command fails. Otherwise the worker is called with the
/// third argument as subject, the parsed byte, the constant 0
/// and the seventh argument, and the worker's result is
/// returned.
pub fn apply_parsed_byte_with_subject(
    args: &CommandArgs,
    parse_byte: &mut dyn FnMut(&CommandArgs) -> Option<i8>,
    worker: &mut dyn FnMut(usize, i8, i32, usize) -> bool,
) -> bool {
    let value = match parse_byte(args) {
        Some(value) => value,
        None => return false,
    };
    worker(args.slots[2], value, 0, args.slots[6])
}

/// Parses one integer argument; on parse failure the command
/// fails. Otherwise the worker is called with the third
/// argument, the parsed value, the constant 0 and the seventh
/// argument, its (void) result is discarded, and the command
/// succeeds.
pub fn call_worker_with_parsed_integer_and_succeed(
    args: &CommandArgs,
    parse_integer: &mut dyn FnMut(&CommandArgs) -> Option<i32>,
    worker: &mut dyn FnMut(usize, i32, i32, usize),
) -> bool {
    let value = match parse_integer(args) {
        Some(value) => value,
        None => return false,
    };
    worker(args.slots[2], value, 0, args.slots[6]);
    true
}

/// Parses one unsigned value, stores 0.0 into the output, and
/// then — only when the reference argument is non-null and a
/// checker object is present — stores 1.0 instead when the
/// checker accepts the parsed value under the given mask. A
/// parse failure fails the command before the output is
/// touched.
pub fn query_flag_into_output(
    args: &CommandArgs,
    parse_unsigned: &mut dyn FnMut(&CommandArgs) -> Option<u32>,
    reference_present: bool,
    checker: Option<&dyn Fn(u32, u32) -> bool>,
    mask: u32,
    output: &mut f64,
) -> bool {
    let value = match parse_unsigned(args) {
        Some(value) => value,
        None => return false,
    };
    *output = 0.0;
    if reference_present {
        if let Some(check) = checker {
            if check(value, mask) {
                *output = 1.0;
            }
        }
    }
    true
}

/// Stores 0.0 into the output, and stores 1.0 instead when the
/// subject argument is non-null, a checker object is present,
/// and the checker accepts the constant value 0 under the
/// given mask. Always succeeds; there is no parse step.
pub fn query_zero_value_flag_into_output(
    subject_present: bool,
    checker: Option<&dyn Fn(u32, u32) -> bool>,
    mask: u32,
    output: &mut f64,
) -> bool {
    *output = 0.0;
    if subject_present {
        if let Some(check) = checker {
            if check(0, mask) {
                *output = 1.0;
            }
        }
    }
    true
}

/// Parses a target pointer and an integer; on parse failure
/// the command fails. When the target is non-null its worker
/// is called with "the integer is greater than zero". Always
/// succeeds after a successful parse.
pub fn set_parsed_target_enabled_from_integer(
    args: &CommandArgs,
    parse_target_and_integer: &mut dyn FnMut(&CommandArgs) -> Option<(usize, i32)>,
    worker: &mut dyn FnMut(usize, bool),
) -> bool {
    let (target, value) = match parse_target_and_integer(args) {
        Some(pair) => pair,
        None => return false,
    };
    if target != 0 {
        worker(target, value > 0);
    }
    true
}

/// Parses a target pointer; on parse failure the command
/// fails. When the target is non-null its worker is called
/// with `true`. Always succeeds after a successful parse.
pub fn enable_parsed_target(
    args: &CommandArgs,
    parse_pointer: &mut dyn FnMut(&CommandArgs) -> Option<usize>,
    worker: &mut dyn FnMut(usize, bool),
) -> bool {
    let target = match parse_pointer(args) {
        Some(value) => value,
        None => return false,
    };
    if target != 0 {
        worker(target, true);
    }
    true
}

/// Parses a reference pointer; on parse failure the command
/// fails. The parsed reference is then handed to the worker
/// unconditionally — the original body performs no null check
/// here. Always succeeds after a successful parse.
pub fn activate_parsed_reference(
    args: &CommandArgs,
    parse_pointer: &mut dyn FnMut(&CommandArgs) -> Option<usize>,
    worker: &mut dyn FnMut(usize),
) -> bool {
    let reference = match parse_pointer(args) {
        Some(value) => value,
        None => return false,
    };
    worker(reference);
    true
}

/// Shared pending-result context written by
/// `store_parsed_pointer_as_pending_result`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PendingResultContext {
    /// The most recently stored result pointer.
    pub result: usize,
    /// Pending flag: 1 once a result has been stored.
    pub pending: u32,
}

/// Parses one pointer argument; on parse failure the command
/// fails. Otherwise the parsed pointer is stored into the
/// shared context and its pending flag is set to 1.
pub fn store_parsed_pointer_as_pending_result(
    args: &CommandArgs,
    parse_pointer: &mut dyn FnMut(&CommandArgs) -> Option<usize>,
    context: &mut PendingResultContext,
) -> bool {
    let result = match parse_pointer(args) {
        Some(value) => value,
        None => return false,
    };
    context.result = result;
    context.pending = 1;
    true
}

/// Parses a target pointer and an unsigned value; on parse
/// failure the command fails. The target's flag worker is then
/// called unconditionally (no null check in the original body)
/// with the given flag bit and "the parsed value is non-zero"
/// in both branches.
pub fn set_target_flag_from_parsed_unsigned(
    args: &CommandArgs,
    parse_target_and_unsigned: &mut dyn FnMut(&CommandArgs) -> Option<(usize, u32)>,
    flag_bit: u32,
    worker: &mut dyn FnMut(usize, u32, bool),
) -> bool {
    let (target, enabled) = match parse_target_and_unsigned(args) {
        Some(pair) => pair,
        None => return false,
    };
    if enabled != 0 {
        worker(target, flag_bit, true);
        return true;
    }
    worker(target, flag_bit, false);
    true
}

/// Parses a target pointer and an integer; on parse failure
/// the command fails. The target's flag worker is then called
/// unconditionally (no null check in the original body) with
/// the given flag bit and "the parsed value is non-zero".
pub fn set_target_flag_from_parsed_integer(
    args: &CommandArgs,
    parse_target_and_integer: &mut dyn FnMut(&CommandArgs) -> Option<(usize, i32)>,
    flag_bit: u32,
    worker: &mut dyn FnMut(usize, u32, bool),
) -> bool {
    let (target, value) = match parse_target_and_integer(args) {
        Some(pair) => pair,
        None => return false,
    };
    if value != 0 {
        worker(target, flag_bit, true);
    } else {
        worker(target, flag_bit, false);
    }
    true
}

/// When the object argument is non-null, the worker is called
/// with the object, two constant zeros and the value argument,
/// and its result is returned. With a null object the command
/// succeeds without calling anything.
pub fn apply_value_to_object_or_succeed(
    object: usize,
    value: u32,
    worker: &mut dyn FnMut(usize, i32, i32, u32) -> bool,
) -> bool {
    if object != 0 {
        return worker(object, 0, 0, value);
    }
    true
}

/// When the subject argument is non-null, the worker is called
/// with the subject, two constant zeros and the output slot,
/// and its result is returned. With a null subject the command
/// succeeds without calling anything.
pub fn forward_subject_to_worker_or_succeed(
    subject: usize,
    output: usize,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    if subject != 0 {
        return worker(subject, 0, 0, output);
    }
    true
}

/// Tree-culling state toggled by `toggle_tree_culling`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TreeCullingState {
    /// Whether trees are currently culled.
    pub enabled: bool,
}

/// Flips the tree-culling state to the negation of its current
/// effective value (the global gate ANDed with the stored
/// flag), then reports the new effective value: the message
/// says trees are NOT CULLED when the re-evaluated effective
/// value is true and CULLED when it is false. Always succeeds.
pub fn toggle_tree_culling(
    state: &mut TreeCullingState,
    global_gate: bool,
    report: &mut dyn FnMut(&str),
) -> bool {
    let effective_before = global_gate && state.enabled;
    state.enabled = !effective_before;
    let effective_after = global_gate && state.enabled;
    if effective_after {
        report("All trees are now NOT CULLED.");
    } else {
        report("All trees are now CULLED.");
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args() -> CommandArgs {
        CommandArgs::new([10, 20, 30, 40, 50, 60, 70, 80])
    }

    #[test]
    fn debug_toggle_flips_only_when_enabled_and_level_high() {
        let mut state = DebugToggleState {
            master_enabled: true,
            level: 2,
            flag: false,
        };
        assert!(toggle_debug_flag_when_ready(&mut state));
        assert!(state.flag);
        state.level = 1;
        assert!(toggle_debug_flag_when_ready(&mut state));
        assert!(state.flag);
        state.level = 3;
        state.master_enabled = false;
        assert!(toggle_debug_flag_when_ready(&mut state));
        assert!(state.flag);
    }

    #[test]
    fn forward_first_argument_only() {
        let mut seen = Vec::new();
        forward_first_argument_to_console_sink(
            &[11, 22, 33, 44, 55, 66, 77, 88],
            &mut |v| seen.push(v),
        );
        assert_eq!(seen, vec![11]);
    }

    #[test]
    fn zero_worker_always_succeeds() {
        let mut seen = Vec::new();
        assert!(run_worker_with_zero_and_succeed(&mut |v| seen.push(v)));
        assert_eq!(seen, vec![0]);
    }

    #[test]
    fn apply_parsed_pointer_parse_failure_short_circuits() {
        let mut calls = 0;
        let ok = apply_parsed_pointer_with_subject(
            &args(),
            &mut |_| None,
            &mut |_, _, _, _| {
                calls += 1;
                true
            },
        );
        assert!(!ok);
        assert_eq!(calls, 0);
    }

    #[test]
    fn apply_parsed_pointer_passes_subject_parsed_zero_and_seventh() {
        let mut seen = Vec::new();
        let ok = apply_parsed_pointer_with_subject(
            &args(),
            &mut |_| Some(99),
            &mut |s, v, z, g| {
                seen.push((s, v, z, g));
                false
            },
        );
        assert!(!ok);
        assert_eq!(seen, vec![(30, 99, 0, 70)]);
    }

    #[test]
    fn get_value_of_parsed_pointer_writes_through_result() {
        let mut result = 0.0;
        let ok = get_value_of_parsed_pointer(
            &args(),
            &mut |_| Some(55),
            &mut |reference, target, zero, out| {
                assert_eq!((reference, target, zero), (30, 55, 0));
                *out = 2.5;
                true
            },
            &mut result,
        );
        assert!(ok);
        assert_eq!(result, 2.5);
    }

    #[test]
    fn apply_parsed_integer_and_byte_shapes() {
        let mut seen_i = Vec::new();
        assert!(apply_parsed_integer_with_subject(
            &args(),
            &mut |_| Some(-7),
            &mut |s, v, z, g| {
                seen_i.push((s, v, z, g));
                true
            },
        ));
        assert_eq!(seen_i, vec![(30, -7, 0, 70)]);
        let mut seen_b = Vec::new();
        assert!(!apply_parsed_byte_with_subject(
            &args(),
            &mut |_| Some(-3i8),
            &mut |s, v, z, g| {
                seen_b.push((s, v, z, g));
                false
            },
        ));
        assert_eq!(seen_b, vec![(30, -3, 0, 70)]);
    }

    #[test]
    fn void_worker_shape_succeeds_after_call() {
        let mut seen = Vec::new();
        assert!(call_worker_with_parsed_integer_and_succeed(
            &args(),
            &mut |_| Some(4),
            &mut |s, v, z, g| seen.push((s, v, z, g)),
        ));
        assert_eq!(seen, vec![(30, 4, 0, 70)]);
    }

    #[test]
    fn query_flag_respects_reference_and_checker_presence() {
        let mut out = 9.0;
        assert!(!query_flag_into_output(
            &args(),
            &mut |_| None,
            true,
            Some(&|_, _| true),
            0x20,
            &mut out,
        ));
        assert_eq!(out, 9.0);
        assert!(query_flag_into_output(
            &args(),
            &mut |_| Some(123),
            false,
            Some(&|_, _| true),
            0x20,
            &mut out,
        ));
        assert_eq!(out, 0.0);
        assert!(query_flag_into_output(
            &args(),
            &mut |_| Some(123),
            true,
            Some(&|v, m| v == 123 && m == 0x20),
            0x20,
            &mut out,
        ));
        assert_eq!(out, 1.0);
        assert!(query_flag_into_output(
            &args(),
            &mut |_| Some(123),
            true,
            None,
            0x20,
            &mut out,
        ));
        assert_eq!(out, 0.0);
    }

    #[test]
    fn query_zero_value_flag_uses_constant_zero() {
        let mut out = 0.0;
        assert!(query_zero_value_flag_into_output(
            true,
            Some(&|v, m| v == 0 && m == 0x20000),
            0x20000,
            &mut out,
        ));
        assert_eq!(out, 1.0);
        assert!(query_zero_value_flag_into_output(
            false,
            Some(&|_, _| true),
            0x20000,
            &mut out,
        ));
        assert_eq!(out, 0.0);
    }

    #[test]
    fn parsed_target_enabled_uses_strictly_positive() {
        let mut seen = Vec::new();
        assert!(set_parsed_target_enabled_from_integer(
            &args(),
            &mut |_| Some((77, 0)),
            &mut |t, e| seen.push((t, e)),
        ));
        assert!(set_parsed_target_enabled_from_integer(
            &args(),
            &mut |_| Some((0, 5)),
            &mut |t, e| seen.push((t, e)),
        ));
        assert!(set_parsed_target_enabled_from_integer(
            &args(),
            &mut |_| Some((77, -2)),
            &mut |t, e| seen.push((t, e)),
        ));
        assert_eq!(seen, vec![(77, false), (77, false)]);
    }

    #[test]
    fn enable_parsed_target_and_activate_reference() {
        let mut seen = Vec::new();
        assert!(enable_parsed_target(
            &args(),
            &mut |_| Some(0),
            &mut |t, e| seen.push((t, e)),
        ));
        assert!(seen.is_empty());
        let mut activated = Vec::new();
        assert!(activate_parsed_reference(
            &args(),
            &mut |_| Some(0),
            &mut |r| activated.push(r),
        ));
        assert_eq!(activated, vec![0]);
    }

    #[test]
    fn pending_result_store_sets_flag() {
        let mut context = PendingResultContext::default();
        assert!(store_parsed_pointer_as_pending_result(
            &args(),
            &mut |_| Some(42),
            &mut context,
        ));
        assert_eq!(context.result, 42);
        assert_eq!(context.pending, 1);
    }

    #[test]
    fn target_flag_shapes_call_unconditionally() {
        let mut seen = Vec::new();
        assert!(set_target_flag_from_parsed_unsigned(
            &args(),
            &mut |_| Some((0, 3)),
            16,
            &mut |t, bit, on| seen.push((t, bit, on)),
        ));
        assert!(set_target_flag_from_parsed_integer(
            &args(),
            &mut |_| Some((9, 0)),
            32,
            &mut |t, bit, on| seen.push((t, bit, on)),
        ));
        assert_eq!(seen, vec![(0, 16, true), (9, 32, false)]);
    }

    #[test]
    fn object_and_subject_forwarders_skip_null() {
        let mut calls = 0;
        assert!(apply_value_to_object_or_succeed(0, 5, &mut |_, _, _, _| {
            calls += 1;
            false
        }));
        assert_eq!(calls, 0);
        assert!(!apply_value_to_object_or_succeed(3, 5, &mut |o, z1, z2, v| {
            assert_eq!((o, z1, z2, v), (3, 0, 0, 5));
            false
        }));
        assert!(forward_subject_to_worker_or_succeed(0, 8, &mut |_, _, _, _| false));
    }

    #[test]
    fn tree_culling_toggle_reports_reevaluated_state() {
        let mut state = TreeCullingState { enabled: true };
        let mut messages = Vec::new();
        assert!(toggle_tree_culling(&mut state, true, &mut |m| {
            messages.push(m.to_string())
        }));
        assert!(!state.enabled);
        assert_eq!(messages, vec!["All trees are now CULLED.".to_string()]);
        let mut gated = TreeCullingState { enabled: false };
        let mut messages2 = Vec::new();
        assert!(toggle_tree_culling(&mut gated, false, &mut |m| {
            messages2.push(m.to_string())
        }));
        assert!(gated.enabled);
        assert_eq!(messages2, vec!["All trees are now CULLED.".to_string()]);
    }
}
