//! Package data selectors (VAs 0x005a5140, 0x005a52a0, 0x005a53d0).
//! All external getters are named seams; no values invented.

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Point { pub x: f32, pub y: f32, pub z: f32 }

/// An item/reference as seen by the selectors. Seam fields carry what the
/// original obtained through its getters and vtable slots.
#[derive(Clone, Default)]
pub struct Item {
    pub field_3c: i32,
    pub cell_value: i32,
    pub slot_value: i32,
    pub first_value: i32,
    pub position: Point,
    pub center: Point,
    pub default_position: Point,
    pub linked: Option<Box<Item>>,
    pub link: Option<Link>,
}
#[derive(Clone)]
pub struct Link {
    pub owner_is_self: bool,
    pub target: Option<Box<Item>>,
}
impl Default for Link { fn default() -> Self { Self { owner_is_self: false, target: None } } }

pub struct Process {
    pub mode: u32,
    pub item: Option<Item>,
    pub item_value: i32,
}

/// VA 0x005a5140: current cell selector.
pub fn select_cell(process: Option<&Process>, input: Option<&Item>, refresh: &mut dyn FnMut(&Item)) -> i32 {
    let mut result = 0;
    let use_fallback = match process {
        None => true,
        Some(p) => p.mode == 2,
    };
    if !use_fallback {
        let p = process.unwrap();
        match p.mode {
            1 => { if let Some(it) = &p.item { result = it.cell_value; } }
            0 => { if let Some(it) = &p.item { result = it.cell_value; } }
            6 => { if let Some(inp) = input { if let Some(l) = &inp.linked { result = l.cell_value; } } }
            3 => { if let Some(inp) = input { result = inp.slot_value; } }
            4 | 5 => {
                if let Some(inp) = input {
                    if let Some(link) = &inp.link {
                        if link.owner_is_self {
                            result = match &link.target { Some(t) => t.cell_value, None => inp.cell_value };
                        }
                    }
                }
            }
            _ => {}
        }
    } else if let Some(inp) = input {
        result = inp.first_value;
        if result == 0 { refresh(inp); result = inp.cell_value; }
    }
    result
}

/// VA 0x005a52a0: current value selector (field at offset 0x3C).
pub fn select_value(process: Option<&Process>, input: Option<&Item>, refresh: &mut dyn FnMut(&Item)) -> i32 {
    let mut result = 0;
    let use_fallback = match process {
        None => true,
        Some(p) => p.mode == 2,
    };
    if use_fallback {
        if let Some(inp) = input {
            result = inp.first_value;
            if result == 0 { refresh(inp); result = inp.field_3c; }
        }
    } else {
        let p = process.unwrap();
        match p.mode {
            1 => { result = p.item_value; }
            0 => { if let Some(it) = &p.item { result = it.field_3c; } }
            6 => { if let Some(inp) = input { if let Some(l) = &inp.linked { result = l.field_3c; } } }
            3 => { if let Some(inp) = input { result = inp.slot_value; } }
            4 | 5 => {
                if let Some(inp) = input {
                    if let Some(link) = &inp.link {
                        if link.owner_is_self {
                            result = match &link.target { Some(t) => t.field_3c, None => inp.field_3c };
                        }
                    }
                }
            }
            _ => {}
        }
    }
    result
}

/// Location selector object for VA 0x005a53d0.
pub struct LocationSel {
    pub mode: u32,
    pub cell: Option<CellInfo>,
    pub item: Option<Item>,
}
#[derive(Clone, Default)]
pub struct CellInfo {
    pub reference: Option<Point>,
    pub flags: u32,
    pub grid_x: i32,
    pub grid_y: i32,
}
pub struct ObjView {
    pub linked: Option<Item>,
    pub center: Point,
    pub default_position: Point,
    pub position: Point,
    pub process_package_is_self: bool,
    pub process_target: Option<Point>,
}

/// VA 0x005a53d0: current position selector. Zero point is the original's
/// global zero-vector global.
pub fn select_position(sel: Option<&LocationSel>, object: Option<&ObjView>) -> Point {
    let mut position = Point::default();
    let use_fallback = match sel {
        None => true,
        Some(s) => s.mode == 2,
    };
    if !use_fallback {
        let s = sel.unwrap();
        match s.mode {
            1 => {
                if let Some(cell) = &s.cell {
                    if let Some(r) = cell.reference { position = r; }
                    else if cell.flags & 1 == 0 {
                        position.x = (cell.grid_x << 12) as f32;
                        position.y = (cell.grid_y << 12) as f32;
                        position.z = 0.0;
                    }
                }
            }
            0 => { if let Some(it) = &s.item { position = it.position; } }
            6 => { if let Some(o) = object { if let Some(l) = &o.linked { position = l.position; } } }
            3 => { if let Some(o) = object { position = o.center; } }
            4 | 5 => {
                if let Some(o) = object {
                    if o.process_package_is_self {
                        position = match o.process_target { Some(t) => t, None => o.position };
                    }
                }
            }
            _ => {}
        }
    } else if let Some(o) = object {
        position = o.default_position;
    }
    position
}
