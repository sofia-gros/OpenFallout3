// WV-D3 bundle B batch 7: six routines (0x007960a0, 0x007963a0,
// 0x00796470, 0x00796630, 0x007967e0, 0x00796aa0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const DIST_CALL: u32 = 0x004c_0dc0;
pub const PKG_GET: u32 = 0x0079_5960;
pub const LIST_CLEAR3: u32 = 0x006c_8220;
pub const HEAP_FREE5: u32 = 0x0086_ba60;
pub const PAIR_ADD: u32 = 0x007b_b870;
pub const BASE_INIT_S: u32 = 0xFFFF_01a3;
pub const ADD_TAIL_S: u32 = 0xFFFF_01a2;
pub const DELETE_S: u32 = 0xFFFF_01a4;

/// 0x007960a0 - the clamped distance ratio: the origin's call
/// (0x004c0dc0 with the destination) divided by the premise
/// divisor constant, as a float; when the result is not below
/// the premise high threshold, it becomes the premise high
/// value; else when it is not above the premise low threshold,
/// it becomes the premise low value.
pub fn und_7960a0(
    seam: Seam,
    origin: &mut Obj,
    destination: i64,
    divisor: f32,
    high_threshold: f32,
    high_value: f32,
    low_threshold: f32,
) -> f32 {
    let d = seam_call(seam, DIST_CALL, origin, &[destination]);
    let mut result = d as f32 / divisor;
    if !(result < high_threshold) {
        result = high_value;
    } else if !(result > low_threshold) {
        result = low_threshold;
    }
    result
}

/// 0x007963a0 - rebuild the package index: zero the kind table
/// (premise array of twenty list ids). For each of the 27
/// package slots: take the package (0x00795960 with the index)
/// into the package table (premise array); for a package, walk
/// its definition list (nodes: item at +0x00, next index at
/// +0x04; the walk runs while a node has an item): the
/// definition's kind word (+0x00) selects a kind list - created
/// on first use (premise fresh list id) - and the package is
/// appended to it (modelled add-tail seam on the list pool
/// entry).
pub fn und_7963a0(
    seam: Seam,
    heap: &mut Obj,
    nodes: &[Obj],
    defs: &[Obj],
    kind_table: &mut [i64],
    pkg_table: &mut [i64],
    lists: &mut [Vec<i64>],
    fresh_list: &mut i64,
) {
    for slot in kind_table.iter_mut() {
        *slot = 0;
    }
    for i in 0..27i64 {
        let p = seam_call(seam, PKG_GET, heap, &[i]);
        pkg_table[i as usize] = p;
        if p == 0 {
            continue;
        }
        // the definition list head of package p is a premise:
        // node indices are stored per package in defs' word +0
        let mut node = defs[(p - 1) as usize].word(0x00) as i64;
        while node != 0 {
            let item = nodes[(node - 1) as usize].word(0x00) as i64;
            if item == 0 {
                break;
            }
            let k = defs[(item - 1) as usize].word(0x00) as i64;
            if kind_table[k as usize] == 0 {
                *fresh_list += 1;
                kind_table[k as usize] = *fresh_list;
            }
            let list_id = kind_table[k as usize];
            seam_call(seam, ADD_TAIL_S, heap, &[list_id, p]);
            lists[(list_id - 1) as usize].push(p);
            node = nodes[(node - 1) as usize].word(0x04) as i64;
        }
    }
}

/// 0x00796470 - tear down the package index: delete each of
/// the 27 packages (modelled delete seam on the heap), then for
/// each of the twenty kind lists: when set, clear it
/// (0x006c8220) and free it (0x0086ba60).
pub fn und_796470(seam: Seam, heap: &mut Obj, pkg_table: &[i64], kind_table: &[i64], lists: &mut [Obj]) {
    for &p in pkg_table.iter().take(27) {
        if p != 0 {
            seam_call(seam, DELETE_S, heap, &[p]);
        }
    }
    for &l in kind_table.iter().take(20) {
        if l != 0 {
            seam_call(seam, LIST_CLEAR3, &mut lists[(l - 1) as usize], &[]);
            seam_call(seam, HEAP_FREE5, heap, &[l]);
        }
    }
}

/// Shared constructor tail for the action classes: the pair
/// add (0x007bb870) is folded onto this with the member offset
/// as the first argument, in the written order.
fn add_pairs(seam: Seam, this: &mut Obj, pairs: &[(i64, i64, i64)]) {
    for &(off, a, b) in pairs {
        seam_call(seam, PAIR_ADD, this, &[off, a, b]);
    }
}

/// 0x00796630 - construct the combat action: the base
/// constructor runs with the type (modelled seam), then the
/// pair adds: member +0x04 gets (0x12, 0), (0x12, 0x11), (4, 1),
/// (7, 0); member +0x0c gets (0xb, 1), (0xa, 1), (1, 2); member
/// +0x14 gets (0, 1).
pub fn und_796630(seam: Seam, this: &mut Obj, ty: i64) {
    seam_call(seam, BASE_INIT_S, this, &[ty]);
    add_pairs(
        seam,
        this,
        &[
            (0x04, 0x12, 0),
            (0x04, 0x12, 0x11),
            (0x04, 4, 1),
            (0x04, 7, 0),
            (0x0c, 0xb, 1),
            (0x0c, 0xa, 1),
            (0x0c, 1, 2),
            (0x14, 0, 1),
        ],
    );
}

/// 0x007967e0 - construct the ranged-explosive action: the base
/// constructor runs with the action (modelled seam), then the
/// pair adds: member +0x04 gets (18, 0), (18, 17), (4, 1),
/// (8, 0), (7, 0); member +0x0c gets (11, 0), (10, 0), (1, 2);
/// member +0x14 gets (0, 1).
pub fn und_7967e0(seam: Seam, this: &mut Obj, action: i64) {
    seam_call(seam, BASE_INIT_S, this, &[action]);
    add_pairs(
        seam,
        this,
        &[
            (0x04, 18, 0),
            (0x04, 18, 17),
            (0x04, 4, 1),
            (0x04, 8, 0),
            (0x04, 7, 0),
            (0x0c, 11, 0),
            (0x0c, 10, 0),
            (0x0c, 1, 2),
            (0x14, 0, 1),
        ],
    );
}

/// 0x00796aa0 - construct the action variant: the base
/// constructor runs with the action (modelled seam), then the
/// pair adds: preconditions (+0x04) get (18, 17), (3, 0),
/// (18, 18); effects (+0x0c) get (11, 5), (10, 5), (1, 1);
/// values (+0x14) get (0, 1).
pub fn und_796aa0(seam: Seam, this: &mut Obj, action: i64) {
    seam_call(seam, BASE_INIT_S, this, &[action]);
    add_pairs(
        seam,
        this,
        &[
            (0x04, 18, 17),
            (0x04, 3, 0),
            (0x04, 18, 18),
            (0x0c, 11, 5),
            (0x0c, 10, 5),
            (0x0c, 1, 1),
            (0x14, 0, 1),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctor_pairs() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        und_796630(&mut seam, &mut this, 3);
        und_7967e0(&mut seam, &mut this, 3);
        und_796aa0(&mut seam, &mut this, 3);
    }
}
