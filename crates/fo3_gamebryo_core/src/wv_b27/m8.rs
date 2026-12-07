//! Sequence advance, queue submit, the explicit teardown call, and
//! the emission controller of the 00aa0000 block.

use crate::wv_b27::m1::{teardown, OwnedParts};

/// Sequence state of the 00ab5200 advance.
#[derive(Clone, Copy, Default)]
pub struct SequenceState {
    pub flags: u16,
    pub speed: f32,
    pub start_offset: f32,
    pub duration: f32,
    pub origin: f32,
    pub last_time: f32,
    pub accumulated: f32,
    pub phase: f32,
    pub previous_phase: f32,
}

/// 00ab5200: advances a sequence: the phase accumulates speed times
/// the time delta, wraps into the duration, and — when the callback
/// updates the interval — the event advance (00ab4d70) runs for the
/// crossed span. The two sentinel constants are seam inputs.
#[allow(clippy::too_many_arguments)]
pub fn sequence_advance(
    state: &mut SequenceState,
    time: f32,
    key_count: u16,
    has_linked: bool,
    has_events: bool,
    callback_time: f32,
    sentinel_a: f32,
    sentinel_b: f32,
    has_callback: bool,
    update_time: &dyn Fn(&mut f32) -> bool,
    advance: &dyn Fn(f32, f32, f32, f32, f32, f32),
) {
    if key_count == 0 {
        state.last_time = time;
        return;
    }
    if state.last_time > time {
        state.previous_phase = sentinel_a;
    }
    if !has_linked || !has_events {
        return;
    }
    let playback = state.flags;
    if (playback >> 3) & 1 == 0 {
        return;
    }
    if state.last_time == time && (playback >> 7) & 1 == 0 {
        return;
    }
    let invalid = -(f32::MAX as f64);
    if state.origin as f64 == invalid {
        state.origin = time;
    }
    let delta = if state.last_time as f64 == invalid {
        0.0
    } else {
        time - state.last_time
    };
    let next = state.speed * delta + state.accumulated;
    state.accumulated = next;
    let unwrapped = next + state.start_offset;
    state.phase = unwrapped;
    state.last_time = time;
    let length = state.duration;
    if length != 0.0 {
        let wrapped = (unwrapped as f64 % length as f64) as f32;
        state.phase = wrapped;
        if wrapped < 0.0 {
            state.phase = wrapped + length;
        }
    } else {
        state.phase = 0.0;
    }
    if state.previous_phase == sentinel_b {
        if state.phase > 0.0 {
            state.previous_phase = 0.0;
        } else {
            state.previous_phase = state.phase;
            return;
        }
    }
    let mut wrapped = false;
    let interval = if state.phase > state.previous_phase {
        state.phase - state.previous_phase
    } else {
        wrapped = true;
        state.duration - state.previous_phase + state.phase
    };
    let mut callback_interval = 0.0f32;
    if has_callback && update_time(&mut callback_interval) {
        let end = if wrapped { state.duration } else { state.phase };
        advance(
            interval + callback_time,
            end,
            state.previous_phase,
            0.0,
            state.duration,
            callback_interval,
        );
    }
    state.previous_phase = state.phase;
}

/// 00ab47e0: submits an object to the queue under the global lock:
/// the item is appended to the list, then the pending list is
/// scanned from the head and the first entry equal to the object is
/// removed.
pub fn queue_submit(
    pending: &mut Vec<usize>,
    object: usize,
    events: &mut Vec<(&'static str, usize)>,
) {
    events.push(("lock", 0));
    events.push(("list_append", object));
    let mut i = 0;
    while i < pending.len() {
        let item = pending[i];
        i += 1;
        if item == object {
            pending.remove(i - 1);
            events.push(("pending_remove", object));
            break;
        }
    }
    events.push(("unlock", 0));
}

/// 00aaee80: explicitly invokes the destructor body on the object:
/// the node pointer is released and the two owned parts are deleted
/// in body order.
pub fn explicit_teardown(parts: &mut OwnedParts, events: &mut Vec<&'static str>) {
    teardown(parts, events);
}

/// A particle in the emission ring.
#[derive(Clone, Copy)]
pub struct RingParticle {
    pub flags: u32,
    pub time: f32,
}

/// Emitter ring state for the 00ab4d70 controller.
#[derive(Default)]
pub struct Ring {
    pub particles: Vec<RingParticle>,
    pub cursor: usize,
}

impl Ring {
    /// Pops the cursor particle and advances the cursor, wrapping to
    /// the head at the end (the ring never empties).
    pub fn pop(&mut self) -> Option<RingParticle> {
        if self.particles.is_empty() {
            return None;
        }
        let particle = self.particles[self.cursor];
        self.cursor += 1;
        if self.cursor >= self.particles.len() {
            self.cursor = 0;
        }
        Some(particle)
    }
}

/// 00ab4d70: the emission controller: inside the emit window it
/// converts the elapsed span into per-step ages and emits the
/// remaining particles in steps-sized batches, skipping flagged
/// particles (consumed without counting down), then restores the
/// system's saved current particle and time.
#[allow(clippy::too_many_arguments)]
pub fn emission_control(
    ring: &mut Ring,
    has_emitter: bool,
    now: f32,
    start: f32,
    end: f32,
    emit_start: f32,
    emit_end: f32,
    rate: f32,
    max_count: u16,
    step_cap: u16,
    events: &mut Vec<(&'static str, f32)>,
) -> Vec<f32> {
    let mut times: Vec<f32> = Vec::new();
    if !(has_emitter && rate > 0.0 && emit_start < emit_end && start > emit_start && end < emit_end) {
        return times;
    }
    let duration = if start <= emit_end {
        start - emit_start
    } else {
        emit_end - emit_start
    };
    let mut elapsed = 0.0f32;
    if end >= emit_start {
        elapsed = end - emit_start;
    }
    if ring.particles.is_empty() {
        return times;
    }
    let total = (rate * duration) as u16;
    let mut previous = (rate * elapsed) as u16;
    let added = total.wrapping_sub(previous);
    if added == 0 {
        return times;
    }
    let limit = (max_count as u32 * added as u32) as u16;
    let mut remaining = ring.particles.len() as u16;
    // MinCount takes the limit as a short and the product as an int.
    let product = added as i32 * remaining as i32;
    let count2 = if (limit as i32) < product {
        limit
    } else {
        product as u16
    };
    let mut steps = count2 / remaining;
    if steps > step_cap {
        steps = step_cap;
    }
    if steps == 0 {
        remaining = count2;
        steps = 1;
    }
    let interval = 1.0f32 / rate;
    for _ in 0..steps {
        previous = previous.wrapping_add(1);
        let age = duration - previous as f32 * interval;
        times.push(age);
    }
    events.push(("save_current", 0.0));
    let mut guard = 0usize;
    while remaining > 0 {
        guard += 1;
        if guard > 1_000_000 {
            // Safety stop for the model only: the original loops
            // until the countdown reaches zero, which the cycling
            // pop guarantees only when an unflagged particle exists.
            break;
        }
        if let Some(particle) = ring.pop() {
            if particle.flags & 1 == 0 {
                events.push(("set_current", particle.time));
                events.push(("emit", now));
                remaining -= 1;
            }
        }
    }
    events.push(("restore_current", 0.0));
    times
}
