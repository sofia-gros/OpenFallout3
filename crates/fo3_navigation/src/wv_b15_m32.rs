//! Thirty-second group of the 005e0000 block: the scene update
//! dispatch, the span build, and the boundary triangle collect.

/// One dispatch entry for the scene update.
pub struct DispatchEntry {
    pub kind: i32,
    pub flag: i32,
    pub inner_value: i32,
}

/// 0x005ea060: the scene update dispatch: under the context
/// guard 0x2e, the state singleton is fetched (events); when the
/// world flag bit is clear the owner resolves through the seam.
/// With an owner, a work object is created (events), handed to the
/// owner (event), and the entries are sorted (event) and
/// dispatched by kind: 0x10/0x11 to handler A, 0x20/0x21 to
/// handler B, 0x40 to handler C on the entry's inner value, 0x30
/// to handler D on the inner value — each setting the entry flag
/// to 0 on success and 1 on failure. Both element arrays then take
/// the world pointer (modelled as events). Without an owner every
/// entry's flag becomes 1. The state store (0x005e6b60) runs at
/// the end (event).
pub fn scene_update_dispatch(
    world_flag: bool,
    owner: Option<u64>,
    entries: &mut [DispatchEntry],
    elem48_count: usize,
    elem38_count: usize,
    handler_a: &dyn Fn(&DispatchEntry) -> bool,
    handler_b: &dyn Fn(&DispatchEntry) -> bool,
    handler_c: &dyn Fn(i32) -> bool,
    handler_d: &dyn Fn(i32) -> bool,
    events: &mut Vec<&'static str>,
) {
    events.push("context_set");
    events.push("fetch_state");
    let found = if world_flag {
        false
    } else {
        owner.is_some()
    };
    if found {
        events.push("create_object");
        events.push("assign_pointer");
        events.push("init_owner");
        events.push("sort_entries");
        for entry in entries.iter_mut() {
            let ok = match entry.kind {
                0x10 | 0x11 => handler_a(entry),
                0x20 | 0x21 => handler_b(entry),
                0x40 => handler_c(entry.inner_value),
                0x30 => handler_d(entry.inner_value),
                _ => continue,
            };
            entry.flag = if ok { 0 } else { 1 };
        }
        for _ in 0..elem48_count {
            events.push("set_elem48");
        }
        for _ in 0..elem38_count {
            events.push("set_elem38");
        }
        events.push("release_object");
    } else {
        for entry in entries.iter_mut() {
            entry.flag = 1;
        }
    }
    events.push("store_state");
    events.push("fetch_state");
    events.push("context_restore");
}

/// A span produced by the span build.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Span {
    pub start: i32,
    pub end: i32,
    pub is_new: bool,
}

/// 0x005ed080: builds the spans over the solution's node range:
/// the spans clear (event) and a flag array of the nodes' new
/// bits is built (reserve event). Walking from the first index,
/// each run of new nodes opens at the next true flag and closes
/// just before the next false flag (or at the array end); a gap
/// before the run becomes a non-new span. Inside a run, adjacent
/// node pairs are validated (0x005fdde0, events) and their infos
/// compared — differing infos not linked or overlapped through
/// the seams split the run into new spans. Without a next true
/// flag, the rest is one non-new span. A missing info fails the
/// whole build.
pub fn build_spans(
    first: i32,
    last: i32,
    is_new: &[bool],
    info_of: &dyn Fn(i32) -> Option<u64>,
    linked: &dyn Fn(u64, u64) -> bool,
    events: &mut Vec<(&'static str, i32)>,
) -> Option<Vec<Span>> {
    events.push(("clear_spans", 0));
    events.push(("build_flags", last - first + 1));
    let size = is_new.len() as i32;
    let find = |value: bool, from: i32| -> i32 {
        let mut i = from;
        while i < size {
            if is_new[i as usize] == value {
                return i;
            }
            i += 1;
        }
        -1
    };
    let mut spans = Vec::new();
    let mut i = first;
    while i <= last {
        let open_rel = find(true, i - first);
        if open_rel != -1 {
            let close_found = find(false, open_rel);
            let mut close_rel = close_found - 1;
            if close_found == -1 {
                close_rel = size - 1;
            }
            let open = open_rel + first;
            let close = close_rel + first;
            if open > i {
                spans.push(Span { start: i, end: open - 1, is_new: false });
            }
            let mut start = open;
            let mut m = open;
            while m + 1 <= close {
                events.push(("validate_node", m));
                events.push(("validate_node", m + 1));
                let info1 = info_of(m)?;
                let info2 = info_of(m + 1)?;
                if info1 != info2 && !linked(info1, info2) {
                    spans.push(Span { start, end: m, is_new: true });
                    start = m + 1;
                }
                m += 1;
            }
            spans.push(Span { start, end: close, is_new: true });
            i = close + 1;
        } else {
            spans.push(Span { start: i, end: last, is_new: false });
            i = last + 1;
        }
    }
    Some(spans)
}

/// One triangle state for the boundary collect.
#[derive(Clone, Copy)]
pub struct TriState {
    pub flags: u32,
    pub adjacent: [u16; 3],
}

/// One collected boundary entry.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BoundsEntry {
    pub triangle: u16,
    pub edge: [bool; 3],
    pub next: [u16; 3],
}

/// 0x005e0860: collects the boundary triangles: for each
/// overlapped triangle, its 0x100 flag clears; each edge without
/// its own flag bit and with a valid adjacent triangle that is
/// neither overlapped nor already collected appends a bounds
/// entry (the neighbour's index, its per-edge flag bits, and its
/// adjacencies) and sets the neighbour's 0x100 flag.
pub fn collect_boundary_triangles(
    triangles: &mut [TriState],
    overlapped: &[u16],
    bounds: &mut Vec<BoundsEntry>,
) {
    for &t in overlapped {
        let tri = triangles[t as usize];
        triangles[t as usize].flags &= !0x100;
        for e in 0..3 {
            if tri.flags & (1 << e) != 0 {
                continue;
            }
            let adj = tri.adjacent[e];
            if adj == 0xffff {
                continue;
            }
            if adj as usize >= triangles.len() {
                continue;
            }
            if overlapped.contains(&adj) {
                continue;
            }
            if bounds.iter().any(|b| b.triangle == adj) {
                continue;
            }
            let neighbor = triangles[adj as usize];
            let mut entry = BoundsEntry { triangle: adj, edge: [false; 3], next: [0; 3] };
            for k in 0..3 {
                entry.edge[k] = neighbor.flags & (1 << k) != 0;
                entry.next[k] = neighbor.adjacent[k];
            }
            bounds.push(entry);
            triangles[adj as usize].flags |= 0x100;
        }
    }
}
