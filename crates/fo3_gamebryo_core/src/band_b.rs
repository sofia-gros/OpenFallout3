//! Band B drafts. Seams are closures; no values invented.

/// Shared dynamic-array resize semantics (canon inline Resize used by
/// 0x006029c0, 0x00606470 and others): element size is the caller's concern;
/// offsets are index * element_size.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct DynArray {
    pub present: bool,
    pub size: u32,
    pub capacity: u32,
}

impl DynArray {
    pub fn resize(
        &mut self,
        n: u32,
        allocate: &mut dyn FnMut(u32),
        free: &mut dyn FnMut(),
        grow: &mut dyn FnMut(u32, u32),
    ) {
        if n == 0 {
            if self.present {
                free();
                self.present = false;
                self.capacity = 0;
                self.size = 0;
            }
        } else if n > self.capacity {
            if self.capacity == 0 {
                allocate(n);
                self.present = true;
            } else {
                grow(n, self.size);
            }
            self.capacity = n;
            self.size = n;
        } else if n < self.size {
            self.size = n;
            if n <= self.capacity >> 2 {
                grow(n, n);
                self.capacity = n;
            }
        } else {
            self.size = n;
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct StreamObject {
    pub field_b0: f32,
    pub field_b4: f32,
    pub field_b8: f32,
    pub field_bc: f32,
    pub field_c0: f32,
    pub field_c4: u32,
    pub indices: DynArray,
    pub points: DynArray,
}

/// Canon 0x006029c0: base read, fixed field writes, then two counted
/// element arrays (indices: 4-byte elements; points: 12-byte elements).
#[allow(clippy::too_many_arguments)]
pub fn read_covered_move(
    obj: &mut StreamObject,
    base_read: &mut dyn FnMut(),
    write: &mut dyn FnMut(&str, u32, u32),
    read_count: &mut dyn FnMut() -> u32,
    allocate: &mut dyn FnMut(&str, u32),
    free: &mut dyn FnMut(&str),
    grow: &mut dyn FnMut(&str, u32, u32),
) {
    base_read();
    write("field_b0", 4, 0);
    write("field_b4", 4, 0);
    write("field_b8", 4, 0);
    write("field_bc", 4, 0);
    write("field_c0", 4, 0);
    write("field_c4", 4, 0);
    write("point_c8", 12, 0);
    write("point_d4", 12, 0);
    write("flag_e0", 1, 0);
    let index_count = read_count();
    {
        let mut a = |n: u32| allocate("indices", n);
        let mut f = || free("indices");
        let mut g = |n: u32, k: u32| grow("indices", n, k);
        obj.indices.resize(index_count, &mut a, &mut f, &mut g);
    }
    for i in 0..index_count {
        write("index_elem", 4, i * 4);
    }
    let point_count = read_count();
    {
        let mut a = |n: u32| allocate("points", n);
        let mut f = || free("points");
        let mut g = |n: u32, k: u32| grow("points", n, k);
        obj.points.resize(point_count, &mut a, &mut f, &mut g);
    }
    for i in 0..point_count {
        write("point_elem", 12, i * 12);
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct LoadOwner {
    pub flag40: bool,
    pub value18: u32,
    pub value1c: u32,
    pub temp: DynArray,
    pub pointers: DynArray,
}

/// Canon 0x00606470: versioned load — two entry arrays (48- and 60-byte
/// elements), a temporary node array that is read and discarded, and a
/// pointer array only from version 0x12 up.
#[allow(clippy::too_many_arguments)]
pub fn load_avoid_data(
    owner: &mut LoadOwner,
    read_bytes: &mut dyn FnMut(&str, u32),
    read_count: &mut dyn FnMut() -> u32,
    read_word: &mut dyn FnMut(&str) -> u32,
    read_flag: &mut dyn FnMut() -> bool,
    version: &mut dyn FnMut() -> u32,
    resize_entries48: &mut dyn FnMut(u32),
    read_entry48: &mut dyn FnMut(u32),
    resize_entries60: &mut dyn FnMut(u32),
    read_entry60: &mut dyn FnMut(u32),
    temp_new: &mut dyn FnMut(),
    temp_allocate: &mut dyn FnMut(u32),
    temp_free: &mut dyn FnMut(),
    temp_grow: &mut dyn FnMut(u32, u32),
    read_node: &mut dyn FnMut(u32),
    ptr_allocate: &mut dyn FnMut(u32),
    ptr_free: &mut dyn FnMut(),
    ptr_grow: &mut dyn FnMut(u32, u32),
    read_pointer: &mut dyn FnMut(u32),
    temp_drop: &mut dyn FnMut(),
) {
    owner.flag40 = read_flag();
    owner.value18 = read_word("value18");
    owner.value1c = read_word("value1c");
    let _ = read_bytes;
    let count1 = read_count();
    resize_entries48(count1);
    for i in 0..count1 {
        read_entry48(i);
    }
    let count2 = read_count();
    resize_entries60(count2);
    for i in 0..count2 {
        read_entry60(i);
    }
    temp_new();
    let count3 = read_count();
    owner.temp.resize(count3, temp_allocate, temp_free, temp_grow);
    let mut remaining = count3;
    let mut j = 0u32;
    if remaining > 0 {
        loop {
            read_node(j);
            j += 1;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    if version() >= 0x12 {
        let count4 = read_count();
        owner.pointers.resize(count4, ptr_allocate, ptr_free, ptr_grow);
        for i in 0..count4 {
            read_pointer(i);
        }
    }
    temp_drop();
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct UiState {
    pub active: bool,
    pub overlay: bool,
}

/// Canon 0x0061b070: menu open/close choreography. Menu ids are fetched in
/// canon order 0x3eb, 0x3ea, 0x40b, 0x3ff before the toggle call.
#[allow(clippy::too_many_arguments)]
pub fn menu_toggle(
    ui: Option<UiState>,
    enabled: bool,
    alternate: bool,
    overlay_const: f32,
    current_present: bool,
    menu_present: &mut dyn FnMut(i32) -> bool,
    toggle: &mut dyn FnMut(i32, i32) -> bool,
    view_reset_view: &mut dyn FnMut(i32),
    view_reset: &mut dyn FnMut(i32, i32, i32),
    after_first: &mut dyn FnMut(),
    after_third: &mut dyn FnMut(),
    create_current: &mut dyn FnMut() -> bool,
    root_set_value: &mut dyn FnMut(i32, f32, bool),
    view_activate: &mut dyn FnMut(i32),
    refresh: &mut dyn FnMut(),
    controller_wake: &mut dyn FnMut(),
    controller_set_mode: &mut dyn FnMut(i32),
    close_overlay: &mut dyn FnMut(i32),
) {
    let ui = match ui {
        Some(ui) if ui.active => ui,
        _ => return,
    };
    let first = menu_present(0x3eb);
    let second = menu_present(0x3ea);
    let third = menu_present(0x40b);
    let mut current = menu_present(0x3ff);
    let _ = current_present;
    let handled = toggle(0x3ff, if alternate { 11 } else { 0 });
    if enabled && !handled {
        if first {
            view_reset_view(0x3eb);
            after_first();
        }
        if third {
            view_reset_view(0x40b);
            after_third();
        }
        if second {
            view_reset_view(0x3ea);
        }
        if !current {
            current = create_current();
        }
        if current {
            root_set_value(0x1771, overlay_const, true);
        }
        if current {
            view_activate(0x3ff);
        }
        refresh();
    } else if !enabled && handled {
        if current {
            view_reset_view(0x3ff);
            view_reset(0x3ff, 0, 0);
        }
    }
    if enabled {
        controller_wake();
        controller_set_mode(3);
        if ui.overlay {
            close_overlay(0);
        }
    }
}
