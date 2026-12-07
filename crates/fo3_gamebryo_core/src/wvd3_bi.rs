// WV-D3 continuation: two routines (0x0078c510, 0x0073f500).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HELPER_ENABLED: u32 = 0x0045_f3e0;
pub const MANAGER_CALL: u32 = 0x00ae_4250;
pub const LIST_DESTROY2: u32 = 0x006c_8220;
pub const HEAP_FREE6: u32 = 0x0086_ba60;
pub const HEAP_ALLOC4: u32 = 0x0086_b930;
pub const FIND_ENTRY: u32 = 0xFFFF_011a;
pub const GET_STATUS: u32 = 0xFFFF_011b;
pub const NEW_ENTRY: u32 = 0xFFFF_011c;

/// 0x0078c510 - dispatch the flagged special actors: for each
/// actor in the range (start word at +0x14, end word at +0x28)
/// whose special virtual (byte offset 0x100) passes: take its
/// helper (virtual at byte offset 0x1e4); the helper's enabled
/// call (0x0045f3e0) decides. When the actor's flagged byte
/// (+0x142) is set and the helper is enabled: call the manager
/// (0x00ae4250 with (the actor's object from its virtual at
/// byte offset 0x1d0, 0)) and clear the flagged byte.
pub fn und_78c510(
    seam: Seam,
    this: &Obj,
    actors: &mut [Obj],
    array: &[i64],
    helpers: &mut [Obj],
    manager: &mut Obj,
) {
    let mut i = this.word(0x14) as i64;
    let end = this.word(0x28) as i64;
    while i < end {
        let a_id = array[i as usize];
        i += 1;
        if a_id == 0 {
            continue;
        }
        let a = &mut actors[(a_id - 1) as usize];
        if vdispatch(seam, a, 0x100, &[]) == 0 {
            continue;
        }
        let helper = vdispatch(seam, a, 0x1e4, &[]);
        let enabled = if helper != 0 {
            seam_call(seam, HELPER_ENABLED, &mut helpers[(helper - 1) as usize], &[]) != 0
        } else {
            false
        };
        if a.byte(0x142) != 0 && enabled {
            let object = vdispatch(seam, a, 0x1d0, &[]);
            seam_call(seam, MANAGER_CALL, manager, &[object, 0]);
            a.set_byte(0x142, 0);
        }
    }
}

/// Copy one entry into another, per the canon's field list:
/// key (+0x00), value (+0x04), the b1e byte (+0x1e), state
/// (+0x08), the b1c byte (+0x1c), the b1d byte (+0x1d), end
/// (+0x20), the b1f byte (+0x1f); when the source time float
/// (+0x18) is above the float minimum, also the position
/// (+0x0c..+0x14) and the time bits word (+0x18).
fn entry_copy(dst: &mut Obj, src: &Obj) {
    dst.set_word(0x00, src.word(0x00));
    dst.set_word(0x04, src.word(0x04));
    dst.set_byte(0x1e, src.byte(0x1e));
    dst.set_word(0x08, src.word(0x08));
    dst.set_byte(0x1c, src.byte(0x1c));
    dst.set_byte(0x1d, src.byte(0x1d));
    dst.set_word(0x20, src.word(0x20));
    dst.set_byte(0x1f, src.byte(0x1f));
    if src.f32_at(0x18) > f32::MIN {
        for off in [0x0c, 0x10, 0x14, 0x18] {
            dst.set_word(off, src.word(off));
        }
    }
}

