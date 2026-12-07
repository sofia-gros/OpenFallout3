// WV-D3 bundle A continued: big field constructor, wrapper
// constructors and the handler-chain dispatch (0x0057axxx-0x00621xxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Context setup / enable calls for 0x0057e870.
pub const CTX_SETUP: u32 = 0x00aa_5120;
pub const CTX_ENABLE: u32 = 0x00aa_5440;
/// String copy into a fixed buffer.
pub const STR_COPY: u32 = 0x00bc_8820;
/// Named seam: the manager's accept call in 0x0057e900.
pub const SEAM_MGR_DO: u32 = 0xFFFF_00a0;

/// 0x0057afc0 - field constructor: store the premise table address
/// at +0x00. Zero the ten vectors at +0x3c (12 bytes each), the
/// vectors at +0xb4 and +0xc0. Zero the words at +0x20, +0x24, +0x2c,
/// +0x28, +0x30, +0x34, +0x38 (in that order); store null into the
/// smart pointers at +0x04 and +0x08; store the premise float at
/// +0xec, 4 at +0xf8, 0 at +0x0c, 0 at +0x1c, 0.0 at +0xf0, and 0 at
/// +0x18, +0x14, +0x10, +0x11c, +0x124, +0x120, +0x128. Fill the ten
/// vectors and the +0xc0 vector with the premise constant vector.
/// Then 0.0 at +0xcc, 1.0 at +0xd0, 1.0 at +0xf4, 0.0 at +0x110;
/// allocate and construct the small object (its two words zeroed by
/// construction) into +0xfc; 0.0 at +0x100, 0 at +0x108, the second
/// premise float at +0x10c and 0x20 at +0x118.
pub fn und_57afc0(
    seam: Seam,
    obj: &mut Obj,
    small: &mut Obj,
    table_addr: u32,
    const_vec: [f32; 3],
    float_a: f32,
    float_b: f32,
) {
    obj.set_word(0x00, table_addr);
    for i in 0..10usize {
        for k in 0..3 {
            obj.set_f32(0x3c + i * 12 + k * 4, 0.0);
        }
    }
    for base in [0xb4usize, 0xc0] {
        for k in 0..3 {
            obj.set_f32(base + k * 4, 0.0);
        }
    }
    for off in [0x20usize, 0x24, 0x2c, 0x28, 0x30, 0x34, 0x38] {
        obj.set_word(off, 0);
    }
    obj.set_word(0x04, 0);
    obj.set_word(0x08, 0);
    obj.set_f32(0xec, float_a);
    obj.set_word(0xf8, 4);
    obj.set_word(0x0c, 0);
    obj.set_word(0x1c, 0);
    obj.set_f32(0xf0, 0.0);
    for off in [0x18usize, 0x14, 0x10, 0x11c, 0x124, 0x120, 0x128] {
        obj.set_word(off, 0);
    }
    for i in 0..10usize {
        for k in 0..3 {
            obj.set_f32(0x3c + i * 12 + k * 4, const_vec[k]);
        }
    }
    for k in 0..3 {
        obj.set_f32(0xc0 + k * 4, const_vec[k]);
    }
    obj.set_f32(0xcc, 0.0);
    obj.set_f32(0xd0, 1.0);
    obj.set_f32(0xf4, 1.0);
    obj.set_f32(0x110, 0.0);
    let id = seam_call(seam, HEAP_ALLOC, obj, &[8]);
    seam_call(seam, SEAM_CONSTRUCT, small, &[]);
    small.set_word(0x00, 0);
    small.set_word(0x04, 0);
    obj.set_word(0xfc, id as u32);
    obj.set_f32(0x100, 0.0);
    obj.set_word(0x108, 0);
    obj.set_f32(0x10c, float_b);
    obj.set_word(0x118, 0x20);
}

