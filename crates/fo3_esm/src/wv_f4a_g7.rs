//! Sixth group of the 004a0000 block: the unconditional drain, the
//! copy construction, the warning-watched load, and the second blend
//! variant with member copy.

use crate::wv_f4a_g2::ListNode;

/// Owner for the unconditional drain.
pub struct DrainOwner {
    pub head: usize,
    pub destroyed_nodes: Vec<usize>,
    pub freed_nodes: Vec<usize>,
    pub freed_items: Vec<u32>,
}

/// 0x004a0d20: drains the list like the list-drain body, but every
/// head item is freed through the heap seam (no ownership flag), and
/// the body returns 1 when the head ends empty and successor-free.
pub fn drain_list_free_items(nodes: &mut [ListNode], owner: &mut DrainOwner) -> i32 {
    let head = owner.head;
    loop {
        let item = nodes[head].item;
        let item = match item {
            Some(i) => i,
            None => break,
        };
        let next = nodes[head].next;
        match next {
            Some(n) => {
                nodes[head].next = nodes[n].next;
                nodes[head].item = nodes[n].item;
                nodes[n].next = None;
                owner.destroyed_nodes.push(n);
                owner.freed_nodes.push(n);
            }
            None => {
                nodes[head].item = None;
            }
        }
        owner.freed_items.push(item);
    }
    if nodes[head].next.is_none() && nodes[head].item.is_none() {
        1
    } else {
        0
    }
}

/// 0x004a0f10: copy construction: the base part copies from the source
/// base, then the member copies from the source member with flags 0.
pub fn copy_construct(events: &mut Vec<&'static str>) {
    events.push("base_copy");
    events.push("member_copy_0");
}

/// 0x004a0fb0: loads the weather list under a refcount holder: the
/// counter increments (clamped at zero from below), the load seam
/// runs, the counter decrements (clamped the same way); when the
/// thread-local warning count grew and a region is present, a warning
/// naming the region is logged through the log seam.
pub fn load_with_warning_watch(
    warnings_before: i32,
    warnings_after: i32,
    counter: &mut i32,
    region_name: Option<&str>,
    events: &mut Vec<String>,
) {
    *counter += 1;
    if *counter < 0 {
        *counter = 0;
    }
    events.push("load_list".to_string());
    *counter -= 1;
    if *counter < 0 {
        *counter = 0;
    }
    if warnings_after > warnings_before {
        if let Some(name) = region_name {
            events.push(format!(
                "Warnings were encountered while loading weather list chunk from region {}",
                name
            ));
        }
    }
}

/// The value object for the second blend variant.
#[derive(Default)]
pub struct BlendValue2 {
    pub flag4: u8,
    pub flag5: u8,
    pub byte6: u8,
    pub applied_bytes: Vec<u8>,
    pub member_copies: Vec<i32>,
}

/// Source snapshot for the second blend variant.
pub struct BlendSource2 {
    pub kind: i32,
    pub flag4: u8,
    pub flag5: u8,
    pub byte6: u8,
}

fn mix(x: i32, y: i32) -> i32 {
    (100 - x) * y + x * x
}

/// 0x004a10c0: blend variant requiring kind 3 and a non-zero flag.
/// When this flag5 is set: copy flag4/byte6 and copy the member with
/// flags 0. When the source flag5 is set: nothing. Otherwise the
/// flag4 ladder runs, and its final else copies the member with
/// flags 1 first and then applies the mixed byte.
pub fn blend_value_member(
    this: &mut BlendValue2,
    source: Option<&BlendSource2>,
    flag: i32,
    scale: f64,
    reshape: &dyn Fn(f32) -> f32,
) {
    let o = match source {
        Some(o) => o,
        None => return,
    };
    if o.kind != 3 || flag == 0 {
        return;
    }
    if this.flag5 != 0 {
        this.flag4 = o.flag4;
        this.applied_bytes.push(o.byte6);
        this.member_copies.push(0);
    } else if o.flag5 == 0 {
        if this.flag4 != 0 {
            if o.flag4 != 0 && o.byte6 > this.byte6 {
                this.flag4 = o.flag4;
                this.applied_bytes.push(o.byte6);
                this.member_copies.push(0);
            }
        } else if o.flag4 != 0 {
            this.flag4 = o.flag4;
            this.applied_bytes.push(o.byte6);
            this.member_copies.push(0);
        } else {
            this.member_copies.push(1);
            let a = this.byte6 as i32;
            let b = o.byte6 as i32;
            let mut t = mix(a, b) as f32;
            t += mix(b, a) as f32;
            t = (t as f64 * scale) as f32;
            this.applied_bytes.push((reshape(t) as i32) as u8);
        }
    }
}
