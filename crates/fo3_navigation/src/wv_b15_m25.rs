//! Twenty-fifth group of the 005e0000 block: the entry classify
//! and the path verify.

/// Inputs for the entry classify.
pub struct ClassifyEntry {
    pub flags: u8,
    pub point: [f32; 3],
    pub has_flag: bool,
    pub ready: bool,
}

/// One context item for the entry classify.
pub struct ClassifyItem {
    pub pos: [f32; 3],
    pub field0: i32,
    pub field4: u16,
}

/// 0x005efdd0: classifies one table entry: not the last entry, a
/// flagged next entry (within the table limit) or an unflagged
/// next entry (past it) goes through the interpolate seam — a
/// produced point is copied into the entry (event), stored to the
/// output (event), and returns 1. Otherwise a flagged entry whose
/// point carries the queried flag and is not ready runs the
/// classify seam: 1 falls through to the plain store; 2 scans the
/// context items for one whose position differs from the point by
/// less than the radius squared in XY (the radius read twice in
/// canon) and strictly between -64 and 180 in Z — a hit constructs
/// the found point (event), stores it, and returns 1; no hit
/// delegates to the build dispatch (0x005eebe0); other results
/// return 2. The plain store returns 1; everything else 2.
#[allow(clippy::too_many_arguments)]
pub fn classify_entry(
    entries: &[ClassifyEntry],
    index: usize,
    table_limit: i32,
    radius: f32,
    items: &[ClassifyItem],
    interpolate: &dyn Fn(usize) -> Option<[f32; 3]>,
    classify: &dyn Fn() -> i32,
    build: &dyn Fn() -> i32,
    events: &mut Vec<(&'static str, i32)>,
) -> i32 {
    let entry = &entries[index];
    if index != entries.len() - 1 {
        let next = &entries[index + 1];
        let try_interp = if (index as i32) < table_limit {
            next.flags & 2 != 0
        } else {
            next.flags & 4 == 0
        };
        if try_interp {
            if let Some(point) = interpolate(index) {
                events.push(("copy_into_entry", index as i32));
                events.push(("store_output", 0));
                return 1;
            }
        }
    }
    if entry.flags & 2 != 0 && entry.has_flag && !entry.ready {
        match classify() {
            1 => {}
            2 => {
                for item in items {
                    let diff = [
                        entry.point[0] - item.pos[0],
                        entry.point[1] - item.pos[1],
                        entry.point[2] - item.pos[2],
                    ];
                    let xy = diff[0] * diff[0] + diff[1] * diff[1];
                    if xy < radius * radius && diff[2] > -64.0 && diff[2] < 180.0 {
                        events.push(("construct_found", item.field0));
                        events.push(("store_output", 0));
                        return 1;
                    }
                }
                return build();
            }
            _ => return 2,
        }
    }
    if entry.flags & 2 != 0 && entry.has_flag {
        events.push(("store_output", 0));
        return 1;
    }
    2
}

/// One element view for the path verify.
pub struct VerifyElem {
    pub obj: u64,
    pub obj_pos: [f32; 3],
    pub pos: [f32; 3],
}

/// The run result for the path verify.
pub struct VerifyRun {
    pub ok: bool,
    pub a_count: usize,
    pub b: Vec<VerifyElem>,
}

/// 0x005ee8c0: verifies a built path: both work arrays are forced
/// to capacity 10 (counts clamped to 10, resize events). The run
/// seam executes with the exception block present only when the
/// info flag is clear. With at most one A point, a failed run
/// returns false at once; otherwise the single check (start, end)
/// decides. With more, the checks chain: start to the first
/// element's object position, each element's position to the next
/// element's object position (with the A point at i + 1), and the
/// last element's position to the end — a middle or last failure
/// sets the destination flag (event) before returning false.
/// Returns the run result.
pub fn verify_path(
    a_cap: usize,
    a_cnt: usize,
    b_cap: usize,
    b_cnt: usize,
    info_flag: bool,
    start: [f32; 3],
    end: [f32; 3],
    run: &dyn Fn(bool) -> VerifyRun,
    check: &dyn Fn([f32; 3], [f32; 3], i32, Option<u64>) -> bool,
    events: &mut Vec<(&'static str, i32)>,
) -> bool {
    if a_cap != 10 {
        let keep = a_cnt.min(10);
        events.push(("resize_a", keep as i32));
    }
    if b_cap != 10 {
        let keep = b_cnt.min(10);
        events.push(("resize_b", keep as i32));
    }
    let result = run(info_flag);
    if result.a_count <= 1 {
        if !result.ok {
            return false;
        }
        if !check(start, end, 0, None) {
            return false;
        }
        return result.ok;
    }
    let b = &result.b;
    if !check(start, b[0].obj_pos, 0, Some(b[0].obj)) {
        return false;
    }
    for i in 0..b.len() - 1 {
        if !check(b[i].pos, b[i + 1].obj_pos, (i + 1) as i32, Some(b[i + 1].obj)) {
            events.push(("set_dest_flag", 0));
            return false;
        }
    }
    if !check(b[b.len() - 1].pos, end, (result.a_count - 1) as i32, None) {
        events.push(("set_dest_flag", 0));
        return false;
    }
    result.ok
}
