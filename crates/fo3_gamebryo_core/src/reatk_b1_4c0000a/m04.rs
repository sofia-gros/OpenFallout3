//! Form copy/save/load, terrain and probe bodies (addresses in
//! MAPPING.md).

pub struct ClimateState {
    pub base_token: i32,
    pub text_token: i32,
    pub textures: [i32; 2],
    pub model_token: i32,
    pub value50: u32,
    pub value54: u16,
}

/// Climate copy-from: when the type-cast seam yields a source,
/// the base-part copy fires first, then the text copy with flags
/// 0, then the two texture copies in index order, then the model
/// copy, and finally the two scalar fields are assigned in body
/// order. A failed cast does nothing at all.
pub fn climate_copy_from<FE>(dst: &mut ClimateState, source: Option<&ClimateState>, mut ev: FE)
where FE: FnMut(&str) {
    if let Some(src) = source {
        ev("base_copy");
        dst.base_token = src.base_token;
        ev("text_copy:0");
        dst.text_token = src.text_token;
        for i in 0..2 {
            ev(&format!("tex_copy:{i}"));
            dst.textures[i] = src.textures[i];
        }
        ev("model_copy");
        dst.model_token = src.model_token;
        dst.value50 = src.value50;
        dst.value54 = src.value54;
    }
}

#[derive(Clone)]
pub struct LandState {
    pub textures: [usize; 4],
    pub layers: [[usize; 6]; 4],
    pub alphas: [Option<Vec<[f32; 6]>>; 4],
    pub has_data: bool,
}

fn get_alpha(land: &LandState, quad: usize, point: usize, layer: usize) -> f32 {
    if point < 0x121 && layer < 6 && land.has_data {
        if let Some(table) = &land.alphas[quad] {
            return table[point][layer];
        }
    }
    0.0
}

/// Land layer swap: quadrants >= 4 return at once; a layer >= 6
/// or a missing data block also returns. The layer's texture and
/// the quadrant's current texture are swapped (layer slot read
/// first, then the old texture stored back). When the quadrant
/// has no alpha table the body returns after the swap. Otherwise,
/// for each of the 0x121 points, the six layer alphas (read
/// through the same guarded accessor as the body) are summed in
/// ascending layer order, the remainder 1 - sum is clamped below
/// at 0, and stored into this layer's slot for that point.
pub fn land_swap_layer(land: &mut LandState, quad: u8, layer: u16) {
    if quad >= 4 {
        return;
    }
    if layer >= 6 || !land.has_data {
        return;
    }
    let q = quad as usize;
    let l = layer as usize;
    let texture = land.layers[q][l];
    let old = land.textures[q];
    land.textures[q] = texture;
    land.layers[q][l] = old;
    if land.alphas[q].is_none() {
        return;
    }
    for i in 0..0x121usize {
        let mut sum = 0.0f32;
        for j in 0..6usize {
            sum += get_alpha(land, q, i, j);
        }
        let mut rest = 1.0f32 - sum;
        if rest < 0.0 {
            rest = 0.0;
        }
        land.alphas[q].as_mut().unwrap()[i][l] = rest;
    }
}

/// Reads one colour: the element address is base + index * stride.
/// Packed elements are bytes in b, g, r, a memory order; each is
/// divided by 255.0 in double precision and truncated to float on
/// store, in r, g, b, a assignment order. Unpacked elements are
/// copied verbatim as four floats.
pub fn read_color(data: &[u8], stride: i32, index: i32, packed: bool) -> [f32; 4] {
    let offset = (index * stride) as usize;
    if packed {
        let b = data[offset];
        let g = data[offset + 1];
        let r = data[offset + 2];
        let a = data[offset + 3];
        [
            (r as f64 / 255.0) as f32,
            (g as f64 / 255.0) as f32,
            (b as f64 / 255.0) as f32,
            (a as f64 / 255.0) as f32,
        ]
    } else {
        let mut out = [0.0f32; 4];
        for (i, slot) in out.iter_mut().enumerate() {
            let start = offset + i * 4;
            *slot = f32::from_le_bytes([data[start], data[start + 1], data[start + 2], data[start + 3]]);
        }
        out
    }
}

