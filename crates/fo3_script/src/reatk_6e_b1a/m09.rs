//! m09: 0x006e5520, 0x006e5910, 0x006e7be0, 0x006e8870 (split from m02).
use crate::reatk_6e_b1a::{e, Log};


// ---- 0x006e5520: error message dispatch ----
pub struct ErrorBox {
    pub suppressed: u8,
    pub custom_enabled: bool,
    pub os_present: bool,
    pub svc_present: bool,
    pub svc_flags: u8,
    pub is_owner_thread: bool,
    pub silent_flag: bool,
    pub silent_value: i32,
    pub val_e0: i32,
    pub val_ec: i32,
    pub val_f8: i32,
    pub os_field: i32,
}

fn release_focus(st: &ErrorBox, log: &mut Log) {
    if st.os_present {
        if st.is_owner_thread {
            return;
        }
        if st.svc_present && (st.svc_flags & 8) == 0 {
            e(log, "svc_release_focus(1)".into());
        }
    }
}

pub fn error_box(
    a0: &str,
    a1: &str,
    a2: u32,
    st: &mut ErrorBox,
    log: &mut Log,
    custom_dialog: &mut dyn FnMut(&str, i32, i32, i32, i32, i32) -> bool,
    message_box: &mut dyn FnMut(&str, &str, u32) -> i32,
) -> i32 {
    let mut result: i32 = 6;
    if st.suppressed != 0 {
        return match (a2 & 0xf) as i32 {
            2 => 5,
            _ => 6,
        };
    }
    e(log, "guard_acquire()".into());
    let t = (a2 & 0xf) as i8 as i32;
    if st.custom_enabled && st.os_present && st.svc_present {
        st.custom_enabled = false;
        e(log, "custom_enabled=false".into());
        let (mut v1, mut v2, mut v3) = (0i32, 0i32, 0i32);
        match t {
            3 => {
                v3 = st.val_f8;
                v1 = st.val_e0;
                v2 = st.val_ec;
            }
            4 => {
                v1 = st.val_e0;
                v2 = st.val_ec;
            }
            _ => {}
        }
        let mut done = false;
        if t != 2 && t != 0 {
            if custom_dialog(a0, v1, v2, v3, st.os_field, 0) {
                e(log, "custom_dialog()->true".into());
                done = true;
            }
        }
        if !done {
            if st.silent_flag && st.silent_value != 0 {
                match t {
                    2 => result = 5,
                    3 | 4 => result = 6,
                    _ => {}
                }
            } else {
                release_focus(st, log);
                result = message_box(a0, a1, a2);
                e(log, format!("message_box({a2})->{result}"));
            }
        }
        st.custom_enabled = true;
        e(log, "custom_enabled=true".into());
    } else if !st.silent_flag || st.silent_value == 0 {
        release_focus(st, log);
        result = message_box(a0, a1, a2);
        e(log, format!("message_box({a2})->{result}"));
    }
    e(log, "guard_release()".into());
    result
}

// ---- 0x006e5910: overlay draw pass ----
pub struct Overlay {
    pub holder_node: u32,
    pub menu_node_id: u32,
    pub menu_node_hidden: bool,
}

pub fn overlay_draw(
    st: &mut Overlay,
    flag_a: bool,
    flag_b: bool,
    log: &mut Log,
    pred_a: &mut dyn FnMut() -> bool,
    pred_b: &mut dyn FnMut() -> bool,
    pred_active: &mut dyn FnMut() -> bool,
    pred_d: &mut dyn FnMut() -> bool,
    menu_present: &mut dyn FnMut(i32) -> bool,
    menu_check: &mut dyn FnMut(i32, i32) -> bool,
    create_node: &mut dyn FnMut() -> u32,
) {
    if pred_a() && (flag_a || flag_b) && pred_b() {
        e(log, "tls_set(13)".into());
        let was_active = pred_active();
        e(log, format!("was_active={was_active}"));
        if pred_a() {
            e(log, "overlay_reset()".into());
        }
        if st.holder_node == 0 {
            st.holder_node = create_node();
            e(log, format!("create_node(44)->{}", st.holder_node));
        }
        if !was_active {
            e(log, "menu_node_activate(0)".into());
        }
        let show = pred_d()
            || menu_present(1001)
            || menu_present(1016)
            || menu_present(1059);
        if pred_b() && show {
            let hide = was_active && menu_check(1001, 0);
            let mut previous = false;
            if hide {
                previous = st.menu_node_hidden;
                st.menu_node_hidden = true;
                e(log, format!("menu_node_hide(prev={previous})"));
            }
            e(log, format!("draw({},true,0)", st.holder_node));
            if hide {
                e(log, format!("menu_node_restore({previous})"));
                st.menu_node_hidden = previous;
            }
        }
        e(log, "tls_restore()".into());
    } else if pred_a() {
        e(log, "overlay_reset()".into());
    }
}

