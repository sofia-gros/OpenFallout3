//! Value-store entries and small field operations.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ValueEntry {
    pub value: f32,
    pub enabled: bool,
    pub pending: bool,
    pub dirty: bool,
}

#[derive(Clone, Debug)]
pub struct ValueStore {
    pub entries: [ValueEntry; 73],
}

impl Default for ValueStore {
    fn default() -> Self {
        ValueStore { entries: [ValueEntry::default(); 73] }
    }
}

/// Zero every entry value and enable it, indices 0..73 in order.
pub fn reset_entries(store: &mut ValueStore) {
    for i in 0..73 {
        store.entries[i].value = 0.0;
        store.entries[i].enabled = true;
    }
}

/// If index <= 72: clear pending, then store the value.
pub fn set_value(store: &mut ValueStore, index: u32, value: f32) {
    if index <= 72 {
        store.entries[index as usize].pending = false;
        store.entries[index as usize].value = value;
    }
}

/// Mark cache entries dirty for each dependent index in [0, 73),
/// but only when the dependent list exists and its count is nonzero.
pub fn mark_dependents(store: &mut ValueStore, dependents: &[i32], count: i32) {
    if !dependents.is_empty() && count != 0 {
        for i in 0..count {
            let d = dependents[i as usize];
            if d >= 0 && d < 73 {
                store.entries[d as usize].dirty = true;
            }
        }
    }
}

/// Set flag on and value to zero for all 73 entries, in order.
pub fn init_entries(entries: &mut [ValueEntry; 73]) {
    for i in 0..73 {
        entries[i].enabled = true;
        entries[i].value = 0.0;
    }
}

/// Write defaults through optional out-pointers: int gets 0 first,
/// then float gets 1.0; always returns true.
pub fn default_pair(pf: &mut Option<f32>, pi: &mut Option<i32>) -> bool {
    if let Some(p) = pi.as_mut() {
        *p = 0;
    }
    if let Some(p) = pf.as_mut() {
        *p = 1.0;
    }
    true
}

/// Negative stored float reads back as 0.0, otherwise as stored.
pub fn clamp_nonnegative(v: f32) -> f32 {
    if v < 0.0 { 0.0 } else { v }
}

pub fn or_fields(a: i32, b: i32) -> i32 { a | b }

pub fn and_not_mask(value: &mut i32, mask: i32) { *value &= !mask; }

pub fn add_float(value: &mut f32, amount: f32) { *value += amount; }

pub fn sub_float(value: &mut f32, amount: f32) { *value -= amount; }

/// Returns 1 when (field AND mask) is nonzero; the boolean result is
/// widened to a signed char in the original, modelled here as i8 of 0/1.
pub fn mask_hit(field: i32, mask: i32) -> i8 { ((field & mask) != 0) as i8 }

pub fn max_float(a: f32, b: f32) -> f32 { if a > b { a } else { b } }

/// When flag bit 3 is set and state is 4 or 9, returns state + 1;
/// otherwise returns state unchanged.
pub fn state_bump(flag_bit3_set: bool, state: u32) -> u32 {
    if flag_bit3_set {
        let s = state;
        if s == 4 || s == 9 {
            return s + 1;
        }
    }
    state
}

/// Store a pair of values into the holder fields, in order.
pub fn set_pair(holder: &mut (u16, u32), value: u16, count: u32) {
    holder.0 = value;
    holder.1 = count;
}

/// Subtract the shared step global (seam) from the stored field.
pub fn subtract_global_step(field: &mut f32, global_step: f32) {
    *field -= global_step;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slot {
    pub value: u32,
    pub enabled: u8,
    pub extra: u32,
}

/// Return a copy of the slot at the given index.
pub fn slot_at(slots: &[Slot], index: u32) -> Slot { slots[index as usize] }

/// Copy the slot out, then overwrite its fields in value/enabled/extra order.
pub fn set_slot(slots: &mut [Slot], index: u32, value: u32, enabled: u8, extra: u32) {
    let mut slot = slots[index as usize];
    slot.value = value;
    slot.enabled = enabled;
    slot.extra = extra;
    slots[index as usize] = slot;
}

/// Store three components in x, y, z order.
pub fn set_components(dst: &mut [i32; 3], x: i32, y: i32, z: i32) {
    dst[0] = x;
    dst[1] = y;
    dst[2] = z;
}
