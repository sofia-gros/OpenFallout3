//! Sixteenth group of the 005e0000 block: the group flush, the
//! value build, the random point, and the worker processing.

/// 0x005e5e60: flushes the pending groups: an empty list (no next
/// and no data on the head node) returns false. Each node's key is
/// read before advancing; a group found through the map seam has
/// every element of every item passed through the get-or-create
/// seam (the 0x005e4ce0 body) and processed (event); the key is
/// erased from the map and stored into the store (events), and the
/// group is released (event). The list is cleared at the end
/// (event). Returns true.
pub fn flush_groups(
    keys: &[u64],
    list_empty: bool,
    find_group: &dyn Fn(u64) -> Option<Vec<Vec<u64>>>,
    get_or_create: &dyn Fn(u64) -> u64,
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    if list_empty {
        return false;
    }
    for key in keys {
        if let Some(items) = find_group(*key) {
            for item in &items {
                for element in item {
                    let entry = get_or_create(*element);
                    events.push(("process_entry", entry));
                }
            }
            events.push(("erase_key", *key));
            events.push(("store_group", *key));
            events.push(("release_group", *key));
        }
    }
    events.push(("clear_list", 0));
    true
}

/// 0x005f7b00: builds the value object: an invalid source (radius
/// not positive) returns false. A holder object is created from
/// the source position and radius (event) and initialized through
/// the source seam; each entry is applied with the per-entry
/// weight (the weights array or the global default, an input here)
/// and the source scale; the holder's values are then counted —
/// 0x7f is skipped, positive counts up, the rest down — and stored
/// back; the finish seam runs and the holder is released (event).
pub fn build_values(
    valid: bool,
    entry_count: usize,
    weights: Option<&[f32]>,
    default_weight: f32,
    scale: f32,
    holder_values: &dyn Fn() -> Vec<i8>,
    events: &mut Vec<(&'static str, i32)>,
) -> bool {
    if !valid {
        return false;
    }
    events.push(("create_holder", 0));
    events.push(("init_holder", 0));
    for i in 0..entry_count {
        let _weight = weights.map(|w| w[i]).unwrap_or(default_weight);
        let _ = scale;
        events.push(("apply_entry", i as i32));
    }
    let values = holder_values();
    let mut pos = 0i32;
    let mut neg = 0i32;
    for v in &values {
        if *v != 0x7f {
            if *v > 0 {
                pos += 1;
            } else {
                neg += 1;
            }
        }
    }
    events.push(("set_positive", pos));
    events.push(("set_negative", neg));
    events.push(("finish_holder", 0));
    events.push(("release_holder", 0));
    true
}

/// One random draw mapped into a range, with the canon formula.
fn random_range(lo: f32, hi: f32, draw: u32) -> f32 {
    (lo as f64 + (hi - lo) as f64 * (draw as f32 as f64) * 2.3283064365386963e-10) as f32
}

/// 0x005f16b0: picks a random point: the locator is constructed
/// (event) and destroyed on exit (event); validity is its check
/// seam, and nav use requires both the acquire seam and validity.
/// Without nav: two random draws give x and the half-extent y, and
/// the output is the position offset (z unchanged). With nav: the
/// project seam and the adjust seam may fill the output; on either
/// failure the locate seam may yield a triangle whose centroid
/// seam supplies the output, else false. The nav reference is
/// released on exit (event) when acquired.
pub fn random_point(
    position: [f32; 3],
    range: f32,
    check: &dyn Fn(i32) -> bool,
    acquire: &dyn Fn() -> Option<u64>,
    project: &dyn Fn(u64, [f32; 3], f32) -> Option<[f32; 3]>,
    adjust: &dyn Fn(u64, [f32; 3]) -> Option<[f32; 3]>,
    locate: &dyn Fn(u64, [f32; 3]) -> Option<u32>,
    centroid: &dyn Fn(u64, u32) -> [f32; 3],
    next_random: &dyn Fn() -> u32,
    events: &mut Vec<&'static str>,
) -> Option<[f32; 3]> {
    events.push("locator_create");
    let valid = check(0);
    let nav = acquire();
    let use_nav = nav.is_some() && valid;
    let result = if !use_nav {
        let fx = random_range(-range, range, next_random());
        let half = ((range * range - fx * fx) as f64).sqrt() as f32;
        let fy = random_range(-half, half, next_random());
        Some([position[0] + fx, position[1] + fy, position[2]])
    } else {
        let nav = nav.unwrap();
        let projected = project(nav, position, range);
        let adjusted = projected.and_then(|out| adjust(nav, out));
        match adjusted {
            Some(out) => Some(out),
            None => match locate(nav, position) {
                Some(triangle) => Some(centroid(nav, triangle)),
                None => None,
            },
        }
    };
    if nav.is_some() {
        events.push("release_nav");
    }
    events.push("locator_destroy");
    result
}

/// 0x005e7ed0: processes the workers: for each factory slot, the
/// worker comes from the cache seam; its dequeue seam yields the
/// item; a target found through the map seam has its bound center
/// (bound times the game-units constant, through float) compared
/// against its position — a squared distance above 25 runs the
/// process seam (the 0x005e77d0 body) — and the target is added to
/// the target list (event) and released (event) either way.
pub fn process_workers(
    count: u32,
    get_worker: &dyn Fn(u32) -> u64,
    dequeue_item: &dyn Fn(u64) -> (u64, [f32; 3]),
    find_target: &dyn Fn(u64) -> Option<(u64, [f32; 3])>,
    events: &mut Vec<(&'static str, u64)>,
) {
    let scale = 6.999040126800537f64;
    for i in 0..count {
        let worker = get_worker(i);
        let (item, bound) = dequeue_item(worker);
        if let Some((target, position)) = find_target(item) {
            let center = [
                (bound[0] as f64 * scale) as f32,
                (bound[1] as f64 * scale) as f32,
                (bound[2] as f64 * scale) as f32,
            ];
            let diff = [
                center[0] - position[0],
                center[1] - position[1],
                center[2] - position[2],
            ];
            let squared = diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2];
            if squared > 25.0 {
                events.push(("process_target", target));
            }
            events.push(("list_add", target));
            events.push(("release_target", target));
        }
    }
}
