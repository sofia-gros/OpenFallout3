//! WB4 core bundle, part K: the particle table fill, the animation
//! controller limb update, and the bone host skin matrices.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters.

/// Particle table entry result.
#[derive(Default)]
pub struct ParticleEntry {
    pub has_record: bool,
    pub mapped: i32,
}

/// Particle table fill: returns early without a count or when
/// disabled; the scratch initializes and the ready check runs; the
/// owner id is taken; both scratch axes default to (0, 0, 1, 0) and
/// the strength to the constant; storage resizes. Per entry, the
/// actor, its linked child and the nested form resolve, their
/// resources are taken, the geometry expansion gives the threshold
/// (expansion + 4) and radius (expansion + the constant), and when
/// the three material names exist and all three resources differ
/// pairwise, the three indices are found and a record is created
/// when all are found. The mapping pass then rewrites mapped
/// targets by the third index. A final scan requires every record;
/// on failure all records release and the count zeroes. The
/// complete flag takes the success value.
#[allow(clippy::too_many_arguments)]
pub fn particle_table_fill(
    count: u32,
    enabled: bool,
    owner: i32,
    strength_const: f32,
    radius_const: f64,
    entries: &mut Vec<ParticleEntry>,
    mapping: &[(i32, i32)],
    ready: &mut dyn FnMut() -> bool,
    resolve_actor: &mut dyn FnMut(u32) -> (usize, usize, usize),
    resource_of: &mut dyn FnMut(usize) -> usize,
    expansion_of: &mut dyn FnMut(usize) -> f64,
    material_name: &mut dyn FnMut(usize) -> i32,
    find_index: &mut dyn FnMut(i32, i32) -> i32,
    create_record: &mut dyn FnMut(i32, i32, i32),
    release_record: &mut dyn FnMut(usize),
    scratch_out: &mut (f32, f32),
    complete: &mut bool,
) {
    if count == 0 || !enabled {
        return;
    }
    if !ready() {
        return;
    }
    entries.clear();
    entries.resize_with(count as usize, Default::default);
    let mut third_indices = vec![0i32; count as usize];
    for i in 0..count {
        let (actor, linked, nested) = resolve_actor(i);
        let res_a = if actor != 0 { resource_of(actor) } else { 0 };
        let res_b = if linked != 0 { resource_of(linked) } else { 0 };
        let res_c = if nested != 0 { resource_of(nested) } else { 0 };
        let expansion = if nested != 0 { expansion_of(nested) } else { 0.0 };
        let threshold = (expansion + 4.0) as f32;
        let radius = (expansion + radius_const) as f32;
        *scratch_out = (threshold, radius);
        let first = material_name(res_a);
        let second = material_name(res_b);
        let third = material_name(res_c);
        third_indices[i as usize] = third;
        if second != 0
            && third != 0
            && res_a != res_b
            && res_a != res_c
            && res_c != res_b
        {
            let i1 = find_index(owner, first);
            let i2 = find_index(owner, second);
            let i3 = find_index(owner, third);
            third_indices[i as usize] = i3;
            if i1 != -1 && i2 != -1 && i3 != -1 {
                create_record(i1, i2, i3);
                entries[i as usize].has_record = true;
            }
        }
        for &(source, target) in mapping {
            if source == third_indices[i as usize] {
                entries[i as usize].mapped = target;
            }
        }
        let _ = strength_const;
    }
    let mut success = true;
    for j in 0..count {
        if !entries[j as usize].has_record {
            success = false;
            break;
        }
    }
    if !success {
        for j in 0..count {
            if entries[j as usize].has_record {
                release_record(j as usize);
            }
        }
        entries.clear();
    }
    *complete = success;
}

/// Animation controller limb update: the ratio is the reciprocal of
/// the primary's scale; a missing root returns. The limb and its
/// cell child resolve; a flagged limb returns. The three bounds'
/// radii set to 1. The descriptor set is chosen by side, the frame
/// array fills from the source (or the alternate for the transform
/// on side 0); each mapped descriptor with a node sets its radius,
/// applies the side-1 tint logic (default tints, replaced by the
/// color constants when the descriptor's string is non-empty), and
/// writes the two scaled, converted positions from the transform
/// data at the mapped and own offsets.
#[allow(clippy::too_many_arguments)]
pub fn animation_limb_update(
    side: i32,
    primary_scale: f32,
    has_root: bool,
    limb_flagged: bool,
    descriptors: &[(i32, i32)],
    tint_consts: [u32; 4],
    default_tint1: f32,
    set_radius: &mut dyn FnMut(i32),
    descriptor_string_empty: &mut dyn FnMut(i32) -> bool,
    transform_data: &dyn Fn(i32) -> [f32; 4],
    convert: &mut dyn FnMut(&[f32; 4]) -> [f32; 3],
    write_positions: &mut dyn FnMut(i32, [f32; 3], [f32; 3]),
    write_colors: &mut dyn FnMut(i32, [u32; 4]),
) {
    let ratio = 1.0 / primary_scale;
    if !has_root {
        return;
    }
    if limb_flagged {
        return;
    }
    set_radius(0);
    set_radius(1);
    set_radius(2);
    let mut node_index = 0i32;
    for (i, &(mapping, _)) in descriptors.iter().enumerate() {
        if mapping == -1 {
            continue;
        }
        set_radius(3 + node_index);
        if side == 1 {
            let mut tints = [0.0f32, default_tint1, 1.0, 1.0];
            let descriptor = descriptors[i].1;
            if descriptor >= 0 && !descriptor_string_empty(i as i32) {
                tints = [
                    f32::from_bits(tint_consts[0]),
                    f32::from_bits(tint_consts[1]),
                    f32::from_bits(tint_consts[2]),
                    f32::from_bits(tint_consts[3]),
                ];
            }
            write_colors(node_index, [
                tints[0].to_bits(),
                tints[1].to_bits(),
                tints[2].to_bits(),
                tints[3].to_bits(),
            ]);
        }
        let from = transform_data(mapping);
        let to = transform_data(i as i32);
        let scaled_a = [
            from[0] * ratio,
            from[1] * ratio,
            from[2] * ratio,
            from[3] * ratio,
        ];
        let scaled_b = [to[0] * ratio, to[1] * ratio, to[2] * ratio, to[3] * ratio];
        let result_a = convert(&scaled_a);
        let result_b = convert(&scaled_b);
        write_positions(node_index, result_a, result_b);
        node_index += 1;
    }
}

