//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c05.rs

#[cfg(test)]
#[path = "c05_tests.rs"]
mod tests;

/// 0x00429a80: when the list and owner are present and the head item is
/// non-null (modelled as a non-empty name list), under memory context
/// 0x33: for each name in order, build the path (prefix + name when a
/// prefix is given); when the model map has the path, notify the owner
/// with the stored value; otherwise get-or-create the group for the
/// owner, create an item for the path, apply the group to it and call
/// its slot 0x20. Afterwards, when a group exists: if its count is
/// positive, apply the parent task, put it in the group map (mode 1),
/// set its state to 5 and call slot 0x28; else release it.
pub fn load_list(names: &[String], owner_present: bool, _a3: i32, parent_task: u32,
                 prefix: Option<&str>,
                 models_get: &mut dyn FnMut(&str) -> Option<i32>,
                 groups_get: &mut dyn FnMut() -> Option<(u32, i32)>,
                 event: &mut dyn FnMut(&str)) {
    if names.is_empty() || !owner_present { return; }
    event("scope:51");
    let mut group: Option<(u32, i32)> = None;
    for name in names {
        let path = match prefix {
            Some(p) => format!("{p}{name}"),
            None => name.clone(),
        };
        if let Some(out) = models_get(&path) {
            event(&format!("notify:{out}"));
        } else {
            if group.is_none() {
                group = match groups_get() {
                    Some(g) => Some(g),
                    None => { event("make_group"); Some((0, 1)) }
                };
            }
            event(&format!("make_item:{path}"));
            event("item_apply_group");
            event("item_slot20");
        }
    }
    if let Some((_, count)) = group {
        if count > 0 {
            event(&format!("group_apply:{parent_task}"));
            event("group_put:1");
            event("group_state:5");
            event("group_slot28");
        } else {
            event("group_release");
        }
    }
}

/// 0x0042fe30: report two statistic sinks. For sink A (when active), each
/// iteration step that yields a record logs (and forwards to the sink via
/// slot 0x44) when rec[1]+rec[2] > 0 or `keep` is set. For sink B (when
/// active), a record logs (and forwards via slot 0x34) only when
/// rec[3]+rec[4] > 0. Format strings are unidentified globals, supplied
/// through the format seams.
#[allow(clippy::too_many_arguments)]
pub fn stat_report(a_active: bool, a_steps: &[Option<(i32, [i32; 5])>],
                   b_active: bool, b_steps: &[Option<(i32, [i32; 5])>],
                   keep: bool, sink_present: bool,
                   format_a: &mut dyn FnMut(i32, i32, i32, i32) -> String,
                   format_b: &mut dyn FnMut(i32, i32, i32, i32) -> String,
                   event: &mut dyn FnMut(&str)) {
    if a_active {
        for step in a_steps {
            if let Some((cnt, rec)) = step {
                if rec[1] + rec[2] > 0 || keep {
                    let buf = format_a(rec[1] + rec[2], rec[1], rec[2], *cnt);
                    event(&format!("log:{buf}"));
                    if sink_present { event(&format!("sink44:{buf}")); }
                }
            }
        }
    }
    if b_active {
        for step in b_steps {
            if let Some((cnt, rec)) = step {
                if rec[3] + rec[4] > 0 {
                    let buf = format_b(rec[3] + rec[4], rec[3], rec[4], *cnt);
                    event(&format!("log:{buf}"));
                    if sink_present { event(&format!("sink34:{buf}")); }
                }
            }
        }
    }
}

/// 0x0042e0a0: resolve the thread-local queue object, then enqueue a
/// holder for the ref (holder creation increments, its destruction after
/// the enqueue decrements).
pub fn enqueue_ref(arg: u32, get_queue: &mut dyn FnMut() -> u32,
                   event: &mut dyn FnMut(&str)) {
    let queue = get_queue();
    event(&format!("incref:{arg}"));
    event(&format!("enqueue:{queue}:{arg}"));
    event(&format!("decref:{arg}"));
}

pub struct RefObj {
    pub type_: u8,
    pub name_len: usize,
    pub id: u32,
}

pub struct ProcessRef {
    /// Type-table flags for this ref; processing requires flags & 0x7c.
    pub entry_flags: u8,
    /// The ref's flag word (bits 16/17/18 select the branch).
    pub bits: u32,
    pub check90: bool,
    pub checka0: bool,
    pub obj: Option<RefObj>,
}

/// 0x0042f6e0: when the base name is non-empty and its check does not
/// block, load the base (priority byte) and mark done; always release
/// the base. Then, unless the list head is empty, for each ref whose
/// type-table flags intersect 0x7c: skip when done and the ref's a0
/// check passes; dispatch on bits 16/17/18 as in the trace (name load /
/// two sub loads / temp-object load / two-step load); count refs where
/// both checks fail and bit 18 is set; reset the ref. Finally set the
/// state field to 5 and call slot 0x0a.
pub fn process_refs(name_len: usize, prio: u8, name_blocked: bool, list_empty: bool,
                    refs: &[ProcessRef], counter: &mut i32,
                    event: &mut dyn FnMut(&str)) {
    let mut done = false;
    if name_len > 0 && !name_blocked {
        event(&format!("load_base:{prio}"));
        done = true;
    }
    event("release_base");
    if !list_empty {
        for r in refs {
            if r.entry_flags & 0x7c == 0 { continue; }
            if done && r.checka0 { continue; }
            if let Some(x) = &r.obj {
                if r.bits & (1 << 16) != 0 {
                    if x.type_ == 0x28 && x.name_len > 0 {
                        event(&format!("load_name:{}:{prio}", x.id));
                    }
                } else if r.bits & (1 << 17) != 0 {
                    if x.type_ == 0x18 {
                        event(&format!("load_sub:{}:0", x.id));
                        event(&format!("load_sub:{}:1", x.id));
                    }
                } else if r.bits & (1 << 18) != 0 {
                    if x.type_ == 0x2a {
                        event(&format!("make_temp:{}", x.id));
                        event(&format!("load_temp:{}", x.id));
                        event(&format!("destroy_temp:{}", x.id));
                    } else if x.type_ == 0x2b {
                        event(&format!("load_c:{}", x.id));
                        event(&format!("load_name:{}:{prio}", x.id));
                    }
                }
            }
            if !r.check90 && !r.checka0 && r.bits & (1 << 18) != 0 {
                *counter += 1;
            }
            event("reset_ref");
        }
    }
    event("state:5");
    event("slot_a");
}
