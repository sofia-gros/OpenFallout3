//! m01: 0x006e02f0, 0x006e0570, 0x006e0bf0, 0x006e1120, 0x006e1400,
//! 0x006e1430, 0x006e1b60, 0x006e2080.
use crate::reatk_6e_b1a::{e, Log};

// ---- 0x006e02f0: periodic all-cells test/save ----
pub struct TestCells {
    pub counter: i32,
    pub grid_interior: bool,
    pub interior_present: bool,
    pub cells: Vec<bool>,
}

pub fn test_cells(
    mode: i32,
    st: &mut TestCells,
    log: &mut Log,
    grid_count: &mut dyn FnMut() -> u32,
    find_ref: &mut dyn FnMut() -> u32,
    cell_call: &mut dyn FnMut(u32),
    lookup: &mut dyn FnMut(u32, i32, u32) -> u32,
    create_ref: &mut dyn FnMut(u32, u32) -> u32,
    get_pos: &mut dyn FnMut(u32) -> [f32; 3],
    set_pos: &mut dyn FnMut(u32, [f32; 3]),
    player_index: i32,
    player_data: u32,
    factory_base: u32,
) {
    if mode != 4 {
        if mode != 5 {
            return;
        }
        let mut count = grid_count();
        e(log, "grid_count()".into());
        if st.grid_interior {
            count = 1;
        }
        for i in 0..count {
            let present = if st.grid_interior {
                st.interior_present
            } else {
                st.cells[i as usize]
            };
            if present {
                cell_call(i);
                e(log, format!("cell_update({i})"));
            }
        }
        for _ in 0..5 {
            let found = find_ref();
            e(log, "find_ref(0,0,0)".into());
            let wh = lookup(player_data, player_index, found);
            e(log, format!("lookup(data,index,{found})->{wh}"));
            let r = create_ref(factory_base, wh);
            e(log, format!("create_ref(base,{wh})->{r}"));
            let mut pos = get_pos(r);
            e(log, format!("get_pos({r})"));
            pos[2] = (pos[2] as f64 + 1000.0) as f32;
            set_pos(r, pos);
            e(log, format!("set_pos({r},{pos:?})"));
        }
    }
    let n = st.counter;
    if n % 50 == 0 {
        e(log, format!("format_name(Test All Cells {n}.ess)"));
        e(log, "save_test(0,name,1)".into());
    }
    st.counter = st.counter.wrapping_add(1);
}

// ---- 0x006e0570: get item, return it only if valid ----
pub fn validated_item(
    log: &mut Log,
    get: &mut dyn FnMut() -> u32,
    valid: &mut dyn FnMut(u32) -> bool,
) -> u32 {
    let item = get();
    e(log, "item_get()".into());
    if item != 0 {
        let v = valid(item);
        e(log, format!("item_valid({item})->{v}"));
        if v {
            return item;
        }
    }
    0
}

// ---- 0x006e0bf0: queue form data or log it, then release data ----
pub struct FormInfo {
    pub is_actor_form: bool,
    pub form_id: u32,
    pub name: String,
}

pub fn queue_form(
    form: &FormInfo,
    log: &mut Log,
    get_data: &mut dyn FnMut() -> u32,
) {
    let data = get_data();
    e(log, "queued_data()".into());
    if form.is_actor_form {
        e(log, format!("form_attach({data})"));
    } else {
        e(log, format!("log_missing(name={},id={})", form.name, form.form_id));
    }
    if data != 0 {
        e(log, format!("data_release({data})"));
        e(log, format!("heap_free({data})"));
    }
}

// ---- 0x006e1120: drain one of three maps, dispatching per entry ----
#[derive(Clone, Copy, Default)]
pub struct MapObj {
    pub id: u32,
    pub is_actor_form: bool,
    pub is_actor: bool,
    pub tls_owner: bool,
    pub tls_node: u32,
    pub holder_node: u32,
}

pub fn drain_map(
    kind: usize,
    entries: &[(MapObj, u32)],
    log: &mut Log,
    is_actor_form: &mut dyn FnMut(u32) -> bool,
    is_actor: &mut dyn FnMut(u32) -> bool,
) {
    for (obj, data) in entries {
        let mut attached = true;
        let mut actor = 0u32;
        if is_actor_form(obj.id) {
            e(log, format!("obj_is_actor_form({})", obj.id));
            // GetNode: TLS owner shortcut, else holder's node (0 if no holder).
            let node = if obj.tls_owner { obj.tls_node } else { obj.holder_node };
            attached = node != 0;
            if is_actor(obj.id) {
                e(log, format!("obj_is_actor({})", obj.id));
                actor = obj.id;
            }
        }
        let _ = obj;
        if attached {
            let name = ["entry_f50", "entry_b40", "entry_bf0"][kind];
            e(log, format!("{name}({})", entries_id(entries, obj)));
        } else {
            match kind {
                0 => {
                    if actor != 0 {
                        e(log, format!("heap_free({data})"));
                    } else {
                        e(log, format!("list_remove_f0({data})"));
                    }
                }
                1 => e(log, format!("heap_free({data})")),
                _ => e(log, format!("list_remove_f30({data})")),
            }
        }
    }
    e(log, format!("map_clear({kind})"));
}

