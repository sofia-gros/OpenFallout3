//! Owner/record transfer and locked list walks.
use crate::reatk_b1_4c0000d::{push, Ev};

/// 0x004d48c0: copy from a looked-up source (seam: lookup with the two
/// type tokens 0xF46078 / 0xF47A3C). When found: base-copy seam, embedded
/// copy seam, release of the old payload through the manager seam (both
/// branches of the flag test call it identically), payload cleared, flag
/// byte and float copied, refresh seam, then the payload branch: when
/// the flag bit is set, a 0x2C block copy runs when both destination and
/// (flag-gated) source payload exist; otherwise three words are copied
/// when both exist (source payload gated inversely). Two trailing words
/// and the helper virtual copy run last.
pub fn transfer_record(ev: &mut Ev, found: bool, self_flag: u8, src_flag: u8,
                       src_float: f32, dst_payload: bool, src_payload: bool,
                       words: [i32; 3], tail: [i32; 2]) -> Option<(u8, f32, [i32; 3], [i32; 2])> {
    push(ev, "lookup:0:15987544:15978876:0".into());
    if !found { return None; }
    push(ev, "base_copy".into());
    push(ev, "embedded_copy".into());
    push(ev, "release_payload".into());
    push(ev, "clear_payload".into());
    push(ev, format!("refresh_after_copy"));
    let flag = 1u8;
    if self_flag & flag != 0 {
        let copy_ok = if src_flag & flag == 0 { false } else { src_payload };
        if dst_payload && copy_ok { push(ev, "block_copy:44".into()); }
    } else {
        let copy_ok = if src_flag & flag != 0 { false } else { src_payload };
        if dst_payload && copy_ok { push(ev, format!("word_copy:{words:?}")); }
    }
    push(ev, "helper_copy".into());
    Some((src_flag, src_float, words, tail))
}

/// 0x004d51c0: release the held target. Only when a target exists: when
/// flag bit 0 is set and the manager's held slot equals the target, the
/// manager clear seam runs; the target is cleared; then, when flag bit
/// 0 is clear and a secondary object exists, its release seam runs.
pub fn release_target(ev: &mut Ev, target: i32, flags: u32, manager_held: i32,
                      secondary: bool, state: &mut (i32, bool)) {
    if target == 0 { return; }
    if flags & 1 != 0 && manager_held == target { push(ev, "manager_clear:0".into()); }
    state.0 = 0;
    if flags & 1 == 0 && secondary { push(ev, "secondary_release".into()); state.1 = true; }
}

/// 0x004dc860: notify the root node (the state's first item's sub-node,
/// or none), then walk the map in order notifying every item whose
/// parent is not the root.
pub fn notify_all(ev: &mut Ev, has_state: bool, root: Option<i32>, items: &[(i32, Option<i32>)]) {
    if let Some(r) = root { push(ev, format!("notify:{r}")); }
    if !has_state { return; }
    for (item, parent) in items {
        if *parent != root { push(ev, format!("notify:{item}")); }
    }
}

/// Shared faction/npc gate core for 0x004dab30 and 0x004dac10.
/// dab30: result starts false; the form seam must yield a form; the ref
/// must pass its gate or false is returned at once; an npc owner matches
/// by identity; a faction owner compares the ref base's faction rank
/// (player flag = ref is the global player) against the clamped minimum.
/// dac10: the actor gate returns false at once; flags 0x60 block; the
/// extra-data gate and actor gate choose the inner branch or an early
/// false return; npc inequality sets the result; faction rank strictly
/// below the required rank sets the result.
pub fn owner_gate(ev: &mut Ev, mode_dac10: bool, actor_blocked: bool, form_kind: i32,
                  ref_gate: bool, npc_same: bool, rank: i32, min_rank: i32,
                  flags: u32, extra_gate: bool) -> bool {
    if mode_dac10 {
        if actor_blocked { return false; }
        push(ev, "owner_form".into());
        if form_kind == 0 || flags & 0x60 != 0 { return false; }
        if !(!extra_gate && ref_gate) { return false; }
        return match form_kind {
            1 => !npc_same,
            2 => rank < min_rank,
            _ => false,
        };
    }
    let mut result = false;
    push(ev, "owner_form".into());
    if form_kind == 0 { return false; }
    if !ref_gate { return false; }
    match form_kind {
        1 => { if npc_same { result = true; } }
        2 => { if rank >= min_rank { result = true; } }
        _ => {}
    }
    result
}

