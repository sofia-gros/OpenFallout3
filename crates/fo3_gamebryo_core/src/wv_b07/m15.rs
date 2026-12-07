//! m15: post-load resolution, sorted insertion and file search.
use crate::common::*;

// ---- 00547f10: ragdoll post-load ----

/// Deleted flag (bit 3) returns at once. Two stored references resolve
/// in order — body-part data, then preview actor — each through the id
/// seam and cast, logging its own "could not find" message on failure.
/// The set-flag call with true closes.
pub fn post_load_ragdoll(
    is_deleted: bool,
    body_part: Option<u32>,
    body_part_ok: bool,
    preview: Option<u32>,
    preview_ok: bool,
    trace: &mut Trace,
) {
    if is_deleted {
        return;
    }
    if let Some(id) = body_part {
        ev(trace, format!("resolve-body-part:{}", id));
        if !body_part_ok {
            ev(trace, format!("log:body-part-missing:{}", id));
        }
    }
    if let Some(id) = preview {
        ev(trace, format!("resolve-preview:{}", id));
        if !preview_ok {
            ev(trace, format!("log:preview-missing:{}", id));
        }
    }
    ev(trace, "set-flag:true".into());
}

// ---- 0054a590: sorted bucket insertion ----

/// Null item or index above 11 returns. The bucket node is created
/// when missing. Walk: stop at the terminal node or at the first item
/// whose key exceeds the new key, tracking the previous node. Stopping
/// at a node inserts there; running off the end appends after the
/// previous node.
pub fn insert_sorted(
    bucket: &mut Vec<(u32, u8)>,
    bucket_exists: bool,
    item: Option<(u32, u8)>,
    index: u32,
    trace: &mut Trace,
) {
    let (id, key) = match item {
        None => return,
        Some(v) => v,
    };
    if index > 11 {
        return;
    }
    if !bucket_exists {
        ev(trace, format!("create-bucket:{}", index));
    }
    let mut at = bucket.len();
    for (i, (_, k)) in bucket.iter().enumerate() {
        if *k > key {
            at = i;
            break;
        }
    }
    bucket.insert(at, (id, key));
    ev(trace, format!("insert-sorted:{}:{}", index, at));
}

// ---- 00541280: item work dispatch ----

/// Create the item when missing. When its field 0x14 is set, the work
/// runs on a fresh temporary item that is freed afterwards; otherwise
/// it runs on the stored item. Always returns true.
pub fn dispatch_item_work(
    item_exists: &mut bool,
    item_busy: bool,
    trace: &mut Trace,
) -> bool {
    if !*item_exists {
        ev(trace, "create-item".into());
        *item_exists = true;
    }
    if item_busy {
        ev(trace, "create-temp-item".into());
        ev(trace, "work-on-temp".into());
        ev(trace, "heap-free-temp".into());
        return true;
    }
    ev(trace, "work-on-item".into());
    true
}

// ---- 00541a00: randomised file search ----

/// The pattern is the path plus the global suffix. With the global
/// multi-result flag clear: a single find runs; a hit copies the found
/// path back and returns true. With it set: collect all matches, count
/// those with data; a zero count deletes the list and fails. Otherwise
/// pick index (random draw % count) among data-bearing nodes in order,
/// copy that node's text to the path, free every node's data on the
/// way, destroy and delete the list, and return true.
pub fn search_file(
    multi: bool,
    single_found: Option<String>,
    matches: Vec<Option<String>>,
    random_draw: u32,
    trace: &mut Trace,
) -> (bool, Option<String>) {
    if !multi {
        let found = single_found.is_some();
        return (found, single_found);
    }
    let count = matches.iter().filter(|m| m.is_some()).count();
    if count == 0 {
        if !matches.is_empty() {
            ev(trace, "delete-list".into());
        }
        return (false, None);
    }
    let mut selected = (random_draw % count as u32) as i64;
    let mut chosen = None;
    for m in &matches {
        // Canon decrements the selection counter for EVERY node in the
        // loop update; a copy happens only when it reaches 0 on a
        // data-bearing node.
        if selected == 0 {
            if let Some(text) = m {
                chosen = Some(text.clone());
            }
        }
        selected -= 1;
        if m.is_some() {
            ev(trace, "heap-free-node-data".into());
        }
    }
    ev(trace, "destroy-list".into());
    (true, chosen)
}

// ---- 005446d0: head-part save ----

/// Gate build; sub-18 save; sub-24 save with its three model tags; the
/// byte at 0x44 written under the data tag; every list item's field 0C
/// written under the name tag in list order; finish call.
pub fn save_head_part(byte44: u8, item_fields: &[i32], trace: &mut Trace) {
    ev(trace, "build-gate-record".into());
    ev(trace, "sub18-save".into());
    ev(trace, "sub24-save:MODL:MODT:MODS".into());
    ev(trace, format!("chunk:ATAD:{}", byte44));
    for f in item_fields {
        ev(trace, format!("chunk:HNAM:{}", f));
    }
    ev(trace, "finish-build".into());
}

// ---- 00544740: head-part difference (subset form) ----

/// Cast failure or a base difference means different; then byte 0x44;
/// then every item of the *other* list must be found in this list —
/// one missing item means different.
pub fn head_part_differs(
    cast: Option<(bool, u8, Vec<u32>)>,
    own_byte: u8,
    own_items: &[u32],
) -> bool {
    let (base_differs, other_byte, other_items) = match cast {
        None => return true,
        Some(p) => p,
    };
    if base_differs {
        return true;
    }
    if other_byte != own_byte {
        return true;
    }
    for item in &other_items {
        if !own_items.contains(item) {
            return true;
        }
    }
    false
}
