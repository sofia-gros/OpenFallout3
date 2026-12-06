// 005672e0 info resolve: initialized bit (flags>>3)&1 -> return. Walk list:
// remap seam each ref; cast seam; on failure splice-remove (three canon
// shapes modelled as remove index) and log warn seam; else store and
// advance. Then secondary resolve, component seam, attached seam, listener
// loop seam count, final-ref double-cast seam (perk else actor-value),
// set initialized seam.
pub fn resolve_info_005672e0(flags: u32, refs: &[Option<u32>], has_secondary: bool,
    has_component: bool, has_attached: bool, listeners: usize, final_kind: u8,
    log: &mut Vec<String>) -> Vec<u32> {
    if (flags >> 3) & 1 == 1 { return Vec::new(); }
    let mut kept: Vec<u32> = Vec::new();
    for r in refs {
        log.push("remap_ref".into());
        match r { Some(v) => { kept.push(*v); }, None => { log.push("warn_missing_ref".into()); } }
    }
    if has_secondary { log.push("resolve_secondary".into()); }
    if has_component { log.push("component_load".into()); }
    if has_attached { log.push("attached_load".into()); }
    for i in 0..listeners { log.push(format!("listener_{i}")); }
    if final_kind == 1 { log.push("final_perk".into()); }
    else if final_kind == 2 { log.push("final_actor_value".into()); }
    log.push("set_initialized".into());
    kept
}
