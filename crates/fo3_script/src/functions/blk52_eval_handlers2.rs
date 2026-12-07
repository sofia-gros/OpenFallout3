//! More command handlers built on the real argument evaluator: additional
//! worker shapes, the unsigned gated queries, and the remaining individual
//! bodies whose extracted values drive a call, a store, or a result.

use super::blk52_eval_handlers::{
    evaluate, out_float, out_form, out_int, out_uint, EvalFrame,
};
use crate::extract_args::{ExtractContext, ExtractedValue};

// ---------------------------------------------------------------------------
// Worker-shape wrappers reusing the first module's shapes through new
// generic helpers local to this module.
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

pub fn cmd_00525740(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_00525980(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_00525b00(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_00529e90(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_005221c0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_00527ca0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_0052d540(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_0052ec30(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

pub fn cmd_0052fe30(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
) -> bool {
    int_worker_result(frame, context, worker)
}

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

pub fn cmd_00524810(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

pub fn cmd_00524cb0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

pub fn cmd_005254e0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

pub fn cmd_00524eb0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

pub fn cmd_0052ef70(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, usize) -> bool,
) -> bool {
    form_worker_addr(frame, context, worker)
}

pub fn cmd_00525410(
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

pub fn cmd_0052caa0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    form_worker_result(frame, context, worker)
}

pub fn cmd_0052fd10(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    form_worker_result(frame, context, worker)
}

pub fn cmd_0052fbe0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    form_worker_result(frame, context, worker)
}

pub fn cmd_00525340(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    form_worker_result(frame, context, worker)
}

pub fn cmd_0052c710(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    form_worker_result(frame, context, worker)
}

/// The worker runs on the global player character instead of the subject.
pub fn cmd_005258c0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    worker(player, form, 0, frame.result)
}

/// A void worker on the subject with the result address, then success.
pub fn cmd_0052b700(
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

/// A void worker on the subject with the numeric result, then success.
pub fn cmd_00529620(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, &mut f64),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, 0);
    worker(frame.subject, value, 0, frame.result);
    true
}

/// A void worker keyed by the subject with the extracted form.
pub fn cmd_0052e0f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    worker(frame.subject, form);
    true
}

// ---------------------------------------------------------------------------
// Unsigned workers and the unsigned gated queries.
// ---------------------------------------------------------------------------

fn uint_worker_addr_initial(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    initial: u32,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, initial);
    worker(frame.subject, value, 0, frame.result_addr)
}

pub fn cmd_0052ff00(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    uint_worker_addr_initial(frame, context, 0, worker)
}

pub fn cmd_0052efd0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    uint_worker_addr_initial(frame, context, 1, worker)
}

pub fn cmd_00524040(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, 0);
    worker(frame.subject, value, 0, frame.result)
}

/// Two unsigned outputs go to one worker.
pub fn cmd_0052d5a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, u32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let first = out_uint(&outputs, 0, 0);
    let second = out_uint(&outputs, 1, 0);
    worker(frame.subject, first, second, frame.result)
}

/// The unsigned output is passed on as a form-sized value.
pub fn cmd_00524bd0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, 0);
    worker(frame.subject, value as usize, 0, frame.result)
}

/// Two unsigned outputs go to one worker with the subject.
pub fn cmd_005250f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(usize, u32, u32, &mut f64) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let first = out_uint(&outputs, 0, 0);
    let second = out_uint(&outputs, 1, 0);
    worker(frame.subject, first, second, frame.result)
}

/// The worker runs on the global player character. The value local is
/// originally uninitialized, so an uncompiled script (which succeeds
/// without producing output) reads indeterminate data in the original;
/// zero stands in for that case here.
pub fn cmd_00525860(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    worker: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, 0);
    worker(player, value, 0, frame.result_addr)
}

fn gate_uint(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    mask: u32,
    has: &mut dyn FnMut(usize, u32, u32) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_uint(&outputs, 0, 0);
    *frame.result = 0.0;
    if frame.subject != 0 && events != 0 && has(events, value, mask) {
        *frame.result = 1.0;
    }
    true
}

pub fn cmd_005272b0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, u32, u32) -> bool,
) -> bool {
    gate_uint(frame, context, events, 0x8000, has)
}

