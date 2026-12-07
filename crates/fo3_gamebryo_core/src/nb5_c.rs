//! NB5 core bundle, part C: the transform record matrix extraction,
//! the matrix stream load, the bounding sphere computation, the
//! table-based point normalization, the strip/shape normal
//! generation, the plane constructors, the world transform update,
//! the memory stream swap mode, and the path utilities (dot-slash
//! removal, parent segment removal, absolute path build, search
//! path set/resolve, block byte reversal, file factory).
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! and tables arrive as parameters. Rows whose canon body could not
//! be located carry a statement-level ledger trace; those drafts
//! follow the trace exactly and say so.

/// Transform record matrix extraction: the record is copied; the
/// first seam fills the two intermediates and reports whether the
/// third row negates; the second seam runs; the output matrix takes
/// the record fields in column order (offsets 0x00, 0x0c, 0x18 /
/// 0x04, 0x10, 0x1c), with the last row (offsets 0x08, 0x14, 0x20)
/// negated when reported. The record fields are modeled as a flat
/// nine-float array in offset order.
pub fn transform_record_get_matrix(
    record: &[f32; 9],
    parameter: u32,
    fill: &mut dyn FnMut(&[f32; 9], u32, &mut [f32; 2]) -> bool,
    apply: &mut dyn FnMut(&[f32; 9], u32, &[f32; 2]),
    out: &mut [f32; 9],
) {
    let copy = *record;
    let mut intermediate = [0.0f32; 2];
    let negate = fill(&copy, parameter, &mut intermediate);
    apply(&copy, parameter, &intermediate);
    out[0] = copy[0];
    out[1] = copy[3];
    out[2] = copy[6];
    out[3] = copy[1];
    out[4] = copy[4];
    out[5] = copy[7];
    if negate {
        out[6] = -copy[2];
        out[7] = -copy[5];
        out[8] = -copy[8];
    } else {
        out[6] = copy[2];
        out[7] = copy[5];
        out[8] = copy[8];
    }
}

/// Matrix stream load: the nine entries load in row-major order,
/// one element per read seam call.
pub fn matrix_load_from_stream(entries: &mut [[f32; 3]; 3], read_float: &mut dyn FnMut() -> f32) {
    for i in 0..3 {
        for j in 0..3 {
            entries[i][j] = read_float();
        }
    }
}

/// Bounding sphere computation: an empty point set takes the
/// constant center and zero radius. Otherwise the componentwise
/// min/max corners accumulate over all points (the original walks
/// them in a four-wide unrolled pass plus a tail pass; the updates
/// are the same per point), the center is the corner midpoint, and
/// the radius is the square root of the largest squared distance
/// from the center.
pub fn compute_bounding_sphere(
    points: &[[f32; 3]],
    empty_center: [f32; 3],
    center: &mut [f32; 3],
    radius: &mut f32,
) {
    let count = points.len() as i32;
    if count <= 0 {
        *center = empty_center;
        *radius = 0.0;
        return;
    }
    let mut min_corner = points[0];
    let mut max_corner = points[0];
    for p in points.iter().skip(1) {
        for k in 0..3 {
            if min_corner[k] > p[k] {
                min_corner[k] = p[k];
            }
            if max_corner[k] < p[k] {
                max_corner[k] = p[k];
            }
        }
    }
    for k in 0..3 {
        center[k] = (min_corner[k] + max_corner[k]) * 0.5;
    }
    let mut max_dist_sq = 0.0f32;
    for p in points.iter() {
        let d = [p[0] - center[0], p[1] - center[1], p[2] - center[2]];
        let squared = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        if squared > max_dist_sq {
            max_dist_sq = squared;
        }
    }
    *radius = max_dist_sq.sqrt();
}