pub struct HeightCell {
    pub key: i32,
    pub slot_a: i32,
    pub slot_b: i32,
    pub slot_d: i32,
    pub fx: f32,
    pub fy: f32,
    pub flag4c: bool,
    pub flag4d: bool,
}

/// Terrain height interpolation: the three corner points are
/// fetched in a, b, d order with the cell key. The two slopes are
/// computed per branch with the division evaluated in double
/// precision and truncated to float, as in the body; the 4C+4D
/// branch's final combination is also evaluated in double
/// precision, the other branches in float, matching the body's
/// expression types. The body always returns true; only the
/// height is modelled here.
pub fn height_interp<FF>(cell: &HeightCell, mut fetch: FF) -> f32
where FF: FnMut(i32, i32) -> [f32; 3] {
    let a = fetch(cell.key, cell.slot_a);
    let b = fetch(cell.key, cell.slot_b);
    let d = fetch(cell.key, cell.slot_d);
    if !cell.flag4c {
        let s1 = ((a[2] - b[2]) as f64 / 128.0) as f32;
        let s2 = ((d[2] - a[2]) as f64 / 128.0) as f32;
        if !cell.flag4d {
            b[2] + cell.fx * s1 + cell.fy * s2
        } else {
            b[2] + cell.fy * s1 + cell.fx * s2
        }
    } else if cell.flag4d {
        let s1 = ((a[2] - d[2]) as f64 / 128.0) as f32;
        let s2 = ((a[2] - b[2]) as f64 / 128.0) as f32;
        (a[2] as f64
            - ((128.0 - cell.fx as f64) * s1 as f64
                + (128.0 - cell.fy as f64) * s2 as f64)) as f32
    } else {
        let s1 = ((b[2] - a[2]) as f64 / 128.0) as f32;
        let s2 = ((d[2] - a[2]) as f64 / 128.0) as f32;
        a[2] + s1 * cell.fx + s2 * cell.fy
    }
}

/// Parameter dispatch: a missing object returns at once. When the
/// parameter's type byte is 0x1e, the callee at object offset
/// 0x2c is called with the parameter itself. Otherwise the
/// resolver seam runs on the parameter; a null result returns,
/// and the callee at object offset 0x1c is called with the
/// resolved value.
pub fn dispatch_param<FE, FR>(object: Option<usize>, type_byte: u8, param_token: usize,
    mut ev: FE, mut resolve: FR)
where FE: FnMut(String), FR: FnMut() -> Option<usize> {
    if object.is_none() {
        return;
    }
    if type_byte == 0x1e {
        ev(format!("call:0x2c:{param_token}"));
        return;
    }
    let resolved = match resolve() {
        None => return,
        Some(v) => v,
    };
    ev(format!("call:0x1c:{resolved}"));
}

pub struct SaveForm<'a> {
    pub byte24: u8,
    pub byte25: u8,
    pub name: Option<&'a str>,
}

/// Form save: the base save fires first. When buffer flag bit 1
/// is set, the packed byte (byte24 & 0x60) | byte25 is written
/// with size 1 and flags 0. When the buffer flags' top bit is
/// set, the change-list save fires. When bit 2 is set, the name
/// (or the empty string when null) is written as text with flags
/// 0. When bit 3 is set, the extra-data seam's result is written
/// as a reference with flags 0. The buffer flags word is the
/// 32-bit value the body reads at buffer offset 0x17.
pub fn save_form<FE, FX>(flags: u32, form: &SaveForm, mut ev: FE, mut extra: FX)
where FE: FnMut(String), FX: FnMut() -> Option<usize> {
    ev("base_save".to_string());
    if (flags >> 1) & 1 != 0 {
        let v = (form.byte24 & 0x60) | form.byte25;
        ev(format!("write_byte:{v}"));
    }
    if flags & 0x8000_0000 != 0 {
        ev("changes_save".to_string());
    }
    if (flags >> 2) & 1 != 0 {
        ev(format!("write_text:{}", form.name.unwrap_or("")));
    }
    if (flags >> 3) & 1 != 0 {
        let r = extra().unwrap_or(0);
        ev(format!("write_ref:{r}"));
    }
}

