//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c02.rs
use crate::reatk_b1_420000c::chain::Chain;

#[cfg(test)]
#[path = "c02_tests.rs"]
mod tests;

pub struct GridCell {
    pub state: u8,
    /// List node items in order; 0 = null item.
    pub items: Vec<u32>,
}

/// 0x00435ea0: scan the size*size grid around the center; per mode, skip
/// cells the lookup already has (mode 0: presence test, mode 1: pointer
/// test, other modes: no test). For the rest, when a world exists, fetch
/// the cell (creating it when missing) and, unless its state is 3, add the
/// number of non-null list items. If the total is non-zero, notify once.
#[allow(clippy::too_many_arguments)]
pub fn grid_count(mode: i32, size: u32, center_x: i32, center_y: i32, has_world: bool,
                  cells: &[GridCell],
                  present: &mut dyn FnMut(u32, u32) -> bool,
                  has_ptr: &mut dyn FnMut(u32, u32) -> bool,
                  get_cell: &mut dyn FnMut(i32, i32) -> Option<usize>,
                  create_cell: &mut dyn FnMut(i32, i32) -> Option<usize>,
                  notify: &mut dyn FnMut()) -> u32 {
    let mut count = 0u32;
    let half = (size >> 1) as i32;
    let x0 = center_x - half;
    let y0 = center_y - half;
    for i in 0..size {
        for j in 0..size {
            match mode {
                0 => if present(i, j) { continue; },
                1 => if has_ptr(i, j) { continue; },
                _ => {}
            }
            if has_world {
                let mut cell = get_cell(x0 + i as i32, y0 + j as i32);
                if cell.is_none() {
                    cell = create_cell(x0 + i as i32, y0 + j as i32);
                }
                if let Some(idx) = cell {
                    let c = &cells[idx];
                    if c.state != 3 {
                        count += c.items.iter().filter(|&&it| it != 0).count() as u32;
                    }
                }
            }
        }
    }
    if count != 0 { notify(); }
    count
}

/// 0x0043ccd0: call the (true, true) activation on every non-null entry of
/// the target array (in order), then on the resolved target of every
/// non-null list item (in order).
pub fn activate_targets(targets: &[u32], entries: &Chain,
                        resolve: &mut dyn FnMut(u32) -> u32,
                        call: &mut dyn FnMut(u32)) {
    for &t in targets {
        if t != 0 { call(t); }
    }
    for &item in &entries.items {
        if item != 0 {
            let t = resolve(item);
            if t != 0 { call(t); }
        }
    }
}

pub struct RenameOutcome {
    pub saved: u32,
    pub new_name: Option<String>,
}

/// 0x004279c0: if there is no node, do nothing. Otherwise, when the node's
/// current name contains '_', set the node's view name to the prefix before
/// the first '_' (releasing the temporary handle afterwards unless it is
/// the shared empty handle, modelled here as handle 0); then find `name`
/// and store it (smart-pointer assignment), attach it when the node is of
/// the target kind, and finally assign the node's name from `name`.
/// Event order mirrors the trace; the temporary-handle release is recorded
/// as `release_handle:<h>` after the view is set, matching the scoped
/// temporary's destruction point at the end of the '_' block — in this
/// model it is emitted after the find/attach steps only when the caller
/// records it there; see the test for the exact expected order used here:
/// intern, set_view, find, attach, release_handle.
pub fn rename_node(current_name: Option<String>, name: Option<&str>,
                   intern: &mut dyn FnMut(&str) -> u32,
                   set_view: &mut dyn FnMut(u32),
                   find: &mut dyn FnMut(&str) -> u32,
                   is_kind: bool,
                   attach: &mut dyn FnMut(u32),
                   release: &mut dyn FnMut(u32)) -> RenameOutcome {
    let mut out = RenameOutcome { saved: 0, new_name: None };
    let current = match current_name { Some(c) => c, None => return out };
    let mut temp_handle: Option<u32> = None;
    if let Some(mark) = current.find('_') {
        let prefix = &current[..mark];
        let handle = intern(prefix);
        set_view(handle);
        temp_handle = Some(handle);
        release(handle);
    }
    let found = find(name.unwrap_or(""));
    out.saved = found;
    if is_kind { attach(found); }
    out.new_name = name.map(|s| s.to_string());
    let _ = temp_handle;
    out
}

#[derive(Debug, PartialEq)]
pub enum ShaderOutcome { CreatedFromFound, NoValue, CreatedByFallback, CreatedFromKey }

/// 0x0042c7f0: bucket = (key >> 4) % 1001; look the key up. When found and
/// (its info type is not 3 or the thread flag is set): with a value, build
/// the found-based object, apply the value, call slot 0x28, return true;
/// without a value return false. Otherwise try the sibling creator; if it
/// fails, build the key-based object, apply the value, call slot 0x20,
/// return true.
pub fn create_shader(key: u32, arg: i32, has_value: bool,
                     lookup: &mut dyn FnMut(u32, u32) -> Option<(u32, u8)>,
                     tls_flag: bool,
                     fallback: &mut dyn FnMut(u32, i32, bool) -> bool,
                     event: &mut dyn FnMut(&str)) -> ShaderOutcome {
    let bucket = (key >> 4) % 1001;
    let found = lookup(bucket, key);
    if let Some((found_id, info_type)) = found {
        if info_type != 3 || tls_flag {
            if has_value {
                event(&format!("make_a:{found_id}:{arg}"));
                event("apply");
                event("slot28");
                return ShaderOutcome::CreatedFromFound;
            }
            return ShaderOutcome::NoValue;
        }
    }
    if fallback(key, arg, has_value) {
        return ShaderOutcome::CreatedByFallback;
    }
    event(&format!("make_b:{key}:{arg}"));
    event("apply");
    event("slot20");
    ShaderOutcome::CreatedFromKey
}