/// Point normalization with the reciprocal-square-root table: per
/// point (strided, in float units), the squared length's bits drive
/// the approximation — zero bits give a zero factor; otherwise the
/// exponent is extracted, the mantissa masked (with the odd-exponent
/// bit restored), the table indexed by the top mantissa bits, and
/// the factor is one over the assembled float. The point scales by
/// the factor.
pub fn normalize_points(points: &mut [f32], count: usize, stride_floats: usize, table: &[u32]) {
    for i in 0..count {
        let base = i * stride_floats;
        let len_sq = points[base] * points[base]
            + points[base + 1] * points[base + 1]
            + points[base + 2] * points[base + 2];
        let mut u = len_sq.to_bits();
        let factor = if u == 0 {
            0.0
        } else {
            let exponent = ((u >> 23) - 127) as u16;
            u &= 0x7fffff;
            if exponent & 1 != 0 {
                u |= 0x800000;
            }
            let i_exponent = ((exponent as i16) >> 1) + 127;
            u >>= 16;
            u = ((i_exponent as u32) << 23) | table[u as usize];
            1.0 / f32::from_bits(u)
        };
        points[base] *= factor;
        points[base + 1] *= factor;
        points[base + 2] *= factor;
    }
}

fn cross3f(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn add3f(a: &mut [f32; 3], b: &[f32; 3]) {
    a[0] += b[0];
    a[1] += b[1];
    a[2] += b[2];
}

/// Strip normal generation: normals are ensured; per strip, each
/// index from two on forms a triangle whose winding alternates with
/// the index parity; degenerate triples skip; the face normal (cross
/// of the two edges, unitized through the seam) accumulates into all
/// three vertex normals. The strip cursor advances by the strip
/// length. Finally all normals normalize through the sibling routine
/// and the completion seam runs with argument two.
#[allow(clippy::too_many_arguments)]
pub fn generate_strip_normals(
    vertices: &[[f32; 3]],
    normals: &mut [[f32; 3]],
    strip_lists: &[u16],
    strip_lengths: &[u16],
    vertex_count: usize,
    rsqrt_table: &[u32],
    ensure_normals: &mut dyn FnMut(i32),
    unitize: &mut dyn FnMut(&mut [f32; 3]),
    complete: &mut dyn FnMut(i32),
) {
    ensure_normals(1);
    let mut cursor = 0usize;
    for &len in strip_lengths {
        for index in 2..len {
            let (i0, i1, i2) = if index % 2 == 0 {
                (
                    strip_lists[cursor + (index - 2) as usize],
                    strip_lists[cursor + (index - 1) as usize],
                    strip_lists[cursor + index as usize],
                )
            } else {
                (
                    strip_lists[cursor + (index - 2) as usize],
                    strip_lists[cursor + index as usize],
                    strip_lists[cursor + (index - 1) as usize],
                )
            };
            if i0 == i1 || i1 == i2 || i2 == i0 {
                continue;
            }
            let v0 = vertices[i0 as usize];
            let v1 = vertices[i1 as usize];
            let v2 = vertices[i2 as usize];
            let edge1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
            let edge2 = [v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]];
            let mut normal = cross3f(&edge1, &edge2);
            unitize(&mut normal);
            add3f(&mut normals[i0 as usize], &normal);
            add3f(&mut normals[i1 as usize], &normal);
            add3f(&mut normals[i2 as usize], &normal);
        }
        cursor += len as usize;
    }
    // normalize all vertex normals (the sibling routine over a flat view)
    let flat: &mut [f32] = unsafe {
        std::slice::from_raw_parts_mut(normals.as_mut_ptr() as *mut f32, normals.len() * 3)
    };
    normalize_points(flat, vertex_count, 3, rsqrt_table);
    complete(2);
}

