// WV-D3 bundle A continued: handler walks, output list build and
// container sound (0x00621xxx-0x00639xxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Menu-id gate free call.
pub const ID_GATE: u32 = 0x0061_c490;
/// Owner target notification.
pub const OWNER_NOTIFY: u32 = 0x0062_3d70;
/// Name-to-value lookup.
pub const NAME_VALUE: u32 = 0x00be_a9e0;
/// Sound creation calls on the global sound manager.
pub const SOUND_CREATE_NAMED: u32 = 0x00bc_fc40;
pub const SOUND_CREATE_LITERAL: u32 = 0x00bc_fcd0;
/// Sound play call on the created sound.
pub const SOUND_PLAY: u32 = 0x00bd_00c0;
/// Named seam: the callback run at the end of 0x00621470.
pub const SEAM_CALLBACK_RUN: u32 = 0xFFFF_00b0;

/// 0x00621470 - walk the global entry list (nodes[0] is the global
/// head; entry at node +0x00, next at node +0x04): an empty entry
/// ends the walk; an entry whose Key (virtual at byte offset 0x04)
/// equals the key and whose Visit (virtual at byte offset 0x00, with
/// 0) returns true also ends it. Then run the callback (named seam)
/// with (data, key).
pub fn und_621470(
    seam: Seam,
    nodes: &[Obj],
    entries: &mut [Obj],
    callback: &mut Obj,
    data_id: i64,
    key: i64,
) {
    let mut idx = 0usize;
    loop {
        let node = &nodes[idx];
        let entry = node.word(0x00) as i64;
        if entry == 0 {
            break;
        }
        let k = vdispatch(seam, &mut entries[(entry - 1) as usize], 0x04, &[]);
        if k == key {
            let v = vdispatch(seam, &mut entries[(entry - 1) as usize], 0x00, &[0]);
            if v != 0 {
                break;
            }
        }
        let next = node.word(0x04);
        if next == 0 {
            break;
        }
        idx = (next - 1) as usize;
    }
    seam_call(seam, SEAM_CALLBACK_RUN, callback, &[data_id, key]);
}

/// 0x006240c0 - menu event dispatch: when the menu's own Handle
/// (table entry at byte offset 0x38) accepts (id, value), return
/// true. Otherwise walk the global handler list: a null handler ends
/// the walk; when the handler Matches (byte offset 0x0c) the menu,
/// the menu-id gate passes (ID at byte offset 0x34 fed to
/// 0x0061c490) and the handler is Enabled (byte offset 0x04), Find
/// the target (byte offset 0x08, with the id): when found, notify
/// the owner (0x00623d70 with (target, 0xfc3, true)), run the
/// handler's Done (byte offset 0x10) and return true. Else false.
#[allow(clippy::too_many_arguments)]
pub fn und_6240c0(
    seam: Seam,
    owner: &mut Obj,
    nodes: &[Obj],
    handlers: &mut [Obj],
    menu: &mut Obj,
    target_obj: &mut Obj,
    id: i64,
    value: f32,
) -> bool {
    let handled = vdispatch(seam, menu, 0x38, &[id, value.to_bits() as i64]);
    if handled != 0 {
        return true;
    }
    let mut idx = 0usize;
    loop {
        let node = &nodes[idx];
        let handler = node.word(0x00) as i64;
        if handler == 0 {
            break;
        }
        let h = &mut handlers[(handler - 1) as usize];
        let matches = vdispatch(seam, h, 0x0c, &[0]);
        if matches != 0 {
            let mid = vdispatch(seam, menu, 0x34, &[]);
            let gate = seam_call(seam, ID_GATE, owner, &[mid]);
            if gate != 0 {
                let enabled = vdispatch(seam, h, 0x04, &[]);
                if enabled != 0 {
                    let target = vdispatch(seam, h, 0x08, &[id]);
                    if target != 0 {
                        seam_call(seam, OWNER_NOTIFY, owner, &[target, 0xfc3, 1]);
                        vdispatch(seam, h, 0x10, &[]);
                        let _ = target_obj;
                        return true;
                    }
                }
            }
        }
        let next = node.word(0x04);
        if next == 0 {
            break;
        }
        idx = (next - 1) as usize;
    }
    false
}

