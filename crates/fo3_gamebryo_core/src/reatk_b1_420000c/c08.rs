//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c08.rs
use crate::reatk_b1_420000c::chain::{chain_prepend, Chain};

#[cfg(test)]
#[path = "c08_tests.rs"]
mod tests;

/// Loader seams for 0x00437650.
pub trait EntryLoader {
    fn read_count(&mut self) -> u32;
    fn read_id(&mut self) -> u32;
    fn resolve_form(&mut self, id: u32) -> u32;
    fn read_u16(&mut self) -> u32;
    fn read_u32(&mut self) -> u32;
    fn read_ref(&mut self) -> u32;
    /// Returns the cell's form id, or None when there is no cell.
    fn grid_cell(&mut self, x: u32, y: u32) -> Option<u32>;
    fn checker(&mut self, form_id: u32) -> bool;
    fn resolve_ref(&mut self, ref_id: u32);
    fn set_ref(&mut self, cell_form_id: u32, ref_id: u32);
}

/// 0x00437650: read the entry count; for each entry resolve its form
/// (id read, then resolve), read its 2-byte count, and prepend it to the
/// entry list (the entry value modelled here is the resolved form id;
/// the count is consumed in trace order). Then read the grid size and
/// for every (x, y): read a ref id; when the cell exists, the ref id is
/// non-zero and the checker accepts the cell's form id, resolve the ref
/// and set it on the cell (flag true).
pub fn load_entries_grid(loader: &mut dyn EntryLoader) -> Chain {
    let mut entries = Chain::new();
    let n = loader.read_count();
    for _ in 0..n {
        let id = loader.read_id();
        let base = loader.resolve_form(id);
        let _count = loader.read_u16();
        chain_prepend(&mut entries, base);
    }
    let size = loader.read_u32();
    for x in 0..size {
        for y in 0..size {
            let cell = loader.grid_cell(x, y);
            let ref_id = loader.read_ref();
            if let Some(form_id) = cell {
                if ref_id != 0 && loader.checker(form_id) {
                    loader.resolve_ref(ref_id);
                    loader.set_ref(form_id, ref_id);
                }
            }
        }
    }
    entries
}

pub struct AnimStep {
    pub key: String,
    /// True when the anim's loader is absent or its check passes.
    pub removable: bool,
}

/// 0x004307f0 (destructor): report stats; when the model map is
/// non-empty, delete every model, counting those whose two counters sum
/// positive, and log when the count is positive. Then sweep animations:
/// remove and delete those whose loader is absent or passes its check;
/// when animations remain, delete them all, count positive-sum ones and
/// log. Finally delete the owned maps/objects in the trace's order.
pub fn cleanup_loader(models: &[Option<(i32, i32)>], models_count: usize,
                      anims_first: &[AnimStep],
                      anims_second: &[Option<(i32, i32)>], anims_count_after: usize,
                      event: &mut dyn FnMut(&str)) {
    event("report_stats");
    if models_count > 0 {
        let mut count = 0u32;
        for m in models {
            if let Some((a, b)) = m {
                if a + b > 0 { count += 1; }
                event("delete_model");
            }
        }
        if count > 0 {
            event(&format!("log:MODELS: ModelLoader still contains {count} NIF files.\r\n"));
        }
    }
    for step in anims_first {
        if step.removable {
            event(&format!("remove_anim:{}", step.key));
            event("delete_anim");
        }
    }
    if anims_count_after > 0 {
        let mut count = 0u32;
        for a in anims_second {
            if let Some((x, y)) = a {
                if x + y > 0 { count += 1; }
                event("delete_anim");
            }
        }
        if count > 0 {
            event(&format!("log:ANIMATION: ModelLoader still has {count} KF files.\r\n"));
        }
    }
    for name in ["models", "animations", "unk1c", "unk18", "unk14", "unk10",
                 "unk08", "unk0c", "unk28", "unk20", "unk24"] {
        event(&format!("delete:{name}"));
    }
}

/// 0x0042d4e0: build the path (global prefix + owner name). For type 9,
/// try indices 0 and 1 in order; otherwise index -1. A cache hit needs
/// the cache to exist, the lookup to succeed, and shape/data/data-field
/// all non-null; on a hit with a parent, create the task, apply the
/// parent and call slot 0x28. On a miss, queue the file load (file
/// index 1).
#[allow(clippy::too_many_arguments)]
pub fn load_named(owner_name: &str, priority: i32, parent_present: bool, type_: i32,
                  base_prefix: &str,
                  cache_available: &mut dyn FnMut(&str, i32) -> bool,
                  make_name: &mut dyn FnMut(&str, i32) -> String,
                  cache_lookup: &mut dyn FnMut(&str) -> Option<(u32, u32, i32)>,
                  event: &mut dyn FnMut(&str)) {
    let path = format!("{base_prefix}{owner_name}");
    let try_one = |idx: i32,
                   cache_available: &mut dyn FnMut(&str, i32) -> bool,
                   make_name: &mut dyn FnMut(&str, i32) -> String,
                   cache_lookup: &mut dyn FnMut(&str) -> Option<(u32, u32, i32)>,
                   event: &mut dyn FnMut(&str)| {
        let name = make_name(&path, idx);
        let hit = cache_available(&name, idx)
            && matches!(cache_lookup(&name), Some((s, d, f)) if s != 0 && d != 0 && f != 0);
        if hit {
            if parent_present {
                event("make_task");
                event("task_apply_parent");
                event("task_slot28");
            }
        } else {
            event(&format!("load_file:{name}:{priority}:1"));
        }
        hit
    };
    if type_ == 9 {
        for i in 0..2 {
            try_one(i, cache_available, make_name, cache_lookup, event);
        }
    } else {
        try_one(-1, cache_available, make_name, cache_lookup, event);
    }
}