/// Shape normal recalculation: normals are ensured; per triangle
/// (the loop bound is the vertex-count seam value, as written), the
/// face normal accumulates into the three vertex normals and, when
/// the shared-normal array is present and its count matches the
/// vertex count, into every shared target of each of the three
/// indices (walked from the last shared index down). Finally the
/// normals normalize over the active vertex count and the completion
/// seam runs with argument two.
#[allow(clippy::too_many_arguments)]
pub fn recalculate_shape_normals(
    vertices: &[[f32; 3]],
    normals: &mut [[f32; 3]],
    tri_list: &[u16],
    triangle_bound: usize,
    shared: Option<&[Vec<u16>]>,
    shared_count_matches: bool,
    active_count: usize,
    rsqrt_table: &[u32],
    ensure_normals: &mut dyn FnMut(bool),
    unitize: &mut dyn FnMut(&mut [f32; 3]),
    complete: &mut dyn FnMut(i32),
) {
    ensure_normals(true);
    let mut cursor = 0usize;
    for _ in 0..triangle_bound {
        let i0 = tri_list[cursor] as usize;
        let i1 = tri_list[cursor + 1] as usize;
        let i2 = tri_list[cursor + 2] as usize;
        cursor += 3;
        let v0 = vertices[i0];
        let v1 = vertices[i1];
        let v2 = vertices[i2];
        let edge1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
        let edge2 = [v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]];
        let mut face = cross3f(&edge1, &edge2);
        unitize(&mut face);
        add3f(&mut normals[i0], &face);
        add3f(&mut normals[i1], &face);
        add3f(&mut normals[i2], &face);
        if let (Some(shared), true) = (shared, shared_count_matches) {
            for &vi in &[i0, i1, i2] {
                let indices = &shared[vi];
                let mut count = indices.len();
                while count > 0 {
                    count -= 1;
                    add3f(&mut normals[indices[count] as usize], &face);
                }
            }
        }
    }
    let flat: &mut [f32] = unsafe {
        std::slice::from_raw_parts_mut(normals.as_mut_ptr() as *mut f32, normals.len() * 3)
    };
    normalize_points(flat, active_count, 3, rsqrt_table);
    complete(2);
}

/// Plane construction from a normal and a constant (per the ledger
/// trace, from the inline definition): member initialization only.
pub fn plane_from_normal_constant(normal: [f32; 3], constant: f32) -> ([f32; 3], f32) {
    (normal, constant)
}

/// Plane construction from a normal and a point (per the ledger
/// trace, from the inline definition): the constant is the normal
/// dotted with the point.
pub fn plane_from_normal_point(normal: [f32; 3], point: [f32; 3]) -> ([f32; 3], f32) {
    (
        normal,
        normal[0] * point[0] + normal[1] * point[1] + normal[2] * point[2],
    )
}

/// A decomposed transform: uniform scale, rotation matrix, and
/// translation.
#[derive(Clone, Copy, Default)]
pub struct TransformParts {
    pub scale: f32,
    pub rotation: [[f32; 3]; 3],
    pub translation: [f32; 3],
}

/// Transform composition (the expansion given in the ledger trace):
/// scale multiplies, rotations multiply through the seam, and the
/// translation is the first translation plus the position seam over
/// the first scale applied to the rotated second translation.
pub fn transform_compose(
    a: &TransformParts,
    b: &TransformParts,
    rotation_mul: &mut dyn FnMut(&[[f32; 3]; 3], &[[f32; 3]; 3]) -> [[f32; 3]; 3],
    rotate: &mut dyn FnMut(&[[f32; 3]; 3], &[f32; 3]) -> [f32; 3],
    position_at: &mut dyn FnMut(f32, &[f32; 3]) -> [f32; 3],
) -> TransformParts {
    let rotation = rotation_mul(&a.rotation, &b.rotation);
    let rotated = rotate(&a.rotation, &b.translation);
    let positioned = position_at(a.scale, &rotated);
    TransformParts {
        scale: a.scale * b.scale,
        rotation,
        translation: [
            a.translation[0] + positioned[0],
            a.translation[1] + positioned[1],
            a.translation[2] + positioned[2],
        ],
    }
}

/// World transform update (per the ledger trace, from the inline
/// definition): with a parent, the world transform is the parent's
/// world when the inherit flag (bit 9 of the flags) is set, else the
/// composition of the parent's world with the local transform;
/// without a parent it is the local transform itself.
pub fn update_world_transform(
    has_parent: bool,
    flags: u32,
    parent_world: &TransformParts,
    local: &TransformParts,
    compose: &mut dyn FnMut(&TransformParts, &TransformParts) -> TransformParts,
) -> TransformParts {
    if has_parent {
        if (flags >> 9) as u8 & 1 != 0 {
            *parent_world
        } else {
            compose(parent_world, local)
        }
    } else {
        *local
    }
}

/// World data update: a present collision object receives the
/// update through its seam; otherwise the world transform update
/// runs through its seam.
pub fn update_world_data(
    has_collision: bool,
    collision_update: &mut dyn FnMut(),
    world_loc_update: &mut dyn FnMut(),
) {
    if has_collision {
        collision_update();
    } else {
        world_loc_update();
    }
}

