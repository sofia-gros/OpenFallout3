// WV-D3 bundle A continued: the global drain loop (0x00727a10),
// the pending-entry release (0x00727d60), and the shader entry
// load (0x00727c60).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const LIST_CLEAR: u32 = 0x006c_8220;
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// The current object's table process entry (named seam).
pub const TABLE_PROCESS: u32 = 0xFFFF_00f6;
/// Pending-entry target call.
pub const ENTRY_CALL: u32 = 0x0042_9640;
/// Path probe, entry create, string duplicate, entry set-name.
pub const PATH_PROBE: u32 = 0x00bc_7d50;
pub const ENTRY_CREATE: u32 = 0x0042_9eb0;
pub const STR_DUP: u32 = 0x00a5_b690;
pub const ENTRY_SETNAME: u32 = 0xFFFF_00f8;
/// Path formatting (named seam).
pub const PATH_FORMAT: u32 = 0xFFFF_00f7;

/// 0x00727a10 - drain the global work list: the globals block
/// holds the current object id at +0x00 and the list head node id
/// at +0x04 (nodes hold value id at +0x00, next id at +0x04 as raw
/// ids in this global model). While a node or a current object
/// exists: process the current object through its table (named
/// seam); reload the head; when a node exists, pop it (head =
/// node.next, current = node.value, node.next = 0), clear it
/// (0x006c8220) and free it (0x0086ba60), and reload the head;
/// otherwise set the current object to zero.
pub fn und_727a10(seam: Seam, globals: &mut Obj, heap: &mut Obj, nodes: &mut [Obj], objects: &mut [Obj]) {
    loop {
        let mut node_id = globals.word(0x04) as i64;
        let current = globals.word(0x00) as i64;
        if node_id == 0 && current == 0 {
            return;
        }
        if current != 0 {
            seam_call(seam, TABLE_PROCESS, &mut objects[(current - 1) as usize], &[]);
        }
        node_id = globals.word(0x04) as i64;
        if node_id != 0 {
            let node = &mut nodes[(node_id - 1) as usize];
            let next = node.word(0x04) as i64;
            let value = node.word(0x00) as i64;
            globals.set_word(0x04, next as u32);
            globals.set_word(0x00, value as u32);
            node.set_word(0x04, 0);
            seam_call(seam, LIST_CLEAR, node, &[]);
            seam_call(seam, HEAP_FREE, heap, &[node_id]);
        } else {
            globals.set_word(0x00, 0);
        }
    }
}

/// 0x00727d60 - when the global pending entry (globals word +0x00)
/// exists, call the target (0x00429640) with (the entry's word at
/// +0x08, 1, 1) and clear the global.
pub fn und_727d60(seam: Seam, globals: &mut Obj, entries: &[Obj], target: &mut Obj) {
    let entry_id = globals.word(0x00) as i64;
    if entry_id != 0 {
        let v = entries[(entry_id - 1) as usize].word(0x08) as i64;
        seam_call(seam, ENTRY_CALL, target, &[v, 1, 1]);
        globals.set_word(0x00, 0);
    }
}

/// 0x00727c60 - load the shader entry: clear the global entry
/// (globals word +0x00); format the path (named seam with the two
/// premise string ids into the premise buffer id); when the
/// premise device flag is set and the path probe (0x00bc7d50 with
/// (buffer, 0, 0, -1)) succeeds: create the entry (0x00429eb0 with
/// (buffer, 0, 1, 0, 0, 0)) into the global; duplicate the string
/// (0x00a5b690 with the buffer) as a refcounted name handle and set
/// it as the entry's name (named seam); the temporary handle's
/// refcount (modelled as the handle block's word +0x00, standing
/// for the count stored before the string data) is decremented on
/// scope exit when it is not the null handle premise.
#[allow(clippy::too_many_arguments)]
pub fn und_727c60(
    seam: Seam,
    globals: &mut Obj,
    singleton: &mut Obj,
    entries: &mut [Obj],
    handles: &mut [Obj],
    fmt_ids: [i64; 2],
    buffer_id: i64,
    device_flag: bool,
    null_handle: i64,
) {
    globals.set_word(0x00, 0);
    seam_call(seam, PATH_FORMAT, globals, &[fmt_ids[0], fmt_ids[1], buffer_id]);
    if !device_flag {
        return;
    }
    if seam_call(seam, PATH_PROBE, globals, &[buffer_id, 0, 0, -1]) == 0 {
        return;
    }
    let entry = seam_call(seam, ENTRY_CREATE, singleton, &[buffer_id, 0, 1, 0, 0, 0]);
    globals.set_word(0x00, entry as u32);
    let handle = seam_call(seam, STR_DUP, globals, &[buffer_id]);
    if entry != 0 {
        seam_call(seam, ENTRY_SETNAME, &mut entries[(entry - 1) as usize], &[handle]);
    }
    if handle != null_handle && handle != 0 {
        let h = &mut handles[(handle - 1) as usize];
        let c = h.word(0x00);
        h.set_word(0x00, c.wrapping_sub(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_pending() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut globals = Obj::new(None);
        globals.set_word(0x00, 1);
        let mut entries = vec![Obj::new(None)];
        entries[0].set_word(0x08, 42);
        let mut target = Obj::new(None);
        und_727d60(&mut seam, &mut globals, &entries, &mut target);
        assert_eq!(globals.word(0x00), 0);
    }
}