// ---- 0x006e7be0: finish startup / present first frame ----
pub struct StartupFinish {
    pub has_part4: bool,
    pub result: u32,
    pub owner_field: u32,
    pub self_a: u32,
    pub self_b: u32,
    pub flag_f230: bool,
    pub has_reset_obj: bool,
    pub has_parent: bool,
    pub parent_refs: i32,
}

pub fn startup_finish(st: &mut StartupFinish, log: &mut Log) {
    if st.has_part4 {
        e(log, "part4_update()".into());
    }
    e(log, format!("scene_touch({})", st.owner_field));
    if st.result != 0 {
        e(log, format!("loader_load({})", st.result));
    }
    e(log, "sub_a8890()".into());
    e(log, "sub_a68e0()".into());
    e(log, "global_ada4c0()".into());
    e(log, "global_ad59e0()".into());
    e(log, "manager_node_update()".into());
    if st.flag_f230 {
        e(log, "global_b2f5e0()".into());
    }
    e(log, "device_set_indices(0)".into());
    e(log, "device_set_stream(0,0,0,0)".into());
    if st.has_reset_obj {
        e(log, "sem_increment()".into());
        e(log, "sem_release(1)".into());
    }
    if st.has_parent {
        e(log, format!(
            "create_notice(first={},second={},parent,800,600)",
            st.self_b, st.self_a
        ));
        st.parent_refs -= 1;
        if st.parent_refs == 0 {
            e(log, "parent_delete()".into());
        }
        st.has_parent = false;
        e(log, "parent_clear()".into());
    }
    e(log, "global_b0e510()".into());
}

// ---- 0x006e8870: global shutdown (destructor body) ----
pub struct Shutdown {
    pub manager_present: bool,
    pub ptrs: Vec<(String, bool, i32)>,
    pub special_present: bool,
    pub special_flag: bool,
    pub arrays: Vec<(String, Vec<bool>)>,
    pub thread_count: i32,
    pub refs: Vec<(String, bool, i32)>,
}

fn clear_ptr(name: &str, present: &mut bool, refs: &mut i32, log: &mut Log) {
    if *present {
        *refs -= 1;
        if *refs == 0 {
            e(log, format!("delete_this({name})"));
        }
        *present = false;
        e(log, format!("clear({name})"));
    }
}

pub fn global_shutdown(st: &mut Shutdown, log: &mut Log) {
    e(log, "global_bca4b0()".into());
    e(log, "manager_8d40()".into());
    e(log, "globals_zero(3)".into());
    if st.manager_present {
        e(log, "manager_bea260()".into());
        e(log, "heap_free(manager)".into());
        st.manager_present = false;
    }
    e(log, "manager_clear()".into());
    for (name, present, refs) in st.ptrs.iter_mut() {
        let (n, p, r) = (name.clone(), present, refs);
        clear_ptr(&n, p, r, log);
    }
    if st.special_present && !st.special_flag {
        e(log, "delete_this(special,1)".into());
    }
    for (name, items) in st.arrays.iter() {
        for (i, present) in items.iter().enumerate() {
            if *present {
                e(log, format!("delete_this({name}[{i}],1)"));
            }
        }
    }
    if st.thread_count > 1 {
        e(log, "queue1_wait()".into());
        e(log, "queue2_wait()".into());
        e(log, "global_f0da0()".into());
    }
    for (name, present, refs) in st.refs.iter_mut() {
        let (n, p, r) = (name.clone(), present, refs);
        clear_ptr(&n, p, r, log);
    }
}