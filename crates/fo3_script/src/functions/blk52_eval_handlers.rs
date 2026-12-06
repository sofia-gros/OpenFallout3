//! Command handlers that call the shared argument evaluator for real and
//! then apply their extracted value: a worker call, a global store, or a
//! gated query. Each function preserves its body's evaluation order: the
//! evaluator runs first (unless the body says otherwise), its result gates
//! the rest exactly where the body gates it, and output locals keep their
//! initial values when an uncompiled script produces no output.

use crate::extract_args::{
    extract_arguments, ExtractContext, ExtractedValue, ParameterDescriptor,
};

/// Everything a command handler needs for one invocation.
pub struct EvalFrame<'a> {
    pub parameters: Option<&'a [ParameterDescriptor]>,
    pub data: &'a [u8],
    pub offset: &'a mut usize,
    pub subject: usize,
    pub container: usize,
    pub result: &'a mut f64,
    pub result_addr: usize,
}

pub(crate) fn evaluate(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    outputs: &mut Vec<ExtractedValue>,
) -> bool {
    extract_arguments(
        frame.parameters,
        frame.data,
        &mut *frame.offset,
        context,
        outputs,
    )
}

pub(crate) fn out_int(outputs: &[ExtractedValue], index: usize, initial: i32) -> i32 {
    match outputs.get(index) {
        Some(ExtractedValue::Integer(value)) => *value,
        Some(ExtractedValue::Byte(value)) => i32::from(*value),
        _ => initial,
    }
}

pub(crate) fn out_uint(outputs: &[ExtractedValue], index: usize, initial: u32) -> u32 {
    match outputs.get(index) {
        Some(ExtractedValue::Integer(value)) => *value as u32,
        Some(ExtractedValue::Byte(value)) => u32::from(*value as u8),
        _ => initial,
    }
}

pub(crate) fn out_byte_signed(outputs: &[ExtractedValue], index: usize, initial: i8) -> i8 {
    match outputs.get(index) {
        Some(ExtractedValue::Byte(value)) => *value as i8,
        Some(ExtractedValue::Integer(value)) => *value as i8,
        _ => initial,
    }
}

pub(crate) fn out_byte_unsigned(outputs: &[ExtractedValue], index: usize, initial: u8) -> u8 {
    match outputs.get(index) {
        Some(ExtractedValue::Byte(value)) => *value as u8,
        Some(ExtractedValue::Integer(value)) => *value as u8,
        _ => initial,
    }
}

pub(crate) fn out_float(outputs: &[ExtractedValue], index: usize, initial: f32) -> f32 {
    match outputs.get(index) {
        Some(ExtractedValue::Float(value)) => *value,
        _ => initial,
    }
}

pub(crate) fn out_form(outputs: &[ExtractedValue], index: usize, initial: usize) -> usize {
    match outputs.get(index) {
        Some(ExtractedValue::Form(value)) => *value,
        _ => initial,
    }
}

pub(crate) fn out_text(outputs: &[ExtractedValue], index: usize) -> Vec<u8> {
    match outputs.get(index) {
        Some(ExtractedValue::Text(value)) => value.clone(),
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// Integer output, then a boolean worker on the subject with the result
// address: worker(subject, value, 0, result_addr).
// ---------------------------------------------------------------------------

fn int_worker_addr(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    initial: i32,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, initial);
    worker(frame.subject, value, 0, frame.result_addr)
}

pub fn cmd_00528fa0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    int_worker_addr(frame, context, 0, worker)
}

pub fn cmd_0052d4e0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    int_worker_addr(frame, context, 0, worker)
}

pub fn cmd_0052fd70(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    int_worker_addr(frame, context, 0, worker)
}

pub fn cmd_0052ef10(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    int_worker_addr(frame, context, -1, worker)
}

// ---------------------------------------------------------------------------
// Integer output, then a boolean worker writing through the numeric result:
// worker(subject, value, 0, result).
// ---------------------------------------------------------------------------

fn int_worker_result(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    worker(frame.subject, value, 0, frame.result)
}