pub fn cmd_00527770(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, u32, u32) -> bool,
) -> bool {
    gate_uint(frame, context, events, 0x2000_0000, has)
}

/// The extracted form is reinterpreted as an unsigned key here.
pub fn cmd_00526e30(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, u32, u32) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    *frame.result = 0.0;
    if frame.subject != 0 && events != 0 && has(events, form as u32, 2) {
        *frame.result = 1.0;
    }
    true
}

pub fn cmd_00526db0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, usize, u32) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    *frame.result = 0.0;
    if frame.subject != 0 && events != 0 && has(events, form, 0x4000) {
        *frame.result = 1.0;
    }
    true
}

/// The evaluator's result is ignored here: the extracted integer (or its
/// zero initial value) feeds the gated query either way.
pub fn cmd_005273f0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    events: usize,
    has: &mut dyn FnMut(usize, i32, u32) -> bool,
) -> bool {
    let mut outputs = Vec::new();
    let _ = evaluate(frame, context, &mut outputs);
    let value = out_int(&outputs, 0, 0);
    *frame.result = 0.0;
    if frame.subject != 0 && events != 0 && has(events, value, 0x4_0000) {
        *frame.result = 1.0;
    }
    true
}

// ---------------------------------------------------------------------------
// Success-pattern and multi-output bodies.
// ---------------------------------------------------------------------------

/// The form feeds the success-pattern worker with fixed arguments.
pub fn cmd_0052d300(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(i32, usize, i32, i32),
) -> bool {
    let mut outputs = Vec::new();
    let mut success = true;
    if !evaluate(frame, context, &mut outputs) {
        success = false;
    } else {
        let form = out_form(&outputs, 0, 0);
        worker(0, form, 1, 1);
    }
    success
}

/// Three integer outputs; the middle one is discarded. The first positive
/// output wins the worker call, in order.
pub fn cmd_0052d160(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    worker: &mut dyn FnMut(i32, i32, i32, bool),
) -> bool {
    let mut outputs = Vec::new();
    let mut result = true;
    if !evaluate(frame, context, &mut outputs) {
        result = false;
    } else {
        let first = out_int(&outputs, 0, 0);
        let second = out_int(&outputs, 2, 0);
        if first > 0 {
            worker(0, first, 0, true);
        } else if second > 0 {
            worker(1, second, 0, true);
        }
    }
    result
}

/// Both extracted floats are stored as absolute values in two globals.
pub fn cmd_00526920(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    globals: &mut [f32; 2],
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let first = out_float(&outputs, 0, 0.0).abs();
    globals[0] = first;
    let second = out_float(&outputs, 1, 0.0).abs();
    globals[1] = second;
    true
}

/// The extracted value is a float (this command's parameter type is the
/// float type, and the binary reads and stores it with float loads and
/// stores). A new positive value updates both global floats and raises
/// the flag.
pub fn cmd_0052c100(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    current: &mut f32,
    flag: &mut bool,
    mirror: &mut f32,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_float(&outputs, 0, 0.0);
    if *current != value && value > 0.0 {
        *current = value;
        *flag = true;
        *mirror = value;
    }
    true
}

/// With the inverse flag the value is clamped to [-1, 1] and converted
/// through arcsine to degrees; otherwise it is converted to radians and
/// its sine is stored.
pub fn cmd_0052ff60(frame: &mut EvalFrame, context: &mut ExtractContext) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let mut value = out_float(&outputs, 0, 0.0);
    let inverse = out_int(&outputs, 1, 0);
    if inverse != 0 {
        if value < -1.0 {
            value = -1.0;
        } else if value > 1.0 {
            value = 1.0;
        }
        let radians = f64::from(value).asin() as f32;
        *frame.result = f64::from(radians) * 57.295_776_367_187_5;
    } else {
        let radians = (f64::from(value) * 0.017_453_292_384_743_69) as f32;
        let sine = f64::from(radians).sin() as f32;
        *frame.result = f64::from(sine);
    }
    true
}

