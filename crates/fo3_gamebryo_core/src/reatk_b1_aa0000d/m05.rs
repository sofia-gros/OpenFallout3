// Module m05: linked-object stream load (0x00ab9cb0), type-gated forwarding
// (0x00ab9ec0), sphere mesh generation (0x00ab1a80), key registration
// (0x00aa6dc0).
use super::Pt;

// ---- 0x00ab9cb0: load a linked object from a stream ----
/// Trace: the base load runs first; the link id is read from the stream
/// (read seam); when the stream has a map and the id is nonzero, the map
/// lookup runs (lookup seam) producing a possibly-null object; a found
/// object is passed to the stream's registration slot (register seam).
pub fn load_link<L: FnMut(u32) -> Option<i32>, R: FnMut(i32), B: FnMut(), Rd: FnMut() -> u32>(
    link_id_hint: u32,
    has_map: bool,
    mut lookup: L,
    mut register: R,
    mut base_load: B,
    mut read_link: Rd,
) {
    let _ = link_id_hint;
    base_load();
    let link_id = read_link();
    let mut found: Option<i32> = None;
    if has_map && link_id != 0 {
        found = lookup(link_id);
    }
    if let Some(obj) = found {
        register(obj);
    }
}

// ---- 0x00ab9ec0: type-gated forwarding to a destination ----
#[derive(Clone, Debug)]
pub struct ForwardObject {
    /// Type chain from the object's type upward (walked by the gate).
    pub chain: Vec<i32>,
    pub payload_key: Option<i32>,
}

/// Trace: a null object yields no local; otherwise the type chain is
/// walked for the target type (target seam value) and the object is kept
/// only when found (the traced mask with all-ones / zero). When a local
/// exists and carries a payload, its key is looked up in the context map
/// (only when both map and key are present); a hit forwards the object
/// to the destination (send seam) and returns true. All other paths
/// return false.
pub fn try_forward<L: FnMut(i32) -> Option<i32>, S: FnMut(i32)>(
    object: Option<&ForwardObject>,
    target_type: i32,
    has_map: bool,
    mut lookup: L,
    mut send: S,
) -> bool {
    let local: Option<&ForwardObject> = match object {
        None => None,
        Some(o) => {
            let mut found = false;
            for t in &o.chain {
                if *t == target_type {
                    found = true;
                    break;
                }
            }
            if found {
                Some(o)
            } else {
                None
            }
        }
    };
    if let Some(o) = local {
        if let Some(key) = o.payload_key {
            let mut out: Option<i32> = None;
            if has_map {
                out = lookup(key);
            }
            if out.is_some() {
                send(key);
                return true;
            }
        }
    }
    false
}

// ---- 0x00ab1a80: sphere mesh generation ----
// Helper semantics exactly as traced (the names in the canon are swapped
// relative to their bodies): the "cos value" helper returns sin, the
// "sin value" helper returns cos.
fn cos_value(angle: f32) -> f32 { (angle as f64).sin() as f32 }
fn sin_value(angle: f32) -> f32 { (angle as f64).cos() as f32 }
fn sphere_cos(angle: f32) -> f64 { cos_value(angle) as f64 }
fn sphere_sin(angle: f32) -> f64 { sin_value(angle) as f64 }

