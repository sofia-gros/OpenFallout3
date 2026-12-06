//! 0x004b4780 armor record loader variant (chunk loop, scripted reader).

use crate::common::{swap16, swap32, Step};

#[derive(Default)]
pub struct ArmorB {
    pub rating: u16,
    pub rating_hi: u16,
    pub biped_flags: u8,
    pub part_mask: u32,
    pub field158: u32,
    pub type_byte: u8,
}

/// Returns false only on the record-type mismatch (0x60 required);
/// on success the type byte is set to 0x18 at the end (canon trace).
pub fn load_armor_b(a: &mut ArmorB, type_byte: u8, version: u16, swap: bool, steps: &[Step], ev: &mut Vec<String>) -> bool {
    if type_byte != 0x60 { return false; }
    ev.push("load-header".into());
    ev.push("reset:0".into());
    for step in steps {
        let c = &step.chunk;
        match c.tag {
            0x324f4349 => ev.push(format!("set:string10c={}", c.text)),
            0x32444f4d => ev.push(format!("set:model_bc={}", c.text)),
            0x3243494d => ev.push(format!("set:texture124={}", c.text)),
            0x33444f4d => ev.push(format!("set:model_9c={}", c.text)),
            0x44444f4d => ev.push("model-data:m7c".into()),
            0x34444f4d => ev.push(format!("set:model_dc={}", c.text)),
            0x44494445 => ev.push(format!("set:editor={}", c.text)),
            0x44534f4d => ev.push("model-data:m9c".into()),
            0x444e424f => ev.push("read-bounds".into()),
            0x4c444f4d => ev.push(format!("set:model_7c={}", c.text)),
            0x4d414e44 => {
                let slot = c.value;
                a.rating = if swap { swap16(slot as u16) } else { slot as u16 };
                a.rating_hi = (slot >> 16) as u16;
                ev.push("read:dnam".into());
            }
            0x4c4c5546 => ev.push("list:field30".into()),
            0x4e4f4349 => ev.push(format!("set:string100={}", c.text)),
            0x53324f4d => ev.push("model-alt:mbc".into()),
            0x50595445 => a.field158 = c.value,
            0x4f43494d => ev.push(format!("set:texture114={}", c.text)),
            0x53334f4d => ev.push("model-alt:m9c".into()),
            0x53444f4d => ev.push("model-alt:m7c".into()),
            0x53344f4d => ev.push("model-alt:mdc".into()),
            0x54324f4d => ev.push("model-tex:mbc".into()),
            0x54434d42 => ev.push(format!("set:model_134={}", c.text)),
            0x54344f4d => ev.push("model-tex:mdc".into()),
            0x54334f4d => ev.push("model-tex:m9c".into()),
            0x54444d42 => {
                if version < 11 {
                    let flags = if swap { swap16(c.value as u16) } else { c.value as u16 };
                    a.biped_flags = (c.value >> 16) as u8;
                    a.part_mask = flags as u32;
                } else {
                    a.part_mask = if swap { swap32(c.value) } else { c.value };
                    a.biped_flags = (c.block_hi & 0xff) as u8;
                }
                a.biped_flags &= !0x10;
                ev.push("read:bmdt".into());
            }
            0x44545344 | 0x54534544 => ev.push("tail:+0x14c".into()),
            0x54444f4d => ev.push("model-tex:m7c".into()),
            _ => {}
        }
        if c.tag == 0x41544144 && swap {
            a.rating = swap16(a.rating);
        }
        if !step.has_next { break; }
    }
    a.type_byte = 0x18;
    true
}