pub fn cmd_00522240(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_00525660(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_00526020(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_00529ef0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

/// The worker's first argument is the null object here, not the subject.
pub fn cmd_00523a90(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    worker(0, value, 0, frame.result)
}

/// The worker runs on the global player character instead of the subject.
pub fn cmd_005257a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    worker(player, value, 0, frame.result)
}

// ---------------------------------------------------------------------------
// Form output, then a boolean worker: worker(subject, form, 0, ...).
// ---------------------------------------------------------------------------

fn form_worker_addr(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    worker(frame.subject, form, 0, frame.result_addr)
}

pub fn cmd_00529e30(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

pub fn cmd_0052f660(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

pub fn cmd_00525540(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

pub fn cmd_005252e0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

pub fn cmd_00525920(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

fn form_worker_result(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    worker(frame.subject, form, 0, frame.result)
}

pub fn cmd_0052da70(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    form_worker_result(frame, context, worker)
}

pub fn cmd_0052fdd0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    form_worker_result(frame, context, worker)
}

pub fn cmd_00524d10(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    form_worker_result(frame, context, worker)
}

/// The worker runs only when both the subject and the form are non-null;
/// otherwise the command still succeeds.
fn form_worker_guarded(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    if frame.subject != 0 && form != 0 {
        return worker(frame.subject, form, 0, frame.result_addr);
    }
    true
}

pub fn cmd_00527b10(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_guarded(frame, context, worker)
}

pub fn cmd_00528be0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_guarded(frame, context, worker)
}

pub fn cmd_0052e770(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    if frame.subject != 0 && form != 0 {
        return worker(frame.subject, form, 0, frame.result);
    }
    true
}

/// Only the subject guards the worker here.
pub fn cmd_00527da0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    if frame.subject != 0 {
        return worker(frame.subject, form, 0, frame.result_addr);
    }
    true
}

/// The worker runs on the global player character instead of the subject.
pub fn cmd_00525800(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    worker(player, form, 0, frame.result_addr)
}

/// A void worker on the subject, then success.
pub fn cmd_00529540(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    worker(frame.subject, form, 0, frame.result_addr);
    true
}

// ---------------------------------------------------------------------------
// Unsigned output, then a boolean worker on the subject.
// ---------------------------------------------------------------------------

fn uint_worker_addr(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    first: Option<usize>,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, 0);
    worker(first.unwrap_or(frame.subject), value, 0, frame.result_addr)
}

pub fn cmd_0052c650(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    uint_worker_addr(frame, context, None, worker)
}

pub fn cmd_0052fc40(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    uint_worker_addr(frame, context, None, worker)
}

pub fn cmd_00524950(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    uint_worker_addr(frame, context, None, worker)
}

pub fn cmd_00525600(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    uint_worker_addr(frame, context, None, worker)
}

pub fn cmd_005261f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    uint_worker_addr(frame, context, None, worker)
}

pub fn cmd_00524d90(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    uint_worker_addr(frame, context, Some(0), worker)
}

// ---------------------------------------------------------------------------
// Byte outputs. The signed variants read an originally uninitialized local
// when an uncompiled script produces no output; that read is indeterminate
// in the original, so zero stands in for it here.
// ---------------------------------------------------------------------------

pub fn cmd_005228b0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_byte_signed(&outputs, 0, 0);
    worker(frame.subject, i32::from(value), 0, frame.result_addr)
}

pub fn cmd_00522af0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_byte_signed(&outputs, 0, 0);
    worker(frame.subject, i32::from(value), 0, frame.result_addr)
}

pub fn cmd_00522a30(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_byte_signed(&outputs, 0, 0);
    worker(frame.subject, i32::from(value), 0, frame.result)
}

pub fn cmd_0052e3c0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_byte_unsigned(&outputs, 0, 0);
    worker(frame.subject, i32::from(value), 0, frame.result)
}

// ---------------------------------------------------------------------------
// Global stores and manager calls.
// ---------------------------------------------------------------------------

/// The extracted integer becomes a global boolean flag.
fn int_store_global_bool(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    flag: &mut bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    *flag = value != 0;
    true
}

pub fn cmd_00520e40(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    flag: &mut bool,
) -> bool {
    int_store_global_bool(frame, context, flag)
}

