// WV-D3 bundle A continued: global list clearing (0x006c3990), a
// node-chain size sum with a debug report (0x006c6630), and a map
// insert with flag update (0x006ca2d0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Global-state setter called with true.
pub const SET_GLOBAL_STATE: u32 = 0x006c_1960;
/// Payload and record cleanup calls.
pub const PAYLOAD_CLEAN: u32 = 0x006c_6e80;
pub const RECORD_CLEAN: u32 = 0x006c_1760;
/// List clear.
pub const LIST_CLEAR: u32 = 0x006c_8220;
/// Manager check, per-item size, form lookup, debug print.
pub const MANAGER_CHECK: u32 = 0x006d_aa00;
pub const ITEM_SIZE: u32 = 0x006c_7040;
pub const FORM_LOOKUP: u32 = 0x0045_5190;
pub const DEBUG_PRINT: u32 = 0x00c2_4b70;
/// Form name through its table (named seam, no canon address).
pub const FORM_NAME: u32 = 0xFFFF_00d0;
/// Map insert and the form predicate.
pub const MAP_INSERT: u32 = 0x007a_7290;
pub const FORM_PRED: u32 = 0x004e_6b10;

/// 0x006c3990 - clear the three global lists: set the global flag
/// byte and call the state setter with true. Walk the record list
/// from its embedded head (stop at a node with no next and no data):
/// for each record, when it has a payload, clean the payload
/// (0x006c6e80), free it and clear the pointer; then clean the
/// record's values (0x006c1760) and free the record. Clear the list
/// (0x006c8220). Walk the second list the same way, freeing each
/// data pointer, then clear it and clear the third list.
/// Lists are index models: data id at +0x00, next index+1 at +0x04,
/// node 0 is the embedded head. Records hold the payload id at
/// +0x04.
pub fn und_6c3990(
    seam: Seam,
    heap: &mut Obj,
    globals: &mut Obj,
    rec_nodes: &mut [Obj],
    records: &mut [Obj],
    payloads: &mut [Obj],
    data_nodes: &mut [Obj],
) {
    globals.set_byte(0x00, 1);
    seam_call(seam, SET_GLOBAL_STATE, heap, &[1]);
    let mut idx = 0usize;
    loop {
        let (data_id, next) = {
            let n = &rec_nodes[idx];
            (n.word(0x00) as i64, n.word(0x04) as i64)
        };
        if next == 0 && data_id == 0 {
            break;
        }
        if data_id != 0 {
            let rec = &mut records[(data_id - 1) as usize];
            let payload_id = rec.word(0x04) as i64;
            if payload_id != 0 {
                seam_call(seam, PAYLOAD_CLEAN, &mut payloads[(payload_id - 1) as usize], &[]);
                seam_call(seam, HEAP_FREE, heap, &[payload_id]);
                rec.set_word(0x04, 0);
            }
            seam_call(seam, RECORD_CLEAN, rec, &[]);
            seam_call(seam, HEAP_FREE, heap, &[data_id]);
        }
        if next == 0 {
            break;
        }
        idx = (next - 1) as usize;
    }
    seam_call(seam, LIST_CLEAR, &mut rec_nodes[0], &[]);
    let mut idx = 0usize;
    loop {
        let (data_id, next) = {
            let n = &data_nodes[idx];
            (n.word(0x00) as i64, n.word(0x04) as i64)
        };
        if next == 0 && data_id == 0 {
            break;
        }
        if data_id != 0 {
            seam_call(seam, HEAP_FREE, heap, &[data_id]);
        }
        if next == 0 {
            break;
        }
        idx = (next - 1) as usize;
    }
    seam_call(seam, LIST_CLEAR, &mut data_nodes[0], &[]);
    seam_call(seam, LIST_CLEAR, heap, &[]);
}

