//! m36: foot-IK copy, note copy, attack damage.
use crate::common::*;

// ---- 00549370: foot-IK data copy ----

/// The IK copy protocol (clear elements, free and clear strings,
/// resize both, copy elements, deep-copy strings), then the seven
/// floats 04..1C, then the head byte.
pub fn copy_foot_ik(
    own_strings: usize,
    other_elements: usize,
    other_strings: &[usize],
    trace: &mut Trace,
) {
    ev(trace, "clear-elements".into());
    for i in 0..own_strings {
        ev(trace, format!("heap-free-string:{}", i));
    }
    ev(trace, "clear-strings".into());
    ev(trace, format!("resize-elements:{}", other_elements));
    ev(trace, format!("resize-strings:{}", other_strings.len()));
    for i in 0..other_elements {
        ev(trace, format!("copy-element:{}", i));
    }
    for (i, len) in other_strings.iter().enumerate() {
        ev(trace, format!("dup-string:{}:{}", i, len + 1));
    }
    ev(trace, "copy-floats:04-1c".into());
    ev(trace, "copy-head-byte".into());
}

// ---- 005459d0: note copy ----

/// Cast failure returns. Base copy; adopt the source's type through
/// the type setter; set the speaker (applies only for type 3); by the
/// now-current type copy sound / text (component copy) / image /
/// topic. The own quest list is destroyed and rebuilt by head-adding
/// each source quest in source order. The read flag copies last.
pub fn copy_note(cast_ok: bool, source_type: i8, source_quests: usize, trace: &mut Trace) {
    if !cast_ok {
        return;
    }
    ev(trace, "base-copy".into());
    ev(trace, format!("set-type:{}", source_type));
    ev(trace, "set-speaker".into());
    match source_type {
        0 => ev(trace, "set-sound".into()),
        1 => ev(trace, "copy-text-component".into()),
        2 => ev(trace, "copy-image-component".into()),
        3 => ev(trace, "set-topic".into()),
        _ => {}
    }
    ev(trace, "destroy-quests".into());
    for i in 0..source_quests {
        ev(trace, format!("add-head-quest:{}", i));
    }
    ev(trace, "copy-read-flag".into());
}

// ---- 0054f590: attack damage ----

/// When the idle manager is loaded, the global byte is clear and
/// hasIdles is still 0xFF: probe the manager with the model path —
/// a list with an item sets hasIdles 1, else 0. Zero hasIdles returns
/// 0. PC-level-mult owners scale: level clamped to at least 1 as a
/// signed short, damage = base + (u16)(global float * level). Others
/// return the base damage.
pub fn attack_damage(
    manager_loaded: bool,
    global_byte: bool,
    has_idles: &mut u8,
    probe_has_item: bool,
    pc_level_mult: bool,
    level: u16,
    base_damage: u16,
    level_scale: f32,
) -> u16 {
    if manager_loaded && !global_byte && *has_idles == 0xff {
        *has_idles = if probe_has_item { 1 } else { 0 };
    }
    if *has_idles == 0 {
        return 0;
    }
    if pc_level_mult {
        let mut lvl = level as i16;
        if lvl < 1 {
            lvl = 1;
        }
        let extra = (level_scale * lvl as f32) as u16;
        return base_damage.wrapping_add(extra);
    }
    base_damage
}
