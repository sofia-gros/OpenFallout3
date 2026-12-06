//! 0x004d70f0 (422 lines) and 0x004d5390 (451 lines).
use crate::reatk_b1_4c0000d2::{push, Ev};

// ---- 0x004d70f0: walk the inner list, acting on items that fail the check
// and whose data byte at offset 4 is not '%' (0x25).
pub fn walk_items(
    mode_byte: u8,
    inner_present: bool,
    ev: &mut Ev,
    first: &mut dyn FnMut() -> Option<u32>,
    advance: &mut dyn FnMut(u32) -> (Option<u32>, Option<u32>, Option<u32>),
    check: &mut dyn FnMut(u32) -> bool,
    data_byte: &mut dyn FnMut(u32) -> u8,
    act: &mut dyn FnMut(&mut Ev, u32),
) {
    if mode_byte != 6 || !inner_present {
        return;
    }
    push(ev, "first".into());
    let mut current = first();
    while let Some(cur) = current {
        push(ev, format!("advance:{cur}"));
        let (result, _scratch, next) = advance(cur);
        current = next;
        if let Some(item) = result {
            push(ev, format!("check:{item}"));
            if !check(item) {
                push(ev, format!("byte:{item}"));
                if data_byte(item) != b'%' {
                    act(ev, item);
                }
            }
        }
    }
}

// ---- 0x004d5390: ground height query over a linked list of objects.
pub struct HitScript {
    pub shape_types: Vec<i32>,
    pub shape_value: f32,
    pub test_result: bool,
    pub result_z: f32,
}
pub struct EntryScript {
    pub hit: Option<HitScript>,
}

pub fn ground_height(
    flags: u8,
    height: f32,
    source_value: Option<f32>,
    input: [f32; 3],
    entries: &[EntryScript],
    out: &mut f32,
    ev: &mut Ev,
) -> bool {
    let mut found = false;
    let f = flags;
    if (f & 1) != 0 && (f & 2) == 0 {
        *out = -3.402823466e38f32;
        return false;
    }
    let h: f32;
    if (f & 2) != 0 && (f & 1) == 0 {
        if (height as f64) != 3.4028234663852886e38 {
            h = height;
        } else if let Some(s) = source_value {
            push(ev, "source_get".into());
            h = s;
        } else {
            h = 0.0;
        }
    } else {
        h = -3.402823466e38f32;
    }
    *out = h;
    let mut pos = input;
    for (idx, entry) in entries.iter().enumerate() {
        push(ev, format!("point:{idx}"));
        push(ev, format!("direction:{idx}"));
        push(ev, format!("body:{idx}"));
        push(ev, format!("wrapper:{idx}"));
        push(ev, format!("inner:{idx}"));
        push(ev, format!("hit:{idx}"));
        if let Some(hit) = &entry.hit {
            let mut type_calls = hit.shape_types.iter();
            push(ev, format!("type:{idx}"));
            if type_calls.next().copied().unwrap_or(0) == 1 {
                pos[2] = hit.shape_value;
            }
            push(ev, format!("type:{idx}"));
            if type_calls.next().copied().unwrap_or(0) == 2 {
                pos[2] = hit.shape_value;
            }
            push(ev, format!("test:{}", pos[2]));
            if hit.test_result {
                push(ev, format!("result:{idx}"));
                let value = hit.result_z;
                if value > *out {
                    *out = value;
                }
                found = true;
            }
        }
    }
    found
}
