//! 0x004d5f10 (458 lines): under a guard, release the inner list, then walk
//! the item list clearing each item's component state and notifying it.
//! The sentinel item (a shared global) is skipped.
use crate::reatk_b1_4c0000d2::{push, Ev};

pub struct ItemState {
    pub is_sentinel: bool,
    pub object: Option<usize>,
}
pub struct ObjectState {
    pub component: Option<usize>,
}
pub struct CompState {
    pub sub: Option<usize>,
}
pub struct SubState {
    pub flags: u32,
    pub a: f32,
    pub b: f32,
}
pub struct CtxState {
    pub current_item: Option<usize>,
    pub component: Option<usize>,
}
pub struct GuardState {
    pub count: i64,
    pub value: i64,
}

#[allow(clippy::too_many_arguments)]
pub fn reset_items(
    nodes: &[Option<usize>],
    items: &mut [ItemState],
    objects: &[ObjectState],
    comps: &mut [CompState],
    subs: &mut [SubState],
    ctx: &CtxState,
    guard: &mut GuardState,
    ev: &mut Ev,
) {
    push(ev, "guard_enter".into());
    push(ev, "release_all".into());
    push(ev, "tls_read".into());
    for (ni, node_item) in nodes.iter().enumerate() {
        let _ = ni;
        if let Some(item_idx) = node_item {
            if !items[*item_idx].is_sentinel {
                let comp_idx: Option<usize>;
                if ctx.current_item == Some(*item_idx) {
                    push(ev, format!("ctx_match:{item_idx}"));
                    comp_idx = ctx.component;
                } else {
                    comp_idx = items[*item_idx]
                        .object
                        .and_then(|o| objects[o].component);
                }
                if let Some(ci) = comp_idx {
                    push(ev, format!("slot4:{ci}"));
                    if let Some(si) = comps[ci].sub {
                        subs[si].flags &= !0x4000u32;
                        subs[si].a = 0.0;
                        subs[si].b = 0.0;
                        push(ev, format!("sub_clear:{si}"));
                    }
                }
                push(ev, format!("slot115:{item_idx}"));
            }
        }
    }
    // guard release: decrement; on reaching zero, compare-exchange the
    // guard word to zero.
    guard.count -= 1;
    push(ev, "guard_release".into());
    if guard.count == 0 {
        let cmp = guard.value;
        if guard.value == cmp {
            guard.value = 0;
        }
        push(ev, "guard_cas".into());
    }
}
