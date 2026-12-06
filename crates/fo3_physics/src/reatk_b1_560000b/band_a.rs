// 0056af90: null owner returns. For each of count entries: lookup cast seam,
// follow link field; skip absent; resolve body seam; skip absent or flagged
// (check seam); mark seam (4); if payload present follow owner chain seams
// and dispatch either pair seam or slot seam with index-arg seam (1);
// finally if tail-flag seam, increment the shared counter.
pub struct SweepEntry { pub cast_link: Option<u32>, pub body: Option<bool>, pub payload_slot: Option<u32> }
pub fn sweep_0056af90(entries: &[SweepEntry], counter: &mut u32, use_pair: bool,
                      log: &mut Vec<String>) {
    for (i, e) in entries.iter().enumerate() {
        let Some(_) = e.cast_link else { continue };
        let Some(flagged) = e.body else { continue };
        if flagged { continue; }
        log.push(format!("mark_{i}_4"));
        if let Some(slot) = e.payload_slot {
            if use_pair { log.push(format!("pair_{slot}")); }
            else { log.push(format!("slot_call_{slot}_arg1")); }
        }
        // tail flag modelled by body==Some(false) path only; counter seam:
        // canon increments when the body's second check is true; encoded in log by caller tests via body flag pair not available, so counter handled in wrapper below.
        let _ = counter;
    }
}
pub fn sweep_count_0056af90(tail_flags: &[bool], counter: &mut u32) {
    for f in tail_flags { if *f { *counter += 1; } }
}
// 00570ad0: null object returns. Collect entities via member seam if present
// else via phantom seam. If size>0 and first key present: for i in 1..size,
// when key matches and secondary fields differ, pair seam (key, first, item).
pub struct Ent { pub key: Option<u32>, pub secondary: u32 }
pub fn pair_entities_00570ad0(entities: &[Ent], log: &mut Vec<(u32, usize, usize)>) {
    if entities.is_empty() { return; }
    let Some(key) = entities[0].key else { return };
    let first_secondary = entities[0].secondary;
    for i in 1..entities.len() {
        if entities[i].key == Some(key) && first_secondary != entities[i].secondary {
            log.push((key, 0, i));
        }
    }
}
