// Chargen builders, menu openers, factory dispatch, pickpocket, frame queue.

// 0x006365c0: attribute list build.
pub struct BuildOut {
    pub total: i32,
    pub points: i32,
    pub items: Vec<(i32, i32)>,
    pub mode_arg: i32,
}

pub fn build_006365c0(flag: bool, points: i32, avs: &[i32], base_value: &dyn Fn(i32) -> i32) -> BuildOut {
    let mut out = BuildOut { total: 0, points, items: Vec::new(), mode_arg: 500 };
    if !flag {
        out.points -= 7;
    }
    for &av in avs {
        let value = base_value(av);
        out.items.push((av, value));
        if !flag {
            out.total += value - 1;
        }
    }
    out
}

// 0x00636720: skill list build.
pub struct SkillOut {
    pub items: Vec<(i32, f32, bool)>,
    pub count: i32,
}

pub fn build_00636720(flag54: bool, flag55: bool, avs: &[i32], hidden: &dyn Fn(i32) -> bool, base_value: &dyn Fn(i32) -> i32, actives: [i32; 4], seam_sub: f32) -> SkillOut {
    let mut out = SkillOut { items: Vec::new(), count: 0 };
    for &av in avs {
        if hidden(av) {
            continue;
        }
        let mut value = base_value(av) as f32;
        let mut marked = false;
        if actives.contains(&av) {
            value -= seam_sub;
            marked = true;
            if flag55 {
                if !flag54 {
                    out.count += 1;
                }
            }
        }
        out.items.push((av, value, marked && flag55));
    }
    out
}

// 0x006368f0: chargen menu open guard and field setup.
pub struct OpenOut {
    pub opened: bool,
    pub deleted_old: bool,
    pub kind_branch: Option<i32>,
}

pub fn open_006368f0(kind: i32, points: i32, has_old: bool, menu_ok: bool, ready: bool, trait_fa7: f32, has_menu_after: bool, root_present_on_bad: bool) -> OpenOut {
    let mut out = OpenOut { opened: false, deleted_old: false, kind_branch: None };
    if points <= 0 || kind < 0 || kind > 1 {
        return out;
    }
    if has_old {
        out.deleted_old = true;
    }
    if menu_ok {
        if !ready {
            return out;
        }
        let _depth_write = trait_fa7 == 6006.0 || trait_fa7 == 102.0;
        out.kind_branch = Some(kind);
        out.opened = has_menu_after;
    } else if root_present_on_bad {
        out.deleted_old = true;
    }
    out
}

// 0x006354e0: book menu open.
pub struct BookOpenOut {
    pub opened: bool,
    pub sound: Option<i32>,
    pub deleted_menu: bool,
}

pub fn open_006354e0(has_old: bool, has_book: bool, menu: Option<(i32, i32)>, ready: bool, trait_fa7: f32, is_scroll: bool) -> BookOpenOut {
    let mut out = BookOpenOut { opened: false, sound: None, deleted_menu: false };
    let _ = has_old;
    if !has_book {
        return out;
    }
    if let Some((id, field04)) = menu {
        if id == 0x402 {
            if !ready {
                return out;
            }
            let _depth_write = trait_fa7 == 6006.0 || trait_fa7 == 102.0;
            out.sound = Some(if is_scroll { 0x18 } else { 0x1a });
            out.opened = true;
        } else if field04 != 0 {
            out.deleted_menu = true;
        }
    }
    out
}

// 0x0062cd50: menu factory dispatch. Returns a code for the created menu kind.
pub fn factory_0062cd50(id: i32, flags_present: bool, flags_bit: bool, has_existing: bool, allowed_3f5: bool, has_container: bool, has_book_menu: bool) -> Option<&'static str> {
    let _ = has_existing;
    let flag = flags_present && flags_bit;
    match id {
        0x3ff => Some("create_a_finish"),
        0x40b => Some("create_b_finish"),
        0x3ea => Some("create_c_finish"),
        0x3eb => Some("create_d_finish"),
        0x3ec => Some("create_e"),
        0x3f5 => {
            let _ = flag;
            if allowed_3f5 {
                Some("refind")
            } else {
                None
            }
        }
        0x3ef => Some("create_f"),
        0x403 => Some("create_g"),
        0x3f0 => {
            if has_container {
                Some("create_h")
            } else {
                None
            }
        }
        0x402 => {
            if has_book_menu {
                Some("open_book")
            } else {
                None
            }
        }
        _ => None,
    }
}

// 0x0063a010: pickpocket predicate.
pub struct PickIn {
    pub state: i32,
    pub current_is_field84: bool,
    pub who_is_player: bool,
    pub sneak_flags_a: u32,
    pub sneak_flags_b: u32,
    pub target_alive: bool,
    pub target_restrained: bool,
    pub target_in_combat: bool,
    pub form_type: u32,
    pub mode_ok: bool,
    pub target_check_fails: bool,
    pub process_busy: bool,
    pub has_process: bool,
    pub form_quest_check: bool,
    pub form_has_ref: bool,
    pub ref_flags: u32,
}

pub fn pickpocket_0063a010(s: &PickIn) -> bool {
    let sneaking = (s.sneak_flags_a & 0x400) != 0 && (s.sneak_flags_b & 0x800) == 0;
    if s.state == 2
        && s.current_is_field84
        && s.who_is_player
        && sneaking
        && s.target_alive
        && !s.target_restrained
        && !s.target_in_combat
        && s.form_type == 0x28
        && s.mode_ok
    {
        if s.target_alive {
            if s.target_check_fails {
                return false;
            }
            if s.has_process && s.process_busy {
                return false;
            }
        }
        return s.form_quest_check && s.form_has_ref && (s.ref_flags & 0xf0000) == 0x20000;
    }
    false
}

// 0x00639680: frame queue tick.
pub struct QueueState {
    pub flag_c0: bool,
    pub manager_blocked: bool,
    pub field24: i32,
    pub timer_field08: i32,
    pub field_b0: i32,
    pub flag_c1: bool,
    pub field_a0: u32,
    pub deadline: u32,
}

pub struct QueueOut {
    pub events: Vec<String>,
}

pub fn queue_00639680(st: &mut QueueState, now: u32) -> QueueOut {
    let mut out = QueueOut { events: Vec::new() };
    if st.flag_c0 && !st.manager_blocked {
        return out;
    }
    if st.field24 == 2 {
        return out;
    }
    out.events.push("timer_tick".into());
    out.events.push("blink".into());
    if st.timer_field08 == 0 {
        if st.field_b0 < 2 {
            if st.field_b0 == 0 {
                st.deadline = now + 2000;
                st.field_b0 = 1;
                out.events.push("arm".into());
            } else if st.field_b0 == 1 {
                if now > st.deadline {
                    out.events.push("show_message".into());
                }
            }
        } else if st.flag_c1 {
            out.events.push("process_queue".into());
            st.flag_c1 = false;
        }
    }
    if st.field_a0 != 0 && now > st.field_a0 {
        st.field_a0 = 0;
        out.events.push("root_hide".into());
    }
    out
}