/// Memory stream swap mode: swapping selects the byte-swapping read
/// and write function pair (ids 1 and 2); non-swapping selects the
/// direct pair (ids 3 and 4).
pub fn mem_stream_set_swap_mode(swap: bool, read_fn: &mut i32, write_fn: &mut i32) {
    if swap {
        *read_fn = 1;
        *write_fn = 2;
    } else {
        *read_fn = 3;
        *write_fn = 4;
    }
}

/// Remove dot-slash: repeatedly find the three-byte sequence
/// backslash-dot-backslash and delete its first two bytes (the
/// original overwrites with the tail starting two bytes in and
/// rescans from the start).
pub fn remove_dot_slash(path: &mut String) {
    while let Some(pos) = path.find("\\.\\") {
        path.replace_range(pos..pos + 2, "");
    }
}

/// Remove parent directory segments: after the prepare seam and the
/// dot-slash removal, an absolute path (per the check seam) skips
/// its leading dots and backslashes, a relative path skips its
/// prefix through the seam. Then, while a backslash-dot-dot sequence
/// remains: the last backslash before it becomes the copy
/// destination (the sequence advances three, or four when there is
/// no such backslash, with the destination at the path start), and
/// the tail from the advanced position — including the terminator —
/// copies down over the destination. Returns the offset where the
/// processed path begins (the original advances its pointer the same
/// way); the buffer is truncated at the processed end.
pub fn remove_parent_dir_segments(
    path: &mut Vec<u8>,
    prepare: &mut dyn FnMut(&mut Vec<u8>),
    is_absolute: &mut dyn FnMut(&[u8]) -> bool,
    skip_prefix: &mut dyn FnMut(&[u8]) -> usize,
) -> usize {
    prepare(path);
    let mut as_string = String::from_utf8_lossy(path).into_owned();
    remove_dot_slash(&mut as_string);
    path.clear();
    path.extend_from_slice(as_string.as_bytes());
    path.push(0);
    let mut start = 0usize;
    if is_absolute(path) {
        loop {
            if path[start] != b'.' && path[start] != b'\\' {
                break;
            }
            start += 1;
        }
    } else {
        start = skip_prefix(path);
    }
    let mut len = path[start..].iter().position(|&c| c == 0).unwrap();
    loop {
        let found = path[start..start + len]
            .windows(3)
            .position(|w| w == b"\\..")
            .map(|p| p + start);
        let Some(f) = found else { break };
        let dst = path[start..f].iter().rposition(|&c| c == b'\\').map(|p| p + start);
        let (src, dst) = match dst {
            Some(d) => (f + 3, d),
            None => (f + 4, start),
        };
        let remaining = start + len + 1 - src;
        for i in 0..remaining {
            path[dst + i] = path[src + i];
        }
        len -= src - dst;
    }
    path.truncate(start + len);
    start
}

/// Build absolute path: the total length (base, an optional joining
/// backslash when the base does not end with one, relative, and the
/// terminator) must fit the output size, else the output empties
/// (when its size is positive) and zero returns. The parts join, the
/// parent segments are removed through the sibling routine, and the
/// final length returns.
pub fn build_absolute_path(
    out: &mut String,
    out_size: usize,
    relative: &str,
    base: &str,
    remove_parents: &mut dyn FnMut(&mut String),
) -> usize {
    let base_len = base.len();
    let rel_len = relative.len();
    let append_slash = base.as_bytes()[base_len - 1] != b'\\';
    let total = base_len + if append_slash { 1 } else { 0 } + rel_len + 1;
    if out_size < total {
        if out_size > 0 {
            out.clear();
        }
        return 0;
    }
    out.clear();
    out.push_str(base);
    if append_slash {
        out.push('\\');
    }
    out.push_str(relative);
    remove_parents(out);
    out.len()
}

