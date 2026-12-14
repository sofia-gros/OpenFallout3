//! The remaining evaluator-driven bodies re-judged from the held rows:
//! each one is a single evaluator call followed by a fully determined
//! follow-up (manager activation, control-flag assembly, field-of-view
//! computation, a guarded recursion, a quest stage listing, and similar),
//! with every object operation behind a seam.

use super::blk52_eval_handlers::{evaluate, out_float, out_form, out_int, out_uint, EvalFrame};
use crate::extract_args::{ExtractContext, ExtractedValue};

/// Three extracted floats (with caller-supplied initial values taken from
/// the current globals) are written into the shared state in x, z, y
/// order; a fourth unsigned output is discarded.
pub fn cmd_00522420(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    state: &mut [f32; 3],
    initials: [f32; 3],
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let first = out_float(&outputs, 0, initials[0]);
    let second = out_float(&outputs, 1, initials[1]);
    let third = out_float(&outputs, 2, initials[2]);
    state[0] = first;
    state[2] = second;
    state[1] = third;
    true
}

/// A present owner is prepared, receives the value under two masks and as
/// a method argument, and is then re-entered while a thread-local depth
/// counter stays below five (incremented around the nested call).
pub fn cmd_0052e560(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    depth: &mut i32,
    prepare: &mut dyn FnMut(usize),
    apply: &mut dyn FnMut(i32, u32),
    method: &mut dyn FnMut(usize, i32),
    recurse: &mut dyn FnMut(usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    if frame.subject != 0 {
        prepare(frame.subject);
        apply(value, 0x2000_0000);
        apply(value, 0x1000_0000);
        method(frame.subject, value);
        if *depth < 5 {
            *depth += 1;
            recurse(frame.subject);
            *depth -= 1;
        }
    }
    true
}

/// One stage of a quest listing: its index, its flags byte, and its item
/// nodes in order (a missing item node ends the stage's item list early).
pub struct QuestStage<'a> {
    pub index: u8,
    pub flags: u8,
    pub items: &'a [Option<QuestItem>],
}

/// One item node of a quest stage.
#[derive(Clone, Copy)]
pub struct QuestItem {
    pub index: u8,
    pub has_data: bool,
}

/// When the thread-local show-stages flag is set, each stage of the
/// extracted quest is formatted and emitted in list order: the stage line
/// is assigned first, then the parenthesised item list is appended when
/// the item list has more than one node. A null stage node ends the walk.
pub fn cmd_0053d9c0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    show_stages: bool,
    stages: Option<&[Option<QuestStage>]>,
    emit: &mut dyn FnMut(&str),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let _quest = out_form(&outputs, 0, 0);
    if show_stages {
        if let Some(stages) = stages {
            let mut text = String::new();
            for node in stages {
                let stage = match node {
                    Some(stage) => stage,
                    None => break,
                };
                text = format!("Stage {}: {} ", stage.index, u8::from(stage.flags != 0));
                if stage.items.len() > 1 {
                    text.push_str(" (");
                    let mut position = 0;
                    loop {
                        let item = match stage.items.get(position) {
                            Some(Some(item)) => *item,
                            _ => break,
                        };
                        text.push_str(&format!(
                            "Item {}: {}",
                            item.index,
                            u8::from(item.has_data)
                        ));
                        if position + 1 < stage.items.len() {
                            text.push_str(", ");
                        }
                        position += 1;
                        if position >= stage.items.len() {
                            break;
                        }
                    }
                    text.push_str(")");
                }
                emit(&text);
            }
        }
    }
    true
}

/// Two unsigned outputs dispatch on the global verbosity level, like the
/// single-value variant: above one an event routine fires with both
/// values, otherwise a direct routine runs.
pub fn cmd_0053ff90(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    level: u32,
    event_context: usize,
    on_event: &mut dyn FnMut(usize, i32, usize, u32, u32),
    on_direct: &mut dyn FnMut(usize, u32, u32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let first = out_uint(&outputs, 0, 0);
    let second = out_uint(&outputs, 1, 0);
    if level > 1 {
        on_event(event_context, 0x11df, frame.subject, first, second);
        return true;
    }
    on_direct(frame.subject, first, second);
    true
}

/// A player field records whether the extracted integer is positive.
pub fn cmd_005249b0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    store: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    store(player, value > 0);
    true
}

