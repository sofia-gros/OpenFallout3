//! Rows 0x006a2b50, 0x006a3990, 0x006a3a80, 0x006a4010.
//! Unidentified callees and globals are received as seams.

use crate::reatk_b1_6a0000c::ListEntry;

#[derive(Clone, Debug, PartialEq)]
pub struct RecordInfo {
    pub id: u32,
    pub name: String,
    pub byte9: u8,
    pub field5: u32,
}

fn log_record_line(event: &mut impl FnMut(String), kind: &str, diff: u32, rec: &RecordInfo) {
    event(format!("{kind}_rec:{diff}"));
    let _ = (rec.id, rec.name.as_str(), rec.byte9, rec.field5);
}

/// 0x006a2b50: when the debug predicate holds, read a 4-byte marker
/// (logging a mismatch when a debug record exists), remember the start
/// position and read the block size. Delete every listed effect, clear
/// the list, read a count and load+insert that many effects. When the
/// debug predicate holds again at the end, log over/under-run against
/// block_size + start, using the record form when a record exists and
/// the version otherwise.
#[allow(clippy::too_many_arguments)]
pub fn load_effect_list(
    debug: &mut impl FnMut() -> bool,
    record: Option<RecordInfo>,
    items: &[ListEntry<i32>],
    start_pos: u32,
    end_pos: u32,
    mut event: impl FnMut(String),
    read_u16: &mut impl FnMut() -> u16,
    load_one: &mut impl FnMut() -> Option<i32>,
) {
    let mut block_size: u32 = 0;
    let mut start: u32 = 0;
    if debug() {
        // The marker read itself is a buffer side effect; its value is
        // only compared against the block tag constant.
        let marker = read_u16() as u32 | ((read_u16() as u32) << 16);
        if marker != 0x424c_4f4b {
            if let Some(rec) = &record {
                event(format!("bad_marker:{}", rec.id));
            }
        }
        start = start_pos;
        block_size = read_u16() as u32;
    }
    for (i, node) in items.iter().enumerate() {
        let has_next = i + 1 < items.len();
        if !has_next && node.item.is_none() {
            break;
        }
        if let Some(item) = node.item {
            event(format!("delete:{item}"));
        }
    }
    event("clear_list".to_string());
    let count = read_u16();
    for _ in 0..count {
        if let Some(effect) = load_one() {
            event(format!("insert:{effect}"));
        }
    }
    if debug() {
        let limit = block_size + start;
        if end_pos > limit {
            let diff = end_pos - limit;
            match &record {
                Some(rec) => log_record_line(&mut event, "over", diff, rec),
                None => event(format!("over_ver:{diff}")),
            }
        } else if end_pos < limit {
            let diff = limit - end_pos;
            match &record {
                Some(rec) => log_record_line(&mut event, "under", diff, rec),
                None => event(format!("under_ver:{diff}")),
            }
        }
    }
}

