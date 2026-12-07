// WV-D3 continuation: one routine (0x00726d90).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const LIST_CLEAR: u32 = 0x006c_8220;

/// Process one arrow for 0x00726d90: when the arrow's extra
/// (word at +0x80) names the owner (the extra's owner word at
/// +0x28), clear the owner; then, when the state bit (flags
/// word at +0x08, bit 5) is clear: in the pending variant, set
/// it enabled (virtual at byte offset 0xc4 with true) when
/// enabling, else set its pending word (+0x84) to 3; in the
/// always-enable variant, set it enabled. Finally, when the
/// state bit is set, change its state (virtual at byte offset
/// 0x1cc with (0, true)). The dynamic cast to the arrow type
/// is the premise is_arrow flag.
#[allow(clippy::too_many_arguments)]
fn visit_arrow(
    seam: Seam,
    arrows: &mut [Obj],
    extras: &mut [Obj],
    item: i64,
    is_arrow: &[bool],
    owner_id: i64,
    enable: bool,
    pending_variant: bool,
) {
    if item == 0 || !is_arrow[(item - 1) as usize] {
        return;
    }
    let extra = arrows[(item - 1) as usize].word(0x80) as i64;
    let extra_owner = if extra != 0 {
        extras[(extra - 1) as usize].word(0x28) as i64
    } else {
        0
    };
    if extra_owner == owner_id {
        if extra != 0 {
            extras[(extra - 1) as usize].set_word(0x28, 0);
        }
        if (arrows[(item - 1) as usize].word(0x08) >> 5) & 1 == 0 {
            if pending_variant {
                if enable {
                    vdispatch(seam, &mut arrows[(item - 1) as usize], 0xc4, &[1]);
                } else {
                    arrows[(item - 1) as usize].set_word(0x84, 3);
                }
            } else {
                vdispatch(seam, &mut arrows[(item - 1) as usize], 0xc4, &[1]);
            }
        }
    }
    if (arrows[(item - 1) as usize].word(0x08) >> 5) & 1 != 0 {
        vdispatch(seam, &mut arrows[(item - 1) as usize], 0x1cc, &[0, 1]);
    }
}

/// 0x00726d90 - release an owner's projectiles: without an
/// owner or when it is a projectile (virtual at byte offset
/// 0x224), return. When the owner is an actor (virtual at byte
/// offset 0x100) with a process (word at +0x60): when the
/// process has projectiles (virtual at byte offset 0x6a8),
/// walk its list (nodes with object at +0x00 and next index at
/// +0x04; the walk continues while the node has a next or an
/// object) visiting each arrow (premise cast flags) in the
/// pending variant; clear the list head (0x006c8220). The
/// process kind word (+0x28) steers the rest: kind 0 suppresses
/// the second global list; kind 1 jumps straight to it. The
/// first global list (premise array, indices [0, count1))
/// visits projectiles in the pending variant. The second
/// global list (indices [count2, count3)) visits them in the
/// always-enable variant. Owner identity is the premise
/// owner_id.
#[allow(clippy::too_many_arguments)]
pub fn und_726d90(
    seam: Seam,
    owner: &mut Obj,
    processes: &[Obj],
    nodes: &[Obj],
    arrows: &mut [Obj],
    extras: &mut [Obj],
    items: &[i64],
    is_arrow: &[bool],
    owner_id: i64,
    enable: bool,
    count1: i64,
    count2: i64,
    count3: i64,
) {
    if owner_id == 0 || vdispatch(seam, owner, 0x224, &[]) != 0 {
        return;
    }
    let mut visit_second = true;
    let mut goto_second = false;
    if vdispatch(seam, owner, 0x100, &[]) != 0 {
        let process = owner.word(0x60) as i64;
        if process != 0 {
            let head = vdispatch(seam, &mut { processes[(process - 1) as usize].clone() }, 0x6a8, &[]);
            if head != 0 {
                let mut node = head;
                while node != 0 {
                    let n = &nodes[(node - 1) as usize];
                    let object = n.word(0x00) as i64;
                    let next = n.word(0x04) as i64;
                    if next == 0 && object == 0 {
                        break;
                    }
                    visit_arrow(seam, arrows, extras, object, is_arrow, owner_id, enable, true);
                    node = next;
                }
                seam_call(seam, LIST_CLEAR, &mut { nodes[(head - 1) as usize].clone() }, &[]);
            }
            let kind = processes[(process - 1) as usize].word(0x28);
            if kind == 0 {
                visit_second = false;
            } else if kind == 1 {
                goto_second = true;
            }
        }
    }
    if !goto_second {
        let mut i = 0i64;
        while i < count1 {
            let item = items[i as usize];
            i += 1;
            if item != 0 && vdispatch(seam, &mut arrows[(item - 1) as usize], 0x224, &[]) != 0 {
                visit_arrow(seam, arrows, extras, item, is_arrow, owner_id, enable, true);
            }
        }
    }
    if visit_second {
        let mut i = count2;
        while i < count3 {
            let item = items[i as usize];
            i += 1;
            if item != 0 && vdispatch(seam, &mut arrows[(item - 1) as usize], 0x224, &[]) != 0 {
                visit_arrow(seam, arrows, extras, item, is_arrow, owner_id, enable, false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d90_no_owner() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut owner = Obj::new(None);
        let processes: Vec<Obj> = Vec::new();
        let nodes: Vec<Obj> = Vec::new();
        let mut arrows: Vec<Obj> = Vec::new();
        let mut extras: Vec<Obj> = Vec::new();
        und_726d90(&mut seam, &mut owner, &processes, &nodes, &mut arrows, &mut extras, &[], &[], 0, true, 0, 0, 0);
    }
}