/// Extra-data load: the base load fires first. When the
/// parameter flags' bit 3 is set (the flags word is read at
/// parameter offset 0x17), the extra item seam runs; a present
/// item is converted through the value seam, added to the list,
/// and the mark seam fires with argument 8, in that order.
pub fn load_extra<FE, FI, FC>(flags: u32, mut ev: FE, mut item: FI, mut convert: FC)
where FE: FnMut(String), FI: FnMut() -> Option<usize>, FC: FnMut(usize) -> i32 {
    ev("base_load".to_string());
    if (flags >> 3) & 1 != 0 {
        if let Some(found) = item() {
            let value = convert(found);
            ev(format!("list_add:{value}"));
            ev("mark:8".to_string());
        }
    }
}

pub struct EntryNode {
    pub a: i8,
    pub b: i8,
    pub next: Option<usize>,
}

/// Entry find-or-create: with flag bit 0 clear, nothing happens
/// and the result is None. Otherwise the entry list is obtained
/// through the locate seam (the body's raw-list fetch plus its
/// keyed search) and walked comparing the (a, b) byte pair in
/// order. A match returns that node. When absent and `create` is
/// set, a new node is allocated: appended after the last walked
/// node when there is one; when the list was empty, the node is
/// installed through the set-head seam and the mark seam fires
/// with the body's 0x80000000 flag (recorded as the "mark"
/// event). Allocation is modelled by extending the arena.
pub fn find_or_create_entry<EM, FL, FS>(nodes: &mut Vec<EntryNode>, flags: u8,
    a: i8, b: i8, create: bool, mut mark: EM, mut locate: FL, mut set_head: FS) -> Option<usize>
where EM: FnMut(&str), FL: FnMut() -> Option<usize>, FS: FnMut(usize) {
    if flags & 1 == 0 {
        return None;
    }
    let mut node = locate();
    let mut previous: Option<usize> = None;
    while let Some(index) = node {
        if nodes[index].a == a && nodes[index].b == b {
            break;
        }
        previous = node;
        node = nodes[index].next;
    }
    if node.is_some() {
        return node;
    }
    if !create {
        return None;
    }
    let fresh = nodes.len();
    nodes.push(EntryNode { a, b, next: None });
    match previous {
        Some(prev) => {
            nodes[prev].next = Some(fresh);
        }
        None => {
            set_head(fresh);
            mark("mark");
        }
    }
    Some(fresh)
}

/// Node probe sweep: with a null first argument or a zero mask,
/// nothing is probed and the result is false. The mask bits are
/// extracted in order (bit 0 from the mask itself, bits 1-4 from
/// the zero/sign-extended shift as in the body), and each set bit
/// probes its node (0-4) through the probe seam with flag 0,
/// setting `found` on any true result — there is no early exit.
/// Finally, when bit 3 or bit 4 is set, node 7 is probed the
/// same way. Node tokens come from the node-access seam, which
/// is only consulted for gated probes, in body order.
pub fn node_probe<FG, FP>(a_present: bool, mask: i8, mut get_node: FG, mut probe: FP) -> bool
where FG: FnMut(i32) -> usize, FP: FnMut(usize) -> bool {
    let mut found = false;
    if a_present && mask != 0 {
        let m = mask as i32 as u32;
        let b1 = (m >> 1) & 1 != 0;
        let b2 = (m >> 2) & 1 != 0;
        let b3 = (m >> 3) & 1 != 0;
        let b4 = (m >> 4) & 1 != 0;
        if mask & 1 != 0 && probe(get_node(0)) {
            found = true;
        }
        if b1 && probe(get_node(1)) {
            found = true;
        }
        if b2 && probe(get_node(2)) {
            found = true;
        }
        if b3 && probe(get_node(3)) {
            found = true;
        }
        if b4 && probe(get_node(4)) {
            found = true;
        }
        if (b3 || b4) && probe(get_node(7)) {
            found = true;
        }
    }
    found
}