fn entries_id(_entries: &[(MapObj, u32)], obj: &MapObj) -> u32 {
    obj.id
}

// ---- 0x006e1400: get form, return it only if it passes its check ----
pub fn validated_form(
    log: &mut Log,
    get_form: &mut dyn FnMut() -> u32,
    form_ok: &mut dyn FnMut(u32) -> bool,
) -> u32 {
    let form = get_form();
    e(log, "get_form()".into());
    if form != 0 {
        let ok = form_ok(form);
        e(log, format!("form_check({form})->{ok}"));
        if ok {
            return form;
        }
    }
    0
}

// ---- 0x006e1430: get target, return it only if valid ----
pub fn validated_target(
    log: &mut Log,
    get_target: &mut dyn FnMut() -> u32,
    target_valid: &mut dyn FnMut(u32) -> bool,
) -> u32 {
    let target = get_target();
    e(log, "get_target()".into());
    if target != 0 {
        let ok = target_valid(target);
        e(log, format!("target_valid({target})->{ok}"));
        if ok {
            return target;
        }
    }
    0
}

// ---- 0x006e1b60: build a load buffer from a 2-byte header + payload ----
#[derive(Debug, PartialEq)]
pub struct LoadBuffer {
    pub byte1c: u8,
    pub decoded_size: u32,
    pub read: u32,
    pub total: u32,
    pub buffer_len: u32,
}

pub fn load_buffer(
    header: &[u8],
    log: &mut Log,
    decode: &mut dyn FnMut(u32, &mut u32) -> u32,
) -> LoadBuffer {
    e(log, "buffer_alloc()".into());
    let byte1c = header[1];
    let ty = (header[0] >> 6) as u32;
    let mut size: u32 = 0;
    let read = decode(ty, &mut size);
    e(log, format!("decode(type={ty})->read={read},size={size}"));
    let total = read.wrapping_add(2);
    let buffer_len = size.wrapping_add(total);
    e(log, format!("buffer_init(len={buffer_len},start={total})"));
    LoadBuffer { byte1c, decoded_size: size, read, total, buffer_len }
}

// ---- 0x006e2080: staged step machine, returns step + 1 ----
pub struct StepState {
    pub wait_counter: u32,
}

pub fn step_machine(
    mut step: i32,
    done: &mut bool,
    is_main: bool,
    st: &mut StepState,
    log: &mut Log,
    menu_get: &mut dyn FnMut() -> Option<bool>,
    menu_ready: &mut dyn FnMut() -> bool,
    menu_mode: &mut dyn FnMut() -> i32,
    game_pred: &mut dyn FnMut() -> bool,
    sleep: &mut dyn FnMut(u32),
) -> i32 {
    *done = true;
    match step {
        0 => {
            st.wait_counter = 0;
            if is_main {
                e(log, "game_3420(0)".into());
            }
        }
        1 => {
            e(log, "heap_obj_6ca30()".into());
        }
        2 => {
            // The menu getter is called fresh at each test, in this order:
            // call 1 for the null test, call 2 for the flag test.
            let g1 = menu_get();
            e(log, "menu_get()".into());
            if g1.is_some() {
                let g2 = menu_get();
                e(log, "menu_get()".into());
                if g2 == Some(true) && menu_ready() {
                    e(log, "menu_ready()".into());
                    if menu_mode() == 1 {
                        let _ = menu_get();
                        e(log, "menu_get()->refresh()".into());
                    }
                    e(log, "menu_close()".into());
                }
            }
        }
        5 => {
            if is_main {
                e(log, "step_2d90(0)".into());
                if game_pred() {
                    e(log, "game_pred()->true".into());
                    step = 4;
                } else {
                    e(log, "game_7420(1,0)".into());
                }
                e(log, "game_3420(0)".into());
                e(log, "step_2d90(1)".into());
                e(log, "step_39c0()".into());
                e(log, "aaaa80()".into());
            }
        }
        4 => {
            e(log, "step_39c0()".into());
            e(log, "aaaa80()".into());
        }
        3 => {
            e(log, "aaaa80()".into());
        }
        6 => {
            if !*done {
                *done = true;
            } else if !is_main && st.wait_counter < 5000 {
                sleep(1);
                e(log, "sleep(1)".into());
                st.wait_counter = st.wait_counter.wrapping_add(1);
                step -= 1;
            }
        }
        7 => {
            if !is_main && st.wait_counter < 5000 {
                sleep(1);
                e(log, "sleep(1)".into());
                st.wait_counter = st.wait_counter.wrapping_add(1);
                step -= 1;
            }
        }
        _ => {}
    }
    step + 1
}