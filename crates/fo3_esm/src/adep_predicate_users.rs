//! Rows whose blocker was the type/flag predicate at
//! 0x0054A930 (already landed by the A2 lane, pure): when the
//! type tag is 0x2A the result is flags & 1, otherwise -1.
//! Here the predicate arrives as a caller-supplied result or
//! closure (data-modelled call, the FIN default).

// ----------------------------------------------------------------
// 0x00551130 — containment + predicate
// ----------------------------------------------------------------

/// Trace: false unless the form and its owner exist and the
/// owner's list contains `item` (linear walk). Then predicate
/// 0 requires flag bit 1 clear, predicate 1 requires flag
/// bit 2 clear; any other predicate value stays false.
pub fn contained_flag_check(
    form_present: bool,
    owner_list: Option<&[u32]>,
    item: u32,
    flags: u8,
    predicate: i32,
) -> bool {
    let mut result = false;
    if form_present {
        if let Some(list) = owner_list {
            if list.iter().any(|entry| *entry == item) {
                match predicate {
                    0 => {
                        if flags & 2 == 0 {
                            result = true;
                        }
                    }
                    1 => {
                        if flags & 4 == 0 {
                            result = true;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    result
}

// ----------------------------------------------------------------
// 0x00554CD0 — global pick by predicate
// ----------------------------------------------------------------

/// Trace: the base object sits 0xDC bytes before this object
/// (modelled by the caller passing its predicate result).
/// Predicate 1 selects the first global, anything else the
/// second. The globals are named seams (caller values).
pub fn pick_global(predicate: i32, global_a: i32, global_b: i32) -> i32 {
    if predicate == 1 {
        return global_a;
    }
    global_b
}

// ----------------------------------------------------------------
// 0x00555180 — float value by type and predicate
// ----------------------------------------------------------------

/// Trace: only type 7 uses the computed path. There, a zero
/// value with a present sub-object indexes its two floats by
/// the predicate result converted to unsigned (so -1 and 2
/// both fall to 0.0); otherwise the value itself. Any other
/// type returns the other field.
pub fn typed_float_value(
    type_tag: i32,
    value: f32,
    other: f32,
    sub_values: Option<[f32; 2]>,
    predicate: i32,
) -> f32 {
    if type_tag == 7 {
        if value == 0.0 {
            if let Some(values) = sub_values {
                let index = predicate as u32;
                return if index <= 1 { values[index as usize] } else { 0.0 };
            }
        }
        return value;
    }
    other
}

// ----------------------------------------------------------------
// 0x005552E0 — cached / table value
// ----------------------------------------------------------------

/// Owner state: cached word (+0x20 in the sub-object) and the
/// optional table whose word array starts at its +0x4BC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubValue {
    pub cached: i32,
    pub table: Option<Vec<i32>>,
}

/// Trace: for the player form, the cached word is refreshed
/// through the lookup seam with an argument chosen by the
/// predicate first (0 vs other) and the global flag second:
/// predicate 0 -> flag ? 0x0F : 0x0E; predicate nonzero ->
/// flag ? 0x11 : 0x10. A nonzero cached word is
/// returned. Otherwise the table, when present, is indexed
/// by a fresh predicate call; canon indexes with the raw
/// signed result, so an out-of-range index is an
/// out-of-bounds read in canon (undefined, excluded): the
/// port returns 0 there. No table yields 0.
pub fn sub_value(
    state: &mut SubValue,
    is_player_form: bool,
    global_flag: bool,
    predicate: &mut dyn FnMut() -> i32,
    lookup: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    if is_player_form {
        if predicate() == 0 {
            state.cached = lookup(if global_flag { 0x0F } else { 0x0E });
        } else {
            state.cached = lookup(if global_flag { 0x11 } else { 0x10 });
        }
    }
    if state.cached != 0 {
        return state.cached;
    }
    if let Some(table) = &state.table {
        let index = predicate();
        if index >= 0 && (index as usize) < table.len() {
            return table[index as usize];
        }
        return 0;
    }
    0
}

// ----------------------------------------------------------------
// 0x00557CD0 — model list build
// ----------------------------------------------------------------

/// Host operations of the model list builder.
pub trait ModelListHost {
    /// Base handle seam (the canon handle-returning call).
    fn base_handle(&mut self) -> u32;
    /// Equipment item at a slot; returns its bound id.
    fn equip_at(&mut self, index: i32) -> Option<u32>;
    /// Previous-bound check seam (index, 0, 0 in canon).
    fn prev_check(&mut self, bound: u32, index: i32) -> bool;
    /// Model for a bound against the base (canon seam).
    fn model_of(&mut self, bound: u32, base: u32) -> Option<u32>;
    /// Current weapon's model value, when a weapon exists.
    fn weapon_model(&mut self) -> Option<Option<u32>>;
}

/// Trace: the result list starts empty (canon allocates it
/// first). The equipment pass walks exactly slots 0..20,
/// keeping a seen array (each slot's entry is always empty
/// when visited, as in canon) and remembering the bound of
/// an accepted slot 2 as `previous`; later items are skipped
/// when the previous check passes. Accepted items push their
/// model when one exists. The weapon pass pushes the weapon
/// model value when both exist.
pub fn build_model_list<H: ModelListHost>(host: &mut H, equipment: bool, weapon: bool) -> Vec<u32> {
    let mut result: Vec<u32> = Vec::new();
    if equipment {
        let mut previous: Option<u32> = None;
        let base = host.base_handle();
        let mut seen: [Option<u32>; 20] = [None; 20];
        for index in 0..20i32 {
            if let Some(bound) = host.equip_at(index) {
                let blocked = match previous {
                    Some(prev) => host.prev_check(prev, index),
                    None => false,
                };
                if !blocked && seen[index as usize].is_none() {
                    seen[index as usize] = Some(bound);
                    if let Some(model) = host.model_of(bound, base) {
                        result.push(model);
                    }
                    if index == 2 {
                        previous = Some(bound);
                    }
                }
            }
        }
    }
    if weapon {
        if let Some(value) = host.weapon_model() {
            if let Some(value) = value {
                result.push(value);
            }
        }
    }
    result
}

// ----------------------------------------------------------------
// 0x0055F490 — body file name
// ----------------------------------------------------------------

/// One reference node: parent index, id word (+0x0C), the
/// predicate result, and the virtual flag seam result.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefNode {
    pub parent: Option<usize>,
    pub id_word: u32,
    pub predicate: i32,
    pub flag: bool,
}

/// Trace: walk from the reference to the root node (the
/// do-while stops at the first node without a parent). The
/// gender word is Female only for predicate 1. The flagged
/// form prints the owner id masked, lowercase, then the root
/// id uppercase; the plain form prints only the root id
/// (already masked to 24 bits), uppercase.
pub fn body_file_name(nodes: &[RefNode], reference: usize, owner_id_word: u32) -> String {
    let mut node = reference;
    if nodes[reference].parent.is_some() {
        node = nodes[reference].parent.unwrap();
        loop {
            match nodes[node].parent {
                None => break,
                Some(parent) => node = parent,
            }
        }
    }
    let gender = if nodes[reference].predicate == 1 { "Female" } else { "Male" };
    let node_id = nodes[node].id_word & 0xFF_FFFF;
    if nodes[reference].flag {
        format!("{:08x}_{:08X}ModBody{}", owner_id_word & 0xFF_FFFF, node_id, gender)
    } else {
        format!("{:08X}ModBody{}", node_id, gender)
    }
}

// ----------------------------------------------------------------
// 0x0055F640 — texture path build
// ----------------------------------------------------------------

/// One name entry: text plus a length word (0xFFFF means the
/// length is the string length).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TexName {
    pub text: Option<String>,
    pub len: u16,
}

fn len_of(entry: &TexName) -> usize {
    if entry.len == 0xFFFF {
        // Canon takes the string length of the text; a null
        // text there is undefined in canon and excluded, the
        // port treats it as length 0.
        return entry.text.as_ref().map(|t| t.len()).unwrap_or(0);
    }
    entry.len as usize
}

/// Trace: n = type - 2 must satisfy (n as unsigned) <= 2.
/// The group g is the form predicate (0 with no form). An
/// empty name at n demotes index 2 to 1; an empty name at the
/// final index fails. The output is the texture prefix plus
/// the element text (element index g*3 + idx in the table at
/// owner +0x2F0, element size 12 bytes in canon). For the
/// player form at index 1 or 2, when both the element text
/// and the output contain a dot, the output extension is
/// replaced by the _1st variant of the element extension.
#[allow(clippy::too_many_arguments)]
pub fn texture_path(
    names: &[[TexName; 3]; 24],
    elements: &[Option<String>],
    form: Option<u32>,
    player_form: Option<u32>,
    predicate: i32,
    type_value: i32,
    out: &mut String,
) -> bool {
    let n = type_value - 2;
    if (n as u32) <= 2 {
        let mut idx = n;
        let g: i32 = if form.is_some() { predicate } else { 0 };
        let row = (21 + g) as usize;
        if len_of(&names[row][n as usize]) == 0 && idx == 2 {
            idx = 1;
        }
        if len_of(&names[row][idx as usize]) == 0 {
            return false;
        }
        out.clear();
        out.push_str("Textures\\");
        let elem_index = (g * 3 + idx) as usize;
        let elem_text: &str = elements
            .get(elem_index)
            .and_then(|e| e.as_deref())
            .unwrap_or("");
        out.push_str(elem_text);
        if form.is_some() && form == player_form && (idx == 1 || idx == 2) {
            let dot_a = elem_text.rfind('.');
            let dot_b = out.rfind('.');
            if let (Some(da), Some(db)) = (dot_a, dot_b) {
                let ext = &elem_text[da..];
                out.truncate(db);
                out.push_str("_1st");
                out.push_str(ext);
            }
        }
        return true;
    }
    false
}
