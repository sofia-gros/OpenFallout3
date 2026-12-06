// 0x00622520 pipboy waiver state machine and 0x00626070 gamepad router core.

pub struct WaiverState {
    pub state: i32,
    pub depth: i32,
    pub has_callback: bool,
}

pub struct WaiverIn {
    pub menu_container: bool,
    pub menu_dialog: bool,
    pub anim_group: i32,
    pub has_anim: bool,
    pub has_screen: bool,
    pub anim_slot: i32,
    pub has_sequence: bool,
    pub weapon_ready: bool,
    pub idle_ready: bool,
    pub seam_bool: bool,
    pub seam_ge0: bool,
    pub sit_sleep: i32,
    pub player_busy: bool,
}

pub fn waiver_00622520(st: &mut WaiverState, inp: &WaiverIn, events: &mut Vec<String>) {
    match st.state {
        1 => {
            if inp.menu_container {
                events.push("close_container".into());
            } else if inp.menu_dialog {
                events.push("closer".into());
            } else {
                match inp.anim_group {
                    0 | 1 | 2 | 3 | 4 | 5 | 6 | 8 | 9 | 10 | 11 | 12 | 13 => {}
                    _ => {
                        if inp.has_anim {
                            events.push("anim_stop".into());
                            events.push(format!("anim_play:{}", if inp.has_screen { 0xa7 } else { 0xb2 }));
                            st.depth += 1;
                            events.push("open_seams".into());
                            st.state = 2;
                        }
                    }
                }
            }
        }
        2 => {
            if inp.has_anim && inp.has_sequence {
                if inp.anim_slot == 1 {
                    events.push("host:3".into());
                    let _ = inp.weapon_ready;
                    events.push("anim_seek".into());
                    if inp.idle_ready {
                        events.push("idle_stop".into());
                    }
                    if st.has_callback {
                        events.push("callback".into());
                        st.has_callback = false;
                    }
                    events.push("pipboy_show".into());
                    st.state = 3;
                }
            } else {
                events.push("host0_b".into());
                st.state = 4;
            }
            if inp.seam_bool {
                events.push("host0_c".into());
            }
        }
        3 => {
            if inp.seam_bool {
                events.push("host0_c".into());
            }
        }
        4 => {
            if inp.seam_ge0 {
                events.push("host0_b".into());
                if inp.sit_sleep == 4 {
                    events.push("process_wake".into());
                }
                events.push("set_group4c".into());
                while st.depth != 0 {
                    st.depth -= 1;
                    events.push("sound_pop".into());
                }
                st.state = 5;
            }
        }
        5 => {
            if !inp.player_busy {
                events.push("set_group50".into());
                st.state = 0;
                if st.has_callback {
                    events.push("callback".into());
                    st.has_callback = false;
                }
            }
        }
        _ => {}
    }
}

// 0x00626070: trait id tables.
pub fn directional_trait(button: i32) -> i32 {
    match button {
        1 => 0xfd7,
        2 => 0xfd8,
        4 => 0xfd9,
        3 => 0xfda,
        _ => 0,
    }
}

pub fn action_trait(button: i32) -> i32 {
    match button {
        9 => 0xfdd,
        10 => 0xfde,
        11 => 0xfdf,
        12 => 0xfe0,
        14 => 0xfe2,
        13 => 0xfe1,
        16 => 0xfe4,
        15 => 0xfe3,
        5 => 0xfe7,
        _ => 0,
    }
}

// Console pick-index wrap at the tail of 0x00626070.
pub fn pick_wrap(pick_index: i32, button: i32, list_len: u32) -> i32 {
    let mut idx = pick_index + if button == 2 { -1 } else { 1 };
    if idx < -1 {
        idx = list_len as i32 - 1;
    } else if (idx as u32) > list_len.wrapping_sub(1) {
        idx = -1;
    }
    idx
}

// Successor walk with the visited-list cycle guard: the visited list starts
// with the target tile itself, exactly as in the canon body.
pub fn successor_walk(target: usize, first: Option<usize>, next: &dyn Fn(usize) -> Option<usize>, trait_fa3: &dyn Fn(usize) -> bool, trait_faf: &dyn Fn(usize) -> bool) -> Option<usize> {
    let mut visited: Vec<usize> = vec![target];
    let mut succ = first;
    while let Some(s) = succ {
        if visited.contains(&s) {
            break;
        }
        if trait_fa3(s) && trait_faf(s) {
            break;
        }
        visited.push(s);
        succ = next(s);
    }
    if let Some(s) = succ {
        if visited.contains(&s) && !(trait_fa3(s) && trait_faf(s)) {
            return None;
        }
    }
    succ
}
