//! 0x004b6740 clothing record loader (chunk loop, scripted reader).

use crate::common::{swap16, Step};

#[derive(Default)]
pub struct Clothing {
    pub part_mask: u32,
    pub biped_flags: u8,
    pub script_id: u32,
    pub enchant_id: u32,
    pub enchant_amount: u16,
    pub equip_type: i32,
}

/// Returns false only on the record-type mismatch (0x1a required).
pub fn load_clothing(a: &mut Clothing, type_byte: u8, version: u16, swap: bool, steps: &[Step], ev: &mut Vec<String>) -> bool {
    if type_byte != 0x1a { return false; }
    ev.push("load-header".into());
    ev.push("reset:0".into());
    for step in steps {
        let c = &step.chunk;
        match c.tag {
            0x44494445 => ev.push(format!("set:editor={}", c.text)),
            0x444e424f => ev.push("read-bounds".into()),
            0x4c4c5546 => ev.push("list:+0x30".into()),
            0x49524353 => { a.script_id = c.value; ev.push("bind:script".into()); }
            0x4d544945 | 0x4d414e45 => a.enchant_id = c.value,
            0x4d414e41 | 0x544d4145 => a.enchant_amount = c.value16,
            0x54444d42 => {
                if version < 11 {
                    let flags = if swap { swap16(c.value as u16) } else { c.value as u16 };
                    a.biped_flags = (c.value >> 16) as u8;
                    a.part_mask = flags as u32;
                } else {
                    a.part_mask = if swap { crate::common::swap32(c.value) } else { c.value };
                    a.biped_flags = (c.block_hi & 0xff) as u8;
                }
                a.biped_flags &= !0x10;
                ev.push("read:bmdt".into());
            }
            0x54434d42 => ev.push(format!("set:model_rdt={}", c.text)),
            0x4c444f4d => ev.push(format!("set:biped0={}", c.text)),
            0x54444f4d => ev.push("model-tex:biped0".into()),
            0x53444f4d => ev.push("model-alt:biped0".into()),
            0x44444f4d => ev.push("model-data:biped0".into()),
            0x44534f4d => ev.push("model-data:biped1".into()),
            0x32444f4d => ev.push(format!("set:ground0={}", c.text)),
            0x54324f4d => ev.push("model-tex:ground0".into()),
            0x53324f4d => ev.push("model-alt:ground0".into()),
            0x4e4f4349 => ev.push(format!("set:icon0={}", c.text)),
            0x4f43494d => ev.push(format!("set:msgicon0={}", c.text)),
            0x3243494d => ev.push(format!("set:msgicon1={}", c.text)),
            0x33444f4d => ev.push(format!("set:biped1={}", c.text)),
            0x54334f4d => ev.push("model-tex:biped1".into()),
            0x53334f4d => ev.push("model-alt:biped1".into()),
            0x34444f4d => ev.push(format!("set:ground1={}", c.text)),
            0x54344f4d => ev.push("model-tex:ground1".into()),
            0x53344f4d => ev.push("model-alt:ground1".into()),
            0x324f4349 => ev.push(format!("set:icon1={}", c.text)),
            0x44545344 | 0x54534544 => ev.push("tail:+0x144".into()),
            0x50595445 => a.equip_type = c.value as i32,
            0x41544144 => ev.push("skip-read:0,0".into()),
            _ => {}
        }
        if !step.has_next { break; }
    }
    true
}