pub fn cmd_00520df0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    flag: &mut bool,
) -> bool {
    int_store_global_bool(frame, context, flag)
}

/// Only values that fit in sixteen bits are stored, and only then does the
/// command succeed.
fn uint_store_global_u16(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    global: &mut u16,
) -> bool {
    let mut outputs = Vec::new();
    if evaluate(frame, context, &mut outputs) {
        let value = out_uint(&outputs, 0, 0);
        if value <= 65535 {
            *global = value as u16;
            return true;
        }
    }
    false
}

pub fn cmd_00530500(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    global: &mut u16,
) -> bool {
    uint_store_global_u16(frame, context, global)
}

pub fn cmd_005304a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    global: &mut u16,
) -> bool {
    uint_store_global_u16(frame, context, global)
}

/// The extracted float becomes a global float.
pub fn cmd_005208f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    global: &mut f32,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    *global = out_float(&outputs, 0, 0.0);
    true
}

/// Zero clears the global flag, one sets it, anything else leaves it.
pub fn cmd_0052d800(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    flag: &mut bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, -1);
    if value == 0 {
        *flag = false;
    } else if value == 1 {
        *flag = true;
    }
    true
}

/// The extracted integer is stored in a global and printed.
pub fn cmd_00530660(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    global: &mut i32,
    print: &mut dyn FnMut(i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    *global = value;
    print(value);
    true
}

/// The extracted float is printed.
pub fn cmd_00523910(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    print: &mut dyn FnMut(f32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_float(&outputs, 0, 0.0);
    print(value);
    true
}

/// A manager method on the global player object receives the value.
pub fn cmd_00526640(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    manager: usize,
    method: &mut dyn FnMut(usize, i32, i32, i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    method(manager, value, 1, 0);
    true
}

/// A manager method receives the extracted form.
pub fn cmd_0052bf20(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    manager: usize,
    method: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    method(manager, form);
    true
}

/// A player method receives whether the extracted integer is non-zero.
fn player_method_bool(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    method: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    method(player, value != 0);
    true
}

pub fn cmd_0052f5a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    method: &mut dyn FnMut(usize, bool),
) -> bool {
    player_method_bool(frame, context, player, method)
}

pub fn cmd_0052f600(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    method: &mut dyn FnMut(usize, bool),
) -> bool {
    player_method_bool(frame, context, player, method)
}

/// A player method receives the extracted integer itself.
pub fn cmd_0052c9a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    method: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    method(player, value);
    true
}

/// A virtual call on the player object receives the extracted form.
pub fn cmd_0052c940(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    call: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    call(player, form);
    true
}

/// Both global flags mirror whether the extracted form is non-null.
pub fn cmd_0052c470(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    flags: &mut [bool; 2],
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    let present = form != 0;
    flags[0] = present;
    flags[1] = present;
    true
}

// ---------------------------------------------------------------------------
// The evaluator's result is deliberately ignored by these bodies: the local
// keeps its initial value on failure and the follow-up call always runs.
// ---------------------------------------------------------------------------

fn int_default_worker(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    last: i32,
    worker: &mut dyn FnMut(i32, i32, i32),
) -> bool {
    let mut outputs = Vec::new();
    let _ = evaluate(frame, context, &mut outputs);
    let value = out_int(&outputs, 0, 3);
    worker(0, value - 1, last);
    true
}

pub fn cmd_0052d490(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(i32, i32, i32),
) -> bool {
    int_default_worker(frame, context, 1, worker)
}

pub fn cmd_0052d440(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(i32, i32, i32),
) -> bool {
    int_default_worker(frame, context, 0, worker)
}

/// The extracted form (or null) is handed to a worker unconditionally.
pub fn cmd_0052f360(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut outputs = Vec::new();
    let _ = evaluate(frame, context, &mut outputs);
    let form = out_form(&outputs, 0, 0);
    worker(form, 0);
    true
}

/// The text output is extracted and discarded; the command always succeeds.
pub fn cmd_00523760(frame: &mut EvalFrame, context: &mut ExtractContext) -> bool {
    let mut outputs = Vec::new();
    let _ = evaluate(frame, context, &mut outputs);
    let _text = out_text(&outputs, 0);
    true
}

// ---------------------------------------------------------------------------
// Numeric results written through the result slot.
// ---------------------------------------------------------------------------

pub fn cmd_005302a0(frame: &mut EvalFrame, context: &mut ExtractContext) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_float(&outputs, 0, 0.0);
    *frame.result = f64::from(value.abs());
    true
}