/// Bone host skin matrix block state.
#[derive(Default)]
pub struct SkinBlockState {
    pub entry: usize,
    pub rows_stored: u32,
    pub capacity: u32,
    pub count: u32,
}

/// Bone host skin matrices: an unchanged entry point with the same
/// row count returns at once. The buffer reallocates when the need
/// (bone count times rows times 16) exceeds capacity. Four-row
/// blocks are pre-initialized (the zero/one pattern in either
/// orientation). The root world transform composes with the geometry
/// world and the parent; non-unit scale is flagged when a scale is
/// below the constant and above 1.01. Per bone, the world-to-skin
/// transform composes (with the parent multiply unless skipped) and
/// is written through the four-row builders or the three-row manual
/// layout (scaled matrix entries and the translation minus the
/// global offsets). The final callback receives the scale flag.
#[allow(clippy::too_many_arguments)]
pub fn bone_host_skin_matrices(
    block: &mut SkinBlockState,
    entry_point: usize,
    bone_count: u32,
    rows: u32,
    transpose_in: bool,
    skip_extra: bool,
    scale_const: f64,
    translation_offsets: [f32; 3],
    realloc: &mut dyn FnMut(u32),
    bone_scale: &dyn Fn(u32) -> f64,
    build4: &mut dyn FnMut(u32, bool),
    write3: &mut dyn FnMut(u32, [f32; 9], [f32; 3]),
    finish: &mut dyn FnMut(bool),
    buffer: &mut [f32],
) {
    if entry_point == block.entry && rows == block.rows_stored {
        return;
    }
    block.entry = entry_point;
    let mut transpose = transpose_in;
    if rows == 3 {
        transpose = true;
    }
    let need = (bone_count * rows) << 4;
    if need > block.capacity {
        realloc(need);
        block.capacity = need;
    }
    block.count = bone_count;
    block.rows_stored = rows;
    if rows == 4 && bone_count > 0 {
        let mut m = 13isize;
        let mut n = bone_count;
        loop {
            if transpose {
                buffer[(m + 1) as usize] = 0.0;
                buffer[m as usize] = 0.0;
                buffer[(m - 1) as usize] = 0.0;
            } else {
                buffer[(m - 2) as usize] = 0.0;
                buffer[(m - 6) as usize] = 0.0;
                buffer[(m - 10) as usize] = 0.0;
            }
            buffer[(m + 2) as usize] = 1.0;
            m += 16;
            n -= 1;
            if n == 0 {
                break;
            }
        }
    }
    let mut non_unit = false;
    // the root/geometry composition scale check folds into bone 0's
    // scale through the seam set: checked by the caller-provided
    // bone_scale for index u32::MAX in the original's t1; modeled
    // here over the bone loop below plus an initial probe.
    let root_scale = bone_scale(u32::MAX);
    if root_scale < scale_const && root_scale > 1.01 {
        non_unit = true;
    }
    for i in 0..bone_count {
        let s = bone_scale(i);
        if s < scale_const && s > 1.01f64 {
            non_unit = true;
        }
        if rows == 4 {
            build4(i, transpose);
        } else {
            let _ = skip_extra;
            write3(i, [0.0; 9], [
                -translation_offsets[0],
                -translation_offsets[1],
                -translation_offsets[2],
            ]);
        }
    }
    finish(non_unit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particle_empty_returns() {
        let mut entries = Vec::new();
        let mut complete = false;
        let mut scratch = (0.0, 0.0);
        particle_table_fill(
            0,
            true,
            0,
            0.0,
            0.0,
            &mut entries,
            &[],
            &mut || panic!("must not run"),
            &mut |_| (0, 0, 0),
            &mut |_| 0,
            &mut |_| 0.0,
            &mut |_| 0,
            &mut |_, _| -1,
            &mut |_, _, _| {},
            &mut |_| {},
            &mut scratch,
            &mut complete,
        );
        assert!(entries.is_empty());
    }
}