/// 0x006a3990: total = base size; +6 when the debug predicate holds;
/// +1 unconditionally; +primary size when present; per entry +1 and
/// +size when present. A global debug flag with a record logs the
/// growth. Version >= 65 adds 5, version >= 107 adds 1. All u16 wrap.
pub fn total_size(
    flag: i32,
    base: impl Fn(i32) -> u16,
    debug_pred: bool,
    primary: Option<u16>,
    entries: [Option<u16>; 20],
    record: Option<RecordInfo>,
    version: u8,
    mut event: impl FnMut(String),
) -> u16 {
    let mut total = base(flag);
    let original = total;
    if debug_pred {
        total = total.wrapping_add(6);
    }
    total = total.wrapping_add(1);
    if let Some(size) = primary {
        total = total.wrapping_add(size);
    }
    for entry in entries {
        total = total.wrapping_add(1);
        if let Some(size) = entry {
            total = total.wrapping_add(size);
        }
    }
    if let Some(rec) = &record {
        let grown = total.wrapping_sub(original);
        event(format!("log_rec:{grown}:{}:{}:{}", rec.id, rec.name, rec.field5));
    }
    if version >= 65 {
        total = total.wrapping_add(5);
    }
    if version >= 107 {
        total = total.wrapping_add(1);
    }
    total
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Positions {
    pub begin: i64,
    pub patch: i64,
    pub end: i64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaveOwnerB {
    pub item: Option<i32>,
    pub items: [Option<i32>; 20],
    pub data: u32,
    pub state: u8,
    pub flag: u8,
}

/// 0x006a3a80: save the base part; when the debug predicate holds write
/// the block tag and a zero size placeholder (position remembered);
/// write the primary item presence byte and save it when present; the
/// same for all 20 entries in order; version >= 65 writes data (4) and
/// state (1); version >= 107 writes flag (1); a global debug flag with
/// a record logs the written length; finally, when the debug
/// predicate holds, patch the size at the remembered position.
#[allow(clippy::too_many_arguments)]
pub fn save_owner_b(
    owner: &SaveOwnerB,
    debug: &mut impl FnMut() -> bool,
    version: u8,
    record_flag: bool,
    record: Option<RecordInfo>,
    positions: Positions,
    mut event: impl FnMut(String),
) {
    event("save_base".to_string());
    if debug() {
        event("w_tag".to_string());
        event("w_zero2".to_string());
    }
    event(format!("w1:{}", owner.item.is_some() as u8));
    if let Some(item) = owner.item {
        event(format!("save_item:{item}"));
    }
    for entry in owner.items {
        event(format!("w1:{}", entry.is_some() as u8));
        if let Some(item) = entry {
            event(format!("save_item:{item}"));
        }
    }
    if version >= 65 {
        event(format!("w4:{}", owner.data));
        event(format!("w1:{}", owner.state));
    }
    if version >= 107 {
        event(format!("w1:{}", owner.flag));
    }
    if record_flag {
        if let Some(rec) = &record {
            let len = positions.end - positions.begin;
            event(format!("log_rec:{len}:{}:{}:{}", rec.id, rec.name, rec.field5));
        }
    }
    if debug() {
        event(format!("patch_len:{}", positions.end - positions.patch));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FormKind {
    Weapon { len: u32, model: i32 },
    Biped { model: i32 },
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlotEntry {
    pub inner_head: bool,
    pub form: Option<FormKind>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeInfo {
    pub len: u32,
    pub model: i32,
    pub code: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DestroyState {
    pub primary: Option<SlotEntry>,
    pub slots: [Option<SlotEntry>; 20],
    pub flag_a5: bool,
    pub flag_a6: bool,
    pub flag_a7: bool,
    pub npc_index: Option<i32>,
    pub shape: Option<ShapeInfo>,
    pub found_code: Option<i32>,
}

fn destroy_slot(slot: &Option<SlotEntry>, index: i32, event: &mut impl FnMut(String)) {
    if let Some(slot) = slot {
        if slot.inner_head {
            event("clear_inner".to_string());
        }
        event(format!("cleanup_slot:{index}"));
        event(format!("delete_slot:{index}"));
    }
}

/// 0x006a4010 (destructor): when the primary slot exists and flag a6
/// is set and its form is a weapon with a non-empty model, release the
/// model. When flag a7 is set, resolve the target NPC index (0 when
/// the chain fails) and release the biped model of every slot whose
/// form is biped. Then destroy the primary slot and all 20 slots
/// (inner clear, cleanup, delete). Finally, when flag a5 is set and
/// item/effect exist, release the shape model when its length is
/// positive and the effect lookup returns the effect itself; clear a5.
pub fn destroy_owner(state: &mut DestroyState, mut event: impl FnMut(String)) {
    if state.flag_a6 {
        if let Some(slot) = &state.primary {
            if let Some(FormKind::Weapon { len, model }) = slot.form {
                if len > 0 {
                    event(format!("release_model:{model}"));
                }
            }
        }
    }
    if state.flag_a7 {
        let index = state.npc_index.unwrap_or(0);
        for slot in &state.slots {
            if let Some(slot) = slot {
                if let Some(FormKind::Biped { model }) = slot.form {
                    event(format!("release_biped:{model}:{index}"));
                }
            }
        }
    }
    let primary = state.primary.take();
    destroy_slot(&primary, -1, &mut event);
    for (i, slot) in state.slots.iter().enumerate() {
        destroy_slot(slot, i as i32, &mut event);
    }
    state.slots = [None; 20];
    if state.flag_a5 {
        if let Some(shape) = &state.shape {
            if shape.len > 0 && state.found_code == Some(shape.code) {
                event(format!("release_model:{}", shape.model));
            }
        }
        state.flag_a5 = false;
    }
}
