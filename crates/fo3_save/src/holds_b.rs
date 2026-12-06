//! 006d08a0: load a saved game (two-phase form-buffer application).
//! Includes the 006cf930 helper defined in the same canon body file.
use crate::Rec;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct FormIn {
    pub id: u32,
    pub ty: u32,
    pub is_ref: bool,
    pub parent_none: bool,
    pub is_global_current: bool,
    pub in_handler: bool,
    pub ref_flag0: bool,
    pub v100: bool,
    pub never_unload: bool,
}
#[derive(Clone, Copy)]
pub struct BufIn {
    pub form_id: u32,
    pub change_flags: u32,
    pub ty_x: u32,
    pub form: Option<FormIn>,
    pub combined: u32,
    pub pos3: u32,
    pub sub_target: u32,
}
#[derive(Clone, Copy)]
pub struct HeaderIn { pub form_offset: u32, pub unk14: u32, pub tail_offset: u32, pub first_block_offset: u32, pub form_count: u32 }

// 0x006cf930 — returns (keep, form_cleared)
pub fn check_form_930(rec: &mut Rec, form: &FormIn, flags_in: u32, forced: bool) -> (bool, bool) {
    if form.is_global_current { return (true, false); }
    let mut flags = flags_in;
    if form.is_ref && flags & 14 != 0 {
        if form.in_handler || form.ref_flag0 {
            flags &= !14;
            if flags != 0 { return (false, false); }
            if form.v100 { rec.push(format!("unload60({})", form.id)); }
            return (true, false);
        }
        if forced && !form.never_unload {
            rec.push(format!("unload30({})", form.id));
            return (true, true);
        }
        rec.push(format!("error_ref_unload(id={},flags={})", form.id, flags));
    }
    (flags == 0, false)
}

pub trait SeamB08 {
    fn restore_check(&mut self, rec: &mut Rec) -> bool;
    fn lookup_form(&mut self, rec: &mut Rec, id: u32) -> Option<FormIn>;
    fn in_handler(&mut self, rec: &mut Rec, id: u32) -> bool;
    fn combine(&mut self, rec: &mut Rec, old: u32, new: u32, ty: u32) -> u32;
}