/// The extracted float selects a bucket (1, 2, 4, 8, 12, or 16); the
/// selection is printed when the console flag in thread-local state is
/// set, and always stored in the global.
pub fn cmd_0052c180(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    global: &mut i32,
    console_enabled: &mut dyn FnMut() -> bool,
    print: &mut dyn FnMut(i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_float(&outputs, 0, 0.0);
    let input = value as i32;
    let selected = if input < 2 {
        1
    } else if input < 4 {
        2
    } else if input < 8 {
        4
    } else if input < 12 {
        8
    } else if input < 16 {
        12
    } else {
        16
    };
    if console_enabled() {
        print(selected);
    }
    *global = selected;
    true
}

// ---------------------------------------------------------------------------
// Individual bodies with cast seams, vtable seams, and pre-zeroed results.
// ---------------------------------------------------------------------------

/// When the extracted value is non-zero and the subject's predicate
/// accepts, the subject's method receives the value and the mode.
pub fn cmd_0052cb00(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    predicate: &mut dyn FnMut(usize) -> bool,
    method: &mut dyn FnMut(usize, i32, i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    let mode = out_int(&outputs, 1, -1);
    if value != 0 && predicate(frame.subject) {
        method(frame.subject, value, mode);
    }
    true
}

/// The result is zeroed before the evaluator runs. The extracted value
/// itself is unused beyond success: a present subject is queried and its
/// two state calls always run, in order.
pub fn cmd_00526fb0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    query: &mut dyn FnMut(usize, i32) -> bool,
    apply: &mut dyn FnMut(usize, i32),
) -> bool {
    *frame.result = 0.0;
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    if frame.subject != 0 {
        if query(frame.subject, 2) {
            *frame.result = 1.0;
        }
        apply(frame.subject, 1);
        apply(frame.subject, 2);
    }
    true
}

/// Form plus value plus flags: the result is zeroed after extraction, and
/// the target's method runs when both the value and the target are
/// non-null.
pub fn cmd_00525f10(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    method: &mut dyn FnMut(usize, usize, u32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let target = out_form(&outputs, 0, 0);
    let value = out_form(&outputs, 1, 0);
    let flags = out_uint(&outputs, 2, 0);
    *frame.result = 0.0;
    if value != 0 && target != 0 {
        method(target, value, flags);
    }
    true
}

/// The subject is cast to an actor view; a successful cast receives
/// whether the extracted value is positive.
pub fn cmd_005266a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    cast: &mut dyn FnMut(usize) -> usize,
    method: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    if frame.subject != 0 {
        let object = cast(frame.subject);
        if object != 0 {
            method(object, value > 0);
        }
    }
    true
}

/// The result is zeroed before the evaluator runs; a present reference's
/// virtual method receives whether the extracted value is positive.
pub fn cmd_00528f20(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    call: &mut dyn FnMut(usize, bool),
) -> bool {
    *frame.result = 0.0;
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let reference = out_form(&outputs, 0, 0);
    let value = out_int(&outputs, 1, 0);
    if reference != 0 {
        call(reference, value > 0);
    }
    true
}

/// A player method receives whether the extracted form is non-null.
pub fn cmd_005255a0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    method: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    method(player, form != 0);
    true
}

/// A global byte records whether the extracted form is non-null.
pub fn cmd_005238c0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    global: &mut u8,
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    *global = u8::from(form != 0);
    true
}

/// A player method receives the extracted form when it is non-null.
pub fn cmd_0052eeb0(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    player: usize,
    method: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let form = out_form(&outputs, 0, 0);
    if form != 0 {
        method(player, form);
    }
    true
}