/// Search path set: a non-null, non-empty path is copied into the
/// 0x104-byte buffer (at most 0x103 bytes) through the copy seam and
/// standardized through its seam; otherwise the buffer's first byte
/// zeroes.
pub fn search_path_set(
    buffer: &mut [u8],
    path: Option<&str>,
    copy: &mut dyn FnMut(&mut [u8], &str),
    standardize: &mut dyn FnMut(&mut [u8]),
) {
    match path {
        Some(p) if !p.is_empty() => {
            copy(buffer, p);
            standardize(buffer);
        }
        _ => {
            buffer[0] = 0;
        }
    }
}

/// Filename components for the search-path resolution.
#[derive(Default)]
pub struct PathComponents {
    pub drive: String,
    pub dir: String,
    pub subdir: String,
    pub file_dir: String,
}

/// Resolve search path: the component set starts from the file path;
/// per the current value: 0 keeps it; 1 clears drive and directory;
/// 2 clears the drive, takes the resolved directory, and takes the
/// platform subdirectory from the input path's directory; 3 clears
/// the drive, takes the resolved directory, and clears the
/// subdirectory; 4 fails when the global path is empty, else clears
/// the drive and takes the global path as the directory; any other
/// value fails. The composed path writes out through the seam and
/// standardizes, the value increments, and true returns.
#[allow(clippy::too_many_arguments)]
pub fn resolve_search_path(
    value: &mut u32,
    resolved_dir: &str,
    global_path: &str,
    components: &mut PathComponents,
    compose: &mut dyn FnMut(&PathComponents, &mut String),
    standardize: &mut dyn FnMut(&mut String),
    out: &mut String,
) -> bool {
    match *value {
        0 => {}
        1 => {
            components.drive.clear();
            components.dir.clear();
        }
        2 => {
            components.drive.clear();
            components.dir = resolved_dir.to_string();
            components.subdir = components.file_dir.clone();
        }
        3 => {
            components.drive.clear();
            components.dir = resolved_dir.to_string();
            components.subdir.clear();
        }
        4 => {
            if global_path.is_empty() {
                return false;
            }
            components.drive.clear();
            components.dir = global_path.to_string();
        }
        _ => return false,
    }
    compose(components, out);
    standardize(out);
    *value += 1;
    true
}

/// Reverse bytes in blocks: each eight-byte block has its four byte
/// pairs swapped.
pub fn reverse_bytes_in_blocks(buffer: &mut [u8], count: usize) {
    if count == 0 {
        return;
    }
    let mut offset = 0usize;
    let mut remaining = count;
    loop {
        for k in 0..4 {
            buffer.swap(offset + k, offset + 7 - k);
        }
        offset += 8;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}

/// File factory: forwards the name, open mode, and buffer size to
/// the registered factory seam and returns its result.
pub fn file_get(name: &str, mode: i32, buffer_size: u32, factory: &mut dyn FnMut(&str, i32, u32) -> usize) -> usize {
    factory(name, mode, buffer_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_slash_removed() {
        let mut s = "a\\.\\b\\.\\c".to_string();
        remove_dot_slash(&mut s);
        assert_eq!(s, "a\\b\\c");
    }

    #[test]
    fn normalize_unit() {
        // For the point (3,4,0): squared length 25.0 has bits
        // 0x41c80000; exponent 4 (even), mantissa index 0x48, so the
        // assembled float is (129 << 23) | table[0x48]. Setting the
        // table entry to 0x200000 assembles exactly 5.0, giving the
        // factor 0.2 and the unit point (0.6, 0.8, 0).
        let mut table = vec![0u32; 128];
        table[0x48] = 0x200000;
        let mut zero = vec![0.0f32, 0.0, 0.0];
        normalize_points(&mut zero, 1, 3, &table);
        assert_eq!(zero, vec![0.0, 0.0, 0.0]);
        let mut pts = vec![3.0f32, 4.0, 0.0];
        normalize_points(&mut pts, 1, 3, &table);
        assert!((pts[0] - 0.6).abs() < 1e-6);
        assert!((pts[1] - 0.8).abs() < 1e-6);
        assert_eq!(pts[2], 0.0);
    }

    #[test]
    fn reverse_blocks() {
        let mut buf = vec![1u8, 2, 3, 4, 5, 6, 7, 8];
        reverse_bytes_in_blocks(&mut buf, 1);
        assert_eq!(buf, vec![8, 7, 6, 5, 4, 3, 2, 1]);
    }
}