pub fn cmd_005301a0(frame: &mut EvalFrame, context: &mut ExtractContext) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_float(&outputs, 0, 0.0);
    *frame.result = f64::from(value.sqrt());
    true
}

/// With the inverse flag the value is treated as a tangent and converted to
/// degrees; otherwise it is treated as degrees and its tangent is stored.
pub fn cmd_00530100(frame: &mut EvalFrame, context: &mut ExtractContext) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_float(&outputs, 0, 0.0);
    let inverse = out_int(&outputs, 1, 0);
    if inverse != 0 {
        let radians = f64::from(value).atan() as f32;
        *frame.result = f64::from(radians) * 57.295_776_367_187_5;
    } else {
        let radians = (f64::from(value) * 0.017_453_292_384_743_69) as f32;
        let tangent = f64::from(radians).tan() as f32;
        *frame.result = f64::from(tangent);
    }
    true
}

/// The evaluator's own result is the command's result.
pub fn cmd_0052c270(frame: &mut EvalFrame, context: &mut ExtractContext) -> bool {
    let mut outputs = Vec::new();
    evaluate(frame, context, &mut outputs)
}

// ---------------------------------------------------------------------------
// Method calls on the extracted form itself.
// ---------------------------------------------------------------------------

/// The form's method runs only when the form is non-null.
fn form_method_guarded(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    method: &mut dyn FnMut(usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    if form != 0 {
        method(form);
    }
    true
}

pub fn cmd_0052f030(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    method: &mut dyn FnMut(usize),
) -> bool {
    form_method_guarded(frame, context, method)
}

/// The form's method receives fixed integer arguments when non-null.
fn form_method_args_guarded(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    args: (i32, i32),
    method: &mut dyn FnMut(usize, i32, i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    if form != 0 {
        method(form, args.0, args.1);
    }
    true
}

pub fn cmd_0052b620(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    method: &mut dyn FnMut(usize, i32, i32),
) -> bool {
    form_method_args_guarded(frame, context, (-1, 0), method)
}

pub fn cmd_00525000(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    method: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    if form != 0 {
        method(form, 1);
    }
    true
}

pub fn cmd_00525050(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    method: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    if form != 0 {
        method(form, false);
    }
    true
}

/// The method runs on whatever the evaluator produced, null included.
pub fn cmd_0052e9d0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    method: &mut dyn FnMut(usize, i32, i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    method(form, 16, 0);
    true
}

/// Two extracted forms go to one worker.
pub fn cmd_0052b6a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let first = out_form(&outputs, 0, 0);
    let second = out_form(&outputs, 1, 0);
    worker(first, second);
    true
}

/// A void worker receives whether the extracted integer is positive.
pub fn cmd_0052e080(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    worker(frame.subject, value > 0);
    true
}

/// A void worker receives the value and two fixed arguments.
pub fn cmd_0052e480(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(i32, f32, i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    worker(value, 0.0, 0);
    true
}

// ---------------------------------------------------------------------------
// The success-pattern pair: the worker runs only on evaluator success, and
// the command reports the evaluator's success.
// ---------------------------------------------------------------------------

fn int_success_worker(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    args: (i32, i32, i32),
    worker: &mut dyn FnMut(i32, i32, i32, i32),
) -> bool {
    let mut outputs = Vec::new();
    let mut success = true;
    if !evaluate(frame, context, &mut outputs) {
        success = false;
    } else {
        let value = out_int(&outputs, 0, 0);
        worker(args.0, value, args.1, args.2);
    }
    success
}

pub fn cmd_0052d2a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(i32, i32, i32, i32),
) -> bool {
    int_success_worker(frame, context, (0, 0, 1), worker)
}

pub fn cmd_0052d3e0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(i32, i32, i32, i32),
) -> bool {
    int_success_worker(frame, context, (1, 1, 1), worker)
}

