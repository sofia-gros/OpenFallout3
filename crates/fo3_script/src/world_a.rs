// World grid / reference-list traces.

/// Grid map seam: key -> list of cell/ref tokens (head insertion order
/// is the seam list's own order; canon AddHead prepends).
pub struct GridMap {
    pub created: bool,
    pub lists: Vec<(u32, Vec<usize>)>,
}
impl GridMap {
    pub fn new() -> Self {
        GridMap { created: false, lists: Vec::new() }
    }
    pub fn find(&self, key: u32) -> Option<usize> {
        self.lists.iter().position(|(k, _)| *k == key)
    }
    pub fn insert_list(&mut self, key: u32) -> usize {
        self.lists.push((key, Vec::new()));
        self.lists.len() - 1
    }
    pub fn add_head(&mut self, idx: usize, token: usize) {
        self.lists[idx].1.insert(0, token);
    }
}

/// VA 00505730: register a cell in the world grid over its extent.
/// float_to_int is the canon fnv_FloatToInt seam.
pub struct CellInfo505730 {
    pub token: usize,
    pub kind: u32,
    pub extent: (f32, f32, f32),
    pub pos: (f32, f32, f32),
}
pub fn world_00505730(
    cell: Option<CellInfo505730>,
    kind_a: u32,
    kind_b: u32,
    float_to_int: &dyn Fn(f32) -> i32,
    contains: &dyn Fn(usize, i32, i32) -> bool,
    map: &mut Option<GridMap>,
) {
    let cell = match cell {
        Some(c) => c,
        None => return,
    };
    if cell.kind != kind_a && cell.kind != kind_b {
        return;
    }
    let (ex, ey, ez) = cell.extent;
    let length = ex * ex + ey * ey + ez * ez;
    let radius = length.sqrt();
    let (px, py, _) = cell.pos;
    let min_x = float_to_int(px - radius) >> 12;
    let min_y = float_to_int(py - radius) >> 12;
    let max_x = float_to_int(px + radius) >> 12;
    let max_y = float_to_int(py + radius) >> 12;
    let center_x = float_to_int(px) >> 12;
    let center_y = float_to_int(py) >> 12;
    for x in min_x..=max_x {
        for y in min_y..=max_y {
            if (x != center_x || y != center_y) && contains(cell.token, x, y) {
                if map.is_none() {
                    *map = Some(GridMap::new());
                }
                let m = map.as_mut().unwrap();
                m.created = true;
                let key = (((x as i16 as i32 as u32) << 16) | ((y as i16 as u16) as u32));
                let idx = match m.find(key) {
                    Some(i) => i,
                    None => m.insert_list(key),
                };
                m.add_head(idx, cell.token);
            }
        }
    }
}

/// VA 00502930: get-or-create per-file offset data. FLT_MAX literals are
/// from the canon body.
#[derive(Clone)]
pub struct OffsetData {
    pub offsets00: u32,
    pub file_offset14: u32,
    pub minimum: (f32, f32),
    pub maximum: (f32, f32),
}
pub fn world_00502930(
    file: Option<usize>,
    next_file: &dyn Fn(usize) -> Option<usize>,
    map: &mut Vec<(usize, OffsetData)>,
) -> OffsetData {
    let mut cur = file;
    while let Some(f) = cur {
        match next_file(f) {
            Some(n) => cur = Some(n),
            None => break,
        }
    }
    let key = cur.unwrap_or(0);
    if let Some((_, d)) = map.iter().find(|(k, _)| *k == key) {
        return d.clone();
    }
    let data = OffsetData {
        offsets00: 0,
        file_offset14: 0,
        minimum: (f32::MAX, f32::MAX),
        maximum: (-f32::MAX, -f32::MAX),
    };
    map.push((key, data.clone()));
    data
}

/// Critical-section seam recorder.
pub struct CritSec {
    pub events: Vec<&'static str>,
}
impl CritSec {
    pub fn new() -> Self {
        CritSec { events: Vec::new() }
    }
    pub fn enter(&mut self) {
        self.events.push("enter");
    }
    pub fn leave(&mut self) {
        self.events.push("leave");
    }
}