// 0x006d08a0
pub fn load_game<S: SeamB08>(s: &mut S, rec: &mut Rec, restore_mode: bool, header: &HeaderIn, bufs: &[BufIn],
                             changes_in: HashMap<u32, u32>, pending_in: HashMap<u32, u32>) -> bool {
    rec.push("new_state".into());
    rec.push("get_final_name".into());
    rec.push("get_write_name(260)".into());
    rec.push("state_log_names".into());
    rec.push("read_state_byte(1)".into());
    let restoring = s.restore_check(rec);
    if !restoring && !restore_mode {
        rec.push("delete_new_state".into());
        rec.push("restore_old_state".into());
        rec.push("state_byte=0xff".into());
        return false;
    }
    rec.push("delete_old_state".into());
    rec.push("clear_references".into());
    rec.push("load_done_notify".into());
    rec.push("global_reset_call".into());
    rec.push("load_flags|=2".into());
    rec.push("read_header(0x6e)".into());
    rec.push("save_pos".into());
    rec.push(format!("seek({})", header.form_offset));
    rec.push("new_form_map(0x13af)".into());
    rec.push("read_form_map".into());
    rec.push("read_other_map".into());
    rec.push("state_replace(read+link+delete_old)".into());
    rec.push("seek_back".into());
    let mut changes = changes_in; // becomes previousChanges, then swapped back below
    let mut pending = pending_in;
    rec.push("reset_change_counter(0)".into());
    rec.push("handler_byte=1".into());
    rec.push(format!("seek({})", header.unk14));
    std::mem::swap(&mut changes, &mut pending);
    // after the swap canon holds: self->changes = old previous (our `changes` var now holds pending_in's map)
    // pendingChanges (canon) = the map that receives phase-1 sets = our `pending` var.
    rec.push("save_pos2".into());
    rec.push("buffers_clear".into());
    rec.push(format!("buffers_set_capacity({})", header.form_count));
    rec.push("load_flags|=1".into());
    struct St { flags: u32, form: Option<FormIn>, form_id: u32, change_flags: u32, ty_x: u32, sub_target: u32, old_flags: u32 }
    let mut states: Vec<St> = Vec::new();
    for b in bufs {
        rec.push(format!("buf_read_header({})", b.form_id));
        let mut cur = *changes.get(&b.form_id).unwrap_or(&0);
        let prev = *pending.get(&b.form_id).unwrap_or(&0);
        if prev != 0 {
            cur |= prev;
            pending.remove(&b.form_id);
            rec.push(format!("pending_erase({})", b.form_id));
        }
        pending.insert(b.form_id, b.change_flags);
        let old_flags = cur;
        let mut form = s.lookup_form(rec, b.form_id);
        rec.push(format!("load_pos({})->{}", b.form_id, b.pos3));
        rec.push(format!("seek({})", b.pos3));
        let mut st_flags: u32 = 0;
        let mut override_set = false;
        if let Some(f) = form {
            let invalid = f.ty != b.ty_x || (f.is_ref && f.parent_none);
            if invalid {
                if s.in_handler(rec, b.form_id) {
                    rec.push(format!("drop_form({})", f.id));
                    form = None;
                    override_set = true;
                } else {
                    if f.ty != b.ty_x { rec.push(format!("error_type_mismatch({})", b.form_id)); }
                    st_flags |= 1;
                }
            } else {
                rec.push(format!("revert({})", f.id));
                let combined = s.combine(rec, old_flags, b.change_flags, b.ty_x);
                if combined != 0 {
                    let (keep, cleared) = check_form_930(rec, &f, combined, false);
                    if cleared { form = None; }
                    if !keep {
                        rec.push(format!("queue_reconstruct({})", f.id));
                        st_flags |= 8;
                    }
                }
                override_set = true;
            }
        } else {
            override_set = true;
        }
        if override_set {
            changes.remove(&b.form_id);
            rec.push(format!("changes_erase({})", b.form_id));
        }
        states.push(St { flags: st_flags, form, form_id: b.form_id, change_flags: b.change_flags, ty_x: b.ty_x, sub_target: b.sub_target, old_flags });
    }
    rec.push("apply_pending".into());
    rec.push("delete_old_form_map".into());
    rec.push("handler_byte=0".into());
    rec.push("post_load_call".into());
    rec.push("seek_back2".into());
    // phase 2
    for st in &states {
        if st.flags & 1 != 0 {
            changes.remove(&st.form_id);
            rec.push(format!("changes_erase({})", st.form_id));
            rec.push(format!("buf_read_header({})", st.form_id));
            rec.push("seek(0)".into());
            rec.push(format!("buf_delete({})", st.form_id));
            continue;
        }
        if let Some(f) = st.form {
            rec.push(format!("buf_read_header({})", st.form_id));
            let invalid = f.ty != st.ty_x || (f.is_ref && f.parent_none);
            if invalid {
                if f.ty != st.ty_x { rec.push(format!("error_type_mismatch({})", st.form_id)); }
                changes.remove(&st.form_id);
                rec.push(format!("changes_erase({})", st.form_id));
                rec.push("seek(0)".into());
                rec.push(format!("buf_delete({})", st.form_id));
                continue;
            }
            rec.push(format!("buf_read_data({})", st.form_id));
            rec.push(format!("initial_data(id={},flags={})", st.form_id, st.change_flags));
            rec.push(format!("form_flags_or({:#x})", 0x20_0000));
            rec.push(format!("form_load({})", f.id));
        } else {
            rec.push(format!("sub_buffer_read(target={})", st.sub_target));
            rec.push(format!("change_set(id={},flags={},target={})", st.form_id, st.change_flags, st.sub_target));
        }
        rec.push(format!("buf_free_data({})", st.form_id));
    }
    rec.push(format!("seek({})", header.tail_offset));
    rec.push("range_call(0,12)".into());
    rec.push("reset_world_call(true)".into());
    rec.push("range_call(0,12)".into());
    rec.push(format!("seek({})", header.first_block_offset));
    rec.push("state_byte=0xff".into());
    rec.push("state_log_final".into());
    rec.push("load_flags&=~3".into());
    true
}