/// The four extracted floats are otherwise unused: when the subject has
/// an underlying object, the manager is activated for it with two calls
/// and its active flag is set. The duration output starts at fifteen.
pub fn cmd_005206a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    manager: usize,
    active: &mut i32,
    probe: &mut dyn FnMut(usize) -> usize,
    begin: &mut dyn FnMut(usize, usize),
    begin_second: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    if frame.subject != 0 && probe(frame.subject) != 0 {
        begin(manager, frame.subject);
        begin_second(manager, frame.subject);
        *active = 1;
    }
    true
}

/// The mirror image: the manager is reset for the subject and its active
/// flag is cleared. The first extracted float starts at fifteen.
pub fn cmd_00520740(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    manager: usize,
    active: &mut i32,
    probe: &mut dyn FnMut(usize) -> usize,
    reset: &mut dyn FnMut(usize, i32, i32, i32),
    finish: &mut dyn FnMut(usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    if frame.subject != 0 && probe(frame.subject) != 0 {
        reset(manager, 0, 0, 0);
        finish(manager);
        *active = 0;
    }
    true
}

/// Four floats with defaults (500, 0.1, 0.05, and a discarded fourth) go
/// to the float settings object.
pub fn cmd_005207e0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    apply: &mut dyn FnMut(f32, f32, f32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let first = out_float(&outputs, 0, 500.0);
    let second = out_float(&outputs, 1, 0.1);
    let third = out_float(&outputs, 2, 0.05);
    apply(first, second, third);
    true
}

/// The result is zeroed after extraction; the cast subject receives the
/// two unsigned values when the cast succeeds and the first is non-zero.
pub fn cmd_00525bc0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    cast: &mut dyn FnMut(usize) -> usize,
    method: &mut dyn FnMut(usize, u32, u32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let first = out_uint(&outputs, 0, 0);
    let second = out_uint(&outputs, 1, 0);
    *frame.result = 0.0;
    let object = cast(frame.subject);
    if object != 0 && first != 0 {
        method(object, first, second);
    }
    true
}

/// The result is zeroed before extraction. A zero second value falls back
/// to the player object's stored fallback before the worker runs.
pub fn cmd_0052b250(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player_fallback: i32,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64),
) -> bool {
    *frame.result = 0.0;
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let parsed = out_int(&outputs, 0, 0);
    let mut fallback = out_int(&outputs, 1, 0);
    if fallback == 0 {
        fallback = player_fallback;
    }
    worker(frame.subject, parsed, fallback, frame.result);
    true
}

/// The subject is cast first; the evaluator runs only for a successful
/// cast, and a failed extraction then fails the command. A console print
/// of the cast object's query result follows when the console flag is
/// set (the original dereferences the cast result there, so a null cast
/// with the flag set is outside defined behaviour; zero stands in).
pub fn cmd_0052aa40(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    console: bool,
    cast: &mut dyn FnMut(usize) -> usize,
    query: &mut dyn FnMut(usize) -> i32,
    print: &mut dyn FnMut(i32),
) -> bool {
    let actor = cast(frame.subject);
    if actor != 0 {
        let mut outputs = Vec::new();
        if !evaluate(frame, context, &mut outputs) {
            return false;
        }
    }
    if console {
        // 原典 FUN_0052aa40 (f3blk_00520000_o2.cpp:50149) はコンソール
        // 出力時に actor を無条件に逆参照する (actor->FUN_006f57f0())。
        // actor が null の場合は原典では未定義動作/クラッシュとなる
        // 経路のため、ここでは原典バグとして扱い 0 を出力する
        // (意図的な逸脱。再調査 2026-12-14 で明示)。
        let value = if actor != 0 { query(actor) } else { 0 };
        print(value);
    }
    true
}

