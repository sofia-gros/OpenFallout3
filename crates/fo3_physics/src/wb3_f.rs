//! WB3 physics bundle, part F: pixel format conversion, filter list
//! removal, quicksort, extended mesh validation, shape support queries,
//! translate shapes, convex list/piece helpers, UV data loading,
//! multisphere raycast, storage mesh finishing, shape type registration,
//! and multi-ray shapes.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters.

fn add4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn mul4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn dot3(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Pixel format descriptor for the RGB conversion.
#[derive(Clone, Copy, Default)]
pub struct PackedFormat {
    pub right_shift: [u8; 4],
    pub left_shift: [u8; 4],
    pub mask: [u32; 4],
}

/// Convert RGB to packed 16-bit: the source advances five bytes per pixel
/// (three read, two skipped); each channel is shifted right, shifted left
/// and masked (channels 0, 1 and 3 of the format) and OR'd together.
pub fn rgb_to_packed16_convert(
    width: u32,
    height: u32,
    src: &[u8],
    dest: &mut [u16],
    fmt: &PackedFormat,
) {
    let mut s = 0usize;
    let mut d = 0usize;
    for _y in 0..height {
        for _x in 0..width {
            let r = src[s] as u32;
            let g = src[s + 1] as u32;
            let b = src[s + 2] as u32;
            s += 5;
            dest[d] = (((r >> fmt.right_shift[0]) << fmt.left_shift[0] & fmt.mask[0])
                | ((g >> fmt.right_shift[1]) << fmt.left_shift[1] & fmt.mask[1])
                | ((b >> fmt.right_shift[3]) << fmt.left_shift[3] & fmt.mask[3]))
                as u16;
            d += 1;
        }
    }
}

/// Remove a filter from the list: the found slot is refilled from the
/// last element as the count drops, and the filter is released either
/// way. The original's not-found path writes one slot before the array
/// (undefined behavior in the original); the port only drops the count in
/// that case, and the deviation is confined to that path.
pub fn filter_list_remove(
    filters: &mut Vec<usize>,
    filter: usize,
    release: &mut dyn FnMut(usize),
) {
    let count = filters.len() as i32;
    let mut index = -1i32;
    for i in 0..count {
        if filters[i as usize] == filter {
            index = i;
            break;
        }
    }
    let size = count - 1;
    if index >= 0 && size != index {
        filters[index as usize] = filters[size as usize];
    }
    if size >= 0 {
        filters.truncate(size as usize);
    }
    release(filter);
}

/// Quicksort over items with the middle element as pivot: the j == i
/// case only advances both indices (no swap), equal runs swap; the two
/// recursive calls cover [low, j] and [i, high] under their guards. This
/// is the recursive form used by the ray collector family; it differs in
/// trace from the iterative quicksort used elsewhere.
pub fn quicksort_items<T: Copy>(
    arr: &mut [T],
    low: i32,
    high: i32,
    less: &mut dyn FnMut(&T, &T) -> bool,
) {
    let mut i = low;
    let mut j = high;
    let pivot = arr[((low + high) >> 1) as usize];
    loop {
        while less(&arr[i as usize], &pivot) {
            i += 1;
        }
        while less(&pivot, &arr[j as usize]) {
            j -= 1;
        }
        if j >= i {
            if j == i {
                j -= 1;
                i += 1;
            } else {
                arr.swap(i as usize, j as usize);
                j -= 1;
                i += 1;
            }
        }
        if i > j {
            break;
        }
    }
    if low < j {
        quicksort_items(arr, low, j, less);
    }
    if i < high {
        quicksort_items(arr, i, high, less);
    }
}

/// One extended mesh group.
#[derive(Clone)]
pub struct MeshGroup {
    pub flag_a: u8,
    pub flag_b: u8,
    pub children: Vec<usize>,
}

/// Extended mesh validation: every child's value (queried with a1 and
/// 0x100) must lie within the limit selected by the group's two flag
/// bytes — 0x200 when both are clear, 0x1d0 when only A is set, 0x1a0
/// otherwise; the first violation returns -1, success returns 0xc0.
pub fn extended_mesh_validate(
    groups: &[MeshGroup],
    a1: i32,
    child_value: &mut dyn FnMut(usize, i32, i32) -> i32,
) -> i32 {
    for group in groups {
        for child in &group.children {
            let r = child_value(*child, a1, 0x100);
            let limit = if group.flag_a == 0 && group.flag_b == 0 {
                0x200
            } else if group.flag_b == 0 && group.flag_a != 0 {
                0x1d0
            } else {
                0x1a0
            };
            if r < 0 || r > limit {
                return -1;
            }
        }
    }
    0xc0
}

/// Packed tri-strips maximum projection: the running maximum starts at
/// the global initial value (passed in) and updates whenever the current
/// projection is NOT smaller — the `!(max > current)` form is the
/// original's. Timer brackets surround the walk.
#[allow(clippy::too_many_arguments)]
pub fn packed_tri_strips_max_projection(
    init: f32,
    arg: i32,
    name_a: &str,
    name_b: &str,
    first: &mut dyn FnMut() -> i32,
    next: &mut dyn FnMut(i32) -> i32,
    shape_at: &mut dyn FnMut(i32) -> usize,
    max_projection: &mut dyn FnMut(usize, i32) -> f32,
    timer: &mut dyn FnMut(&str),
) -> f32 {
    timer(name_a);
    let mut max_proj = init;
    let mut idx = first();
    while idx != -1 {
        let shape = shape_at(idx);
        let current = max_projection(shape, arg);
        if !(max_proj > current) {
            max_proj = current;
        }
        idx = next(idx);
    }
    timer(name_b);
    max_proj
}

/// Translate shape offset: the contained shape fills both outputs first,
/// then the rotated translation (y * column1 + x * column0 + z * column2,
/// accumulated in that order) is added to both.
pub fn translate_shape_offset(
    translation: &[f32; 4],
    rotation_cols: &[[f32; 4]; 3],
    output: &mut [[f32; 4]; 2],
    contained: &mut dyn FnMut(&[[f32; 4]; 3], &mut [[f32; 4]; 2]),
) {
    contained(rotation_cols, output);
    let moved = add4(
        &add4(
            &mul4(&[translation[1]; 4], &rotation_cols[1]),
            &mul4(&[translation[0]; 4], &rotation_cols[0]),
        ),
        &mul4(&[translation[2]; 4], &rotation_cols[2]),
    );
    output[0] = add4(&output[0], &moved);
    output[1] = add4(&output[1], &moved);
}

/// Translate shape local body: the points are copied, the first two are
/// shifted into local space by the translation, an identity transform
/// with the translation as its fourth column is combined with the motion,
/// and the contained shape is called with the local points and the new
/// context (folded into the call seam).
#[allow(clippy::too_many_arguments)]
pub fn translate_shape_local_body(
    translation: &[f32; 4],
    points: &[[f32; 4]; 3],
    motion: usize,
    contained_shape: usize,
    value: i32,
    combine: &mut dyn FnMut(usize, &[[f32; 4]; 4]),
    call: &mut dyn FnMut(&[[f32; 4]; 3], usize, i32),
) {
    let mut local = *points;
    local[0] = sub4(&points[0], translation);
    local[1] = sub4(&points[1], translation);
    let c: [[f32; 4]; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        *translation,
    ];
    combine(motion, &c);
    call(&local, contained_shape, value);
}

fn get_int24_w(v: &[f32; 4]) -> i32 {
    (v[3].to_bits() & 0x00ff_ffff) as i32
}

fn set_int24_w(v: &mut [f32; 4], id: i32) {
    v[3] = f32::from_bits((v[3].to_bits() & 0xff00_0000) | (id as u32 & 0x00ff_ffff));
}

/// Convex list support point: the child with the strictly greatest
/// support dot (starting from the global initial value, passed in) wins;
/// the supporting vertex's w lane then encodes its previous low 24 bits
/// plus the winning sub-shape index shifted by 8.
pub fn convex_list_support_point(
    shapes: &[usize],
    direction: &[f32; 4],
    init_max: f32,
    get_support: &mut dyn FnMut(usize, &[f32; 4]) -> [f32; 4],
    supporting: &mut [f32; 4],
) {
    let mut max_dot = init_max;
    let mut sub_shape = 0i32;
    for (i, shape) in shapes.iter().enumerate() {
        let support = get_support(*shape, direction);
        let dot = dot3(&support, direction);
        if dot > max_dot {
            max_dot = dot;
            *supporting = support;
            sub_shape = i as i32;
        }
    }
    let id = get_int24_w(supporting) + (sub_shape << 8);
    set_int24_w(supporting, id);
}

/// Search state for the recursive convex list search.
#[derive(Default)]
pub struct SearchState {
    pub depth: i32,
    pub slots: Vec<i32>,
}

/// Recursive convex list search: between the profiler records, the depth
/// rises for the child walk; each child's own search result may select
/// it (the last selection wins); after the depth drops, the selection is
/// stored at the restored depth slot. Returns whether anything was
/// selected.
pub fn convex_list_search_recursive(
    children_of: &dyn Fn(i32) -> Vec<i32>,
    node: i32,
    state: &mut SearchState,
    prof_begin: &mut dyn FnMut(&str),
    prof_end: &mut dyn FnMut(&str),
) -> bool {
    prof_begin("TtrcCxList");
    state.depth += 1;
    let mut selected = -1i32;
    for id in children_of(node) {
        let found = convex_list_search_recursive(children_of, id, state, prof_begin, prof_end);
        if found {
            selected = id;
        }
    }
    state.depth -= 1;
    if selected != -1 {
        let d = state.depth as usize;
        if d >= state.slots.len() {
            state.slots.resize(d + 1, 0);
        }
        state.slots[d] = selected;
    }
    let result = selected != -1;
    prof_end("Et");
    result
}

/// Convex list raycast: between the monitor records, every key's shape
/// is fetched and ray-cast with a child body carrying that key, until the
/// key sequence ends at 0xffffffff.
pub fn convex_list_raycast(
    first_key: &mut dyn FnMut() -> u32,
    next_key: &mut dyn FnMut(u32) -> u32,
    shape_for_key: &mut dyn FnMut(u32) -> usize,
    cast_ray: &mut dyn FnMut(usize, u32),
    monitor_begin: &mut dyn FnMut(&str),
    monitor_end: &mut dyn FnMut(&str),
) {
    monitor_begin("TtrcShpCollect");
    let mut key = first_key();
    while key != 0xffff_ffff {
        let shape = shape_for_key(key);
        cast_ray(shape, key);
        key = next_key(key);
    }
    monitor_end("Et");
}

/// Convex piece raycast: the results level rises, every key whose filter
/// passes (or with no filter) is ray-cast and the LAST hit index is kept,
/// the level falls, and the kept index becomes the result key. Returns
/// whether any hit occurred.
#[allow(clippy::too_many_arguments)]
pub fn convex_piece_raycast(
    keys: &[u32],
    filter_present: bool,
    filter_enabled: &mut dyn FnMut(u32) -> bool,
    get_shape: &mut dyn FnMut(u32) -> usize,
    ray_cast: &mut dyn FnMut(usize) -> bool,
    change_level: &mut dyn FnMut(i32),
    set_key: &mut dyn FnMut(i32),
    timer: &mut dyn FnMut(&str),
) -> bool {
    timer("TtrcConvxPiece");
    change_level(1);
    let mut hit_index = -1i32;
    for (i, key) in keys.iter().enumerate() {
        if !filter_present || filter_enabled(*key) {
            let child = get_shape(*key);
            if ray_cast(child) {
                hit_index = i as i32;
            }
        }
    }
    change_level(-1);
    if hit_index != -1 {
        set_key(hit_index);
    }
    timer("Et");
    hit_index != -1
}

/// Convex piece support vertex: the best support (strictly greater dot,
/// from the global initial value) is copied out; the vertex id is the
/// support w bits masked with 0xc0ffffff, divided by 16, plus three per
/// item index; the output w finally stores id | 0x3f000000 as bits.
pub fn convex_piece_support_vertex(
    items: &[usize],
    dir: &[f32; 4],
    init_best: f32,
    run_support: &mut dyn FnMut(usize, &[f32; 4]) -> [f32; 4],
    out: &mut [f32; 4],
) {
    let mut best = init_best;
    let mut vertex_id = 0i32;
    for (i, item) in items.iter().enumerate() {
        let support = run_support(*item, dir);
        let dot = dir[0] * support[0] + dir[1] * support[1] + dir[2] * support[2];
        if dot > best {
            best = dot;
            out[0] = support[0];
            out[1] = support[1];
            out[2] = support[2];
            out[3] = support[3];
            vertex_id = ((support[3].to_bits() & 0xc0ff_ffff) as i32) / 16 + (i as i32) * 3;
        }
    }
    out[3] = f32::from_bits((vertex_id as u32) | 0x3f00_0000);
}

/// Collection AABB: starts from the ±float-max corners (w lanes zero),
/// then folds in every child's AABB by component min/max over all four
/// lanes.
pub fn collection_aabb(
    keys: &[i32],
    get_shape: &mut dyn FnMut(i32) -> usize,
    child_aabb: &mut dyn FnMut(usize) -> ([f32; 4], [f32; 4]),
    out: &mut ([f32; 4], [f32; 4]),
) {
    out.0 = [3.40282e38, 3.40282e38, 3.40282e38, 0.0];
    out.1 = [-3.40282e38, -3.40282e38, -3.40282e38, 0.0];
    for key in keys {
        let child = get_shape(*key);
        let (mn, mx) = child_aabb(child);
        for k in 0..4 {
            out.0[k] = out.0[k].min(mn[k]);
            out.1[k] = out.1[k].max(mx[k]);
        }
    }
}

/// Piece shape AABB: starts from the ±float-max corners in ALL lanes,
/// folds in the transformed vertices, then expands by sphere radius +
/// tolerance on every lane.
pub fn piece_shape_aabb(
    vertices: &[[f32; 4]],
    transform: &dyn Fn(&[f32; 4]) -> [f32; 4],
    sphere_radius: f32,
    tolerance: f32,
    out: &mut ([f32; 4], [f32; 4]),
) {
    out.0 = [3.40282e38; 4];
    out.1 = [-3.40282e38; 4];
    for v in vertices {
        let world = transform(v);
        for k in 0..4 {
            out.0[k] = out.0[k].min(world[k]);
            out.1[k] = out.1[k].max(world[k]);
        }
    }
    let radius = sphere_radius + tolerance;
    for k in 0..4 {
        out.0[k] -= radius;
        out.1[k] += radius;
    }
}

/// UV data counts and strides for the four sections.
#[derive(Default)]
pub struct UvData {
    pub counts: [u32; 4],
    pub strides: [u32; 4],
}

/// UV data load: after the base load, each of the four sections (U
/// offset, V offset, U tiling, V tiling) reads its count and, when
/// nonzero, its stride followed by the table-driven key read for that
/// stride.
pub fn uv_data_load(
    data: &mut UvData,
    load_base: &mut dyn FnMut(),
    read_u32: &mut dyn FnMut() -> u32,
    read_keys: &mut dyn FnMut(u32, u32),
) {
    load_base();
    for section in 0..4 {
        let count = read_u32();
        data.counts[section] = count;
        if count > 0 {
            let stride = read_u32();
            data.strides[section] = stride;
            read_keys(stride, count);
        }
    }
}

/// Multisphere raycast: sphere hits are gathered; each produced output
/// has its normal rotated by the motion transform's columns (w zeroed)
/// and is collected; the consumed hit is swap-removed from the fractions
/// and indices arrays until none remain.
pub fn multisphere_raycast(
    rotation_cols: &[[f32; 4]; 3],
    collect_hits: &mut dyn FnMut() -> (i32, [f32; 8], [i32; 8]),
    next_output: &mut dyn FnMut(&[f32; 8], &[i32; 8], i32) -> ([f32; 4], i32),
    collect: &mut dyn FnMut(&[f32; 4]),
) {
    let (mut hits, mut fractions, mut indices) = collect_hits();
    if hits == 0 {
        return;
    }
    loop {
        let (normal, i) = next_output(&fractions, &indices, hits);
        let (x, y, z) = (normal[0], normal[1], normal[2]);
        let rotated = [
            rotation_cols[0][0] * x + rotation_cols[1][0] * y + rotation_cols[2][0] * z,
            rotation_cols[0][1] * x + rotation_cols[1][1] * y + rotation_cols[2][1] * z,
            rotation_cols[0][2] * x + rotation_cols[1][2] * y + rotation_cols[2][2] * z,
            0.0,
        ];
        collect(&rotated);
        hits -= 1;
        fractions[i as usize] = fractions[hits as usize];
        indices[i as usize] = indices[hits as usize];
        if hits == 0 {
            break;
        }
    }
}

/// One storage mesh subpart's base pointers and type bytes.
#[derive(Clone, Copy, Default)]
pub struct Subpart {
    pub material_index_base: usize,
    pub material_data_base: usize,
    pub vertex_base: usize,
    pub index_base: usize,
    pub index_striding_type: u8,
    pub material_index_type: i32,
}

/// One subpart storage's array bases.
#[derive(Clone, Copy, Default)]
pub struct SubpartStorage {
    pub vertices: usize,
    pub indices16: usize,
    pub indices32: usize,
    pub material_indices8: usize,
    pub material_indices16: usize,
    pub materials: usize,
}

/// Storage mesh finishing: when finishing, each subpart's bases are
/// wired from its storage — with the original's crossed naming kept as
/// written (the material index base receives the vertices base, the
/// material data base the index array chosen by the striding type, the
/// vertex base the material index array chosen by the index type, and
/// the index base the materials base).
pub fn storage_mesh_finishing(
    finishing: bool,
    subparts: &mut [Subpart],
    storages: &[SubpartStorage],
) {
    if finishing {
        for (i, part) in subparts.iter_mut().enumerate() {
            let storage = &storages[i];
            part.material_index_base = storage.vertices;
            if part.index_striding_type == 1 {
                part.material_data_base = storage.indices16;
            } else {
                part.material_data_base = storage.indices32;
            }
            if part.material_index_type == 1 {
                part.vertex_base = storage.material_indices8;
            } else {
                part.vertex_base = storage.material_indices16;
            }
            part.index_base = storage.materials;
        }
    }
}

/// Array assignment for integer arrays: the base assignment runs first;
/// when the capacity is short, a non-local buffer is returned and a new
/// one allocated at the source's byte size (the capacity state becomes
/// the element count, dropping the local flag, as written); the elements
/// are then copied.
#[allow(clippy::too_many_arguments)]
pub fn array_assign_ints(
    dest_count: &mut i32,
    dest_cap_state: &mut i32,
    dest: &mut Vec<i32>,
    source: &[i32],
    base_assign: &mut dyn FnMut(),
    return_memory: &mut dyn FnMut(usize),
    allocate: &mut dyn FnMut(i32) -> Vec<i32>,
) {
    base_assign();
    let capacity = *dest_cap_state & 0x3fff_ffff;
    if capacity < source.len() as i32 {
        if *dest_cap_state & i32::MIN == 0 {
            return_memory(capacity as usize * 4);
        }
        let bytes = source.len() as i32 * 4;
        *dest = allocate(bytes);
        *dest_cap_state = bytes / 4;
    }
    *dest_count = source.len() as i32;
    let n = source.len();
    dest[..n].copy_from_slice(source);
}

/// Shape type registration: the eighteen (type, agent class) pairs are
/// registered in the original's exact order.
pub fn shape_type_registration(register: &mut dyn FnMut(i32, i32)) {
    register(2, 1);
    register(4, 1);
    register(5, 1);
    register(6, 1);
    register(3, 1);
    register(7, 1);
    register(0xc, 1);
    register(0xd, 1);
    register(0x13, 1);
    register(0x16, 8);
    register(0xa, 8);
    register(0xf, 8);
    register(0x1e, 8);
    register(0x1f, 8);
    register(0xb, 9);
    register(1, 0x19);
    register(0x1b, 0x18);
    register(0xe, 0x18);
}

/// One multi-ray.
#[derive(Clone, Copy, Default)]
pub struct Ray {
    pub start: [f32; 4],
    pub end: [f32; 4],
}

/// Multi-ray shape construction: each ray copies from the input; its
/// start w becomes the ray length; the direction is normalized with the
/// reciprocal square root Newton refinement (zero length gives a zero
/// direction, via the andnot mask); the end advances along the direction
/// by the ray radius.
pub fn multiray_shape_construct(rays_in: &[Ray], ray_radius: f32, out: &mut Vec<Ray>) {
    out.clear();
    for src in rays_in {
        let mut ray = *src;
        let mut vec = sub4(&ray.end, &ray.start);
        let len = dot3(&vec, &vec).sqrt();
        ray.start[3] = len;
        let len2 = dot3(&vec, &vec);
        let e = 1.0 / len2.sqrt();
        let mut r = (0.5 * e) * (3.0 - (len2 * e) * e);
        if len2 == 0.0 {
            r = 0.0;
        }
        vec = mul4(&[r; 4], &vec);
        ray.end = add4(&mul4(&vec, &[ray_radius; 4]), &ray.end);
        out.push(ray);
    }
}

/// Multi-ray AABB: the world rays are produced by the transform seam;
/// the bounds start at the two global constants (passed in) and fold in
/// each ray's end then start; the temporary array is cleared at the end.
pub fn multiray_aabb(
    rays: &[Ray],
    bound_a: f32,
    bound_b: f32,
    transform_points: &mut dyn FnMut(&[Ray]) -> Vec<Ray>,
    clear: &mut dyn FnMut(),
    out: &mut ([f32; 4], [f32; 4]),
) {
    let world = transform_points(rays);
    let mut mn = [bound_a; 4];
    let mut mx = [bound_b; 4];
    for ray in &world {
        for k in 0..4 {
            mn[k] = mn[k].min(ray.end[k]);
            mx[k] = mx[k].max(ray.end[k]);
        }
        for k in 0..4 {
            mn[k] = mn[k].min(ray.start[k]);
            mx[k] = mx[k].max(ray.start[k]);
        }
    }
    out.0 = mn;
    out.1 = mx;
    clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quicksort_sorts() {
        let mut a = [5i32, 2, 9, 1, 7, 3];
        quicksort_items(&mut a, 0, 5, &mut |x, y| x < y);
        assert_eq!(a, [1, 2, 3, 5, 7, 9]);
    }

    #[test]
    fn filter_remove_found() {
        let mut v = vec![10usize, 20, 30];
        let mut released = 0usize;
        filter_list_remove(&mut v, 20, &mut |f| released = f);
        assert_eq!(v, vec![10, 30]);
        assert_eq!(released, 20);
    }

    #[test]
    fn multiray_unit_ray() {
        let rays = [Ray {
            start: [0.0, 0.0, 0.0, 0.0],
            end: [2.0, 0.0, 0.0, 0.0],
        }];
        let mut out = Vec::new();
        multiray_shape_construct(&rays, 0.5, &mut out);
        assert_eq!(out[0].start[3], 2.0);
        assert!((out[0].end[0] - 2.5).abs() < 1e-5);
    }

    #[test]
    fn rgb_pack() {
        let fmt = PackedFormat {
            right_shift: [3, 2, 0, 3],
            left_shift: [11, 5, 0, 0],
            mask: [0xf800, 0x07e0, 0, 0x001f],
        };
        let src = [255u8, 0, 0, 9, 9];
        let mut dest = [0u16; 1];
        rgb_to_packed16_convert(1, 1, &src, &mut dest, &fmt);
        assert_eq!(dest[0], 0xf800);
    }
}
