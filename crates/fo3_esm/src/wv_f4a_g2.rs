//! Behavioural functions of the 004a0000 block. Callees and globals that
//! are not yet ported are modelled as named seams (closures or event logs);
//! the computation trace of each canon body is preserved exactly.

/// The blend kernel shared by the value-blend body: (100 - x) * y + x * x.
fn mix(x: i32, y: i32) -> i32 {
    (100 - x) * y + x * x
}

/// Snapshot of the source value object for the blend body.
pub struct BlendSource {
    pub kind: i32,
    pub current: i32,
    pub flag4: u8,
    pub flag5: u8,
    pub byte6: u8,
}

/// The value object mutated by the blend body.
#[derive(Default)]
pub struct BlendValue {
    pub flag4: u8,
    pub flag5: u8,
    pub byte6: u8,
    pub applied_bytes: Vec<u8>,
    pub set_values: Vec<i32>,
}

/// 0x004a0130: blends the source value into this value. `scale` is the
/// global scale constant seam; `reshape` is the float-reshape callee seam.
pub fn blend_value(
    this: &mut BlendValue,
    source: Option<&BlendSource>,
    enable: i32,
    scale: f64,
    reshape: &dyn Fn(f32) -> f32,
) {
    blend_value_kind(this, source, enable, scale, reshape, 4);
}

/// Shared body of the blend family; 0x004a0690 is the same trace with
/// the required kind 7 instead of 4.
pub fn blend_value_kind(
    this: &mut BlendValue,
    source: Option<&BlendSource>,
    enable: i32,
    scale: f64,
    reshape: &dyn Fn(f32) -> f32,
    kind: i32,
) {
    let o = match source {
        Some(o) => o,
        None => return,
    };
    if o.kind != kind || enable == 0 {
        return;
    }
    if this.flag5 != 0 {
        this.flag4 = o.flag4;
        this.applied_bytes.push(o.byte6);
        this.set_values.push(o.current);
        return;
    }
    if o.flag5 != 0 {
        return;
    }
    if this.flag4 != 0 {
        if o.flag4 != 0 && o.byte6 > this.byte6 {
            this.flag4 = o.flag4;
            this.applied_bytes.push(o.byte6);
            this.set_values.push(o.current);
        }
        return;
    }
    if o.flag4 != 0 {
        this.flag4 = o.flag4;
        this.applied_bytes.push(o.byte6);
        this.set_values.push(o.current);
        return;
    }
    if o.byte6 > this.byte6 {
        this.set_values.push(o.current);
    }
    let a = this.byte6 as i32;
    let b = o.byte6 as i32;
    let mut s = mix(a, b) as f32;
    s += mix(b, a) as f32;
    s = (s as f64 * scale) as f32;
    // The canon conversion goes float -> int -> low byte; replicate that
    // two-step truncation rather than a direct float-to-u8 cast.
    this.applied_bytes.push((reshape(s) as i32) as u8);
}

/// One node of the singly linked list drained by the list body.
pub struct ListNode {
    pub item: Option<u32>,
    pub next: Option<usize>,
}

/// Owner of the embedded head node drained by the list body.
pub struct ListOwner {
    pub head: usize,
    pub owns_items: bool,
    pub count: i32,
    pub freed_nodes: Vec<usize>,
    pub destroyed_nodes: Vec<usize>,
    pub deleted_items: Vec<u32>,
}

/// 0x004a18f0: drains the list: repeatedly unlinks the head's successor,
/// destroys and frees it, deletes the head's item when owned, then
/// zeroes the count.
pub fn drain_list(nodes: &mut [ListNode], owner: &mut ListOwner) {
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
        if owner.owns_items {
            owner.deleted_items.push(item);
        }
    }
    owner.count = 0;
}

