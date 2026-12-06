//! Lookups, cache and geometry helpers (addresses in MAPPING.md).
//! Locking, counters and callees are event/closure seams in body order.

fn get_at(values: &[f32], i: usize) -> f32 {
    if i < values.len() { values[i] } else { 0.0 }
}

/// 0058a140 target/source views.
pub struct KindCopy { pub values: Vec<f32> }
pub struct KindSource { pub kind: i32, pub scalar: f32, pub values: Vec<f32> }
/// 0058a140: on a kind match, set the scalar (event seam), resize to the
/// source count (event seam, applied), then copy element-wise.
pub fn copy_if_kind_matches(target: &mut KindCopy, my_kind: i32, other: &KindSource, mut event: impl FnMut(String)) {
    if my_kind == other.kind {
        event(format!("scalar:{}", other.scalar));
        event(format!("resize:{}:true", other.values.len()));
        target.values.resize(other.values.len(), 0.0);
        for i in 0..target.values.len() {
            let v = get_at(&other.values, i);
            if target.values[i] != v {
                target.values[i] = v;
            }
        }
    }
}

/// 0058ada0: node -> object -> data -> transform -> table lookup. All steps
/// are seam closures; tokens stand in for the unidentified pointers.
pub fn lookup_transform(node_present: bool, mut find: impl FnMut() -> Option<bool>, mut transform: impl FnMut() -> Option<i32>, mut lookup: impl FnMut(i32) -> Option<i32>) -> Option<i32> {
    let mut r: Option<i32> = None;
    if node_present {
        if let Some(has_data) = find() {
            if has_data {
                r = transform();
            }
        }
    }
    match r {
        None => None,
        Some(v) => lookup(v),
    }
}

/// 0058ae60: strided copy of 3-int vectors. `dest` is (slots, stride in
/// elements). The trailing flag notification is a seam closure.
pub fn copy_strided(geom_present: bool, extra_src: Option<&Vec<[i32; 3]>>, dest: Option<(&mut Vec<[i32; 3]>, usize)>, count: usize, flag: bool, mut notify: impl FnMut(u32)) {
    if !geom_present {
        return;
    }
    let src = match extra_src {
        Some(s) => s,
        None => return,
    };
    let (dest, stride) = match dest {
        Some(d) => d,
        None => return,
    };
    let mut d = 0usize;
    for i in 0..count {
        dest[d] = src[i];
        d += stride;
    }
    if flag {
        notify(1);
    }
}

/// 0058aef0: gated update under a lock. Seams in body order: manager lookup,
/// lock acquire(1), snapshot+copy (returns the state whose first field gates
/// the update), update, lock release.
#[allow(clippy::too_many_arguments)]
pub fn gated_update<T>(object: Option<T>, value: f32, mut manager_of: impl FnMut() -> bool, mut acquire: impl FnMut(i32) -> bool, mut snapshot: impl FnMut() -> (u32, u32, bool), mut update: impl FnMut(f32), mut release: impl FnMut()) {
    if object.is_none() || value < 0.0 {
        return;
    }
    if manager_of() && acquire(1) {
        let state = snapshot();
        if state.0 != 0 {
            update(value);
        }
        release();
    }
}

/// 0058af90: bounding sphere. The min/max loop examines points[0..count-1]
/// (the canon iterator starts at element 0 and advances after each copy,
/// running count-1 times); the radius loop examines all count points.
/// `origin` is the global zero-point seam used for the empty case.
pub fn bounding_sphere(points: &[[f32; 3]], count: i32, origin: [f32; 3]) -> ([f32; 3], f32) {
    if count <= 0 {
        return (origin, 0.0);
    }
    let n = count as usize;
    let mut minimum = points[0];
    let mut maximum = minimum;
    for idx in 0..(n - 1) {
        let current = points[idx];
        if minimum[0] > current[0] { minimum[0] = current[0]; }
        if minimum[1] > current[1] { minimum[1] = current[1]; }
        if minimum[2] > current[2] { minimum[2] = current[2]; }
        if maximum[0] < current[0] { maximum[0] = current[0]; }
        if maximum[1] < current[1] { maximum[1] = current[1]; }
        if maximum[2] < current[2] { maximum[2] = current[2]; }
    }
    let center = [
        0.5 * (minimum[0] + maximum[0]),
        0.5 * (minimum[1] + maximum[1]),
        0.5 * (minimum[2] + maximum[2]),
    ];
    let mut max_dist_sq = 0.0f32;
    for idx in 0..n {
        let current = points[idx];
        let delta = [current[0] - center[0], current[1] - center[1], current[2] - center[2]];
        let dist_sq = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
        if dist_sq > max_dist_sq {
            max_dist_sq = dist_sq;
        }
    }
    (center, max_dist_sq.sqrt())
}