/// Field of view: both extracted floats are clamped against the global
/// maximum (a value not below the maximum becomes the maximum; a zero
/// below it becomes 75), converted so non-positive values become
/// reciprocals, then fanned out to the manager, the shader manager, two
/// player fields, and two globals, in that order.
pub fn cmd_005338c0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    max_fov: f32,
    manager: usize,
    apply_manager: &mut dyn FnMut(usize, f32, i32, i32, i32),
    apply_shader: &mut dyn FnMut(f32),
    player_fields: &mut [f32; 2],
    globals: &mut [f32; 2],
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let mut value = out_float(&outputs, 0, 0.0);
    let mut zoom = out_float(&outputs, 1, 0.0);
    if !(max_fov > value) {
        value = max_fov;
    } else if value == 0.0 {
        value = 75.0;
    }
    if !(max_fov > zoom) {
        zoom = max_fov;
    } else if zoom == 0.0 {
        zoom = 75.0;
    }
    let fov = if value > 0.0 { value } else { 1.0 / -value };
    let ratio = if zoom > 0.0 { zoom } else { 1.0 / -zoom };
    apply_manager(manager, fov, 0, 0, 0);
    apply_shader(fov);
    player_fields[0] = fov;
    player_fields[1] = ratio;
    globals[1] = ratio;
    globals[0] = fov;
    true
}

