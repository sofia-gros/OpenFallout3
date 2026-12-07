// WV-D3 bundle B batch 6: six routines (0x00794ba0, 0x007952f0,
// 0x007955e0, 0x00795740, 0x00795910, 0x00796010).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};
use crate::wvd3_cq::list_remove;

pub const LIST_DONE_CHECK: u32 = 0x0064_5c20;
pub const HEAD_POP: u32 = 0x008f_a360;
pub const ITEM_CLEAR_S: u32 = 0xFFFF_01a1;
pub const GLOBAL_CALL_E1: u32 = 0x005e_3010;
pub const FREE_CALL_E1: u32 = 0x0049_c740;
pub const FREE_CALL_E2: u32 = 0x0046_b690;
pub const FREE_CALL_E3: u32 = 0x0046_b790;
pub const CHILD_CALL: u32 = 0x0048_c940;
pub const DATA_PREP: u32 = 0x0083_1680;
pub const DATA_VIEW: u32 = 0x0083_1730;
pub const DATA_DONE: u32 = 0x0083_16f0;
pub const DATA_CALL_E1: u32 = 0x0083_1380;
pub const STR_CMP: u32 = 0x00c0_09eb;
pub const GET_CONTROLLER_S: u32 = 0xFFFF_019f;
pub const AS_NODE_S: u32 = 0xFFFF_01a0;
pub const SCALE_DOWN_S: u32 = 0x0079_5110;

/// 0x00794ba0 - drain two embedded lists (head node premises)
/// and run the global shutdown calls: for the first list,
/// repeat: when the done check (0x00645c20 on the head node)
/// passes, stop; clear the head item when present (the item's
/// own clear, a modelled seam); pop the head (0x008fa360,
/// modelled by the shared remove). The second list drains the
/// same way without the clear. Then: the global call
/// (0x005e3010 on the premise global), the global word zeroed
/// (premise), and the three free calls (0x0049c740, 0x0046b690,
/// 0x0046b790).
pub fn und_794ba0(
    seam: Seam,
    global: &mut Obj,
    heap: &mut Obj,
    nodes: &mut [Obj],
    items: &mut [Obj],
    head_a: i64,
    head_b: i64,
) {
    for (hi, head) in [(0usize, head_a), (1usize, head_b)] {
        loop {
            if seam_call(seam, LIST_DONE_CHECK, &mut nodes[(head - 1) as usize], &[]) != 0 {
                break;
            }
            let item = nodes[(head - 1) as usize].word(0x00) as i64;
            if hi == 0 && item != 0 {
                seam_call(seam, ITEM_CLEAR_S, &mut items[(item - 1) as usize], &[]);
            }
            if item != 0 {
                seam_call(seam, HEAD_POP, &mut nodes[(head - 1) as usize], &[]);
                list_remove(nodes, head, item);
            } else {
                break;
            }
        }
    }
    seam_call(seam, GLOBAL_CALL_E1, global, &[]);
    global.set_word(0x04, 0);
    seam_call(seam, FREE_CALL_E1, heap, &[]);
    seam_call(seam, FREE_CALL_E2, heap, &[]);
    seam_call(seam, FREE_CALL_E3, heap, &[]);
}

/// 0x007952f0 - measure an object's height: without data
/// (premise id), return 0. When the data is of kind A and the
/// object of kind B (premise flags): scan its modifiers
/// (premise count) through the child call (0x0048c940 with the
/// index) until one of kind C (premise flag per child, premise
/// array) yields its float at +0x5c. Otherwise, when the data
/// has a controller (modelled seam) whose virtual index 23
/// passes: prepare (0x00831680 with true); for each of the
/// controller's vertices (premise count), refresh the view
/// (0x00831730) and track the maximum vertex y (premise array);
/// finish (0x008316f0). Otherwise, when the data has vertices
/// (premise flag): track the maximum y over its vertex count
/// (premise).
pub fn und_7952f0(
    seam: Seam,
    data: &mut Obj,
    object: &mut Obj,
    children: &mut [Obj],
    data_id: i64,
    kind_a: bool,
    kind_b: bool,
    modifier_count: i64,
    child_is_c: &[bool],
    has_vertices: bool,
    vertex_count: i64,
    vertex_ys: &[f32],
) -> f32 {
    let mut result = 0.0f32;
    if data_id == 0 {
        return result;
    }
    if kind_a {
        if kind_b {
            let mut i = 0i64;
            while result == 0.0 && i < modifier_count {
                let child = seam_call(seam, CHILD_CALL, object, &[i]);
                i += 1;
                if child != 0 && child_is_c[(child - 1) as usize] {
                    result = children[(child - 1) as usize].f32_at(0x5c);
                }
            }
        }
    } else {
        let ctl = seam_call(seam, GET_CONTROLLER_S, data, &[]);
        if ctl != 0 && vdispatch(seam, data, 23 * 4, &[]) != 0 {
            if seam_call(seam, DATA_PREP, data, &[1]) != 0 {
                let mut i = 0i64;
                while i < vertex_count {
                    seam_call(seam, DATA_VIEW, data, &[i]);
                    let y = vertex_ys[i as usize];
                    if result < y {
                        result = y;
                    }
                    i += 1;
                }
                seam_call(seam, DATA_DONE, data, &[]);
            }
        } else if has_vertices {
            let mut i = 0i64;
            while i < vertex_count {
                let y = vertex_ys[i as usize];
                if result < y {
                    result = y;
                }
                i += 1;
            }
        }
    }
    result
}