/// 0x006c6630 - wrapping u16 size sum over a node chain: the result
/// starts at 6 when the manager check (0x006daa00) is non-zero, then
/// gains 2, each node's item size (0x006c7040), and a final 2. When
/// the debug premise flag is set and the manager has a record (id at
/// +0x88), look the form up by the record id (0x00455190) and emit
/// the debug print (0x00c24b70) with (format id, result, record id,
/// form name id, the record's flags word read unaligned at +0x05,
/// 0xc0, second string id).
pub fn und_6c6630(
    seam: Seam,
    host: &mut Obj,
    nodes: &[Obj],
    items: &mut [Obj],
    manager: &mut Obj,
    record: &Obj,
    debug_flag: bool,
    fmt_id: i64,
    fmt2_id: i64,
) -> u16 {
    let mut result: u16 = 0;
    if seam_call(seam, MANAGER_CHECK, manager, &[]) != 0 {
        result = 6;
    }
    result = result.wrapping_add(2);
    let mut idx = if nodes.is_empty() { 0 } else { 1 };
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let item_id = node.word(0x00) as i64;
        let next = node.word(0x04) as i64;
        if next == 0 && item_id == 0 {
            break;
        }
        if item_id != 0 {
            let s = seam_call(seam, ITEM_SIZE, &mut items[(item_id - 1) as usize], &[]);
            result = result.wrapping_add(s as u16);
        }
        idx = next;
    }
    result = result.wrapping_add(2);
    if debug_flag {
        let record_id = manager.word(0x88) as i64;
        if record_id != 0 {
            let form = seam_call(seam, FORM_LOOKUP, host, &[record.word(0x00) as i64]);
            let name = seam_call(seam, FORM_NAME, host, &[form]);
            let flags = (record.byte(0x05) as i64)
                | ((record.byte(0x06) as i64) << 8)
                | ((record.byte(0x07) as i64) << 16)
                | ((record.byte(0x08) as i64) << 24);
            seam_call(
                seam,
                DEBUG_PRINT,
                host,
                &[fmt_id, result as i64, record.word(0x00) as i64, name, flags, 0xc0, fmt2_id],
            );
            let _ = record_id;
        }
    }
    result
}

/// 0x006ca2d0 - insert (form, arg) into the map under the form's key
/// word at +0x0c (or the given id when there is no form), via
/// 0x007a7290, then update the map flags word at +0x10: no form sets
/// bits 6; else the form's virtual at byte offset 0x60 decides: when
/// non-zero, the predicate 0x004e6b10 sets bit 2 when true and bit 4
/// when false; when zero, a form type byte of 0x43 at +0x04 sets
/// bit 4.
pub fn und_6ca2d0(seam: Seam, map: &mut Obj, form: Option<&mut Obj>, form_id: i64, id: i64, arg: i64) {
    match form {
        None => {
            seam_call(seam, MAP_INSERT, map, &[id, 0, arg]);
            let f = map.word(0x10);
            map.set_word(0x10, f | 6);
        }
        Some(form) => {
            let key = form.word(0x0c) as i64;
            seam_call(seam, MAP_INSERT, map, &[key, form_id, arg]);
            if vdispatch(seam, form, 0x60, &[]) != 0 {
                if seam_call(seam, FORM_PRED, form, &[]) != 0 {
                    let f = map.word(0x10);
                    map.set_word(0x10, f | 2);
                } else {
                    let f = map.word(0x10);
                    map.set_word(0x10, f | 4);
                }
            } else if form.byte(0x04) == 0x43 {
                let f = map.word(0x10);
                map.set_word(0x10, f | 4);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_flags() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut map = Obj::new(None);
        und_6ca2d0(&mut seam, &mut map, None, 0, 7, 0);
        assert_eq!(map.word(0x10), 6);
    }

    #[test]
    fn size_sum() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == ITEM_SIZE { 10 } else { 0 }
        };
        let mut host = Obj::new(None);
        let mut nodes = vec![Obj::new(None)];
        nodes[0].set_word(0x00, 1);
        let mut items = vec![Obj::new(None)];
        let mut mgr = Obj::new(None);
        let record = Obj::new(None);
        let r = und_6c6630(&mut seam, &mut host, &nodes, &mut items, &mut mgr, &record, false, 0, 0);
        assert_eq!(r, 14);
    }
}
