//! Bodies whose callees or globals are separated as named seams (closure
//! parameters). The seam call order and argument order follow the canon
//! bodies exactly.

/// VA 00501440: if the cell pointer at offset 0x34 is present, forward
/// `value` to it through the seam; otherwise do nothing.
pub fn forward_to_cell<F: FnOnce(u32, u32)>(cell: Option<u32>, value: u32, seam: F) {
    if let Some(c) = cell {
        seam(c, value);
    }
}

/// VA 00501720: return the own name string when present, otherwise the
/// fallback global string (passed in as the seam value).
pub fn name_or_fallback<'a>(name: Option<&'a str>, fallback: &'a str) -> &'a str {
    match name {
        Some(n) => n,
        None => fallback,
    }
}

/// VA 00501d90: the map seam fills `result` and reports a hit; a hit yields
/// the filled result, a miss yields none.
pub fn map_lookup<F: FnOnce(u32, &mut Option<u32>) -> bool>(key: u32, seam: F) -> Option<u32> {
    let mut result: Option<u32> = None;
    if seam(key, &mut result) {
        result
    } else {
        None
    }
}

/// VA 005028b0: (unsigned char) type == 57 -> true; == 68 -> true; otherwise
/// the fallback predicate seam decides, in that evaluation order.
pub fn form_type_check<F: FnOnce(u32) -> bool>(type_: u32, fallback: F) -> bool {
    if (type_ as u8) == 57 {
        return true;
    }
    if (type_ as u8) == 68 {
        return true;
    }
    fallback(type_)
}

/// VA 00502d40: call the string-set seam with (text, 0), then return true.
/// The seam's own return value is discarded by the canon body.
pub fn set_name<F: FnOnce(&str, u32)>(text: &str, seam: F) -> bool {
    seam(text, 0);
    true
}

/// Bounds block for VA 005032b0 (float fields at offsets 0x04..0x10).
#[derive(Clone, Copy)]
pub struct Bounds {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

/// VA 005032b0: fetch bounds through the seam; absent bounds -> -1.
/// Each bound is truncated to int, then shifted right by 12, in canon
/// order: min_x, min_y, max_x, the x range check, max_y, the y range check.
/// Result: (max_x - min_x + 1) * (y - min_y) - min_x + x.
pub fn cell_index<F: FnOnce(u32) -> Option<Bounds>>(source: u32, x: i32, y: i32, seam: F) -> i32 {
    let bounds = match seam(source) {
        Some(b) => b,
        None => return -1,
    };
    let min_x = (bounds.min_x as i32) >> 12;
    let min_y = (bounds.min_y as i32) >> 12;
    let max_x = (bounds.max_x as i32) >> 12;
    if x > max_x || x < min_x {
        return -1;
    }
    let max_y = (bounds.max_y as i32) >> 12;
    if y > max_y || y < min_y {
        return -1;
    }
    (max_x - min_x + 1) * (y - min_y) - min_x + x
}

/// Source fields for VA 00506280 (offsets 0x30, 0x34, 0x38).
pub struct CopySource {
    pub sound: u32,
    pub region: u32,
    pub value: u32,
}

/// Destination fields for VA 00506280.
pub struct CopyDest {
    pub sound: u32,
    pub region: u32,
    pub value: u32,
}

/// VA 00506280: when the source is present (the canon dynamic cast seam),
/// copy sound, region, value in that order, then invoke the base-copy seam
/// with the source.
pub fn copy_from_source<F: FnOnce(&CopySource)>(
    source: Option<&CopySource>,
    dest: &mut CopyDest,
    base_copy: F,
) {
    if let Some(src) = source {
        dest.sound = src.sound;
        dest.region = src.region;
        dest.value = src.value;
        base_copy(src);
    }
}

/// Result of VA 00506320 construction.
pub struct AcousticNew {
    pub sound: u32,
    pub region: u32,
    pub vtable_token: u32,
    pub type_byte: u8,
    pub value: u32,
}

impl AcousticNew {
    /// VA 00506320: member initialisation sets sound = 0 and region = 0;
    /// the body then stores the vtable seam token, sets the type byte to
    /// 14, and sets value to 1, in that order.
    pub fn construct(vtable_token: u32) -> Self {
        let mut a = AcousticNew { sound: 0, region: 0, vtable_token: 0, type_byte: 0, value: 0 };
        a.vtable_token = vtable_token;
        a.type_byte = 14;
        a.value = 1;
        a
    }
}

/// Holder for VA 0050b8d0 (field at offset 0x2c).
pub struct ClearThenCall {
    pub value: u32,
}

impl ClearThenCall {
    /// VA 0050b8d0: value = 0 first, then the follow-up seam is called.
    pub fn apply<F: FnOnce(u32)>(&mut self, seam: F) {
        self.value = 0;
        seam(self.value);
    }
}

/// VA 00512ec0: *out = 0.0; if the global active flag (seam value) is
/// false, *out = 1.0; return true.
pub fn global_active_query(global_active: bool, out: &mut f64) -> bool {
    *out = 0.0;
    if !global_active {
        *out = 1.0;
    }
    true
}

/// VA 0051e9c0: invoke the global command-target seam once; return true.
pub fn command_exec<F: FnOnce()>(seam: F) -> bool {
    seam();
    true
}

/// VA 0050ef60: *out = 0.0; if the object is present and its vtable-slot
/// seam call is truthy, *out = 1.0; return true. The object presence check
/// short-circuits before the seam call.
pub fn vtable_query<F: FnOnce(u32) -> bool>(object: Option<u32>, seam: F, out: &mut f64) -> bool {
    *out = 0.0;
    if let Some(o) = object {
        if seam(o) {
            *out = 1.0;
        }
    }
    true
}

/// VA 00512c00: *out = 0.0; if valid(actor) && second(actor) then
/// *out = 1.0; return true. The second seam is not called when the first
/// fails (canon short-circuit order).
pub fn actor_query<V: FnOnce(u32) -> bool, S: FnOnce(u32) -> bool>(
    actor: u32,
    valid: V,
    second: S,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if valid(actor) && second(actor) {
        *out = 1.0;
    }
    true
}

/// Form view for VA 00512da0: a type byte at offset 0x04 plus an identity
/// the seam call reads.
pub struct QueryForm {
    pub type_byte: u8,
    pub id: i32,
}

/// Input view for VA 00512da0: the form pointer sits at offset 0x1c.
pub struct QueryInput<'a> {
    pub form: &'a QueryForm,
}

