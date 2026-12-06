// 00564030: initialized -> return. Per quest-info node (item present):
// uninitialized: quest present -> resolve seam; else alternate present ->
// remap seam then resolve; else count non-deleted infos and warn seam if
// >0. Mark initialized. Then array present: two array seams, per info:
// set owner quest, init, set index (u16). After loop: random -> register
// seam; set initialized(true) seam.
pub struct QuestInfo { pub initialized: bool, pub has_quest: bool, pub has_alt: bool,
    pub infos_deleted: Vec<bool>, pub has_array: bool, pub array_len: usize }
pub fn init_topic_00564030(initialized: bool, infos: &mut [QuestInfo], is_random: bool,
                           log: &mut Vec<String>) {
    if initialized { return; }
    for (qi, q) in infos.iter_mut().enumerate() {
        if !q.initialized {
            if q.has_quest { log.push(format!("resolve_quest_{qi}")); }
            else if q.has_alt { log.push(format!("remap_alt_{qi}")); log.push(format!("resolve_alt_{qi}")); }
            else {
                let non_deleted = q.infos_deleted.iter().filter(|d| !**d).count();
                if non_deleted > 0 { log.push(format!("warn_{qi}_{non_deleted}")); }
            }
            q.initialized = true;
        }
        if q.has_array {
            log.push(format!("array_reset_{qi}")); log.push(format!("array_resize_{qi}"));
            for i in 0..q.array_len {
                log.push(format!("info_owner_{qi}_{i}"));
                log.push(format!("info_init_{qi}_{i}"));
                log.push(format!("info_index_{qi}_{}", i as u16));
            }
        }
    }
    if is_random { log.push("register_random".into()); }
    log.push("set_initialized_true".into());
}