/// Every object in the global list that reports itself active receives
/// the extracted value, in list order.
pub fn cmd_00531a10(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    objects: &[usize],
    is_active: &mut dyn FnMut(usize) -> bool,
    apply: &mut dyn FnMut(usize, i32, f32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    for &object in objects {
        if object != 0 && is_active(object) {
            apply(object, value, 0.0);
        }
    }
    true
}

/// Seven control toggles (each starting at one) assemble into a flag
/// word — in the order 1, 4, 8, 0x10, 2, 0x20, 0x40 — and the player
/// controls are set with the given enable value.
fn control_flags(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    enable: i32,
    player: usize,
    apply: &mut dyn FnMut(usize, i32, u32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let bits = [
        out_uint(&outputs, 0, 1),
        out_uint(&outputs, 1, 1),
        out_uint(&outputs, 2, 1),
        out_uint(&outputs, 3, 1),
        out_uint(&outputs, 4, 1),
        out_uint(&outputs, 5, 1),
        out_uint(&outputs, 6, 1),
    ];
    let masks = [1u32, 4, 8, 0x10, 2, 0x20, 0x40];
    let mut flags = 0u32;
    for (bit, mask) in bits.iter().zip(masks.iter()) {
        if *bit != 0 {
            flags |= mask;
        }
    }
    apply(player, enable, flags);
    true
}

pub fn cmd_00527870(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    apply: &mut dyn FnMut(usize, i32, u32),
) -> bool {
    control_flags(frame, context, 0, player, apply)
}

/// The same assembly with different starting values (the last four
/// toggles start at zero) and enabling instead of disabling.
pub fn cmd_00527950(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    apply: &mut dyn FnMut(usize, i32, u32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let initials = [1u32, 1, 1, 0, 0, 0, 0];
    let masks = [1u32, 4, 8, 0x10, 2, 0x20, 0x40];
    let mut flags = 0u32;
    for index in 0..7 {
        if out_uint(&outputs, index, initials[index]) != 0 {
            flags |= masks[index];
        }
    }
    apply(player, 1, flags);
    true
}

/// When the owner's first flag bit is set, its stored state is compared
/// against the desired value: the owner is told false when they already
/// match and true when they differ.
pub fn cmd_0052f700(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    owner_flags: u8,
    owner_base: usize,
    lookup: &mut dyn FnMut(usize) -> Option<u8>,
    apply: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    if owner_flags & 1 != 0 {
        let desired = value != 0;
        let existing = match lookup(owner_base) {
            Some(state_flags) => state_flags & 1 != 0,
            None => false,
        };
        if existing == desired {
            apply(frame.subject, false);
            return true;
        }
        apply(frame.subject, true);
    }
    true
}

/// A checked actor's setter receives whether the value is positive.
pub fn cmd_0052fa80(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    check: &mut dyn FnMut(usize) -> bool,
    set: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    if frame.subject != 0 && check(frame.subject) {
        set(frame.subject, value > 0);
    }
    true
}

/// A present target is handed to the subject when the subject reports
/// itself as an actor.
pub fn cmd_0052cb90(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    is_actor: &mut dyn FnMut(usize) -> bool,
    apply: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let target = out_form(&outputs, 0, 0);
    if target != 0 && is_actor(frame.subject) {
        apply(frame.subject, target);
    }
    true
}

/// The subject's method receives the extracted unsigned value. The value
/// local is originally uninitialized, so an uncompiled script reads
/// indeterminate data in the original; zero stands in for that case.
pub fn cmd_0052e1f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    method: &mut dyn FnMut(usize, u32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, 0);
    method(frame.subject, value);
    true
}

/// Two water forms are validated by kind: each invalid one is reported
/// (with its own message) and cleared; a surviving pair is remapped.
pub fn cmd_00530900(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    kind_of: &mut dyn FnMut(usize) -> u8,
    report: &mut dyn FnMut(&str),
    remap: &mut dyn FnMut(usize, usize),
) -> bool {
    *frame.result = 0.0;
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let mut water = out_form(&outputs, 0, 0);
    let mut target = out_form(&outputs, 1, 0);
    if water == 0 || kind_of(water) != 0x4e {
        report("Invalid water type for water to be remapped.");
        water = 0;
    }
    if target == 0 || kind_of(target) != 0x4e {
        report("Invalid water type for water to remap to.");
        target = 0;
    }
    if water != 0 && target != 0 {
        remap(water, target);
    }
    true
}

/// A long virtual-call chain: the sequence's state must differ from
/// four, the actor's controller is reset, and when the actor's cell
/// passes both manager checks the sequence is attached through the
/// controller with the actor's other object.
pub fn cmd_005233d0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    manager: usize,
    sequence_state: &mut dyn FnMut(usize) -> i32,
    controller_of: &mut dyn FnMut(usize) -> usize,
    other_of: &mut dyn FnMut(usize) -> usize,
    cell_of: &mut dyn FnMut(usize) -> usize,
    reset: &mut dyn FnMut(usize),
    manager_check: &mut dyn FnMut(usize, usize, i32) -> bool,
    attach: &mut dyn FnMut(usize, usize, i32, usize, f32, i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_form(&outputs, 0, 0);
    if frame.subject != 0 && value != 0 && sequence_state(value) != 4 {
        let controller = controller_of(frame.subject);
        let other = other_of(frame.subject);
        reset(controller);
        let cell = cell_of(frame.subject);
        if cell != 0
            && manager_check(manager, cell, 1)
            && manager_check(manager, cell, 0)
        {
            attach(controller, value, 0, other, 1.0, 0);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::blk52_eval_handlers::EvalFrame;
    use super::*;
    use crate::extract_args::{ParameterDescriptor, ResolvedReference};

    fn make_type_table() -> Vec<crate::extract_args::ParameterTypeInfo> {
        let mut table = vec![crate::extract_args::ParameterTypeInfo::default(); 4];
        table[3].is_reference = true;
        table
    }

    fn context(compiled: bool) -> ExtractContext<'static> {
        ExtractContext {
            type_table: Box::leak(Box::new(make_type_table())),
            script_compiled: compiled,
            resolve_reference: Box::leak(Box::new(|_| {
                Some(ResolvedReference {
                    form: 0xBBBB,
                    form_type: 0,
                    is_reference: true,
                })
            })),
            is_reference_form_type: Box::leak(Box::new(|_| true)),
            cast_form: Box::leak(Box::new(|pointer, _| pointer)),
            book_enchantment: Box::leak(Box::new(|_| 0)),
            parse_number: Box::leak(Box::new(|data: &[u8], offset: &mut usize| {
                let bytes: [u8; 4] = data[*offset..*offset + 4].try_into().ok()?;
                *offset += 4;
                Some(f64::from(i32::from_le_bytes(bytes)))
            })),
            report_bad_type: Box::leak(Box::new(|_| {})),
        }
    }

    fn frame<'a>(
        parameters: Option<&'a [ParameterDescriptor]>,
        data: &'a [u8],
        offset: &'a mut usize,
        result: &'a mut f64,
    ) -> EvalFrame<'a> {
        EvalFrame {
            parameters,
            data,
            offset,
            subject: 0x1111,
            container: 0x2222,
            result,
            result_addr: 0x7777,
        }
    }

    fn int_data(values: &[i32]) -> Vec<u8> {
        let mut data = vec![values.len() as u8, 0];
        for value in values {
            data.extend_from_slice(&value.to_le_bytes());
        }
        data
    }

    fn int_params(count: usize) -> Vec<ParameterDescriptor> {
        vec![ParameterDescriptor { parameter_type: 1 }; count]
    }

    #[test]
    fn control_flags_disable_all() {
        let params = int_params(7);
        let data = int_data(&[0, 0, 0, 0, 0, 0, 0]);
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(true);
        let mut seen = Vec::new();
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_00527870(&mut f, &mut ctx, 0x9999, &mut |p, e, fl| {
            seen.push((p, e, fl));
        });
        assert!(ok);
        assert_eq!(seen, vec![(0x9999, 0, 0)]);
    }

    #[test]
    fn control_flags_defaults_when_uncompiled() {
        let params = int_params(7);
        let data = int_data(&[0, 0, 0, 0, 0, 0, 0]);
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(false);
        let mut seen = Vec::new();
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_00527950(&mut f, &mut ctx, 0x9999, &mut |p, e, fl| {
            seen.push((p, e, fl));
        });
        assert!(ok);
        assert_eq!(seen, vec![(0x9999, 1, 1 | 4 | 8)]);
    }

    #[test]
    fn fov_clamps_to_max() {
        let params = [
            ParameterDescriptor { parameter_type: 2 },
            ParameterDescriptor { parameter_type: 2 },
        ];
        let data = int_data(&[200, 90]);
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(true);
        let mut fields = [0.0f32; 2];
        let mut globals = [0.0f32; 2];
        let mut manager_seen = Vec::new();
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_005338c0(
            &mut f,
            &mut ctx,
            120.0,
            0x5555,
            &mut |m, v, a, b, c| manager_seen.push((m, v, a, b, c)),
            &mut |_| {},
            &mut fields,
            &mut globals,
        );
        assert!(ok);
        assert_eq!(manager_seen, vec![(0x5555, 120.0, 0, 0, 0)]);
        assert_eq!(fields, [120.0, 90.0]);
        assert_eq!(globals, [120.0, 90.0]);
    }

    #[test]
    fn quest_listing_formats_stages() {
        let params = [ParameterDescriptor { parameter_type: 3 }];
        let data = vec![1, 0, b'r', 5, 0];
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(true);
        let items = [
            Some(QuestItem {
                index: 1,
                has_data: true,
            }),
            Some(QuestItem {
                index: 2,
                has_data: false,
            }),
        ];
        let stages = [Some(QuestStage {
            index: 3,
            flags: 1,
            items: &items,
        })];
        let mut emitted = Vec::new();
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_0053d9c0(&mut f, &mut ctx, true, Some(&stages), &mut |text| {
            emitted.push(text.to_string());
        });
        assert!(ok);
        assert_eq!(emitted, vec!["Stage 3: 1  (Item 1: 1, Item 2: 0)".to_string()]);
    }

    #[test]
    fn water_remap_reports_invalid() {
        let params = [ParameterDescriptor { parameter_type: 3 }, ParameterDescriptor { parameter_type: 3 }];
        let data = vec![2, 0, b'r', 5, 0, b'r', 6, 0];
        let mut offset = 0;
        let mut result = 9.0;
        let mut ctx = context(true);
        let mut reports = Vec::new();
        let mut remapped = Vec::new();
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_00530900(
            &mut f,
            &mut ctx,
            &mut |_| 0x10,
            &mut |message| reports.push(message.to_string()),
            &mut |a, b| remapped.push((a, b)),
        );
        assert!(ok);
        assert_eq!(reports.len(), 2);
        assert!(remapped.is_empty());
        assert_eq!(result, 0.0);
    }

    #[test]
    fn guarded_recursion_counts_depth() {
        let params = int_params(1);
        let data = int_data(&[7]);
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(true);
        let mut depth = 4;
        let order = std::cell::RefCell::new(Vec::new());
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_0052e560(
            &mut f,
            &mut ctx,
            &mut depth,
            &mut |_| order.borrow_mut().push("prepare"),
            &mut |_, _| order.borrow_mut().push("apply"),
            &mut |_, _| order.borrow_mut().push("method"),
            &mut |_| order.borrow_mut().push("recurse"),
        );
        assert!(ok);
        assert_eq!(
            order.into_inner(),
            vec!["prepare", "apply", "apply", "method", "recurse"]
        );
        assert_eq!(depth, 4);
    }
}