/// 0x004d66e0: locked proximity walk. A missing callback returns false
/// before locking. The sentinel-headed list is walked (stopping at the
/// empty tail node): items failing either distance gate are skipped
/// (the second gate is bypassed when the two radii are equal and the
/// pair-test seam passes); a callback returning true unlocks and
/// returns false. Completing the walk unlocks and returns true. The
/// sentinel float seam value compares by equality.
pub fn proximity_walk(ev: &mut Ev, has_cb: bool, sentinel: f32, fa: f32, fb: f32,
                      items: &[i32], gate_a: &dyn Fn(i32) -> i32,
                      gate_b: &dyn Fn(i32) -> i32, pair_ok: bool,
                      cb: &dyn Fn(i32) -> bool) -> bool {
    if !has_cb { return false; }
    push(ev, "lock".into());
    for &item in items {
        if fa != sentinel && gate_a(item) >= 0 { continue; }
        if fb != sentinel && (fb != fa || !pair_ok) && gate_b(item) >= 0 { continue; }
        if cb(item) { push(ev, "unlock".into()); return false; }
    }
    push(ev, "unlock".into());
    true
}

/// 0x004d6b80: locked process walk over the sentinel list. Items are
/// skipped when the inner object's gate fails, when bit 5 of the
/// shifted field is set, or when the item's own gate passes. A found
/// replacement differing from the inner object requires the state gate,
/// then detach / reassign / reattach seams run and the inner pointer is
/// replaced. The provider seam at the item tail then conditionally
/// forwards the item. The lock count is decremented and released at 0.
pub fn process_walk(ev: &mut Ev, items: &[(bool, bool, bool, Option<i32>, i32, bool, bool)],
                    state_gate: &dyn Fn(i32) -> bool) {
    push(ev, "lock".into());
    push(ev, "current_state".into());
    for (idx, it) in items.iter().enumerate() {
        let (inner_ok, bit5, own_gate, found, inner, state_needed, provider) = it;
        if !inner_ok { continue; }
        if *bit5 { continue; }
        if *own_gate { continue; }
        let mut cur = *inner;
        if let Some(f) = found {
            if *f != cur {
                if *state_needed && !state_gate(idx as i32) { continue; }
                push(ev, format!("detach:{idx}"));
                push(ev, format!("reassign:{idx}:{f}"));
                push(ev, format!("reattach:{idx}"));
                push(ev, format!("inner_flag:{idx}"));
                cur = *f;
            }
        }
        let _ = cur;
        if *provider { push(ev, format!("provider_forward:{idx}")); }
    }
    push(ev, "lock_release_if_zero".into());
}

/// 0x004d8120: locked ref cleanup. Each list ref that fails the parent
/// check and whose base marker byte is '%' (0x25) resolves its target
/// (queried twice, as in the body) and forwards target to its owner.
pub fn cleanup_refs(ev: &mut Ev, refs: &[(bool, u8, bool)]) {
    push(ev, "lock".into());
    for (parent_ok, marker, has_target) in refs {
        if !parent_ok && *marker == 0x25 && *has_target {
            push(ev, "resolve_target".into());
            push(ev, "resolve_target".into());
            push(ev, "forward_to_owner".into());
        }
    }
    push(ev, "unlock".into());
}

/// 0x004deac0: locked purge of the ref list. The helper seam runs and
/// the word field is zeroed first. Each head ref: the global player ref
/// is removed and disabled. Others: the skip flag is set when the
/// 0x400 flag, the global object and its zero byte at 0x5a9 combine; a
/// temporary ref with flag bit 0 clear and no skip is deleted (flag
/// 0x400) or disabled; otherwise the flagged-space seam and the global
/// remove seam run. The head is removed in every branch. The lock count
/// is decremented and compare-exchanged at zero.
pub fn purge_refs(ev: &mut Ev, refs: &[(bool, bool, u8, bool, bool)], flags: u32,
                  global_present: bool, global_byte_zero: bool, player: usize) {
    push(ev, "lock".into());
    push(ev, "helper".into());
    push(ev, "zero_word".into());
    for (idx, r) in refs.iter().enumerate() {
        let (is_temp, space_flagged, byte24, has_space, space_is_23) = r;
        if idx == player {
            push(ev, format!("remove_head:{idx}"));
            push(ev, format!("disable:{idx}"));
            continue;
        }
        let skip = flags & 0x400 != 0 && global_present && global_byte_zero;
        if *is_temp && byte24 & 1 == 0 && !skip {
            if flags & 0x400 != 0 { push(ev, format!("delete:{idx}:1")); }
            else { push(ev, format!("disable:{idx}")); }
        } else {
            if *has_space && *space_is_23 && *space_flagged { push(ev, format!("space_seam:{idx}")); }
            push(ev, format!("global_remove:{idx}"));
        }
        push(ev, format!("remove_head:{idx}"));
    }
    push(ev, "lock_release_if_zero".into());
}
