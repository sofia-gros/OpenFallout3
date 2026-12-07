//! Part 14: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x0052a830 (canon 27959-28455): set the target's cast text. Two
// ints are extracted (failure -> false). For a non-player object with
// a cast actor whose process field exists: with a target, its apply
// runs with (target field C0, 0); the cast of the process target may
// give an inner object — with b non-zero the inner takes b's set form
// and the cast flag clears; else with a non-zero the inner takes a's
// set form and the flag clears. Without a target, the actor slot runs
// with (0, 0, 0, 1, a, b, -1.0, -1.0) — the last two arguments are
// floats: the binary loads the float at file offset 0x9b22b8 (LE
// bytes 00 00 80 bf = -1.0f) once and stores it into both argument
// slots.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn set_target_cast_text(
    extract: &mut dyn FnMut(&mut i32, &mut i32) -> bool,
    object: Option<usize>,
    player: usize,
    cast_actor: &mut dyn FnMut(usize) -> Option<usize>,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    target_of: &mut dyn FnMut(usize) -> Option<usize>,
    target_apply: &mut dyn FnMut(usize, i32, i32),
    target_field_c0: &mut dyn FnMut(usize) -> i32,
    process_target: &mut dyn FnMut(usize) -> Option<usize>,
    cast_inner: &mut dyn FnMut(usize) -> Option<usize>,
    inner_of: &mut dyn FnMut(usize) -> usize,
    inner_set_b: &mut dyn FnMut(usize, i32),
    inner_set_a: &mut dyn FnMut(usize, i32),
    set_cast_flag: &mut dyn FnMut(usize, bool),
    actor_slot: &mut dyn FnMut(usize, i32, i32, i32, i32, i32, i32, f32, f32),
) -> bool {
    let mut a = 0i32;
    let mut b = 0i32;
    if !extract(&mut a, &mut b) {
        return false;
    }
    if object != Some(player) {
        if let Some(obj) = object {
            if let Some(actor) = cast_actor(obj) {
                if let Some(process) = process_of(actor) {
                    match target_of(actor) {
                        Some(target) => {
                            let field = target_field_c0(target);
                            target_apply(target, field, 0);
                            if let Some(raw) = process_target(process) {
                                if let Some(cast) = cast_inner(raw) {
                                    let inner = inner_of(cast);
                                    if b != 0 {
                                        inner_set_b(inner, b);
                                        set_cast_flag(cast, false);
                                    } else if a != 0 {
                                        inner_set_a(inner, a);
                                        set_cast_flag(cast, false);
                                    }
                                }
                            }
                        }
                        None => {
                            actor_slot(actor, 0, 0, 0, 1, a, b, -1.0, -1.0);
                        }
                    }
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052abc0 (canon 24051-24836): set the level. The actor is cast
// and its base fetched BEFORE extraction (extraction failure still
// returns false). For the player, the progress apply takes the level.
// Otherwise the base data setters run in order, each narrowed to
// unsigned short: level always; the calc flag fires a calc; a min or
// max other than -1 sets and calcs. With a container and an inventory,
// the three inventory calls run, then the base cast to NPC applies
// (actor, true, true, false, true) or, failing that, the creature
// cast applies (actor, true, true, true). With the actor check, a
// second NPC cast of a freshly fetched base may run its clear call.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn set_level(
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    base_of: &mut dyn FnMut(usize) -> usize,
    extract: &mut dyn FnMut(&mut i32, &mut i32, &mut i32, &mut i32) -> bool,
    is_player: &mut dyn FnMut(usize) -> bool,
    progress_of: &mut dyn FnMut() -> usize,
    progress_apply: &mut dyn FnMut(usize, i32),
    set_level_value: &mut dyn FnMut(usize, u16),
    calc: &mut dyn FnMut(usize, bool),
    set_min: &mut dyn FnMut(usize, u16),
    set_max: &mut dyn FnMut(usize, u16),
    container_of: &mut dyn FnMut(usize) -> Option<usize>,
    inventory_of: &mut dyn FnMut(usize) -> Option<usize>,
    inventory_call_a: &mut dyn FnMut(usize, bool, i32),
    inventory_call_b: &mut dyn FnMut(usize),
    inventory_call_c: &mut dyn FnMut(usize),
    cast_npc: &mut dyn FnMut(usize) -> Option<usize>,
    npc_apply: &mut dyn FnMut(usize, usize, bool, bool, bool, bool),
    cast_creature: &mut dyn FnMut(usize) -> Option<usize>,
    creature_apply: &mut dyn FnMut(usize, usize, bool, bool, bool),
    check_actor: &mut dyn FnMut(usize) -> bool,
    cast_npc_other: &mut dyn FnMut(usize) -> Option<usize>,
    npc_clear: &mut dyn FnMut(usize, bool),
) -> bool {
    let actor = cast_actor();
    if let Some(actor_id) = actor {
        let base = base_of(actor_id);
        let mut level = 0i32;
        let mut use_calc = 0i32;
        let mut min = -1i32;
        let mut max = -1i32;
        if !extract(&mut level, &mut use_calc, &mut min, &mut max) {
            return false;
        }
        if is_player(actor_id) {
            let progress = progress_of();
            progress_apply(progress, level);
        } else {
            set_level_value(base, level as u16);
            if use_calc != 0 {
                calc(base, true);
            }
            if min != -1 {
                set_min(base, min as u16);
                calc(base, true);
            }
            if max != -1 {
                set_max(base, max as u16);
                calc(base, true);
            }
            let container = container_of(actor_id);
            let inventory = inventory_of(actor_id);
            if let (Some(_), Some(inv)) = (container, inventory) {
                inventory_call_a(inv, false, 0);
                inventory_call_b(inv);
                inventory_call_c(inv);
                if let Some(npc) = cast_npc(base) {
                    npc_apply(npc, actor_id, true, true, false, true);
                } else if let Some(creature) = cast_creature(base) {
                    creature_apply(creature, actor_id, true, true, true);
                }
            }
            if check_actor(actor_id) {
                let base = base_of(actor_id);
                if let Some(npc) = cast_npc_other(base) {
                    npc_clear(npc, false);
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052af20 (canon 17363-17742): apply a value to the owner's
// target. The float is extracted (extraction failure -> false). With
// a cast actor: the owner (process field, dereferenced
// unconditionally) yields a target; with a target the actor apply runs
// with (target, value, true). The function returns true whenever the
// actor exists, whether or not a target was found; every other path
// returns false.
// ---------------------------------------------------------------------------

pub fn apply_owner_target_value(
    extract: &mut dyn FnMut(&mut f32) -> bool,
    cast_actor: &mut dyn FnMut() -> Option<usize>,
    owner_of: &mut dyn FnMut(usize) -> Option<usize>,
    owner_target: &mut dyn FnMut(usize) -> Option<usize>,
    apply: &mut dyn FnMut(usize, usize, f32, bool),
) -> bool {
    let mut value = 0.0f32;
    if extract(&mut value) {
        if let Some(actor) = cast_actor() {
            let owner = owner_of(actor).expect("canon dereferences the owner");
            if let Some(target) = owner_target(owner) {
                apply(actor, target, value, true);
            }
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// 0x0052b030 (canon 8950-9328): set the player enabled flag from
// the extracted int (value != 0). Extraction failure -> false.
// ---------------------------------------------------------------------------

pub fn set_player_enabled(
    extract: &mut dyn FnMut(&mut i32) -> bool,
    enabled: &mut bool,
) -> bool {
    let mut value = 0i32;
    if !extract(&mut value) {
        return false;
    }
    *enabled = value != 0;
    true
}