/// Two integers; the second starts at one, and the worker's last argument
/// compares it against the success flag (still true when the worker runs).
pub fn cmd_0052d360(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(i32, i32, i32, bool),
) -> bool {
    let mut outputs = Vec::new();
    let mut result = true;
    let mode_initial = i32::from(result);
    if !evaluate(frame, context, &mut outputs) {
        result = false;
    } else {
        let value = out_int(&outputs, 0, 0);
        let mode = out_int(&outputs, 1, mode_initial);
        worker(i32::from(result), value, 0, mode == i32::from(result));
    }
    result
}

// ---------------------------------------------------------------------------
// Gated queries: the result starts at zero and becomes one when the event
// object's membership predicate accepts the extracted key under a mask.
// The evaluator receives the frame's subject and container; the gated
// object is the separate events argument.
// ---------------------------------------------------------------------------

fn gate_int(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    mask: u32,
    require_subject: bool,
    has: &mut dyn FnMut(usize, i32, u32) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    *frame.result = 0.0;
    if (!require_subject || frame.subject != 0) && events != 0 && has(events, value, mask) {
        *frame.result = 1.0;
    }
    true
}

pub fn cmd_00527230(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, i32, u32) -> bool,
) -> bool {
    gate_int(frame, context, events, 16, true, has)
}

pub fn cmd_00526d30(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, i32, u32) -> bool,
) -> bool {
    gate_int(frame, context, events, 1, true, has)
}

pub fn cmd_00526f30(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, i32, u32) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, 0);
    *frame.result = 0.0;
    if frame.subject != 0 && events != 0 && has(events, value as i32, 4) {
        *frame.result = 1.0;
    }
    true
}

pub fn cmd_005277f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, i32, u32) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, 0);
    *frame.result = 0.0;
    if frame.subject != 0 && events != 0 && has(events, value as i32, 0x4000_0000) {
        *frame.result = 1.0;
    }
    true
}

fn gate_form(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    mask: u32,
    has: &mut dyn FnMut(usize, usize, u32) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    *frame.result = 0.0;
    if frame.subject != 0 && events != 0 && has(events, form, mask) {
        *frame.result = 1.0;
    }
    true
}

pub fn cmd_00526eb0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, usize, u32) -> bool,
) -> bool {
    gate_form(frame, context, events, 8, has)
}

pub fn cmd_005276f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, usize, u32) -> bool,
) -> bool {
    gate_form(frame, context, events, 0x1000_0000, has)
}

pub fn cmd_005274f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, usize, u32) -> bool,
) -> bool {
    gate_form(frame, context, events, 0x400, has)
}

/// The extracted form is reinterpreted as an integer key here.
pub fn cmd_00527570(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, i32, u32) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    *frame.result = 0.0;
    if frame.subject != 0 && events != 0 && has(events, form as i32, 2048) {
        *frame.result = 1.0;
    }
    true
}

/// The result is zeroed before the evaluator runs; the predicate is then
/// called with a literal zero key under its mask, whatever was extracted.
pub fn cmd_00527130(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, i32, u32) -> bool,
) -> bool {
    *frame.result = 0.0;
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let _flags = out_int(&outputs, 0, i32::MIN);
    *frame.result = 0.0;
    if frame.subject != 0 && events != 0 && has(events, 0, 0x20_0000) {
        *frame.result = 1.0;
    }
    true
}

// ---------------------------------------------------------------------------
// Remaining individual shapes.
// ---------------------------------------------------------------------------

/// Text plus a mode integer go to a manager method.
pub fn cmd_005240a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    manager: usize,
    method: &mut dyn FnMut(usize, &[u8], i32, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let text = out_text(&outputs, 0);
    let mode = out_int(&outputs, 1, 0);
    method(manager, &text, -1, mode != 0);
    true
}

