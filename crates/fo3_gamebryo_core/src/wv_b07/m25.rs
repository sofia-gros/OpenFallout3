//! m25: refcounted resize, idle reorder, body-part data load.
use crate::common::*;

// ---- 005574c0: refcounted handle array resize ----

/// Equal size returns. Shrinking releases each non-null slot in
/// [newSize, size) (assign null) and decrements the count per release,
/// then size = newSize. The old array is kept aside; capacity becomes
/// newSize; a positive size allocates a fresh array, copy-assigns the
/// surviving slots and null-assigns the rest; zero nulls the pointer.
/// The old array is deleted (releasing its handles) last.
pub fn resize_ref_array(
    slots: &mut Vec<Option<u32>>,
    capacity: u16,
    new_size: u32,
    count: &mut u32,
    trace: &mut Trace,
) -> u16 {
    if new_size == capacity as u32 {
        return capacity;
    }
    let size = slots.len() as u32;
    if new_size < size {
        for i in new_size..size {
            if slots[i as usize].is_some() {
                ev(trace, format!("release-slot:{}", i));
                slots[i as usize] = None;
                *count -= 1;
            }
        }
        slots.truncate(new_size as usize);
    }
    let new_capacity = new_size as u16;
    if new_size > 0 {
        ev(trace, format!("alloc-array:{}", new_capacity));
        slots.resize(new_size as usize, None);
    } else {
        slots.clear();
    }
    ev(trace, "delete-old-array".into());
    new_capacity
}

// ---- 005531d0: idle list reorder ----

pub enum IdleScan {
    NotIdle,
    IsSelf,
    IsChild,
}

/// Null list returns. Scan the list: non-idle entries count as
/// removed; self records its index; the first entry whose next points
/// at self is the child (later ones log "Multiple next idles"). When
/// self and child exist and the child is not already right after self:
/// extract the child, compact, adjust removed when the child preceded
/// self, insert the child at self - removed + 1, compact again, and
/// recurse into the child.
pub fn reorder_idle_list(
    has_list: bool,
    scan: &[IdleScan],
    trace: &mut Trace,
) {
    if !has_list {
        return;
    }
    let mut removed: i64 = 0;
    let mut self_idx: i64 = -1;
    let mut first: i64 = -1;
    for (i, entry) in scan.iter().enumerate() {
        match entry {
            IdleScan::NotIdle => removed += 1,
            IdleScan::IsSelf => self_idx = i as i64,
            IdleScan::IsChild => {
                if first == -1 {
                    first = i as i64;
                } else {
                    ev(trace, "log:multiple-next-idles".into());
                }
            }
        }
    }
    if self_idx != -1 && first != -1 && first != self_idx + 1 {
        ev(trace, format!("extract-at:{}", first));
        ev(trace, "compact".into());
        if first < self_idx {
            removed += 1;
        }
        ev(trace, format!("insert-at:{}", self_idx - removed + 1));
        ev(trace, "compact".into());
        ev(trace, "recurse-child".into());
    }
}

// ---- 00542b80: body-part data record load ----

pub enum PartChunk {
    EditorId,
    Bounds,
    Model,
    Part,
    Ragdoll,
    Other(u32),
    End,
}

/// The record type byte must be 0x57. Base load, then the chunk loop:
/// EDID sets the editor id; OBND reads the bounds subrecord; MODL and
/// MODT run the model load; PNAM/BPNN/BPTN create a part — a failed
/// part load logs, deletes the part and fails the whole load; after a
/// part, peeking a following part-family or RAGA tag logs "advanced
/// too far" and marks recovery; a changed warning counter logs the
/// part warnings; the part is appended either way. RAGA reads the
/// ragdoll id. The loop advances unless recovered or exhausted.
pub fn load_body_part_data(
    type_ok: bool,
    chunks: &[PartChunk],
    part_loads: &[bool],
    part_warnings_changed: &[bool],
    peeked: &[u32],
    trace: &mut Trace,
) -> bool {
    if !type_ok {
        return false;
    }
    ev(trace, "base-load".into());
    let mut part_index = 0usize;
    for chunk in chunks {
        let mut recovered = false;
        match chunk {
            PartChunk::EditorId => ev(trace, "set-editor-id".into()),
            PartChunk::Bounds => ev(trace, "read-bounds".into()),
            PartChunk::Model => ev(trace, "load-model".into()),
            PartChunk::Part => {
                ev(trace, "create-part".into());
                if !part_loads[part_index] {
                    ev(trace, "log:part-load-failed".into());
                    ev(trace, "delete-part".into());
                    return false;
                }
                let peek = peeked[part_index];
                if peek == 0x4e4e_5042 || peek == 0x4147_4152 || peek == 0x4d41_4e50 || peek == 0x4e54_5042 {
                    ev(trace, "log:advanced-too-far".into());
                    recovered = true;
                }
                if part_warnings_changed[part_index] {
                    ev(trace, "log:part-warnings".into());
                }
                ev(trace, "append-part".into());
                part_index += 1;
            }
            PartChunk::Ragdoll => ev(trace, "read-ragdoll-id".into()),
            PartChunk::Other(_) => {}
            PartChunk::End => break,
        }
        let _ = recovered;
    }
    true
}

// ---- 00543be0: single reference fix (alternate cast target) ----

/// Identical protocol to the single-resource resolution: a nonzero
/// stored value resolves through the context; failure logs by name
/// when the context has one, else by id.
pub fn fix_single_reference(
    stored: &mut Option<u32>,
    context_has_name: bool,
    resolved_ok: bool,
    trace: &mut Trace,
) {
    crate::m23::resolve_single_resource(stored, context_has_name, resolved_ok, trace);
}
