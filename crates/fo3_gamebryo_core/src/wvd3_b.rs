// WV-D3 bundle A continued: registry insert, map-pair construction,
// singleton getters and the small geometry factories (0x0047xxxx).

use crate::wvd_model::{seam_call, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
pub const MEM_ALLOC: u32 = 0x0089_eb90;
pub const RAW_ALLOC: u32 = 0x0089_e810;
/// Map lookup in the link registry (returns the entry id or 0).
pub const MAP_FIND: u32 = 0x00be_a7b0;
/// Map insert in the link registry.
pub const MAP_INSERT: u32 = 0x0088_0f70;
/// Entry key initialisation.
pub const ENTRY_SET_KEY: u32 = 0x008e_9650;
/// Target-node append on the entry's embedded node.
pub const NODE_APPEND: u32 = 0x0049_fac0;
/// Attach a property to an audiovisual object.
pub const ATTACH_PROPERTY: u32 = 0x0042_36f0;
/// Post-attach initialisation free call.
pub const INIT_GEOMETRY: u32 = 0x00ad_e300;
/// Named seam: memset over an allocated block.
pub const SEAM_MEMSET: u32 = 0xFFFF_0011;
/// Named seam: allocate through the global memory manager object.
pub const SEAM_MANAGER_ALLOC: u32 = 0xFFFF_0012;
/// Named seam: the indirect fill call through the global function pointer.
pub const SEAM_FILL_FNPTR: u32 = 0xFFFF_0013;
/// Named seams for the recursive visibility walk.
pub const SEAM_GET_GEOMETRY: u32 = 0xFFFF_0020;
pub const SEAM_SET_FLAG: u32 = 0xFFFF_0021;
pub const SEAM_GET_NODE: u32 = 0xFFFF_0022;
pub const SEAM_IS_VISUAL: u32 = 0xFFFF_0023;
pub const SEAM_NODE_SIZE: u32 = 0xFFFF_0024;
pub const SEAM_NODE_AT: u32 = 0xFFFF_0025;
/// Object method returning a flag word (0x00826590).
pub const CHECK_FLAG_26590: u32 = 0x0082_6590;
/// Object method called after attaching (0x008268a0).
pub const AFTER_ATTACH: u32 = 0x0082_68a0;
/// Singleton holder constructor (0x00474ae0).
pub const HOLDER_CTOR: u32 = 0x0047_4ae0;

/// 0x004700e0 - link registry add: when the key or the target is null,
/// do nothing. Look the key up in the registry map (at this +0x04):
/// when found, use that entry; otherwise allocate and construct a new
/// entry, insert it into the map, initialise its key and store the
/// value at entry +0x04. Then walk the entry's target-node list
/// (embedded head node first, item at node +0x00, next index-plus-one
/// at node +0x04): when any node's item equals the target id, stop.
/// Otherwise append the target through the embedded node's append
/// call. The node list is the caller-supplied `nodes` block vector,
/// whose first element is the embedded head node.
#[allow(clippy::too_many_arguments)]
pub fn und_4700e0(
    seam: Seam,
    registry: &mut Obj,
    entry: &mut Obj,
    nodes: &mut Vec<Obj>,
    key_id: i64,
    value: i64,
    target_id: i64,
) {
    if key_id == 0 || target_id == 0 {
        return;
    }
    let found = seam_call(seam, MAP_FIND, registry, &[key_id]);
    if found == 0 {
        let entry_id = seam_call(seam, HEAP_ALLOC, registry, &[0x10]);
        seam_call(seam, SEAM_CONSTRUCT, entry, &[]);
        seam_call(seam, MAP_INSERT, registry, &[key_id, entry_id]);
        seam_call(seam, ENTRY_SET_KEY, entry, &[key_id]);
        entry.set_word(0x04, value as u32);
    }
    let mut cur = 0usize;
    loop {
        if nodes[cur].word(0x00) == target_id as u32 {
            return;
        }
        let next = nodes[cur].word(0x04);
        if next == 0 {
            break;
        }
        cur = (next - 1) as usize;
    }
    seam_call(seam, NODE_APPEND, entry, &[target_id]);
    let mut node = Obj::new(None);
    node.set_word(0x00, target_id as u32);
    let new_id = (nodes.len() + 1) as u32;
    nodes[cur].set_word(0x04, new_id);
    nodes.push(node);
}

/// Helper for 0x00471430: build one map block: store the base table
/// address, capacity `n` at +0x04, count 0 at +0x0c, allocate the
/// bucket array (n words through the raw allocate entry) at +0x08,
/// zero it through the memset seam, then store the derived table
/// address over the base one.
fn build_map(seam: Seam, host: &mut Obj, map: &mut Obj, n: u32, base: u32, derived: u32) {
    map.set_word(0x00, base);
    map.set_word(0x04, n);
    map.set_word(0x0c, 0);
    let buckets = seam_call(seam, RAW_ALLOC, host, &[n as i64 * 4]);
    seam_call(seam, SEAM_MEMSET, map, &[buckets, 0, n as i64 * 4]);
    map.set_word(0x08, buckets as u32);
    map.set_word(0x00, derived);
}

/// 0x00471430 - process cloning-state construction: build the clones
/// map and the states map (in that order) with capacity `n`, then copy
/// the two globals (the copy-type word and the append byte, supplied
/// as premises) into this +0x08 and the byte at this +0x0c, and return
/// this. The four table addresses are premises of the two map types.
#[allow(clippy::too_many_arguments)]
pub fn und_471430(
    seam: Seam,
    proc: &mut Obj,
    clones: &mut Obj,
    states: &mut Obj,
    n: u32,
    tables: [u32; 4],
    copy_type: u32,
    append: u8,
) {
    let clones_id = seam_call(seam, HEAP_ALLOC, proc, &[0x10]);
    build_map(seam, proc, clones, n, tables[0], tables[1]);
    proc.set_word(0x00, clones_id as u32);
    let states_id = seam_call(seam, HEAP_ALLOC, proc, &[0x10]);
    build_map(seam, proc, states, n, tables[2], tables[3]);
    proc.set_word(0x04, states_id as u32);
    proc.set_word(0x08, copy_type);
    proc.set_byte(0x0c, append);
}

/// 0x00474ba0 - singleton getter: when the stored holder pointer is
/// zero and `create` is non-zero, allocate 8 bytes through the global
/// memory manager, construct the holder (0x00474ae0) and store it;
/// return the stored pointer.
pub fn und_474ba0(seam: Seam, globals: &mut Obj, holder: &mut Obj, create: i64) -> i64 {
    if globals.word(0x00) == 0 && create != 0 {
        let id = seam_call(seam, SEAM_MANAGER_ALLOC, globals, &[8]);
        seam_call(seam, HOLDER_CTOR, holder, &[]);
        globals.set_word(0x00, id as u32);
    }
    globals.word(0x00) as i64
}

/// 0x00477d30 - vertex expansion: when the object is null or its data
/// block's count (unsigned short at data +0x00; data pointer at object
/// +0xb8) is zero, return 0. Otherwise allocate count * 12 bytes,
/// run the indirect fill call with (count, the data block's word at
/// +0x04, the new block, the transform at object +0x68) and return the
/// new block id.
pub fn und_477d30(
    seam: Seam,
    host: &mut Obj,
    obj: &Obj,
    obj_present: bool,
    data: &Obj,
) -> i64 {
    if !obj_present || data.u16_at(0x00) == 0 {
        return 0;
    }
    let count = data.u16_at(0x00) as i64;
    let out = seam_call(seam, HEAP_ALLOC, host, &[count * 12]);
    seam_call(
        seam,
        SEAM_FILL_FNPTR,
        host,
        &[count, data.word(0x04) as i64, out, 0x68],
    );
    let _ = obj;
    out
}

/// Shared tail of the geometry factories: construct the shape through
/// the construct seam with the given argument list, optionally create
/// a property object, attach it and run the post-attach call.
#[allow(clippy::too_many_arguments)]
fn finish_shape(
    seam: Seam,
    host: &mut Obj,
    shape: &mut Obj,
    shape_id: i64,
    args: &[i64],
    extra: bool,
    prop: &mut Obj,
) -> i64 {
    seam_call(seam, SEAM_CONSTRUCT, shape, args);
    if extra {
        seam_call(seam, MEM_ALLOC, host, &[0x80]);
        seam_call(seam, SEAM_CONSTRUCT, prop, &[]);
        seam_call(seam, ATTACH_PROPERTY, shape, &[shape_id]);
        seam_call(seam, INIT_GEOMETRY, shape, &[0, 0]);
    }
    shape_id
}

/// 0x00479f20 - box geometry factory: copy the eight corners into a
/// new vertex block (3 floats each), fill a colour block with the same
/// colour eight times, allocate 144 bytes for 72 triangle indices and
/// store the fixed index list, construct the shape with (8, vertices,
/// 0, colours, 0, 0, 0, 24, indices); when `extra` is set, create and
/// attach a property and run the post-attach call. Returns the shape.
#[allow(clippy::too_many_arguments)]
pub fn und_479f20(
    seam: Seam,
    host: &mut Obj,
    verts: &mut Obj,
    colours: &mut Obj,
    indices: &mut Obj,
    shape: &mut Obj,
    prop: &mut Obj,
    corners: &[[f32; 3]; 8],
    colour: [f32; 4],
    extra: bool,
) -> i64 {
    let verts_id = seam_call(seam, HEAP_ALLOC, host, &[8 * 12]);
    for (i, c) in corners.iter().enumerate() {
        for (k, v) in c.iter().enumerate() {
            verts.set_f32(i * 12 + k * 4, *v);
        }
    }
    let colours_id = seam_call(seam, HEAP_ALLOC, host, &[8 * 16]);
    for i in 0..8 {
        for (k, v) in colour.iter().enumerate() {
            colours.set_f32(i * 16 + k * 4, *v);
        }
    }
    let indices_id = seam_call(seam, RAW_ALLOC, host, &[144]);
    const IDX: [u16; 72] = [
        0, 2, 1, 0, 3, 2, 0, 7, 3, 0, 4, 7, 1, 4, 0, 1, 5, 4, 2, 5, 1, 2, 6, 5, 3, 6, 2, 3, 7, 6, 4,
        7, 6, 4, 6, 5, 0, 1, 2, 0, 2, 3, 0, 3, 7, 0, 7, 4, 1, 0, 4, 1, 4, 5, 2, 1, 5, 2, 5, 6, 3, 2,
        6, 3, 6, 7, 4, 6, 7, 4, 5, 6,
    ];
    for (i, v) in IDX.iter().enumerate() {
        indices.set_u16(i * 2, *v);
    }
    let shape_id = seam_call(seam, MEM_ALLOC, host, &[0x100]);
    finish_shape(
        seam,
        host,
        shape,
        shape_id,
        &[8, verts_id, 0, colours_id, 0, 0, 0, 24, indices_id],
        extra,
        prop,
    )
}

/// 0x0047a320 - triangle geometry factory: same shape as the box
/// factory with three corners, three colours, the six indices
/// (0, 2, 1, 0, 1, 2) in a 12-byte block and shape arguments
/// (3, vertices, 0, colours, 0, 0, 0, 2, indices).
#[allow(clippy::too_many_arguments)]
pub fn und_47a320(
    seam: Seam,
    host: &mut Obj,
    verts: &mut Obj,
    colours: &mut Obj,
    indices: &mut Obj,
    shape: &mut Obj,
    prop: &mut Obj,
    corners: &[[f32; 3]; 3],
    colour: [f32; 4],
    extra: bool,
) -> i64 {
    let verts_id = seam_call(seam, HEAP_ALLOC, host, &[3 * 12]);
    for (i, c) in corners.iter().enumerate() {
        for (k, v) in c.iter().enumerate() {
            verts.set_f32(i * 12 + k * 4, *v);
        }
    }
    let colours_id = seam_call(seam, HEAP_ALLOC, host, &[3 * 16]);
    for i in 0..3 {
        for (k, v) in colour.iter().enumerate() {
            colours.set_f32(i * 16 + k * 4, *v);
        }
    }
    let indices_id = seam_call(seam, RAW_ALLOC, host, &[12]);
    const IDX: [u16; 6] = [0, 2, 1, 0, 1, 2];
    for (i, v) in IDX.iter().enumerate() {
        indices.set_u16(i * 2, *v);
    }
    let shape_id = seam_call(seam, MEM_ALLOC, host, &[0x100]);
    finish_shape(
        seam,
        host,
        shape,
        shape_id,
        &[3, verts_id, 0, colours_id, 0, 0, 0, 2, indices_id],
        extra,
        prop,
    )
}

/// 0x0047a4e0 - line geometry factory: two vertices (start, end), two
/// colours (start, end) and a two-byte segment-flag block (true,
/// false); construct the connections object with (2, vertices,
/// colours, 0, 0, 0, lines); when `add_shader` is set, create and
/// attach a shader property and run the post-attach call.
#[allow(clippy::too_many_arguments)]
pub fn und_47a4e0(
    seam: Seam,
    host: &mut Obj,
    verts: &mut Obj,
    colours: &mut Obj,
    lines: &mut Obj,
    shape: &mut Obj,
    prop: &mut Obj,
    start: [f32; 3],
    start_colour: [f32; 4],
    end: [f32; 3],
    end_colour: [f32; 4],
    add_shader: bool,
) -> i64 {
    let verts_id = seam_call(seam, HEAP_ALLOC, host, &[2 * 12]);
    for (k, v) in start.iter().enumerate() {
        verts.set_f32(k * 4, *v);
    }
    for (k, v) in end.iter().enumerate() {
        verts.set_f32(12 + k * 4, *v);
    }
    let colours_id = seam_call(seam, HEAP_ALLOC, host, &[2 * 16]);
    for (k, v) in start_colour.iter().enumerate() {
        colours.set_f32(k * 4, *v);
    }
    for (k, v) in end_colour.iter().enumerate() {
        colours.set_f32(16 + k * 4, *v);
    }
    let lines_id = seam_call(seam, MEM_ALLOC, host, &[2]);
    lines.set_byte(0x00, 1);
    lines.set_byte(0x01, 0);
    let shape_id = seam_call(seam, MEM_ALLOC, host, &[0x100]);
    seam_call(
        seam,
        SEAM_CONSTRUCT,
        shape,
        &[2, verts_id, colours_id, 0, 0, 0, lines_id],
    );
    if add_shader {
        seam_call(seam, MEM_ALLOC, host, &[0x80]);
        seam_call(seam, SEAM_CONSTRUCT, prop, &[]);
        seam_call(seam, ATTACH_PROPERTY, shape, &[shape_id]);
        seam_call(seam, INIT_GEOMETRY, shape, &[0, 0]);
    }
    shape_id
}

/// 0x0047adc0 - recursive visibility/property walk over an arena of
/// objects (indices into `arena`): when the object has geometry and
/// its flag check (0x00826590 with 3) returns zero, create a property,
/// set its flag (0x30, true), attach it, run the after-attach method
/// and the post-attach free call. Otherwise take its node: when the
/// node exists and is visual, iterate its children and recurse into
/// each non-null child. Node/child queries are named seams returning
/// arena indices plus one (zero means none).
pub fn und_47adc0(seam: Seam, arena: &mut [Obj], index: usize, prop: &mut Obj) {
    let geometry = {
        let obj = &mut arena[index];
        seam_call(seam, SEAM_GET_GEOMETRY, obj, &[])
    };
    let mut handled = false;
    if geometry != 0 {
        let flag = {
            let obj = &mut arena[index];
            seam_call(seam, CHECK_FLAG_26590, obj, &[3])
        };
        if flag == 0 {
            handled = true;
            seam_call(seam, MEM_ALLOC, &mut arena[index], &[0x80]);
            seam_call(seam, SEAM_CONSTRUCT, prop, &[]);
            seam_call(seam, SEAM_SET_FLAG, prop, &[0x30, 1]);
            let obj = &mut arena[index];
            seam_call(seam, ATTACH_PROPERTY, obj, &[index as i64]);
            seam_call(seam, AFTER_ATTACH, obj, &[]);
            seam_call(seam, INIT_GEOMETRY, obj, &[0, 0]);
        }
    }
    if handled {
        return;
    }
    let node = {
        let obj = &mut arena[index];
        seam_call(seam, SEAM_GET_NODE, obj, &[])
    };
    if node == 0 {
        return;
    }
    let node_index = (node - 1) as usize;
    let visual = {
        let n = &mut arena[node_index];
        seam_call(seam, SEAM_IS_VISUAL, n, &[])
    };
    if visual == 0 {
        return;
    }
    let size = {
        let n = &mut arena[node_index];
        seam_call(seam, SEAM_NODE_SIZE, n, &[])
    };
    let mut i = 0i64;
    while i < size {
        let child = {
            let n = &mut arena[node_index];
            seam_call(seam, SEAM_NODE_AT, n, &[i])
        };
        if child != 0 {
            und_47adc0(seam, arena, (child - 1) as usize, prop);
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_dedup() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == MAP_FIND {
                0
            } else {
                1
            }
        };
        let mut reg = Obj::new(None);
        let mut entry = Obj::new(None);
        let mut nodes: Vec<Obj> = vec![Obj::new(None)];
        und_4700e0(&mut seam, &mut reg, &mut entry, &mut nodes, 5, 9, 7);
        assert_eq!(entry.word(0x04), 9);
        assert_eq!(nodes.len(), 2);
        // second add of same target: scan finds it, no new node
        let mut seam2 = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == MAP_FIND {
                1
            } else {
                0
            }
        };
        und_4700e0(&mut seam2, &mut reg, &mut entry, &mut nodes, 5, 9, 7);
        assert_eq!(nodes.len(), 2);
    }

    #[test]
    fn holder_lazy() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == SEAM_MANAGER_ALLOC {
                0x42
            } else {
                0
            }
        };
        let mut g = Obj::new(None);
        let mut h = Obj::new(None);
        assert_eq!(und_474ba0(&mut seam, &mut g, &mut h, 0), 0);
        assert_eq!(und_474ba0(&mut seam, &mut g, &mut h, 1), 0x42);
    }

    #[test]
    fn box_indices() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 3 };
        let mut host = Obj::new(None);
        let (mut v, mut c, mut i, mut s, mut p) = (
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
        );
        let corners = [[0.0f32; 3]; 8];
        und_479f20(
            &mut seam,
            &mut host,
            &mut v,
            &mut c,
            &mut i,
            &mut s,
            &mut p,
            &corners,
            [1.0, 0.0, 0.0, 1.0],
            false,
        );
        assert_eq!(i.u16_at(0), 0);
        assert_eq!(i.u16_at(2), 2);
        assert_eq!(i.u16_at(4), 1);
        assert_eq!(i.u16_at(71 * 2), 6);
    }
}
