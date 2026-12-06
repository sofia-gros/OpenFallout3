// Music-track build, impact-data swap resolution, region-name lookup.

/// Directory iterator seam for VA 0050bc40.
pub trait DirIter {
    /// Returns (result code, done flag) like the canon Next(&done).
    fn next(&mut self) -> (i32, bool);
    fn is_directory(&self) -> bool;
    fn file_name(&self) -> Option<String>;
}

/// VA 0050bc40: build the music file list from a directory scan.
/// `tracks` is head-inserted, matching canon AddHead order.
pub fn build_0050bc40(
    sound_file: String,
    build_path: &dyn Fn(&str) -> String,
    extension: &str,
    iter: &mut dyn DirIter,
    extension_of: &dyn Fn(&str) -> String,
    build_full_path: &dyn Fn(&str, &str) -> String,
    tracks: &mut Vec<String>,
) {
    let path = build_path(&sound_file);
    let mut done = false;
    let mut res = {
        let (r, d) = iter.next();
        done = d;
        r
    };
    while !done && res == 0 {
        if !iter.is_directory() {
            if let Some(name) = iter.file_name() {
                let file_ext = extension_of(&name);
                if file_ext.eq_ignore_ascii_case(extension) {
                    let full = build_full_path(&path, &name);
                    tracks.insert(0, full);
                }
            }
        }
        let (r, d) = iter.next();
        res = r;
        done = d;
    }
}

/// VA 00509e00: resolve impact-swap pairs for all 12 slots.
pub struct ImpactSlot {
    pub entries: Vec<(u32, u32)>, // (old, new) form-id tokens, 0 = null
    pub resolved_pairs: Vec<(u32, u32)>,
}
pub fn resolve_00509e00(
    slots: &mut [Option<ImpactSlot>; 12],
    intern: &dyn Fn(u32) -> u32,
    lookup_impact: &dyn Fn(u32) -> u32,
    form_name: &str,
    form_id: u32,
    log: &mut Vec<String>,
) {
    for i in 0..12 {
        if slots[i].is_none() {
            continue;
        }
        let snapshot: Vec<(u32, u32)> = slots[i].as_ref().unwrap().entries.clone();
        // Canon clears the map, then re-inserts resolved pairs.
        slots[i].as_mut().unwrap().entries.clear();
        slots[i].as_mut().unwrap().resolved_pairs.clear();
        for (old_raw, new_raw) in &snapshot {
            let mut old_resolved = 0u32;
            if *old_raw != 0 {
                let id = intern(*old_raw);
                old_resolved = lookup_impact(id);
                if old_resolved == 0 {
                    log.push(format!(
                        "Could not find old ImpactData ({:08X}) for ImpactSwap on '{}' ({:08X}).",
                        id, form_name, form_id
                    ));
                }
            }
            let mut new_resolved = 0u32;
            if *new_raw != 0 {
                let id = intern(*new_raw);
                new_resolved = lookup_impact(id);
                if new_resolved == 0 {
                    log.push(format!(
                        "Could not find new ImpactData ({:08X}) for ImpactSwap on '{}' ({:08X}).",
                        id, form_name, form_id
                    ));
                }
            }
            if old_resolved != 0 || new_resolved != 0 {
                slots[i]
                    .as_mut()
                    .unwrap()
                    .resolved_pairs
                    .push((old_resolved, new_resolved));
            }
        }
        if slots[i].as_ref().unwrap().resolved_pairs.is_empty() {
            slots[i] = None;
        }
    }
}

/// VA 00505c40: region/worldspace name lookup with a one-entry static
/// cache. String pointers are modelled as Option<String> (None = null).
pub struct RegionStatics {
    pub init_flags: u32,
    pub cached: Option<String>,
    pub cached_owner: usize,
    pub cached_point: (f32, f32, f32),
    pub atexit_registered: bool,
}
impl RegionStatics {
    pub fn new() -> Self {
        RegionStatics {
            init_flags: 0,
            cached: None,
            cached_owner: 0,
            cached_point: (0.0, 0.0, 0.0),
            atexit_registered: false,
        }
    }
}
pub struct RegionCell {
    pub region_key: Option<usize>,
    pub name: Option<String>,
}
pub struct RegionResult {
    pub preferred: bool,
    pub priority: i32,
    pub text: String,
}
pub struct RegionEntry {
    pub flags: u32,
    pub owner: usize,
    /// 0 = null shapes, 1 = shapes with no next and no item, 2 = usable.
    pub shapes_state: u8,
    pub key: usize,
    pub contains_point: bool,
}
pub struct RegionWorld<'a> {
    pub cell_at: &'a dyn Fn(f32, f32) -> Option<RegionCell>,
    pub manager_lookup: &'a dyn Fn(usize) -> Option<RegionResult>,
    pub entries: Vec<Option<RegionEntry>>,
}
fn stricmp_nonzero(a: &str, b: &str) -> bool {
    !a.eq_ignore_ascii_case(b) || a.len() != b.len()
}
pub fn region_name_00505c40(
    statics: &mut RegionStatics,
    world: Option<&RegionWorld>,
    owner_token: usize,
    owner_name: Option<&str>,
    fallback: &str,
    x: f32,
    y: f32,
    z: f32,
    out: &mut String,
) -> bool {
    if statics.init_flags & 1 == 0 {
        statics.init_flags |= 1;
        statics.cached = None;
        statics.atexit_registered = true;
    }
    if statics.init_flags & 2 == 0 {
        statics.init_flags |= 2;
    }
    let world = match world {
        Some(w) => w,
        None => return false,
    };
    if statics.cached_owner == owner_token {
        if statics.cached_point == (x, y, z) {
            *out = statics.cached.clone().unwrap_or_default();
            return false;
        }
    } else {
        statics.cached = Some(String::new());
    }
    statics.cached_owner = owner_token;
    statics.cached_point = (x, y, z);
    *out = String::new();
    if let Some(cell) = (world.cell_at)(x, y) {
        let mut finished = false;
        if let Some(key) = cell.region_key {
            if let Some(result) = (world.manager_lookup)(key) {
                *out = result.text;
                finished = true;
            }
        }
        if !finished {
            *out = cell.name.clone().unwrap_or_default();
        }
    } else {
        let mut priority: i32 = -1;
        let mut preferred: bool = false;
        for node in &world.entries {
            let entry = match node {
                Some(e) => e,
                None => break,
            };
            let flags = (entry.flags >> 5) as u8;
            if flags & 1 != 0
                || entry.owner != owner_token
                || entry.shapes_state != 2
            {
                continue;
            }
            let result = match (world.manager_lookup)(entry.key) {
                Some(r) => r,
                None => continue,
            };
            if !entry.contains_point {
                continue;
            }
            if result.preferred {
                if preferred && result.priority <= priority {
                    continue;
                }
            } else if preferred || result.priority <= priority {
                continue;
            }
            preferred = result.preferred;
            priority = result.priority;
            *out = result.text;
        }
    }
    // finish:
    if out.is_empty() {
        *out = owner_name.unwrap_or("").to_string();
    }
    if out.is_empty() {
        *out = fallback.to_string();
    }
    let cmp_nonzero = match (&statics.cached, out.is_empty()) {
        (Some(c), _) => stricmp_nonzero(out, c),
        (None, _) => true, // b null, out non-null after assignments above
    };
    if !cmp_nonzero {
        return false;
    }
    statics.cached = Some(out.clone());
    true
}
