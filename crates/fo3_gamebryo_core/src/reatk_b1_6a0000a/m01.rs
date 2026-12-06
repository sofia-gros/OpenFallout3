//! Module m01: page reporting, entry saving, effect construction,
//! duplicate scan, boundary update and record sizing.

use super::{ev, Events};

// 0x006a0170: build comma-separated batches of up to five page names and
// hand each batch to the report callback. The buffer is reset per batch;
// a ", " separator follows every name that is not the last overall.
pub fn report_pages(names: &[&str], report: &mut dyn FnMut(&str)) {
    let count = names.len();
    let mut page = 0usize;
    while page < count {
        let mut buffer = String::new();
        let mut item = 0usize;
        while item < 5 && item + page < count {
            buffer.push_str(names[page + item]);
            if page + item + 1 < count {
                buffer.push_str(", ");
            }
            item += 1;
        }
        report(&buffer);
        page += 5;
    }
}

// 0x006a1280: save one object entry. The writer seam records the exact
// call sequence; the nested save runs between the marker and the patch.
#[derive(Default)]
pub struct SaveWriter {
    pub position: u32,
    pub events: Events,
}

pub fn save_entry(
    writer: &mut SaveWriter,
    source_key: Option<u32>,
    index: u8,
    kind: u32,
    save: &mut dyn FnMut(&mut SaveWriter),
) {
    let key = source_key.unwrap_or(0);
    ev(&mut writer.events, &format!("write_key:{key}:0"));
    ev(&mut writer.events, &format!("write_bytes:{index}:1"));
    ev(&mut writer.events, &format!("write_kind:{kind}"));
    let start = writer.position;
    save(writer);
    let length = writer.position.wrapping_sub(start);
    ev(&mut writer.events, &format!("patch:{length}"));
}

// 0x006a13f0: active-effect construction. Field stores follow the
// original order; the two float fields come from the effect view getters
// evaluated inside the argument list, and the condition flag is set only
// when the effect exists and its condition list is non-empty.
#[derive(Debug, PartialEq)]
pub struct ConstructedEffect {
    pub field_30: i32,
    pub flag_bytes: [u8; 4],
    pub field_38: i32,
    pub item: i64,
    pub spell_type: i32,
    pub effect: i64,
    pub zero_float: f32,
    pub value_a: f32,
    pub value_b: f32,
    pub caster: i64,
    pub field_24: i32,
    pub field_3c: i32,
    pub field_40: i32,
    pub field_18: i32,
    pub field_44: i32,
}

pub fn construct_effect(
    caster: i64,
    item: i64,
    effect: i64,
    effect_present: bool,
    spell_type: i32,
    value_a: i32,
    value_b: i32,
    conditions_non_empty: bool,
) -> ConstructedEffect {
    let mut out = ConstructedEffect {
        field_30: -1,
        flag_bytes: [0; 4],
        field_38: 0,
        item,
        spell_type: 0,
        effect: 0,
        zero_float: 0.0,
        value_a: 0.0,
        value_b: 0.0,
        caster: 0,
        field_24: 0,
        field_3c: 0,
        field_40: 0,
        field_18: 0,
        field_44: 0,
    };
    out.spell_type = spell_type;
    out.effect = effect;
    out.flag_bytes = [1, 0, 0, 0];
    out.value_a = value_a as f32;
    out.value_b = value_b as f32;
    out.caster = caster;
    if effect_present && conditions_non_empty {
        out.field_18 = 0x80;
    }
    out
}

// 0x006a1520: scan the target's active effects for a duplicate of the
// held magic. A spell-type 7 entry matches through its potion spell
// against the cast result of the held spell. An actor whose value 0x48
// is positive suppresses a positive result at the end.
#[derive(Clone, Copy)]
pub struct EffectLink {
    pub spell: i64,
    pub active: bool,
    pub spell_type: i32,
    pub potion_spell: Option<i64>,
}

pub fn has_duplicate_effect(
    target_is_actor: bool,
    actor_present: bool,
    actor_value_48: i32,
    cast_result: Option<i64>,
    magic_present: bool,
    magic: Option<i64>,
    effects: &[EffectLink],
) -> bool {
    let mut result = false;
    let mut ignore = false;
    if target_is_actor && actor_present && actor_value_48 > 0 {
        ignore = true;
    }
    if magic_present {
        let mut idx = 0usize;
        while idx < effects.len() && !result {
            let item = &effects[idx];
            if item.active {
                if Some(item.spell) == magic {
                    result = true;
                } else if item.spell_type == 7 {
                    if let Some(potion_spell) = item.potion_spell {
                        if Some(potion_spell) == cast_result {
                            result = true;
                        }
                    }
                }
            }
            idx += 1;
        }
    }
    if result && ignore {
        result = false;
    }
    result
}

// 0x006a1630: boundary state update. Runs only when flag bit 7 or the
// trigger is set and the source resolves. Without force, an unchanged
// evaluated value returns early. The validity check calls the source
// getter a second time and is ANDed with the negation of the duplicate
// scan. A valid result while inactive, ready and unblocked clears
// pending and ready before active is assigned.
#[derive(Clone, Copy)]
pub struct BoundaryState {
    pub current: f32,
    pub flags: u32,
    pub trigger: bool,
    pub source_present: bool,
    pub active: bool,
    pub pending: bool,
    pub ready: bool,
    pub blocked: bool,
}

pub fn boundary_update(
    state: &mut BoundaryState,
    delta: f32,
    force: bool,
    scale: f32,
    source_get: &mut dyn FnMut() -> bool,
    evaluate: &dyn Fn(f32) -> f32,
    checker: &mut dyn FnMut() -> bool,
    other_blocks: &dyn Fn() -> bool,
) {
    let bit = (state.flags >> 7) as u8;
    if (bit & 1) == 1 || state.trigger {
        if state.source_present && source_get() {
            if !force {
                let first = evaluate(state.current / scale);
                if evaluate((state.current + delta) / scale) == first {
                    return;
                }
            }
            let _second_get = source_get();
            let mut valid = checker();
            valid &= !other_blocks();
            if valid && !state.active && state.ready && !state.blocked {
                state.pending = false;
                state.ready = false;
            }
            state.active = valid;
        }
    }
}

// 0x006a1f70: total serialized size of a record list. The manager check
// contributes 6, then 2 unconditionally; each node adds its size plus a
// version-dependent extra (2 at version >= 42) plus 5. A trailing node
// with no successor and no data ends the walk. Arithmetic wraps at 16
// bits, matching the original unsigned-short accumulation.
#[derive(Clone, Copy)]
pub struct ListNode {
    pub has_next: bool,
    pub size: Option<u16>,
}

pub struct DebugRecord {
    pub form_id: u32,
    pub tail: u32,
    pub describe: String,
}

pub fn record_total_size(
    manager_check: bool,
    version: u8,
    nodes: &[ListNode],
    debug_record: Option<&DebugRecord>,
    events: &mut Events,
) -> u16 {
    let mut total: u16 = 0;
    if manager_check {
        total = 6;
    }
    total = total.wrapping_add(2);
    for node in nodes {
        if !node.has_next && node.size.is_none() {
            break;
        }
        let extra: u16 = if version >= 42 { 2 } else { 0 };
        let size = node.size.unwrap_or(0);
        total = total.wrapping_add(size.wrapping_add(extra).wrapping_add(5));
    }
    if let Some(record) = debug_record {
        ev(
            events,
            &format!("debug:{}:{}:{}:{}", total, record.form_id, record.tail, record.describe),
        );
    }
    total
}
