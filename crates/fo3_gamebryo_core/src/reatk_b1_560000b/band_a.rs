// Band A drafts (seam-modelled, trace-faithful).
// 0057e3b0: scoped context 33 (restored on exit via log); if no value: if a
// current value exists and not forced, return; else create via lookup seam
// (id 0x15f); if still none, return. If changed or forced: flags |= 0x3f00,
// store, notify seam, flags |= 0x40.
pub fn set_value_0057e3b0(current: Option<u32>, value: Option<u32>, force: bool,
    created: Option<u32>, flags: &mut u32, log: &mut Vec<&'static str>) -> Option<u32> {
    log.push("scope_set_33");
    let mut cur = current; let mut val = value;
    if val.is_none() {
        if cur.is_some() && !force { log.push("scope_restore"); return cur; }
        log.push("create_0x15f");
        val = created;
        if val.is_none() { log.push("scope_restore"); return cur; }
    }
    if cur != val || force {
        *flags |= 0x3f00; cur = val; log.push("notify_change"); *flags |= 0x40;
    }
    log.push("scope_restore"); cur
}
