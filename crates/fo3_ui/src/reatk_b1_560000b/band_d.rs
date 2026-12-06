// Band D drafts.
// 00564cd0 dialogue builder (control flow): null list -> 0. Drain list
// (release+free each, remove head). Null speaker/target -> 0. Base type
// 0x2b with check false -> 0. Current topic = given or default seam (0xd2).
// Seed random seam. While current and list len < 100: build seam; on failure:
// if a topic was given and its type != 1 break; else current = fallback seam
// (0xd4), retry once, break if still none. Flagged info: two notify seams +
// refresh seam. Append; previous = current; inner link walk with used[500]
// zeroed, choice = -1: random choice seam (choice-1 indexing, re-roll while
// used), mark used, advance choice steps, swap speakers for type 0 or
// (type 2 and coin seam), done when all used or no links/info. Returns count.
pub struct DlgStep { pub build_ok: bool, pub fallback_ok: bool, pub flagged: bool,
    pub link_count: usize, pub info_type: u8, pub next_ok: bool }
pub fn build_dialogue_00564cd0(has_list: bool, drain: usize, has_speakers: bool,
    base_blocked: bool, has_topic: bool, topic_type: u8, steps: &[DlgStep],
    choices: &[usize], coin: bool, debug: bool, log: &mut Vec<String>) -> usize {
    if !has_list { return 0; }
    for i in 0..drain { log.push(format!("drain_{i}")); }
    if !has_speakers { return 0; }
    if base_blocked { return 0; }
    log.push(if has_topic { "topic_given".into() } else { "topic_default_d2".into() });
    log.push("seed_random".into());
    let mut count = 0usize; let mut swapped = false;
    for (si, st) in steps.iter().enumerate() {
        if count >= 100 { break; }
        let mut ok = st.build_ok;
        if !ok {
            if has_topic && topic_type != 1 { break; }
            log.push("topic_fallback_d4".into());
            ok = st.fallback_ok;
            if !ok { break; }
        }
        if st.flagged { log.push("info_notify_0".into()); log.push("info_notify_1".into()); log.push("info_refresh".into()); }
        count += 1;
        log.push(format!("append_{si}"));
        if st.link_count == 0 { continue; }
        let mut used = vec![false; st.link_count];
        let mut choice = choices.get(si).copied().unwrap_or(1);
        if choice == 0 { choice = 1; }
        // re-roll while used (single deterministic pass over seam choices)
        used[choice - 1] = true;
        match st.info_type {
            2 => { if coin { swapped = !swapped; log.push("swap_coin".into()); } },
            0 => { swapped = !swapped; log.push("swap".into()); },
            _ => {},
        }
        let _ = swapped;
        if !st.next_ok { break; }
    }
    if debug { log.push(format!("debug_dump_{count}")); }
    count
}
