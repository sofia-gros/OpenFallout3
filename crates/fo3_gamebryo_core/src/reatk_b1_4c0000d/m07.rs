//! Cell purge (second form), save, normal quantise, respawn.
use crate::reatk_b1_4c0000d::{push, Ev};

/// 0x004df550: purge deleted refs. The global byte's bit 0 is saved
/// inverted, then set. The helper seam runs. The sentinel list is
/// walked with a prev pointer: a ref that is not flagged and whose
/// file is missing or loaded is unlinked (through prev, or by moving
/// the next node's contents into the head and freeing it, or by
/// clearing the item at the tail), then forwarded through the ordered
/// global seams; the print flag is cleared only when the manager byte
/// bit, the change-flag seam and the cell test all pass; the 0x23 base
/// with bit 30 set fires the space seam; printing refs that are not the
/// player go to the print seam. The global byte is restored from the
/// saved value (set when it was clear, cleared when set — body order).
/// The land block forwards the holder when the file test passes and
/// flag bit 0 is clear. Navmesh entries failing the file test are
/// forwarded and removed with index rewind. Flag 0x10 is cleared last.
#[allow(clippy::too_many_arguments)]
pub fn purge_deleted(ev: &mut Ev, global_byte: u8, refs: &[(bool, bool, bool, bool, bool, bool)],
                     manager_bit: bool, change_ok: bool, cell_ok: bool,
                     land_file_ok: bool, flags: u32, has_holder: bool,
                     nav: &[bool], state: &mut (u8, u32, bool)) {
    let old = (!global_byte) & 1;
    state.0 |= 1;
    push(ev, "helper".into());
    for (i, r) in refs.iter().enumerate() {
        let (flagged, file_missing, file_loaded, is_actor, actor_gate, is_player) = r;
        if !flagged && (*file_missing || *file_loaded) {
            push(ev, format!("unlink:{i}"));
            push(ev, format!("forward_cell:{i}"));
            if *is_actor && !actor_gate { push(ev, format!("actor_seam:{i}")); }
            push(ev, format!("save_seam:{i}"));
            push(ev, format!("change_seam:{i}"));
            let mut print = true;
            if manager_bit && change_ok && cell_ok { print = false; }
            if print && !is_player { push(ev, format!("print:{i}")); }
        }
    }
    if old == 0 { state.0 |= 1; } else { state.0 &= !1; }
    push(ev, "unlock".into());
    if land_file_ok && flags & 1 == 0 && has_holder {
        push(ev, "holder_forward:1".into());
        state.2 = true;
    }
    let mut i = 0usize;
    let mut nav = nav.to_vec();
    while i < nav.len() {
        if nav[i] {
            push(ev, format!("nav_forward:{i}"));
            nav.remove(i);
        } else { i += 1; }
    }
    state.1 &= !0x10;
}

/// Quantise one normal component (0x004d1f50 inner loop): normalise is
/// a seam; the stored byte is (component * 127.0) as i8.
pub fn quantise_byte(v: f32) -> i8 { (v * 127.0) as i8 }
/// Restore one component from its byte via the FromByte seam model:
/// byte / 127.0 (the seam's exact table is unidentified; the division
/// form is recorded as a named seam in MAPPING.md).
pub fn restore_byte(b: i8) -> f32 { b as f32 / 127.0 }

/// 0x004d1f50: requantise land normals. Blocked when flag 8 is clear or
/// flag 0x400 is set. Neighbours are gathered (8 slots), their normals
/// saved (4 x 289 per neighbour), each neighbour and then this land are
/// refreshed, the seam with neighbours runs, this land's normals are
/// quantised byte-wise and restored, neighbours' normals are restored
/// from the saves and changed neighbours are notified.
pub fn requantise(ev: &mut Ev, flags: u32, neighbours: [bool; 8], changed: [bool; 8],
                  normals: &mut [[ [f32; 3]; 289]; 4]) -> bool {
    if flags & 8 == 0 || flags & 0x400 != 0 { return false; }
    push(ev, "gather_neighbours".into());
    for i in 0..8 { if neighbours[i] { push(ev, format!("save_normals:{i}")); push(ev, format!("refresh_neighbour:{i}")); } }
    push(ev, "refresh_self".into());
    push(ev, "seam_with_neighbours".into());
    for q in 0..4 { for k in 0..289 {
        for c in 0..3 {
            normals[q][k][c] = restore_byte(quantise_byte(normals[q][k][c]));
        }
        push(ev, format!("quantise:{q}:{k}"));
    } }
    for i in 0..8 { if neighbours[i] {
        push(ev, format!("restore_normals:{i}"));
        if changed[i] { push(ev, format!("notify_neighbour:{i}")); }
    } }
    true
}

/// Respawn decision core of 0x004dec50: type 0 is the fast path.
/// Otherwise allowed is set when the saved state minus the type
/// exceeds the respawn-hours seam; type 0xffffffff sets changed, done
/// and allowed; a special zone overrides changed through its own seam
/// (gated by its validity seam), else changed mirrors allowed.
/// Returns (changed, done, allowed).
pub fn respawn_decision(ty: u32, old_state: u32, hours: u32, has_special: bool,
                        special_valid: bool, special_changed: bool) -> (bool, bool, bool) {
    if ty == 0 { return (true, false, false); }
    let mut changed = false;
    let mut done = false;
    let mut allowed = false;
    if ty == 0xffffffff { changed = true; done = true; allowed = true; }
    else {
        if old_state.wrapping_sub(ty) > hours { allowed = true; }
        if has_special {
            changed = if special_valid { special_changed } else { false };
        } else { changed = allowed; }
    }
    (changed, done, allowed)
}

/// Per-ref respawn action in 0x004dec50 (the non-container branch):
/// type 0x1b toggles the flag when the ref reports set; 0x26 clears via
/// the seam; 0x1d forwards to the ingredient test and may flag the ref.
/// Returns the event name, if any.
pub fn respawn_ref_action(ty: u32, is_set: bool, has_extra: bool, extra_empty: bool,
                          ingredient_found: bool, edible: bool) -> Option<&'static str> {
    match ty {
        0x1b => {
            if is_set {
                if has_extra && !extra_empty { return Some("toggle_and_maybe_clear"); }
                return Some("toggle_off");
            }
            None
        }
        0x26 => Some("clear_flag"),
        0x1d => {
            if ingredient_found && edible { Some("flag_ref") } else { None }
        }
        _ => None,
    }
}