/// A value and an enabled flag go to a settings object.
pub fn cmd_00531100(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    apply: &mut dyn FnMut(i32, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    let enabled = out_int(&outputs, 1, 0);
    apply(value, enabled != 0);
    true
}

/// The form's flag method receives 64 with the extracted flag as its value,
/// on both branches.
pub fn cmd_005295a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    method: &mut dyn FnMut(usize, i32, i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    let enabled = out_uint(&outputs, 1, 0);
    if enabled != 0 {
        method(form, 64, 1);
    } else {
        method(form, 64, 0);
    }
    true
}

/// With no player character the command does nothing at all; with one, a
/// successful extraction stores whether the form is positive into a byte of
/// a global structure when that structure exists.
pub fn cmd_0052a350(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    target: usize,
    store: &mut dyn FnMut(usize, usize, bool),
) -> bool {
    if player != 0 {
        let mut outputs = Vec::new();
        if evaluate(frame, context, &mut outputs) {
            let form = out_form(&outputs, 0, 0);
            if target != 0 {
                store(target, 0x1d5, (form as i32) > 0);
            }
        }
    }
    true
}

/// Without a player character nothing happens; a failed extraction runs a
/// reset routine instead of the value routine.
pub fn cmd_0052a2f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    apply: &mut dyn FnMut(i32),
    reset: &mut dyn FnMut(),
) -> bool {
    if player != 0 {
        let mut outputs = Vec::new();
        if !evaluate(frame, context, &mut outputs) {
            reset();
            return true;
        }
        let value = out_int(&outputs, 0, 0);
        apply(value);
    }
    true
}

/// On success three routines run in order with the extracted value. The
/// value local is originally uninitialized, so an uncompiled script (which
/// succeeds without producing output) reads indeterminate data in the
/// original; zero stands in for that case here.
pub fn cmd_005237e0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    first: &mut dyn FnMut(i32),
    second: &mut dyn FnMut(),
    third: &mut dyn FnMut(),
) -> bool {
    let mut outputs = Vec::new();
    if evaluate(frame, context, &mut outputs) {
        let value = out_int(&outputs, 0, 0);
        first(value);
        second();
        third();
    }
    true
}