/// VA 005049e0: add a reference to the global list or a grid bucket.
pub fn world_005049e0(
    reference: Option<(usize, u32, (f32, f32, f32))>, // (token, skip mask, position)
    crit: &mut CritSec,
    in_global: &dyn Fn(usize) -> bool,
    key_of: &dyn Fn((f32, f32, f32)) -> u32,
    global: &mut Vec<usize>,
    map: &mut GridMap,
) {
    let (token, skip_mask, pos) = match reference {
        Some(r) => r,
        None => return,
    };
    if skip_mask & 1 != 0 {
        return;
    }
    crit.enter();
    if !in_global(token) {
        global.insert(0, token);
    } else {
        let key = key_of(pos);
        let idx = match map.find(key) {
            Some(i) => i,
            None => map.insert_list(key),
        };
        map.add_head(idx, token);
    }
    crit.leave();
}

/// VA 00504ab0: remove a reference from the global list or a grid bucket;
/// an emptied bucket is disposed and erased. `bucket_dispose` records the
/// canon dispose+free seam.
pub fn world_00504ab0(
    reference: Option<(usize, u32, (f32, f32, f32))>, // (token, flags08, position)
    crit: &mut CritSec,
    in_global: &dyn Fn(usize) -> bool,
    key_of: &dyn Fn((f32, f32, f32)) -> u32,
    global: &mut Vec<usize>,
    map: &mut GridMap,
    bucket_dispose: &mut dyn FnMut(u32),
) {
    let (token, flags08, pos) = match reference {
        Some(r) => r,
        None => return,
    };
    let state = ((flags08 >> 14) as u8) & 1;
    if state != 0 {
        return;
    }
    crit.enter();
    if !in_global(token) {
        global.retain(|&t| t != token);
    } else {
        let key = key_of(pos);
        if let Some(idx) = map.find(key) {
            map.lists[idx].1.retain(|&t| t != token);
            if map.lists[idx].1.is_empty() {
                bucket_dispose(key);
                map.lists.remove(idx);
            }
        }
    }
    crit.leave();
}

/// VA 00502290: spiral cell visitation around a point. `dist` is the
/// canon 0x004d3850 seam (other=false for point, true for otherPoint);
/// `visit` is 0x004d66e0; a false visit aborts, except for the final
/// interior-cell call whose result canon ignores.
#[allow(clippy::too_many_arguments)]
pub fn world_00502290(
    point: (f32, f32),
    distance: f32,
    other_point: (f32, f32),
    other_distance: f32,
    options: i32,
    sentinel: f32,
    interior: Option<usize>,
    cell_at: &dyn Fn(i32, i32) -> Option<usize>,
    dist: &dyn Fn(usize, bool) -> f32,
    visit: &mut dyn FnMut(usize) -> bool,
) {
    if options == 0 {
        return;
    }
    let mut found: i32 = 1;
    let mut j: i32 = 0;
    let mut width: i32 = (point.0 as i32) >> 12;
    let mut y: i32 = (point.1 as i32) >> 12;
    if let Some(cell) = cell_at(width, y) {
        if !visit(cell) {
            return;
        }
    }
    while found != 0 {
        width -= 1;
        y -= 1;
        j += 2;
        found = 0;
        // side 1: +x along the top row
        for _ in 0..j {
            if let Some(cell) = cell_at(width, y) {
                if (distance == sentinel || dist(cell, false) < distance)
                    && (other_distance == sentinel || dist(cell, true) < other_distance)
                {
                    found += 1;
                    if !visit(cell) {
                        return;
                    }
                }
            }
            width += 1;
        }
        // side 2: +y along the right column
        for _ in 0..j {
            if let Some(cell) = cell_at(width, y) {
                if (distance == sentinel || dist(cell, false) < distance)
                    && (other_distance == sentinel || dist(cell, true) < other_distance)
                {
                    found += 1;
                    if !visit(cell) {
                        return;
                    }
                }
            }
            y += 1;
        }
        // side 3: -x along the bottom row
        for _ in 0..j {
            if let Some(cell) = cell_at(width, y) {
                if (distance == sentinel || dist(cell, false) < distance)
                    && (other_distance == sentinel || dist(cell, true) < other_distance)
                {
                    found += 1;
                    if !visit(cell) {
                        return;
                    }
                }
            }
            width -= 1;
        }
        // side 4: -y along the left column
        for _ in 0..j {
            if let Some(cell) = cell_at(width, y) {
                if (distance == sentinel || dist(cell, false) < distance)
                    && (other_distance == sentinel || dist(cell, true) < other_distance)
                {
                    found += 1;
                    if !visit(cell) {
                        return;
                    }
                }
            }
            y -= 1;
        }
    }
    if let Some(cell) = interior {
        let _ = visit(cell);
    }
}