/// 0x0057e870 - wrapper constructor: the base construction runs with
/// mode 3 (construct seam), the input is stored at +0x30, then the
/// context setup (0x00aa5120 with the context) and the enable call
/// (0x00aa5440 with 1) run in order.
pub fn und_57e870(seam: Seam, obj: &mut Obj, input_id: i64, context_id: i64) {
    seam_call(seam, SEAM_CONSTRUCT, obj, &[3]);
    obj.set_word(0x30, input_id as u32);
    seam_call(seam, CTX_SETUP, obj, &[context_id]);
    seam_call(seam, CTX_ENABLE, obj, &[1]);
}

/// 0x0057e900 - create and submit an item: when the second argument
/// exists, copy its string into a 0x104-byte local buffer
/// (0x00bc8820). Allocate and construct the item with both arguments,
/// then submit it to the global manager (named seam).
pub fn und_57e900(seam: Seam, host: &mut Obj, item: &mut Obj, manager: &mut Obj, edi_id: i64, esi_id: i64) {
    if esi_id != 0 {
        seam_call(seam, STR_COPY, host, &[esi_id, 0x104]);
    }
    let id = seam_call(seam, HEAP_ALLOC, host, &[0x38]);
    seam_call(seam, SEAM_CONSTRUCT, item, &[edi_id, esi_id]);
    seam_call(seam, SEAM_MGR_DO, manager, &[id]);
}

/// 0x00621430 - handler-chain dispatch: walk the global handler list
/// (nodes[0] is the global head node; handler at node +0x00, next at
/// node +0x04): a null handler ends the walk, and a handler whose
/// enabled test (its table's first entry, modelled as a dispatch at
/// byte offset 0x00 with the tile) returns true also ends it. Then
/// dispatch the menu through its table's first entry (byte offset
/// 0x00) with (key, tile).
pub fn und_621430(
    seam: Seam,
    nodes: &[Obj],
    handlers: &mut [Obj],
    menu: &mut Obj,
    key: i64,
    tile_id: i64,
) {
    let mut idx = 0usize;
    loop {
        let node = &nodes[idx];
        let handler = node.word(0x00) as i64;
        if handler == 0 {
            break;
        }
        let enabled = vdispatch(seam, &mut handlers[(handler - 1) as usize], 0x00, &[tile_id]);
        if enabled != 0 {
            break;
        }
        let next = node.word(0x04);
        if next == 0 {
            break;
        }
        idx = (next - 1) as usize;
    }
    vdispatch(seam, menu, 0x00, &[key, tile_id]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn afc0_fields() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == HEAP_ALLOC {
                0x33
            } else {
                0
            }
        };
        let (mut obj, mut small) = (Obj::new(None), Obj::new(None));
        und_57afc0(&mut seam, &mut obj, &mut small, 0x99, [1.0, 2.0, 3.0], 0.5, 0.25);
        assert_eq!(obj.word(0x00), 0x99);
        assert_eq!(obj.f32_at(0x3c), 1.0);
        assert_eq!(obj.f32_at(0xc0 + 8), 3.0);
        assert_eq!(obj.f32_at(0xb4), 0.0);
        assert_eq!(obj.word(0xf8), 4);
        assert_eq!(obj.word(0xfc), 0x33);
        assert_eq!(obj.word(0x118), 0x20);
        assert_eq!(obj.f32_at(0xec), 0.5);
    }

    #[test]
    fn handler_walk_stops_on_enabled() {
        let log = RefCell::new(Vec::new());
        let mut seam = |_c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log.borrow_mut().push(a.to_vec());
            // enabled test: tile arg 5 means enabled
            (a[0] == 5) as i64
        };
        let mut n0 = Obj::new(None);
        n0.set_word(0x00, 1);
        n0.set_word(0x04, 2);
        let mut n1 = Obj::new(None);
        n1.set_word(0x00, 2);
        let nodes = vec![n0, n1];
        let mut handlers = vec![Obj::new(None), Obj::new(None)];
        let mut menu = Obj::new(None);
        und_621430(&mut seam, &nodes, &mut handlers, &mut menu, 3, 5);
        // first handler already enabled: one test + menu dispatch
        assert_eq!(log.borrow().len(), 2);
    }
}