/// 0058ba60: locked map lookup producing an (inner, leaf) token pair.
pub fn map_lookup_pair(inner: &mut Option<i32>, leaf: &mut Option<i32>, mut find: impl FnMut() -> Option<(i32, i32)>, mut event: impl FnMut(String)) -> bool {
    event("enter".to_string());
    let mut found = false;
    if let Some((i, l)) = find() {
        *inner = Some(i);
        *leaf = Some(l);
        found = true;
    }
    event("leave".to_string());
    found
}

/// 0058bc80: locked name lookup with extension fallback. The map lookup and
/// the found-object touch are seams; `extension` is the suffix seam string.
pub fn name_lookup(name: Option<&str>, extension: &str, mut map_get: impl FnMut(&str) -> Option<i32>, mut touch: impl FnMut(i32)) -> bool {
    let name = match name {
        Some(n) if !n.is_empty() => n,
        _ => return false,
    };
    let mut found = false;
    let mut ptr = map_get(name);
    if ptr.is_none() {
        let mut buf = name.to_string();
        if let Some(dot) = buf.find('.') {
            buf.truncate(dot);
            buf.push_str(extension);
            ptr = map_get(&buf);
        }
    }
    if let Some(p) = ptr {
        touch(p);
        found = true;
    }
    found
}

/// 0058bde0: locked total of per-entry sizes; the switch adds size_a for
/// type 0, size_b for type 1, and 0 otherwise. Wrapping u32 arithmetic.
pub fn total_by_type(entries: &[(u32, u32)], ty: u32, mut event: impl FnMut(String)) -> u32 {
    event("enter".to_string());
    let mut total = 0u32;
    for &(a, b) in entries {
        let n = match ty {
            0 => a,
            1 => b,
            _ => 0,
        };
        total = total.wrapping_add(n);
    }
    event("leave".to_string());
    total
}

/// 0058bef0 entry view.
pub struct SweepEntry { pub key: u32, pub refs: i32, pub present: bool, pub alive: bool }
/// 0058bef0: locked sweep. Entries with refs == 1 are removed (event seam);
/// other present entries are probed (not alive -> busy) and cleaned up
/// (event seam). The owner stays active while busy.
pub fn sweep_entries(entries: &[SweepEntry], active: &mut bool, mut event: impl FnMut(String)) {
    event("enter".to_string());
    let mut busy = false;
    for e in entries {
        if e.refs == 1 {
            event(format!("remove:{}", e.key));
        } else if e.present {
            if !e.alive {
                busy = true;
            }
            event(format!("cleanup:{}", e.key));
        }
    }
    if !busy {
        *active = false;
    }
    event("leave".to_string());
}

/// 0058c9d0: locked capacity growth for two slots. `margin` persists across
/// slots, as in the canon. Count reads and growth are seam closures.
pub fn ensure_capacity(capacities: [u32; 2], context: Option<(u32, u32)>, mut event: impl FnMut(String), mut count_of: impl FnMut(usize) -> u32, mut grow: impl FnMut(usize)) {
    let mut margin = 0u32;
    event("enter".to_string());
    for i in 0..2 {
        if let Some(ctx) = context {
            let amount = if i == 0 { ctx.0 } else { ctx.1 };
            if amount > 0 {
                continue;
            }
            margin = 10;
        }
        let mut count = count_of(i);
        while count + margin > capacities[i] {
            let old = count;
            grow(i);
            count = count_of(i);
            if count == old {
                break;
            }
        }
    }
    event("leave".to_string());
}

/// 0058d000: retain the object (event seam), forward it, release on scope
/// exit (event seam). Absent objects are forwarded without retain/release.
pub fn forward_retained(object: Option<i32>, mut call: impl FnMut(Option<i32>), mut event: impl FnMut(String)) {
    if let Some(o) = object {
        event(format!("retain:{o}"));
    }
    call(object);
    if let Some(o) = object {
        event(format!("release:{o}"));
    }
}

/// 0058d230: locked cache lookup. On a hit: stamp the tick (seam), take the
/// model, run the cache-growth call and the two model calls (event seams in
/// body order), mark dirty.
pub fn cache_lookup(model_out: &mut Option<i32>, dirty: &mut bool, mut find: impl FnMut() -> Option<i32>, mut tick: impl FnMut() -> u32, mut event: impl FnMut(String)) -> bool {
    event("enter".to_string());
    let mut found = false;
    if let Some(m) = find() {
        let _stamped = tick();
        *model_out = Some(m);
        event("growcache".to_string());
        event("use".to_string());
        event("flag".to_string());
        *dirty = true;
        found = true;
    }
    event("leave".to_string());
    found
}
