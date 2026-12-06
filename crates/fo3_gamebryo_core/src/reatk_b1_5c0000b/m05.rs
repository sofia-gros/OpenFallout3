//! Band group 5: enable toggle, edge walk, arc walk, debug events, portal build.
use crate::reatk_b1_5c0000b::{add, cross, mul, plen, sqr, sub, P3};

/// 005c8720: state true -> enable seam, then options seam. State false -> member disable seam,
/// enable seam, options seam, member reactivate seam. enabled = state at the end.
pub fn v005c8720(state: bool) -> (Vec<&'static str>, bool) {
    let acts = if state { vec!["enable", "options"] } else { vec!["member_disable", "enable", "options", "member_reactivate"] };
    (acts, state)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step2160 { pub crossed: i32, pub cur: (i32, i32, i32), pub next: (i32, i32, i32), pub flag6: bool, pub pass: bool, pub edge_flag: bool, pub link: u16, pub link_type: Option<i32>, pub next_flag4: bool, pub hit: P3, pub mesh_changed: bool, pub proj: P3, pub ends: (P3, P3), pub height: f32 }
#[derive(Debug, PartialEq)]
pub struct Out2160 { pub success: bool, pub state: (i32, i32, i32), pub point: P3, pub ratio: f32 }
/// 005d2160: up to 1000 iterations; each increments the counter, flag-6 triangles increment the
/// restricted counter. Cross seam -1: target z replaced by the height seam, out = current state,
/// ratio = restricted / iterations, true. Pass seam false is tightened: linked edge data of
/// type 1 blocks, and radius above the seam threshold with a flag-4 next triangle blocks.
/// Blocked: out = exit state with the intersection seam point, ratio as above, false.
/// Mesh change: position = projection seam + (midpoint - projection) * 0.01. After the loop:
/// out = current, ratio = restricted / iterations (0 when no iterations), false.
pub fn v005d2160(target: P3, radius: f32, radius_threshold: f32, steps: &[Step2160]) -> Out2160 {
    let mut restricted = 0i32; let mut iterations = 0i32;
    let mut state = steps.first().map(|s| s.cur).unwrap_or((0, 0, 0));
    let mut position = target;
    for st in steps.iter().take(1000) {
        iterations += 1; state = st.cur;
        if st.flag6 { restricted += 1; }
        if st.crossed == -1 {
            let mut t = target; t[2] = st.height;
            return Out2160 { success: true, state, point: t, ratio: restricted as f32 / iterations as f32 };
        }
        let mut pass = st.pass;
        if pass {
            if st.edge_flag && st.link != 0xffff && st.link_type == Some(1) { pass = false; }
            if radius > radius_threshold && st.next_flag4 { pass = false; }
        }
        if !pass { return Out2160 { success: false, state: st.cur, point: st.hit, ratio: restricted as f32 / iterations as f32 }; }
        if st.mesh_changed {
            let mid = mul(add(st.ends.0, st.ends.1), 0.5);
            position = add(st.proj, mul(sub(mid, st.proj), 0.01));
        }
        let _ = position;
        state = st.next;
    }
    Out2160 { success: false, state, point: target, ratio: if iterations > 0 { restricted as f32 / iterations as f32 } else { 0.0 } }
}

/// 005c50a0: step angle seam chosen by dir==0 (caller supplies both constants); current = start,
/// next advances by step. While contains(next) and count<24: entry edge reset to -1, walk seam
/// failure returns (false, hit); else advance from=hit, current/next/target recomputed, count+=1.
/// count==24 -> (false, last hit). Final walk to centre + axis-scaled end offset seam point:
/// failure -> (false, hit), success -> (true, hit).
pub fn v005c50a0(entry: i32, centre: P3, radius: f32, dir: i32, angle_fwd: f32, angle_rev: f32, start: f32, end_offset: P3, mut contains: impl FnMut(f32) -> bool, mut walk: impl FnMut(i32, P3) -> (bool, i32)) -> (bool, i32) {
    let step = if dir == 0 { angle_fwd } else { angle_rev };
    let off = |a: f32| P3::from([centre[0] + radius * a.cos(), centre[1] + radius * a.sin(), centre[2]]);
    let mut current = start; let mut next = current + step;
    let mut from = entry; let mut hit = entry; let mut count = 0u32;
    while contains(next) && count < 24 {
        let (ok, h) = walk(from, off(current)); hit = h;
        if !ok { return (false, hit); }
        from = hit; current = next; next = current + step; count += 1;
    }
    if count == 24 { return (false, hit); }
    let target = add(centre, end_offset);
    let (ok, h) = walk(from, target); hit = h;
    if !ok { return (false, hit); }
    (true, hit)
}

#[derive(Debug, PartialEq)]
pub struct Ev7c70 { pub kind: i32, pub pos: P3, pub radius: f32, pub ref_index: u32, pub scale: f32 }
/// 005d7c70: six init seams run in traced order first. When the debug seam is set, three kind-4
/// events (ref 0xffff, scale 100) are each added to both lists: centre at (start+end)*0.5 with
/// radius |start-end|*0.4; right at end + dir*0.2 + side*0.2 and left at end + dir*0.2 - side*0.2,
/// both radius |start-end|*0.25, where dir = start - end and side = cross(axis seam, dir).
pub fn v005d7c70(debug: bool, start: P3, end: P3, axis: P3) -> (Vec<&'static str>, Vec<Ev7c70>) {
    let inits = vec!["init1", "init2", "init3", "init4", "init5", "init6"];
    let mut evs = Vec::new();
    if debug {
        let len = plen(sub(start, end));
        let mk = |pos: P3, radius: f32| Ev7c70 { kind: 4, pos, radius, ref_index: 0xffff, scale: 100.0 };
        evs.push(mk(mul(add(start, end), 0.5), len * 0.4));
        let dir = sub(start, end); let side = cross(axis, dir);
        evs.push(mk(add(add(end, mul(dir, 0.2)), mul(side, 0.2)), len * 0.25));
        evs.push(mk(sub(add(end, mul(dir, 0.2)), mul(side, 0.2)), len * 0.25));
    }
    (inits, evs)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Obj7020 { pub kind: i32, pub pos: P3, pub radius: f32, pub index: usize, pub first: P3, pub second: P3, pub unk2c: f32 }
/// 005c7020: per input, primary refs are the first graph seam's indices not already in primary;
/// secondary refs are the second seam's indices in neither list. Primary objects (kind 0, or 1
/// when either end face has the edge flag; end vectors with z zeroed) are created only when the
/// ends seam succeeds. Secondary entries create a linked pair of kind-2 objects (radius from the
/// settings seam, and 10.0 with unk2c 2.0). Removal: pairs closer than squared 25.0 mark the
/// outer (i,j) key once, in the traced nested order; marked objects are removed in reverse.
pub fn v005c7020(inputs: &[(Vec<usize>, Vec<usize>)], ends_ok: &[bool], face_flag: bool, settings_radius: f32, positions: &[P3]) -> Vec<Vec<Obj7020>> {
    let mut primary: Vec<Vec<usize>> = Vec::new(); let mut secondary: Vec<Vec<usize>> = Vec::new();
    for (p, s) in inputs {
        let mut pv = Vec::new(); let mut sv = Vec::new();
        for &r in p { if !pv.contains(&r) { pv.push(r); } }
        for &r in s { if !pv.contains(&r) && !sv.contains(&r) { sv.push(r); } }
        primary.push(pv); secondary.push(sv);
    }
    let mut out: Vec<Vec<Obj7020>> = vec![Vec::new(); inputs.len()];
    for (i, pv) in primary.iter().enumerate() {
        for (j, &r) in pv.iter().enumerate() {
            if ends_ok.get(i * 16 + j).copied().unwrap_or(false) {
                out[i].push(Obj7020 { kind: if face_flag { 1 } else { 0 }, pos: positions[r], radius: settings_radius, index: r, first: [1.0, 0.0, 0.0], second: [0.0, 1.0, 0.0], unk2c: 0.0 });
            }
        }
    }
    for (i, sv) in secondary.iter().enumerate() {
        for &r in sv {
            let a = Obj7020 { kind: 2, pos: positions[r], radius: settings_radius, index: r, first: [0.0; 3], second: [0.0; 3], unk2c: 0.0 };
            let b = Obj7020 { kind: 2, pos: positions[r], radius: 10.0, index: r, first: [0.0; 3], second: [0.0; 3], unk2c: 2.0 };
            out[i].push(a); out[i].push(b);
        }
    }
    let mut removals: Vec<(usize, usize)> = Vec::new();
    for i in 0..out.len() { for j in 0..out[i].len() {
        let key = (i, j); let mut found = false;
        for k in i..out.len() {
            let l0 = if k == i { j + 1 } else { 0 };
            for l in l0..out[k].len() { if sqr(sub(out[i][j].pos, out[k][l].pos)) < 25.0 { found = true; } }
        }
        if found && !removals.contains(&key) { removals.push(key); }
    } }
    for &(i, j) in removals.iter().rev() { if j < out[i].len() { out[i].remove(j); } }
    out
}
