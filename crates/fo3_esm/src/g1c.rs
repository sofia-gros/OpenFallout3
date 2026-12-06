//! 0x004b5010 armor record loader (chunk loop, scripted reader).

use crate::common::{swap16, swap32, Step};

#[derive(Default)]
pub struct Armor {
    pub rating: u16,
    pub rating_hi: u16,
    pub rating_extra_byte: u8,
    pub biped_byte: u8,
    pub part_mask: u32,
    pub mask_trailing: u32,
    pub field4c: u32,
    pub field50: u16,
    pub field158: u32,
    pub field160: u32,
    pub field168: u32,
    pub field170: u32,
    pub field174: u32,
    pub script_id: u32,
}

/// Returns false only on the record-type mismatch (0x18 required).
pub fn load_armor(a: &mut Armor, type_byte: u8, version: u16, swap: bool, steps: &[Step], ev: &mut Vec<String>) -> bool {
    if type_byte != 0x18 { return false; }
    ev.push("load-header".into());
    ev.push("reset:0".into());
    for step in steps {
        let c = &step.chunk;
        match c.tag {
            0x32444f4d => ev.push(format!("set:model2={}", c.text)),
            0x33444f4d => ev.push(format!("set:model3={}", c.text)),
            0x34444f4d => ev.push(format!("set:model4={}", c.text)),
            0x4c444f4d => ev.push(format!("set:model={}", c.text)),
            0x54434d42 => ev.push(format!("set:bmc={}", c.text)),
            0x3243494d => ev.push(format!("set:mic2={}", c.text)),
            0x4f43494d => ev.push(format!("set:mico={}", c.text)),
            0x324f4349 => ev.push(format!("set:icon2={}", c.text)),
            0x4e4f4349 => ev.push(format!("set:icon={}", c.text)),
            0x44444f4d => ev.push("model-data:model".into()),
            0x44534f4d => ev.push("model-data:model3".into()),
            0x53324f4d => ev.push("model-alt:model2".into()),
            0x53334f4d => ev.push("model-alt:model3".into()),
            0x53344f4d => ev.push("model-alt:model4".into()),
            0x53444f4d => ev.push("model-alt:model".into()),
            0x54324f4d => ev.push("model-tex:model2".into()),
            0x54334f4d => ev.push("model-tex:model3".into()),
            0x54344f4d => ev.push("model-tex:model4".into()),
            0x54444f4d => ev.push("model-tex:model".into()),
            0x41544144 => {
                if c.chunk_size.wrapping_sub(c.consumed) == 2 {
                    let mut rating = c.value16;
                    if swap { rating = swap16(rating); }
                    a.rating = rating;
                    a.rating_extra_byte = 0;
                    ev.push("read:data-rating".into());
                } else {
                    ev.push("skip-read:0,0".into());
                }
            }
            0x44494445 => ev.push(format!("set:editor={}", c.text)),
            0x444e424f => ev.push("read-bounds".into()),
            0x49524353 => { a.script_id = c.value; ev.push("bind:script".into()); }
            0x4c504552 => a.field160 = c.value,
            0x4c504942 => a.field168 = c.value,
            0x4d414e5a => a.field174 = c.value,
            0x4d414e59 => a.field170 = c.value,
            0x4d414e45 | 0x4d544945 => a.field4c = c.value,
            0x50595445 => a.field158 = c.value,
            0x4c4c5546 => ev.push("list:field30".into()),
            0x4d414e44 => {
                let slot = c.value;
                a.rating = if swap { swap16(slot as u16) } else { slot as u16 };
                a.rating_hi = (slot >> 16) as u16;
                ev.push("read:dnam".into());
            }
            0x54444d42 => {
                if version < 11 {
                    let flags = if swap { swap16(c.value as u16) } else { c.value as u16 };
                    a.biped_byte = (c.value >> 16) as u8;
                    a.part_mask = flags as u32;
                } else {
                    a.part_mask = if swap { swap32(c.value) } else { c.value };
                    a.mask_trailing = c.block_hi;
                    a.biped_byte = (c.block_hi & 0xff) as u8;
                }
                a.biped_byte &= 0xef;
                ev.push("read:bmdt".into());
            }
            0x54534544 | 0x44545344 => ev.push("tail:bmc+0x18".into()),
            0x4d414e41 | 0x544d4145 => a.field50 = c.value as u16,
            _ => {}
        }
        if c.tag == 0x41544144 && swap {
            a.rating = swap16(a.rating);
        }
        if !step.has_next { break; }
    }
    true
}