/// 0x007955e0 - scale a node tree recursively: without a node,
/// return. With a positive base, multiply the node's scale
/// triple (premise floats at the premise offset) by scale/base.
/// For a geometry node (premise flag): the base becomes the
/// given base when positive, else the measured height (the
/// sibling 0x007952f0 result, a premise); when the base is
/// non-zero, run the scale-down call (0x00795110 with scale /
/// base) and return. Otherwise recurse into the children of
/// the node container (modelled seam returning whether it is a
/// container; the children are a premise array).
pub fn und_7955e0(
    seam: Seam,
    nodes: &mut [Obj],
    node: i64,
    scale: f32,
    base_in: f32,
    scale_off: usize,
    is_geometry: &[bool],
    measured: &[f32],
    children_of: &[Vec<i64>],
) {
    if node == 0 {
        return;
    }
    let mut base = base_in;
    if base > 0.0 {
        let ratio = scale / base;
        for k in 0..3usize {
            let v = nodes[(node - 1) as usize].f32_at(scale_off + 4 * k);
            nodes[(node - 1) as usize].set_f32(scale_off + 4 * k, v * ratio);
        }
    }
    if is_geometry[(node - 1) as usize] {
        let b = if base > 0.0 { base } else { measured[(node - 1) as usize] };
        base = b;
        if base != 0.0 {
            seam_call(seam, SCALE_DOWN_S, &mut nodes[(node - 1) as usize], &[(scale / base).to_bits() as i64]);
        }
        return;
    }
    if seam_call(seam, AS_NODE_S, &mut nodes[(node - 1) as usize], &[]) != 0 {
        for &child in &children_of[(node - 1) as usize] {
            und_7955e0(seam, nodes, child, scale, base, scale_off, is_geometry, measured, children_of);
        }
    }
}

/// 0x00795740 - refresh a node tree recursively: without a
/// node, return. For a geometry node (premise flag): return its
/// data's call (0x00831380 with 0) when it has data (word at
/// +0xb8), else return. Otherwise recurse into the children
/// (premise array) of the node container (modelled seam).
pub fn und_795740(
    seam: Seam,
    nodes: &mut [Obj],
    datas: &mut [Obj],
    node: i64,
    is_geometry: &[bool],
    children_of: &[Vec<i64>],
) {
    if node == 0 {
        return;
    }
    if is_geometry[(node - 1) as usize] {
        let data = nodes[(node - 1) as usize].word(0xb8) as i64;
        if data != 0 {
            seam_call(seam, DATA_CALL_E1, &mut datas[(data - 1) as usize], &[0]);
        }
        return;
    }
    if seam_call(seam, AS_NODE_S, &mut nodes[(node - 1) as usize], &[]) != 0 {
        for &child in &children_of[(node - 1) as usize] {
            und_795740(seam, nodes, datas, child, is_geometry, children_of);
        }
    }
}

/// 0x00795910 - return the table entry at index idx * 3 (the
/// index word is at +0x24; the table is a premise array).
pub fn und_795910(this: &Obj, table: &[i64]) -> i64 {
    let idx = this.word(0x24) as i64;
    table[(idx * 3) as usize]
}

/// 0x00796010 - store a result by name: scan the name table
/// (premise; 27 entries of 3 words, the name word first) for an
/// entry whose comparison (0x00c009eb with (entry, parameter))
/// is zero; store the result float into the parallel table
/// (premise mutable array of floats) at that index and return
/// true. Return false when nothing matches.
pub fn und_796010(
    seam: Seam,
    heap: &mut Obj,
    names: &[i64],
    out: &mut [f32],
    parameter: i64,
    result: f32,
) -> bool {
    let mut index = 0i64;
    let mut offset = 0i64;
    while offset < 0x144 {
        let value = names[(offset / 4) as usize];
        if seam_call(seam, STR_CMP, heap, &[value, parameter]) == 0 {
            out[index as usize] = result;
            return true;
        }
        offset += 0x0c;
        index += 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t96010_miss() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 1 };
        let mut heap = Obj::new(None);
        let names = vec![0i64; 81];
        let mut out = vec![0.0f32; 27];
        assert!(!und_796010(&mut seam, &mut heap, &names, &mut out, 5, 1.0));
    }
}