/// VA 00512da0: *result = 0.0; if the input is present, read its form; if
/// the form type byte == 0x16 and seam(form) == value then *result = 1.0;
/// return true. (The canon body dereferences the form without a null
/// check; a null form there is undefined behaviour and out of scope, so
/// the form is modelled as a reference.)
pub fn form_value_query<F: FnOnce(&QueryForm) -> i32>(
    input: Option<&QueryInput>,
    value: i32,
    _unused: i32,
    seam: F,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(inp) = input {
        let form = inp.form;
        if form.type_byte == 0x16 && seam(form) == value {
            *result = 1.0;
        }
    }
    true
}

/// VA 00513280: *out = 0.0; if the object is present and its vtable-slot
/// seam check passes, *out = the manager seam's unsigned char result
/// promoted to double; return true.
pub fn manager_query<V: FnOnce(u32) -> bool, M: FnOnce(u32) -> u8>(
    object: Option<u32>,
    vtable_check: V,
    manager: M,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(o) = object {
        if vtable_check(o) {
            *out = manager(o) as f64;
        }
    }
    true
}

/// VA 0051f410: local value = 0; call the seam with the reordered argument
/// list (a, b, h, c, d, e, f, &mut value); return true when the seam
/// returns true, otherwise false.
pub fn forward_eight<F: FnMut(i32, i32, i32, i32, i32, i32, i32, &mut i32) -> bool>(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
    g: i32,
    h: i32,
    mut seam: F,
) -> bool {
    let mut value: i32 = 0;
    if seam(a, b, h, c, d, e, f, &mut value) {
        return true;
    }
    false
}

/// VA 00508e40: call the owner seam; if the owner is not enabled return 0;
/// call the owner seam again and return its entry for `index`. The seam
/// yields (enabled, entry_at_index) on each call.
pub fn owner_entry<F: FnMut() -> (bool, u32)>(_index: u32, mut seam: F) -> u32 {
    let (enabled, _) = seam();
    if !enabled {
        return 0;
    }
    let (_, entry) = seam();
    entry
}

/// Node for VA 0050a840: an item word (0 models the null pointer) and the
/// next pointer.
pub struct ListNode {
    pub item: usize,
    pub next: Option<Box<ListNode>>,
}

/// VA 0050a840 list walk: index = 0; walk nodes; a node with no next and a
/// null item returns the current index; a node whose item equals `value`
/// returns the current index; running off the end returns -1.
pub fn list_find(head: &ListNode, value: usize) -> i32 {
    let mut index: i32 = 0;
    let mut node = head;
    loop {
        if node.next.is_none() && node.item == 0 {
            return index;
        }
        if node.item == value {
            return index;
        }
        match &node.next {
            Some(next) => {
                node = next;
                index += 1;
            }
            None => return -1,
        }
    }
}