/// The subject is cast to an actor view; a successful cast receives
/// whether the value is positive, and a console print follows when the
/// console flag is set, in that order.
pub fn cmd_0052a610(
    frame: &mut EvalFrame,
    context: &mut ExtractContext,
    console: bool,
    cast: &mut dyn FnMut(usize) -> usize,
    method: &mut dyn FnMut(usize, bool),
    print: &mut dyn FnMut(i32),
) -> bool {
    let mut outputs = Vec::new();
    if !evaluate(frame, context, &mut outputs) {
        return false;
    }
    let value = out_int(&outputs, 0, 0);
    let actor = cast(frame.subject);
    if actor != 0 {
        method(actor, value > 0);
    }
    if console {
        print(value);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::blk52_eval_handlers::EvalFrame;
    use super::*;
    use crate::extract_args::{ParameterDescriptor, ResolvedReference};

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

    fn make_type_table() -> Vec<crate::extract_args::ParameterTypeInfo> {
        let mut table = vec![crate::extract_args::ParameterTypeInfo::default(); 4];
        table[3].is_reference = true;
        table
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
    fn gate_uint_sets_result() {
        let params = [ParameterDescriptor { parameter_type: 1 }];
        let mut data = vec![1u8, 0];
        data.extend_from_slice(&3i32.to_le_bytes());
        let mut offset = 0;
        let mut result = 9.0;
        let mut ctx = context(true);
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_005272b0(&mut f, &mut ctx, 0x3333, &mut |e, v, m| {
            assert_eq!((e, v, m), (0x3333, 3, 0x8000));
            true
        });
        assert!(ok);
        assert_eq!(result, 1.0);
    }

    #[test]
    fn three_int_branch_prefers_first() {
        let params = [
            ParameterDescriptor { parameter_type: 1 },
            ParameterDescriptor { parameter_type: 1 },
            ParameterDescriptor { parameter_type: 1 },
        ];
        let mut data = vec![3u8, 0];
        for v in [0i32, 99, 5] {
            data.extend_from_slice(&v.to_le_bytes());
        }
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(true);
        let mut seen = Vec::new();
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_0052d160(&mut f, &mut ctx, &mut |a, b, c, d| {
            seen.push((a, b, c, d));
        });
        assert!(ok);
        assert_eq!(seen, vec![(1, 5, 0, true)]);
    }

    #[test]
    fn bucket_selection_stores_sixteen() {
        let params = [ParameterDescriptor { parameter_type: 2 }];
        let mut data = vec![1u8, 0];
        data.extend_from_slice(&20i32.to_le_bytes());
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(true);
        let mut global = 0;
        let mut printed = Vec::new();
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        let ok = cmd_0052c180(
            &mut f,
            &mut ctx,
            &mut global,
            &mut || true,
            &mut |v| printed.push(v),
        );
        assert!(ok);
        assert_eq!(global, 16);
        assert_eq!(printed, vec![16]);
    }

    #[test]
    fn asin_family_inverse_degrees() {
        let params = [
            ParameterDescriptor { parameter_type: 2 },
            ParameterDescriptor { parameter_type: 1 },
        ];
        let mut data = vec![2u8, 0];
        data.extend_from_slice(&1i32.to_le_bytes());
        data.extend_from_slice(&1i32.to_le_bytes());
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(true);
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        assert!(cmd_0052ff60(&mut f, &mut ctx));
        assert!((result - 90.0).abs() < 0.01);
    }

    #[test]
    fn gamma_float_updates_globals() {
        // Parameter type 2 is the float type: the producer emits a float
        // value, and a new positive value is stored to both globals.
        let params = [ParameterDescriptor { parameter_type: 2 }];
        let mut data = vec![1u8, 0];
        data.extend_from_slice(&2i32.to_le_bytes());
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(true);
        let mut current = 1.0f32;
        let mut flag = false;
        let mut mirror = 0.0f32;
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        assert!(cmd_0052c100(&mut f, &mut ctx, &mut current, &mut flag, &mut mirror));
        assert_eq!(current, 2.0);
        assert!(flag);
        assert_eq!(mirror, 2.0);
    }

    #[test]
    fn gamma_zero_value_stores_nothing() {
        let params = [ParameterDescriptor { parameter_type: 2 }];
        let mut data = vec![1u8, 0];
        data.extend_from_slice(&0i32.to_le_bytes());
        let mut offset = 0;
        let mut result = 0.0;
        let mut ctx = context(true);
        let mut current = 1.0f32;
        let mut flag = false;
        let mut mirror = 3.0f32;
        let mut f = frame(Some(&params), &data, &mut offset, &mut result);
        assert!(cmd_0052c100(&mut f, &mut ctx, &mut current, &mut flag, &mut mirror));
        assert_eq!(current, 1.0);
        assert!(!flag);
        assert_eq!(mirror, 3.0);
    }

    #[test]
    fn pre_zeroed_result_survives_failure() {
        let data = vec![1u8, 0, 0, 0, 0, 0];
        let mut offset = 0;
        let mut result = 7.0;
        let mut ctx = context(true);
        let mut f = frame(None, &data, &mut offset, &mut result);
        let ok = cmd_00528f20(&mut f, &mut ctx, &mut |_, _| {});
        assert!(!ok);
        assert_eq!(result, 0.0);
    }
}
