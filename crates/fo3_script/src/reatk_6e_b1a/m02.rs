//! m02: 0x006e24d0, 0x006e3ce0, 0x006e3e60, 0x006e4c30.
use crate::reatk_6e_b1a::{e, Log};

// ---- 0x006e24d0: movie player tick / skip check ----
pub fn movie_tick(
    continue_playing: bool,
    field20: bool,
    log: &mut Log,
    play: &mut dyn FnMut(bool) -> bool,
    coop_level: &mut dyn FnMut() -> i32,
    key_down: &mut dyn FnMut(i32, i32) -> bool,
    can_stop: &mut dyn FnMut() -> bool,
) -> bool {
    if !play(continue_playing) {
        e(log, "play()->false".into());
        return false;
    }
    let lvl = coop_level();
    e(log, format!("coop_level()->{lvl}"));
    if lvl < 0 {
        return false;
    }
    if continue_playing || field20 {
        e(log, "input_poll()".into());
        let k1 = key_down(5, 1);
        e(log, format!("key(5,1)->{k1}"));
        let hit = k1 || {
            let k2 = key_down(0x1c, 1);
            e(log, format!("key(0x1c,1)->{k2}"));
            k2
        };
        if hit {
            if can_stop() {
                e(log, "can_stop()->true".into());
                e(log, "stop_movie()".into());
            }
            e(log, "input_poll()".into());
            return false;
        }
    }
    true
}

// ---- 0x006e3ce0: register an object in the package array ----
#[derive(Default)]
pub struct PtrArray {
    pub capacity: u16,
    pub size: u16,
    pub used: u16,
    pub grow_by: u16,
    pub items: Vec<u32>,
}

fn ptr_assign(slot: &mut u32, value: u32, log: &mut Log) {
    if *slot != value {
        if *slot != 0 {
            e(log, format!("decref({})", *slot));
        }
        *slot = value;
        if value != 0 {
            e(log, format!("incref({value})"));
        }
    }
}

fn array_set(arr: &mut PtrArray, index: u32, value: u32, log: &mut Log) {
    let idx = index as usize;
    if idx >= arr.items.len() {
        arr.items.resize(idx + 1, 0);
    }
    if index >= arr.size as u32 {
        arr.size = (index + 1) as u16;
        if value != 0 {
            arr.used = arr.used.wrapping_add(1);
        }
    } else if value != 0 {
        if arr.items[idx] == 0 {
            arr.used = arr.used.wrapping_add(1);
        }
    } else if arr.items[idx] != 0 {
        arr.used = arr.used.wrapping_sub(1);
    }
    ptr_assign(&mut arr.items[idx], value, log);
}

pub fn package_register(
    obj: u32,
    enabled: bool,
    arr: &mut PtrArray,
    log: &mut Log,
    grow: &mut dyn FnMut(u32) -> u16,
) {
    e(log, "cleanup_lock()".into());
    if enabled {
        // Local strong pointer: increfs on construction, decrefs at scope end.
        e(log, format!("incref({obj})"));
        let size = arr.size as u32;
        if size >= arr.capacity as u32 {
            let want = size + arr.grow_by as u32;
            arr.capacity = grow(want);
            e(log, format!("array_grow({want})"));
        }
        array_set(arr, size, obj, log);
        e(log, format!("decref({obj})"));
    }
    e(log, "cleanup_unlock()".into());
}

// ---- 0x006e3e60: watch object transform for large relative change ----
pub struct ScaleWatch {
    pub prev_translate: [f32; 3],
    pub prev_column: [f32; 3],
    pub flag: u8,
}

pub fn scale_watch(
    obj: Option<([f32; 3], [f32; 3])>,
    st: &mut ScaleWatch,
    default_point: [f32; 3],
) {
    match obj {
        None => {
            st.prev_column = default_point;
            st.flag = 0;
        }
        Some((cur_a, cur_b)) => {
            let mut over = false;
            for i in 0..3 {
                let ra = (cur_a[i] - st.prev_translate[i]) / st.prev_translate[i];
                let rb = (cur_b[i] - st.prev_column[i]) / st.prev_column[i];
                if ra > 0.01 || rb > 0.01 {
                    over = true;
                }
            }
            st.flag = if over { 1 } else { 0 };
            st.prev_translate = cur_a;
            st.prev_column = cur_b;
        }
    }
}

// ---- 0x006e4c30: resolve user document paths (all string constants are
// named seams; only the call order and branching are modelled) ----
pub fn user_paths(
    log: &mut Log,
    reg_check: &mut dyn FnMut() -> bool,
    shell_folder: &mut dyn FnMut(i32) -> String,
    file_check: &mut dyn FnMut() -> i32,
) {
    let mut use_my_games = true;
    e(log, "format_path(fmt_a,str1)".into());
    if !reg_check() {
        e(log, "reg_check()->false".into());
        use_my_games = false;
    }
    e(log, "format_path(fmt_a,str2)".into());
    if use_my_games && reg_check() {
        e(log, "reg_check()->true".into());
        let mut folder = shell_folder(28);
        e(log, format!("shell_folder(28)->{folder}"));
        e(log, "append(folder,suffix1)".into());
        e(log, "create_dir(folder,0)".into());
        e(log, "store_global1(folder)".into());
        folder = shell_folder(5);
        e(log, format!("shell_folder(5)->{folder}"));
        e(log, "append(folder,suffix2)".into());
        e(log, "create_dir(folder,0)".into());
        e(log, "append(folder,suffix3)".into());
        e(log, "create_dir(folder,0)".into());
        e(log, "store_global2(folder)".into());
    } else {
        e(log, "store_global1(fallback)".into());
        e(log, "store_global2(fallback)".into());
    }
    e(log, "copy_path(global2)".into());
    e(log, "append(path,str2)".into());
    e(log, "ensure_path(path_a)".into());
    e(log, "ensure_path(path_b)".into());
    e(log, "ensure_path(path_c)".into());
    if file_check() == -1 {
        e(log, "file_check()->-1".into());
        e(log, "copy_file(default_ini,path,1)".into());
    }
}