/// A float argument dispatches on a global verbosity level: above one an
/// event routine fires, otherwise a direct routine runs.
pub fn cmd_00539df0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    level: u32,
    event_context: usize,
    on_event: &mut dyn FnMut(usize, i32, usize, f32),
    on_direct: &mut dyn FnMut(usize, f32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_float(&outputs, 0, 0.0);
    if frame.subject == 0 {
        return false;
    }
    if level > 1 {
        on_event(event_context, 0x1156, frame.subject, value);
        return true;
    }
    on_direct(frame.subject, value);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract_args::{ParameterDescriptor, ResolvedReference};

    fn int_params() -> Vec<ParameterDescriptor> {
        vec![ParameterDescriptor { parameter_type: 1 }]
    }

    fn form_params() -> Vec<ParameterDescriptor> {
        vec![ParameterDescriptor { parameter_type: 3 }]
    }

    fn make_type_table() -> Vec<crate::extract_args::ParameterTypeInfo> {
        let mut table = vec![crate::extract_args::ParameterTypeInfo::default(); 4];
        table[3].is_reference = true;
        table
    }

    fn int_data(value: i32) -> Vec<u8> {
        let mut data = vec![1u8, 0];
        data.extend_from_slice(&value.to_le_bytes());
        data
    }

    fn form_data() -> Vec<u8> {
        vec![1, 0, b'r', 5, 0]
    }

    fn make_context(compiled: bool) -> ExtractContext<'static> {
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

    #[test]
    fn int_worker_receives_extracted_value() {
        let params = int_params();
        let data = int_data(42);
        let mut offset = 0;
        let mut result = 0.0;
        let mut context = make_context(true);
        let mut seen = Vec::new();
        let mut frame = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_00528fa0(&mut frame, &mut context, &mut |s, v, z, r| {
            seen.push((s, v, z, r));
            true
        });
        assert!(ok);
        assert_eq!(seen, vec![(0x1111, 42, 0, 0x7777)]);
        assert_eq!(offset, 6);
    }

    #[test]
    fn uncompiled_script_keeps_initial_minus_one() {
        let params = int_params();
        let data = int_data(42);
        let mut offset = 0;
        let mut result = 0.0;
        let mut context = make_context(false);
        let mut seen = Vec::new();
        let mut frame = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_0052ef10(&mut frame, &mut context, &mut |_, v, _, _| {
            seen.push(v);
            true
        });
        assert!(ok);
        assert_eq!(seen, vec![-1]);
    }

    #[test]
    fn failed_evaluation_skips_worker() {
        let data = int_data(42);
        let mut offset = 0;
        let mut result = 0.0;
        let mut context = make_context(true);
        let mut called = false;
        let mut frame = frame(None, &data, &mut offset, &mut result);
        let ok = cmd_00528fa0(&mut frame, &mut context, &mut |_, _, _, _| {
            called = true;
            true
        });
        assert!(!ok);
        assert!(!called);
    }

    #[test]
    fn form_worker_receives_resolved_form() {
        let params = form_params();
        let data = form_data();
        let mut offset = 0;
        let mut result = 0.0;
        let mut context = make_context(true);
        let mut seen = Vec::new();
        let mut frame = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_00529e30(&mut frame, &mut context, &mut |s, f, z, r| {
            seen.push((s, f, z, r));
            true
        });
        assert!(ok);
        assert_eq!(seen, vec![(0x1111, 0xBBBB, 0, 0x7777)]);
    }

    #[test]
    fn guarded_form_worker_skips_null_subject() {
        let params = form_params();
        let data = form_data();
        let mut offset = 0;
        let mut result = 0.0;
        let mut context = make_context(true);
        let mut called = false;
        let mut frame = frame(Some(&params), &data, &mut offset, &mut result);
        frame.subject = 0;
        let ok = cmd_00527b10(&mut frame, &mut context, &mut |_, _, _, _| {
            called = true;
            true
        });
        assert!(ok);
        assert!(!called);
    }

    #[test]
    fn ignored_result_uses_default_three() {
        let data = int_data(42);
        let mut offset = 0;
        let mut result = 0.0;
        let mut context = make_context(true);
        let mut seen = Vec::new();
        let mut frame = frame(None, &data, &mut offset, &mut result);
        let ok = cmd_0052d490(&mut frame, &mut context, &mut |a, b, c| {
            seen.push((a, b, c));
        });
        assert!(ok);
        assert_eq!(seen, vec![(0, 2, 1)]);
    }

    #[test]
    fn global_bool_store_follows_value() {
        let params = int_params();
        let data = int_data(7);
        let mut offset = 0;
        let mut result = 0.0;
        let mut context = make_context(true);
        let mut flag = false;
        let mut frame = frame(Some(&params), &data, &mut offset, &mut result);
        assert!(cmd_00520e40(&mut frame, &mut context, &mut flag));
        assert!(flag);
    }

    #[test]
    fn u16_store_rejects_large_values() {
        let params = int_params();
        let data = int_data(70000);
        let mut offset = 0;
        let mut result = 0.0;
        let mut context = make_context(true);
        let mut global = 5u16;
        let mut frame = frame(Some(&params), &data, &mut offset, &mut result);
        assert!(!cmd_00530500(&mut frame, &mut context, &mut global));
        assert_eq!(global, 5);
    }

    #[test]
    fn gate_sets_result_only_when_predicate_accepts() {
        let params = int_params();
        let data = int_data(9);
        let mut offset = 0;
        let mut result = 5.0;
        let mut context = make_context(true);
        let mut frame = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_00527230(&mut frame, &mut context, 0x3333, &mut |e, v, m| {
            assert_eq!((e, v, m), (0x3333, 9, 16));
            true
        });
        assert!(ok);
        assert_eq!(result, 1.0);
    }

    #[test]
    fn abs_result_written() {
        let params = vec![ParameterDescriptor { parameter_type: 2 }];
        let mut data = vec![1u8, 0];
        data.extend_from_slice(&(-2i32).to_le_bytes());
        let mut offset = 0;
        let mut result = 0.0;
        let mut context = make_context(true);
        let mut frame = frame(Some(&params), &data, &mut offset, &mut result);
        assert!(cmd_005302a0(&mut frame, &mut context));
        assert_eq!(result, 2.0);
    }
}