/// Trace: a root is created and named (name text via the canon global,
/// passed through the name seam argument). The cap arrays hold
/// 2*slices+2 entries: north pole, one ring at the first latitude step,
/// south pole, one ring at pi minus the step (traversed downward with u
/// descending from 1), with fan indices closing each cap. The cap mesh
/// is created with (count, ..., true, false, index/3, indices), updated
/// and attached. Side bands (stacks-2) each emit two vertices per column
/// 0..=slices at successive latitudes, with sequential indices and the
/// strip length 2*slices+2 recorded per band; the side mesh is created
/// with (count, ..., true, false, bands*(slices*2), bands, strips,
/// indices), updated, attached, and the root returned. Creation, naming,
/// update and attach are seams; the full-circle constant is a seam value.
#[allow(clippy::too_many_arguments)]
pub fn make_sphere<T, R, N, C, D, U, A>(
    radius: f32,
    slices: u16,
    stacks: u16,
    color: Option<[f32; 4]>,
    full_circle: f64,
    mut make_root: R,
    mut set_name: N,
    mut make_cap: C,
    mut make_side: D,
    mut update: U,
    mut attach: A,
) -> T
where
    R: FnMut(i32) -> T,
    N: FnMut(&T, &str),
    C: FnMut(u16, u16, &[Pt], &[Pt], &Option<Vec<[f32; 4]>>, &[(f32, f32)], &[u16]) -> T,
    D: FnMut(u16, u16, u16, &[Pt], &[Pt], &Option<Vec<[f32; 4]>>, &[(f32, f32)], &[u16], &[u16]) -> T,
    U: FnMut(&T),
    A: FnMut(&T, &T),
{
    let root = make_root(0);
    // The name text is a canon global string whose contents are not
    // identified in the trace; it reaches the seam at placement time.
    set_name(&root, "");
    let radius5 = 1.0f32;
    let angle_step = 3.1415927410125732f32 / stacks as f32;
    let angle28 = (full_circle / slices as f64) as f32;
    let u_step = 1.0f32 / slices as f32;
    let v_step = 1.0f32 / stacks as f32;
    let cap_len = (2 * slices + 2) as usize;
    let mut cap_vertices = vec![Pt::default(); cap_len];
    let mut cap_normals = vec![Pt::default(); cap_len];
    let mut cap_colors: Option<Vec<[f32; 4]>> = color.map(|_| vec![[0.0; 4]; cap_len]);
    let mut cap_uvs = vec![(0.0f32, 0.0f32); cap_len];
    let mut cap_indices: Vec<u16> = Vec::new();
    let mut vertex_count: u16 = 0;
    let mut pole_index: u16 = 0;
    cap_vertices[0] = Pt::new(0.0, 0.0, radius5 * radius);
    cap_normals[0] = Pt::new(0.0, 0.0, 1.0);
    if let (Some(cv), Some(c)) = (&mut cap_colors, &color) {
        cv[0] = *c;
    }
    cap_uvs[0] = (0.5, 0.0);
    vertex_count += 1;
    let mut cap_u = 0.0f32;
    let mut uv_x = v_step;
    for slice in 0..slices {
        let angle = slice as f32 * angle28;
        let x = -(sphere_cos(angle) as f32) * cos_value(angle_step);
        let y = (sphere_sin(angle) as f32) * cos_value(angle_step);
        let z = radius5 * (sphere_sin(angle_step) as f32);
        let vc = vertex_count as usize;
        cap_vertices[vc] = Pt::new(x * radius, y * radius, z * radius);
        cap_normals[vc] = Pt::new(x * radius5, y * radius5, z * radius5);
        if let (Some(cv), Some(c)) = (&mut cap_colors, &color) {
            cv[vc] = *c;
        }
        cap_uvs[vc] = (cap_u, uv_x);
        vertex_count += 1;
        cap_u += u_step;
        if slice > 0 {
            cap_indices.push(pole_index);
            cap_indices.push(vertex_count - 2);
            cap_indices.push(vertex_count - 1);
        }
    }
    cap_indices.push(pole_index);
    cap_indices.push(vertex_count - 1);
    cap_indices.push(pole_index + 1);
    pole_index = vertex_count;
    let vc = vertex_count as usize;
    cap_vertices[vc] = Pt::new(0.0, 0.0, -radius * radius5);
    cap_normals[vc] = Pt::new(0.0, 0.0, -1.0);
    if let (Some(cv), Some(c)) = (&mut cap_colors, &color) {
        cv[vc] = *c;
    }
    cap_uvs[vc] = (0.5, 1.0);
    vertex_count += 1;
    let mut southern = 3.1415927410125732f32 - angle_step;
    cap_u = 1.0;
    uv_x = 1.0 - v_step;
    let mut index_a: u16 = slices;
    while index_a > 0 {
        let angle = if index_a == slices {
            0.0
        } else {
            index_a as f32 * angle28
        };
        let x = -(sphere_cos(angle) as f32) * cos_value(southern);
        let y = (sphere_sin(angle) as f32) * cos_value(southern);
        let z = radius5 * (sphere_sin(southern) as f32);
        let vc = vertex_count as usize;
        cap_vertices[vc] = Pt::new(x * radius, y * radius, z * radius);
        cap_normals[vc] = Pt::new(x * radius5, y * radius5, z * radius5);
        if let (Some(cv), Some(c)) = (&mut cap_colors, &color) {
            cv[vc] = *c;
        }
        cap_uvs[vc] = (cap_u, uv_x);
        vertex_count += 1;
        cap_u -= u_step;
        if index_a != slices {
            cap_indices.push(pole_index);
            cap_indices.push(vertex_count - 2);
            cap_indices.push(vertex_count - 1);
        }
        index_a -= 1;
    }
    cap_indices.push(pole_index);
    cap_indices.push(vertex_count - 1);
    cap_indices.push(pole_index + 1);
    let cap_triangles = (cap_indices.len() / 3) as u16;
    let cap = make_cap(
        vertex_count,
        cap_triangles,
        &cap_vertices,
        &cap_normals,
        &cap_colors,
        &cap_uvs,
        &cap_indices,
    );
    update(&cap);
    attach(&root, &cap);
    // Side bands.
    let bands: u16 = stacks - 2;
    let strip: u16 = 2 * slices + 2;
    let capacity = bands as usize * strip as usize;
    let mut side_vertices = vec![Pt::default(); capacity];
    let mut side_normals = vec![Pt::default(); capacity];
    let mut side_colors: Option<Vec<[f32; 4]>> = color.map(|_| vec![[0.0; 4]; capacity]);
    let mut side_uvs = vec![(0.0f32, 0.0f32); capacity];
    let mut strips: Vec<u16> = Vec::new();
    let mut side_indices = vec![0u16; capacity];
    let mut side_count: u16 = 0;
    let mut uv_x = 0.0f32;
    for band in 0..bands {
        southern = (band + 1) as f32 * angle_step;
        let mut cap_u = 0.0f32;
        for col in 0..=slices {
            let angle = if col == slices {
                0.0
            } else {
                col as f32 * angle28
            };
            let x = -(sphere_cos(angle) as f32) * cos_value(southern);
            let y = (sphere_sin(angle) as f32) * cos_value(southern);
            let z = radius5 * (sphere_sin(southern) as f32);
            let vc = side_count as usize;
            side_vertices[vc] = Pt::new(x * radius, y * radius, z * radius);
            side_normals[vc] = Pt::new(x * radius5, y * radius5, z * radius5);
            if let (Some(cv), Some(c)) = (&mut side_colors, &color) {
                cv[vc] = *c;
            }
            side_uvs[vc] = (cap_u, uv_x);
            side_indices[vc] = side_count;
            side_count += 1;
            let lat2 = southern + angle_step;
            let x = -(sphere_cos(angle) as f32) * cos_value(lat2);
            let y = (sphere_sin(angle) as f32) * cos_value(lat2);
            let z = radius5 * (sphere_sin(lat2) as f32);
            let vc = side_count as usize;
            side_vertices[vc] = Pt::new(x * radius, y * radius, z * radius);
            side_normals[vc] = Pt::new(x * radius5, y * radius5, z * radius5);
            if let (Some(cv), Some(c)) = (&mut side_colors, &color) {
                cv[vc] = *c;
            }
            side_uvs[vc] = (cap_u, uv_x + v_step);
            side_indices[vc] = side_count;
            side_count += 1;
            cap_u += u_step;
        }
        uv_x += v_step;
        strips.push(strip);
    }
    let side = make_side(
        side_count,
        bands * (slices * 2),
        bands,
        &side_vertices,
        &side_normals,
        &side_colors,
        &side_uvs,
        &strips,
        &side_indices,
    );
    update(&side);
    attach(&root, &side);
    root
}

