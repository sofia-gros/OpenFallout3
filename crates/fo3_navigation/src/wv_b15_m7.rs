//! Seventh group of the 005e0000 block: the type dispatch, the list
//! process, the point query, the key dispatch variant, the edge
//! pairing, the holder scan, and the path query.

/// 0x005fb8c0: type dispatch under a memory-context guard: the TLS
/// context is set to 45 on entry and restored on exit (events). The
/// type selects a handler seam: 0, 3, 4, 5, 6, 7, and 8 have cases;
/// anything else returns false.
pub fn dispatch_by_type(
    object_type: u32,
    handler: &dyn Fn(u32) -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("context_enter");
    let result = match object_type {
        0 | 3 | 4 | 5 | 6 | 7 | 8 => handler(object_type),
        _ => false,
    };
    events.push("context_exit");
    result
}

/// One list entry for the process body.
#[derive(Clone, Copy)]
pub struct ProcessEntry {
    pub flagged: bool,
    pub a: i32,
    pub b: i32,
}

/// 0x005f09e0: processes the built list: a build failure returns
/// false. For each entry: a flagged entry first checks the previous
/// entry — flagged previous with the owner flag clear sets the flag
/// seam and returns false — then runs the primary seam; success
/// continues, failure returns false when the owner flag is clear,
/// else falls through to the secondary seam. Unflagged entries (and
/// fall-throughs) run the secondary seam, whose failure returns
/// false. All entries passing returns true.
pub fn process_entries_flagged(
    entries: &[ProcessEntry],
    owner_flag: bool,
    primary: &dyn Fn(i32, i32) -> bool,
    secondary: &dyn Fn(i32, i32) -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    for (i, e) in entries.iter().enumerate() {
        if e.flagged {
            if i > 0 && entries[i - 1].flagged && !owner_flag {
                events.push("set_flag");
                return false;
            }
            if primary(e.a, e.b) {
                continue;
            }
            if !owner_flag {
                return false;
            }
        }
        if !secondary(e.a, e.b) {
            return false;
        }
    }
    true
}

/// 0x005f1540: point query under a context guard: the point is
/// constructed (event); when its check and accept seams pass, the
/// input is copied out and the result is true. Otherwise the second
/// gate may fetch a resource whose centroid seam supplies the
/// output. The fetched resource is released on scope exit (event).
pub fn query_point(
    input: [f32; 3],
    check: &dyn Fn(i32) -> bool,
    accept: &dyn Fn() -> bool,
    second_gate: &dyn Fn() -> bool,
    fetch: &dyn Fn() -> Option<(u64, i32)>,
    centroid: &dyn Fn(u64, i32) -> [f32; 3],
    events: &mut Vec<&'static str>,
) -> Option<[f32; 3]> {
    events.push("context_enter");
    events.push("construct_point");
    let result = 'outer: {
        if check(0) && accept() {
            break 'outer Some(input);
        }
        if second_gate() {
            if let Some((resource, index)) = fetch() {
                let out = centroid(resource, index);
                events.push("release_resource");
                break 'outer Some(out);
            }
        }
        None
    };
    events.push("context_exit");
    result
}

/// 0x005fe7b0: dispatch variant: the key object must be present and
/// the index not 0xffff; the lookup seam finds the target by the key
/// object's key; the target seam's result is returned.
pub fn dispatch_by_key_object(
    key: Option<i32>,
    index: u16,
    lookup: &dyn Fn(i32) -> bool,
    target: &dyn Fn() -> bool,
) -> bool {
    if let Some(k) = key {
        if index != 0xffff {
            if lookup(k) {
                return target();
            }
        }
    }
    false
}

/// One edge for the pairing body.
#[derive(Clone, Copy, PartialEq)]
pub struct EdgeInit {
    pub start: u64,
    pub end: u64,
    pub word08: u16,
    pub word0a: u16,
    pub field10: i32,
}

fn is_candidate(e: &EdgeInit) -> bool {
    if e.word08 == 0xffff {
        return true;
    }
    if e.word0a != 0xffff {
        return false;
    }
    if e.field10 == 1 || e.field10 == 3 || e.field10 == 4 {
        return false;
    }
    true
}

/// 0x005e0bc0: pairs candidate edges: for each ordered pair (i < j)
/// of candidate edges sharing an endpoint, the combined start/end
/// follows the four match cases in canon order; the helper seam
/// must accept the pair; a new edge is allocated (0x30 through the
/// heap seam) and, when allocation succeeds, constructed from the
/// pair (event); the add seam runs with the possibly-null result.
pub fn pair_edges(
    edges: &[EdgeInit],
    helper: &dyn Fn(u64, u64) -> bool,
    allocate: &dyn Fn() -> Option<u64>,
    events: &mut Vec<(&'static str, u64, u64)>,
) {
    for i in 0..edges.len() {
        let first = &edges[i];
        if !is_candidate(first) {
            continue;
        }
        for j in (i + 1)..edges.len() {
            let second = &edges[j];
            if !is_candidate(second) {
                continue;
            }
            let (start, end) = if first.start == second.start {
                (first.end, second.end)
            } else if first.start == second.end {
                (first.end, second.start)
            } else if first.end == second.start {
                (first.start, second.end)
            } else if first.end == second.end {
                (first.start, second.start)
            } else {
                continue;
            };
            if !helper(start, end) {
                continue;
            }
            let allocated = allocate();
            if allocated.is_some() {
                events.push(("construct_edge", start, end));
            }
            events.push(("add_edge", allocated.unwrap_or(0), 0));
        }
    }
}

/// 0x005fff00: holder scan: a zero enabled flag returns false. Each
/// index below the count (the count is re-read every pass through
/// the count seam, as in the original) whose signed flag byte is not
/// positive runs the member seam; a true result returns true.
pub fn scan_holder(
    enabled: u32,
    flags: &[i8],
    count: &dyn Fn() -> u32,
    member: &dyn Fn(u32) -> bool,
) -> bool {
    if enabled == 0 {
        return false;
    }
    let mut index = 0u32;
    while index < count() {
        if flags[index as usize] <= 0 {
            if member(index) {
                return true;
            }
        }
        index += 1;
    }
    false
}

/// 0x005f0e10: path query: both elements are reset (events). With
/// zero param flags, each element's check seam gates its score seam
/// (defaulting to 0), and the combine seam must pass (the flags are
/// re-read for the second condition, unchanged here). With nonzero
/// flags, both checks run with results ignored. The finish seam at
/// index 0 decides.
pub fn path_query(
    flags: u32,
    first_check: &dyn Fn() -> bool,
    first_score: &dyn Fn() -> i32,
    second_check: &dyn Fn() -> bool,
    second_score: &dyn Fn() -> i32,
    combine: &dyn Fn(i32, i32) -> bool,
    finish: &dyn Fn(i32) -> bool,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("reset_first");
    events.push("reset_second");
    if flags == 0 {
        let mut a = 0;
        let mut b = 0;
        if first_check() {
            a = first_score();
        }
        if second_check() {
            b = second_score();
        }
        if !combine(a, b) && flags == 0 {
            return false;
        }
    } else {
        first_check();
        second_check();
    }
    finish(0)
}
