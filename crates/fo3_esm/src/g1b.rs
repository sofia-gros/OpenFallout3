//! 0x004bf8b0 node-field save and 0x004bc040 weapon post-load init.

use crate::common::swap32;

/// 0x004bf8b0. `node` is the pointer stored at +0x18 modelled as
/// (pointer id, its +0x0c field). Returns events; field18 is in/out.
pub fn save_node_field(field18: &mut u32, node: Option<(u32, u32)>, swap_flag: bool, ev: &mut Vec<String>) {
    ev.push("pre-save".into());
    let node_id = node.map(|(id, _)| id).unwrap_or(0);
    if let Some((_, next)) = node {
        *field18 = next;
    }
    if swap_flag {
        *field18 = swap32(*field18);
    }
    ev.push(format!("write-chunk:tag=0x41544144:at=field18:size=8"));
    if swap_flag {
        *field18 = swap32(*field18);
    }
    *field18 = node_id;
    ev.push("post-save".into());
}

/// Weapon record subset for 0x004bc040. Reference fields hold stored ids
/// (0 = none); `found[i]` is the lookup seam result per reference slot.
pub struct Weapon {
    pub flags08: u32,
    pub form_id: u32,
    pub refs: [u32; 13],
    pub value0f8: f32,
    pub value130: f32,
    pub flags12c: u32,
}

pub const REF_LABELS: [&str; 13] = [
    "projectile", "scope effect", "Spell Item", "open sound", "open sound", "sound",
    "open sound", "open sound", "idle sound", "equip sound", "unequip sound",
    "impact data set", "1st person model object",
];

/// 0x004bc040. `found` = lookup seam per slot; resolved ids replace stored ids
/// only through the seam result value `resolved`.
pub fn weapon_init(w: &mut Weapon, found: &[bool; 13], resolved: &[u32; 13], global_flag: bool, ev: &mut Vec<String>) {
    if (w.flags08 >> 3) & 1 == 1 {
        return;
    }
    for part in ["part0e0", "part068", "part074", "part0a4", "part0b4", "part03c", "part0bc", "part0e8"] {
        ev.push(format!("part-init:{part}"));
    }
    for i in 0..13 {
        let id = w.refs[i];
        if id != 0 {
            ev.push(format!("remap:slot{i}"));
            if found[i] {
                w.refs[i] = resolved[i];
            } else {
                w.refs[i] = 0;
                ev.push(format!("error:Could not find {} ({:08X}) on weapon ({:08X})", REF_LABELS[i], id, w.form_id));
            }
        }
    }
    if w.value0f8 <= 0.0 { w.value0f8 = 1.0; }
    if w.value130 <= 0.0 { w.value130 = 1.0; }
    if global_flag { w.flags12c |= 2; }
    ev.push("set-initialized:true".into());
}