// ---- 0x00aa6dc0: register a key in the reader array ----
#[derive(Clone, Debug, Default)]
pub struct PtrArrayState {
    pub base: Vec<Option<i32>>,
    pub max: u32,
    pub size: u32,
    pub esize: u32,
    pub grow_by: u32,
}

impl PtrArrayState {
    /// Set-at helper exactly as traced: growing past size extends size and
    /// counts a non-null element; replacing counts transitions between
    /// null and non-null; the element is then assigned.
    pub fn set_at(&mut self, index: u32, element: Option<i32>) {
        let i = index as usize;
        if index >= self.size {
            self.size = index + 1;
            if element.is_some() {
                self.esize += 1;
            }
        } else if element.is_some() {
            if self.base[i].is_none() {
                self.esize += 1;
            }
        } else if self.base[i].is_some() {
            self.esize -= 1;
        }
        while self.base.len() <= i {
            self.base.push(None);
        }
        self.base[i] = element;
    }
    /// Grow-checked append exactly as traced in the caller: grow by the
    /// grow-by amount when the index reaches the maximum, then set-at.
    pub fn add_grow(&mut self, element: Option<i32>) {
        let index = self.size;
        if index >= self.max {
            self.max = index + self.grow_by;
        }
        self.set_at(index, element);
    }
}

/// Trace: with no map member, the base implementation result is returned
/// (base seam). Otherwise a key already in the reader map returns false.
/// A handle lookup (seam) whose key field is found in the map wraps the
/// handle's object (wrap seam) as the stored object; failing that, the
/// sibling forwarding call runs (other seam). The key is inserted into
/// the reader map at the current array size, the object is appended via
/// the grow-checked add, and true is returned. The map find helper itself
/// null-checks map and key and reports a non-null output.
#[allow(clippy::too_many_arguments)]
pub fn register_key<C, H, F, W, O, I, B>(
    key: i32,
    map: Option<i32>,
    array: &mut PtrArrayState,
    mut reader_contains: C,
    mut handle_lookup: H,
    mut map_find: F,
    mut wrap_object: W,
    mut other_forward: O,
    mut reader_insert: I,
    mut base_impl: B,
) -> bool
where
    C: FnMut(i32) -> bool,
    H: FnMut(i32) -> Option<(i32, i32)>,
    F: FnMut(i32, i32) -> bool,
    W: FnMut(i32) -> i32,
    O: FnMut(i32, i32),
    I: FnMut(i32, u32),
    B: FnMut(i32) -> bool,
{
    if let Some(map_id) = map {
        let mut obj = key;
        if reader_contains(key) {
            return false;
        }
        let handle = handle_lookup(key);
        let mut wrapped = false;
        if let Some((key_field, gotten)) = handle {
            if map_find(map_id, key_field) {
                obj = wrap_object(gotten);
                wrapped = true;
            }
        }
        if !wrapped {
            other_forward(0, key); // 0 represents the owner (this) in the draft seam
        }
        let idx = array.size;
        reader_insert(key, idx);
        array.add_grow(Some(obj));
        return true;
    }
    base_impl(key)
}
