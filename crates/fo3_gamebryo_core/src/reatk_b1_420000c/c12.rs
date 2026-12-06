//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c12.rs

#[cfg(test)]
#[path = "c12_tests.rs"]
mod tests;

#[derive(Clone)]
pub struct QueueEntry {
    pub flag5a: u8,
    pub path: String,
    pub f50: i32,
    pub f5c: i32,
    pub f58: i16,
}

/// 0x00437990: when the queued object already exists, do nothing.
/// Otherwise, under context 7, create it (argument 5) and for each
/// table entry: flagged entries load their model directly — on success
/// copy the three fields, add it to the scene (flag 1) — and always
/// notify the load afterwards; unflagged entries are queued with
/// priority 5 against the new object.
pub fn build_queued(cur: &mut Option<u32>, ctx: &mut i32, count: u32,
                    entry_at: &mut dyn FnMut(u32) -> Option<QueueEntry>,
                    load_model: &mut dyn FnMut(&str) -> Option<u32>,
                    event: &mut dyn FnMut(&str)) {
    if cur.is_some() { return; }
    let saved = *ctx;
    *ctx = 7;
    *cur = Some(100);
    event("make_queued:5");
    for i in 0..count {
        if let Some(e) = entry_at(i) {
            if e.flag5a & 1 != 0 {
                if let Some(m) = load_model(&e.path) {
                    event(&format!("set_model:{}:{}:{}", e.f50, e.f5c, e.f58));
                    event(&format!("add_scene:{m}:1"));
                }
                event(&format!("notify_load:{}:1:1", e.path));
            } else {
                event(&format!("queue_load:{}:5:{}", e.path, cur.unwrap()));
            }
        }
    }
    *ctx = saved;
}

pub struct RouteOwner {
    pub state: i32,
    /// None = no task list (treated as empty).
    pub tasks_empty: Option<bool>,
    pub related_asset: Option<u32>,
    pub asset: Option<u32>,
    pub is_player: bool,
    pub special220: bool,
    pub special224: bool,
}

/// 0x0042fa80: route a finished task. Return when state < 4, when the
/// task list exists and is not empty, or when state == 6. Take the
/// asset from the related object when missing. The direct route
/// requires an asset, a non-player reference, both world checks and a
/// clear extra check, plus neither special check; then queue it,
/// otherwise hand it to the IO manager.
pub fn route_task(o: &RouteOwner,
                  cell_loaded: &mut dyn FnMut() -> bool,
                  ref_ok: &mut dyn FnMut() -> bool,
                  ref_extra: &mut dyn FnMut() -> bool,
                  event: &mut dyn FnMut(&str)) {
    if o.state < 4 { return; }
    if !o.tasks_empty.unwrap_or(true) { return; }
    if o.state == 6 { return; }
    let mut asset = o.asset;
    if asset.is_none() {
        if let Some(a) = o.related_asset {
            asset = Some(a);
            event(&format!("assign_asset:{a}"));
        }
    }
    let mut direct = false;
    if asset.is_some() && !o.is_player && cell_loaded() && ref_ok() && !ref_extra() {
        direct = true;
    }
    if !o.special224 && !o.special220 && direct {
        event("queue_route");
    } else {
        event("io_route");
    }
}