/// Add an entry to a list head node (the canon's node add: an
/// empty head takes the entry; otherwise a new node takes the
/// old item and links after the head, and the head takes the
/// entry).
fn list_add(nodes: &mut Vec<Obj>, head: i64, entry: i64) {
    if head == 0 {
        return;
    }
    let old = nodes[(head - 1) as usize].word(0x00) as i64;
    if old == 0 {
        nodes[(head - 1) as usize].set_word(0x00, entry as u32);
    } else {
        let old_next = nodes[(head - 1) as usize].word(0x04);
        let mut nn = Obj::new(None);
        nn.set_word(0x00, old as u32);
        nn.set_word(0x04, old_next);
        nodes.push(nn);
        let new_idx = nodes.len() as i64;
        nodes[(head - 1) as usize].set_word(0x04, new_idx as u32);
        nodes[(head - 1) as usize].set_word(0x00, entry as u32);
    }
}

/// One pending-list merge of 0x0073f500: walk the pending head's
/// nodes (item at +0x00, next index+1 at +0x04; stop at a node
/// with no item): find the entry by its key (the find seam,
/// with the second-list flag); when missing, allocate a fresh
/// entry (modelled) and add it to the target head; copy the
/// pending entry into it; free the pending entry (0x0086ba60).
/// Returns whether anything changed. Afterwards the pending
/// head is destroyed (0x006c8220).
#[allow(clippy::too_many_arguments)]
fn merge_pending(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    nodes: &mut Vec<Obj>,
    entries: &mut Vec<Obj>,
    pending_head: i64,
    target_head: i64,
    second: bool,
) -> bool {
    let mut changed = false;
    let mut idx = pending_head;
    while idx != 0 {
        let (p_id, next) = {
            let n = &nodes[(idx - 1) as usize];
            (n.word(0x00) as i64, n.word(0x04) as i64)
        };
        if p_id == 0 {
            break;
        }
        let key = entries[(p_id - 1) as usize].word(0x00) as i64;
        let mut q = seam_call(seam, FIND_ENTRY, this, &[key, second as i64]);
        if q == 0 {
            seam_call(seam, NEW_ENTRY, heap, &[]);
            entries.push(Obj::new(None));
            q = entries.len() as i64;
            list_add(nodes, target_head, q);
        }
        let src = entries[(p_id - 1) as usize].clone();
        entry_copy(&mut entries[(q - 1) as usize], &src);
        changed = true;
        seam_call(seam, HEAP_FREE6, heap, &[p_id]);
        idx = next;
    }
    if pending_head != 0 {
        seam_call(seam, LIST_DESTROY2, &mut nodes[(pending_head - 1) as usize], &[]);
    }
    changed
}

/// 0x0073f500 - merge the pending entry lists into the main
/// lists: the first pending list (head word at +0x260) merges
/// into the first list (head word at +0x254) with the find flag
/// false; when anything changed, the actor's status (the status
/// seam) gets its dirty byte (+0xc5) set when it exists. The
/// second pending list (head word at +0x264) merges into the
/// second list (head word at +0x258) with the find flag true,
/// without the status step. The find and status calls are
/// virtuals whose slots the canon file does not isolate, so
/// they are modelled as named seams.
#[allow(clippy::too_many_arguments)]
pub fn und_73f500(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    nodes: &mut Vec<Obj>,
    entries: &mut Vec<Obj>,
    actor: &mut Obj,
    statuses: &mut [Obj],
) {
    let changed = merge_pending(
        seam,
        this,
        heap,
        nodes,
        entries,
        this.word(0x260) as i64,
        this.word(0x254) as i64,
        false,
    );
    if changed {
        let s = seam_call(seam, GET_STATUS, actor, &[]);
        if s != 0 {
            statuses[(s - 1) as usize].set_byte(0xc5, 1);
        }
    }
    merge_pending(
        seam,
        this,
        heap,
        nodes,
        entries,
        this.word(0x264) as i64,
        this.word(0x258) as i64,
        true,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut nodes: Vec<Obj> = Vec::new();
        let mut entries: Vec<Obj> = Vec::new();
        let mut actor = Obj::new(None);
        let mut statuses: Vec<Obj> = Vec::new();
        und_73f500(&mut seam, &mut this, &mut heap, &mut nodes, &mut entries, &mut actor, &mut statuses);
    }
}