/// 0x006241f0 - build the output value list: with a null output, do
/// nothing. Walk the source list (object at node +0x08, next at node
/// +0x00): when the object's valid test (table entry at byte offset
/// 0x10) passes, look up its name's value (0x00bea9e0; the name id is
/// at object +0x04); when the value is non-zero: when the output
/// already holds a value, allocate and construct a new output node
/// carrying the old value, link it after the output head; then store
/// the new value into the output head.
pub fn und_6241f0(
    seam: Seam,
    owner: &mut Obj,
    sources: &[Obj],
    objects: &mut [Obj],
    output: &mut Obj,
    output_present: bool,
    added: &mut Obj,
) {
    if !output_present {
        return;
    }
    let mut idx = owner.word(0x00) as i64;
    while idx != 0 {
        let node = &sources[(idx - 1) as usize];
        let object_id = node.word(0x08) as i64;
        let next = node.word(0x00) as i64;
        if object_id != 0 {
            let obj = &mut objects[(object_id - 1) as usize];
            let valid = vdispatch(seam, obj, 0x10, &[]);
            if valid != 0 {
                let name_id = obj.word(0x04) as i64;
                let value = seam_call(seam, NAME_VALUE, obj, &[name_id]);
                if value != 0 {
                    if output.word(0x00) != 0 {
                        let old = output.word(0x00);
                        seam_call(seam, HEAP_ALLOC, owner, &[8]);
                        seam_call(seam, SEAM_CONSTRUCT, added, &[old as i64]);
                        added.set_word(0x00, old);
                        added.set_word(0x04, output.word(0x04));
                        output.set_word(0x04, 1);
                    }
                    output.set_word(0x00, value as u32);
                }
            }
        }
        idx = next;
    }
}

/// 0x00639cd0 - container sound: with a null container, return. The
/// base form is at container +0x1c; switch on its type byte (+0x04):
/// type 0x1b: take the open sound (base +0x8c) or close sound (base
/// +0x90) by `open`; when present, create the sound on the global
/// manager (0x00bcfc40 with the sound's sub-string data word - the
/// substring at sound +0x30 has its data at +0x04, with 0 modelling
/// the empty string - plus 0x121, the sound id and 0) and play the
/// created sound (0x00bd00c0). Types 0x2a and 0x2b: create with the
/// premise literal string for open or close (0x00bcfcd0 with 0x121
/// and 0) and play it.
#[allow(clippy::too_many_arguments)]
pub fn und_639cd0(
    seam: Seam,
    container: &Obj,
    container_present: bool,
    base: &Obj,
    sound: &Obj,
    manager: &mut Obj,
    created: &mut Obj,
    open: bool,
    open_literal: i64,
    close_literal: i64,
) {
    if !container_present {
        return;
    }
    let _ = container;
    match base.byte(0x04) {
        0x1b => {
            let sound_id = if open {
                base.word(0x8c)
            } else {
                base.word(0x90)
            };
            if sound_id != 0 {
                let data = sound.word(0x34) as i64;
                let created_id = seam_call(
                    seam,
                    SOUND_CREATE_NAMED,
                    manager,
                    &[data, 0x121, sound_id as i64, 0],
                );
                let _ = created_id;
                seam_call(seam, SOUND_PLAY, created, &[]);
            }
        }
        0x2a | 0x2b => {
            let literal = if open { open_literal } else { close_literal };
            seam_call(seam, SOUND_CREATE_LITERAL, manager, &[literal, 0x121, 0]);
            seam_call(seam, SOUND_PLAY, created, &[]);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_list_build() {
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            if c == NAME_VALUE {
                a[0]
            } else if c == HEAP_ALLOC {
                9
            } else {
                1
            }
        };
        let mut owner = Obj::new(None);
        owner.set_word(0x00, 1);
        let mut src = Obj::new(None);
        src.set_word(0x08, 1);
        let sources = vec![src];
        let mut obj = Obj::new(None);
        obj.set_word(0x04, 42);
        let mut objects = vec![obj];
        let mut output = Obj::new(None);
        let mut added = Obj::new(None);
        und_6241f0(&mut seam, &mut owner, &sources, &mut objects, &mut output, true, &mut added);
        assert_eq!(output.word(0x00), 42);
    }
}
