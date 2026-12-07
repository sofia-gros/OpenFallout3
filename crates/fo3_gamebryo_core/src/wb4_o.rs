//! WB4 core bundle, part O: the tridiagonal eigensolver, the two
//! particle quad emitters, and the liquid action update.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters.

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Tridiagonal eigensolver (QL with shifts, 32 iterations): each
/// iteration first tests the first subdiagonal for negligibility —
/// negligible zeroes it and tests the second: negligible zeroes it
/// and returns true; otherwise the closed-form 2x2 rotation for the
/// (1,2) block applies and returns true. The second subdiagonal is
/// tested symmetrically for the (0,1) block. Otherwise the implicit
/// shift rotation chain runs (first rotation from the Wilkinson
/// shift, the second from the updated entries) and the loop
/// continues; exhausting 32 iterations returns false.
pub fn eigen_tridiagonal_solve(
    matrix: &mut [[f32; 3]; 3],
    diagonal: &mut [f32; 3],
    subdiagonal: &mut [f32; 2],
) -> bool {
    for _ in 0..32 {
        let mut sum = diagonal[0].abs() + diagonal[1].abs();
        if subdiagonal[0].abs() + sum == sum {
            subdiagonal[0] = 0.0;
            sum = diagonal[1].abs() + diagonal[2].abs();
            if subdiagonal[1].abs() + sum == sum {
                subdiagonal[1] = 0.0;
                return true;
            }
            let s = diagonal[2] + diagonal[1];
            let difference = diagonal[1] - diagonal[2];
            let discriminant = (difference * difference + 4.0 * subdiagonal[1] * subdiagonal[1]).sqrt();
            let low = 0.5 * (s - discriminant);
            let high = 0.5 * (s + discriminant);
            let (mut cosine, mut sine) = if difference >= 0.0 {
                (subdiagonal[1], diagonal[1] - low)
            } else {
                (diagonal[2] - low, subdiagonal[1])
            };
            let scratch_inv = 1.0 / (cosine * cosine + sine * sine).sqrt();
            cosine *= scratch_inv;
            sine *= scratch_inv;
            for row in matrix.iter_mut() {
                let scratch = row[2];
                row[2] = sine * row[1] + cosine * scratch;
                row[1] = cosine * row[1] - sine * scratch;
            }
            diagonal[1] = low;
            diagonal[2] = high;
            subdiagonal[1] = 0.0;
            return true;
        }
        sum = diagonal[1].abs() + diagonal[2].abs();
        if subdiagonal[1].abs() + sum == sum {
            subdiagonal[1] = 0.0;
            sum = diagonal[0].abs() + diagonal[1].abs();
            if subdiagonal[0].abs() + sum == sum {
                subdiagonal[0] = 0.0;
                return true;
            }
            let s = diagonal[0] + diagonal[1];
            let difference = diagonal[0] - diagonal[1];
            let discriminant = (difference * difference + 4.0 * subdiagonal[0] * subdiagonal[0]).sqrt();
            let low = 0.5 * (s - discriminant);
            let high = 0.5 * (s + discriminant);
            let (mut cosine, mut sine) = if difference >= 0.0 {
                (subdiagonal[0], diagonal[0] - low)
            } else {
                (diagonal[1] - low, subdiagonal[0])
            };
            let scratch_inv = 1.0 / (cosine * cosine + sine * sine).sqrt();
            cosine *= scratch_inv;
            sine *= scratch_inv;
            for row in matrix.iter_mut() {
                let scratch = row[1];
                row[1] = sine * row[0] + cosine * scratch;
                row[0] = cosine * row[0] - sine * scratch;
            }
            diagonal[0] = low;
            diagonal[1] = high;
            subdiagonal[0] = 0.0;
            return true;
        }
        let mut ratio = (diagonal[1] - diagonal[0]) / (2.0 * subdiagonal[0]);
        let mut root = (ratio * ratio + 1.0).sqrt();
        let mut off = subdiagonal[1];
        let mut shifted = diagonal[2] - diagonal[0];
        if ratio >= 0.0 {
            shifted += subdiagonal[0] / (ratio + root);
        } else {
            shifted += subdiagonal[0] / (ratio - root);
        }
        let (mut sine, mut cosine);
        if off.abs() >= shifted.abs() {
            ratio = shifted / off;
            sine = 1.0 / (ratio * ratio + 1.0).sqrt();
            cosine = ratio * sine;
        } else {
            ratio = off / shifted;
            cosine = 1.0 / (ratio * ratio + 1.0).sqrt();
            sine = ratio * cosine;
        }
        for row in matrix.iter_mut() {
            let scratch = row[2];
            row[2] = sine * row[1] + cosine * scratch;
            row[1] = cosine * row[1] - sine * scratch;
        }
        let mut update = (diagonal[1] - diagonal[2]) * sine + 2.0 * subdiagonal[1] * cosine;
        let coupled = cosine * subdiagonal[0];
        off = sine * subdiagonal[0];
        shifted = cosine * update - subdiagonal[1];
        update *= sine;
        if off.abs() >= shifted.abs() {
            ratio = shifted / off;
            root = (ratio * ratio + 1.0).sqrt();
            subdiagonal[1] = off * root;
            sine = 1.0 / root;
            cosine = ratio * sine;
        } else {
            ratio = off / shifted;
            root = (ratio * ratio + 1.0).sqrt();
            subdiagonal[1] = shifted * root;
            cosine = 1.0 / root;
            sine = ratio * cosine;
        }
        for row in matrix.iter_mut() {
            let scratch = row[1];
            row[1] = sine * row[0] + cosine * scratch;
            row[0] = cosine * row[0] - sine * scratch;
        }
        let middle = diagonal[1] - update;
        diagonal[2] += update;
        let mut update2 = (diagonal[0] - middle) * sine + 2.0 * coupled * cosine;
        subdiagonal[0] = cosine * update2 - coupled;
        update2 *= sine;
        diagonal[1] = middle + update2;
        diagonal[0] -= update2;
    }
    false
}

/// A particle quad vertex record.
#[derive(Clone, Copy, Default)]
pub struct QuadVertex {
    pub pos: [f32; 3],
    pub color: u32,
    pub normal: [f32; 3],
    pub u: f32,
    pub v: f32,
    pub sub_texture: f32,
}

fn pack_color(c: [f32; 4]) -> u32 {
    let a = (c[3] * 255.0) as i32 as u32;
    let r = (c[0] * 255.0) as i32 as u32;
    let g = (c[1] * 255.0) as i32 as u32;
    let b = (c[2] * 255.0) as i32 as u32;
    (a << 24) | (r << 16) | (g << 8) | b
}

/// Billboard particle quads (console renderer form): the normal is
/// right cross up. With angles, each particle's offsets come from
/// the sin/cos of its angle times the width*height scale
/// ((sin+cos) and (cos−sin) combinations); without angles the sum
/// and difference of up and right are used. Colors pack per channel
/// (or white when absent). The four corners emit in the order
/// center−A (0,1), center−B (1,1), center+A (1,0), center+B (0,0).
pub fn particle_quads_emit(
    right: [f32; 3],
    up: [f32; 3],
    centers: &[[f32; 3]],
    colors: Option<&[[f32; 4]]>,
    widths: &[f32],
    heights: &[f32],
    angles: Option<&[f32]>,
    sin_cos: &dyn Fn(f32) -> (f32, f32),
    out: &mut Vec<QuadVertex>,
) {
    let normal = cross3(right, up);
    let count = centers.len();
    match angles {
        Some(angles) => {
            for i in 0..count {
                let color = colors.map_or(0xffff_ffff, |c| pack_color(c[i]));
                let scale = widths[i] * heights[i];
                let (sin, cos) = sin_cos(angles[i]);
                let fa = (sin + cos) * scale;
                let fb = (cos - sin) * scale;
                let ka = [
                    right[0] * fa + up[0] * fb,
                    right[1] * fa + up[1] * fb,
                    right[2] * fa + up[2] * fb,
                ];
                let kb = [
                    right[0] * -fb + up[0] * fa,
                    right[1] * -fb + up[1] * fa,
                    right[2] * -fb + up[2] * fa,
                ];
                emit_quad(out, centers[i], ka, kb, normal, color, 0.0);
            }
        }
        None => {
            let diff = [up[0] - right[0], up[1] - right[1], up[2] - right[2]];
            let sum = [up[0] + right[0], up[1] + right[1], up[2] + right[2]];
            for i in 0..count {
                let color = colors.map_or(0xffff_ffff, |c| pack_color(c[i]));
                let scale = widths[i] * heights[i];
                let ka = [sum[0] * scale, sum[1] * scale, sum[2] * scale];
                let kb = [diff[0] * scale, diff[1] * scale, diff[2] * scale];
                emit_quad(out, centers[i], ka, kb, normal, color, 0.0);
            }
        }
    }
}

fn emit_quad(
    out: &mut Vec<QuadVertex>,
    center: [f32; 3],
    ka: [f32; 3],
    kb: [f32; 3],
    normal: [f32; 3],
    color: u32,
    sub_texture: f32,
) {
    let corners = [
        ([center[0] - ka[0], center[1] - ka[1], center[2] - ka[2]], 0.0, 1.0),
        ([center[0] - kb[0], center[1] - kb[1], center[2] - kb[2]], 1.0, 1.0),
        ([center[0] + ka[0], center[1] + ka[1], center[2] + ka[2]], 1.0, 0.0),
        ([center[0] + kb[0], center[1] + kb[1], center[2] + kb[2]], 0.0, 0.0),
    ];
    for (pos, u, v) in corners {
        out.push(QuadVertex {
            pos,
            color,
            normal,
            u,
            v,
            sub_texture,
        });
    }
}

/// Particle renderer quads (with sub-textures): the normal is
/// computed component-wise from U and V (note the operand order in
/// the original: x = Vz*Uy − Vy*Uz, y = Uz*Vx − Ux*Vz, z = Vy*Ux −
/// Vx*Uy). With rotation angles the radius (size*scale) combines
/// with (cos+sin) and (cos−sin); without, the radius scales V+U and
/// V−U. Each vertex also carries the sub-texture index as a float.
pub fn particle_renderer_quads(
    u_axis: [f32; 3],
    v_axis: [f32; 3],
    positions: &[[f32; 3]],
    colors: Option<&[[f32; 4]]>,
    sizes: &[f32],
    scales: &[f32],
    angles: Option<&[f32]>,
    sub_textures: &[u8],
    sin_cos: &dyn Fn(f32) -> (f32, f32),
    out: &mut Vec<QuadVertex>,
) {
    let normal = [
        v_axis[2] * u_axis[1] - v_axis[1] * u_axis[2],
        u_axis[2] * v_axis[0] - u_axis[0] * v_axis[2],
        v_axis[1] * u_axis[0] - v_axis[0] * u_axis[1],
    ];
    let count = positions.len();
    match angles {
        Some(angles) => {
            for i in 0..count {
                let color = colors.map_or(0xffff_ffff, |c| pack_color(c[i]));
                let radius = sizes[i] * scales[i];
                let (s, c) = sin_cos(angles[i]);
                let cps = (c + s) * radius;
                let cms = (c - s) * radius;
                let ka = [
                    cps * u_axis[0] + cms * v_axis[0],
                    cps * u_axis[1] + cms * v_axis[1],
                    cps * u_axis[2] + cms * v_axis[2],
                ];
                let kb = [
                    -cms * u_axis[0] + cps * v_axis[0],
                    -cms * u_axis[1] + cps * v_axis[1],
                    -cms * u_axis[2] + cps * v_axis[2],
                ];
                emit_quad(out, positions[i], ka, kb, normal, color, sub_textures[i] as f32);
            }
        }
        None => {
            let v_minus_u = [v_axis[0] - u_axis[0], v_axis[1] - u_axis[1], v_axis[2] - u_axis[2]];
            let v_plus_u = [v_axis[0] + u_axis[0], v_axis[1] + u_axis[1], v_axis[2] + u_axis[2]];
            for i in 0..count {
                let color = colors.map_or(0xffff_ffff, |c| pack_color(c[i]));
                let radius = sizes[i] * scales[i];
                let ka = [radius * v_plus_u[0], radius * v_plus_u[1], radius * v_plus_u[2]];
                let kb = [radius * v_minus_u[0], radius * v_minus_u[1], radius * v_minus_u[2]];
                emit_quad(out, positions[i], ka, kb, normal, color, sub_textures[i] as f32);
            }
        }
    }
}

/// Liquid action update: without a link or body the pending flag
/// just clears. The setup runs when no target exists and another
/// owner's nested link is found. Contact constraints of type 11
/// with flag classes 1 or 13 supply a contact whose normal (below
/// 0.5 z) repositions and zeroes the velocity. A displaced position
/// builds the spring force (unit direction times the field scale,
/// projected on the normal), with the wet damping; otherwise the
/// dry damping. The velocity decays by exp(−damping·delta), gravity
/// adds when flagged, and the velocity writes back. Neighbor bodies
/// within the doubled radius push apart (the ratio clamped to
/// [−0.5, 1]); a target adds its rotated impulse push (impulse
/// decaying by 0.89999997615814209). The force scales into the owner
/// and the world is notified when the force is non-zero.
#[allow(clippy::too_many_arguments)]
pub fn liquid_action_update(
    delta: f32,
    has_body: bool,
    position: [f32; 3],
    body_position: [f32; 3],
    contact_normal: Option<[f32; 3]>,
    contact_position: [f32; 3],
    velocity_in: [f32; 4],
    spring_scale: f32,
    damping_wet: f32,
    damping_dry: f32,
    gravity_consts: (f32, f32),
    neighbors: &[([f32; 3], f32)],
    radius: f32,
    strength: f32,
    ratio_consts: (f32, f32, f32),
    target_push: Option<([f32; 3], f32)>,
    force_scale: f32,
    zero_vec: [f32; 3],
    impulse: &mut f32,
    force_out: &mut [f32; 4],
    velocity_out: &mut [f32; 4],
    pending: &mut i32,
) {
    let mut force = zero_vec;
    let mut normal = [0.0f32; 3];
    let mut has_normal = false;
    let mut gravity = false;
    let mut velocity = velocity_in;
    let mut pos = position;
    if has_body {
        if let Some(n) = contact_normal {
            if n[2] < 0.5 {
                pos = contact_position;
                normal = n;
                velocity = [0.0; 4];
            }
        }
        let damping;
        if pos != zero_vec {
            let difference = [
                pos[0] - body_position[0],
                pos[1] - body_position[1],
                pos[2] - body_position[2],
            ];
            gravity = true;
            has_normal = true;
            let squared = difference[0] * difference[0]
                + difference[1] * difference[1]
                + difference[2] * difference[2];
            let distance = squared.sqrt();
            if distance > 0.0 {
                let inverse = 1.0 / distance;
                let unit = [
                    difference[0] * inverse,
                    difference[1] * inverse,
                    difference[2] * inverse,
                ];
                let scaled = [
                    unit[0] * spring_scale,
                    unit[1] * spring_scale,
                    unit[2] * spring_scale,
                ];
                let dot = normal[0] * scaled[0] + normal[1] * scaled[1] + normal[2] * scaled[2];
                force = [
                    normal[0] * dot + force[0],
                    normal[1] * dot + force[1],
                    normal[2] * dot + force[2],
                ];
            }
            damping = damping_wet;
        } else {
            damping = damping_dry;
        }
        let decay = ((damping * -1.0 * delta) as f64).exp() as f32;
        for k in 0..4 {
            velocity[k] *= decay;
        }
        if gravity {
            velocity[2] += -delta * gravity_consts.0 * gravity_consts.1;
        }
        *velocity_out = velocity;
        for (other_pos, _other_radius) in neighbors {
            let scaled_other = [
                other_pos[0] * ratio_consts.2,
                other_pos[1] * ratio_consts.2,
                other_pos[2] * ratio_consts.2,
            ];
            let difference = [
                body_position[0] - scaled_other[0],
                body_position[1] - scaled_other[1],
                body_position[2] - scaled_other[2],
            ];
            let distance = (difference[0] * difference[0]
                + difference[1] * difference[1]
                + difference[2] * difference[2])
                .sqrt();
            if distance > 0.0 && radius + radius > distance {
                let ratio = (radius - distance) / (ratio_consts.0 * radius);
                let hi = if ratio > ratio_consts.1 { 1.0 } else { ratio };
                let lo = if hi < -0.5 { -0.5 } else { hi };
                let mut push = [
                    difference[0] * lo * strength,
                    difference[1] * lo * strength,
                    difference[2] * lo * strength,
                ];
                if has_normal {
                    let dot = normal[0] * push[0] + normal[1] * push[1] + normal[2] * push[2];
                    push = [
                        push[0] - normal[0] * dot,
                        push[1] - normal[1] * dot,
                        push[2] - normal[2] * dot,
                    ];
                }
                force = [force[0] + push[0], force[1] + push[1], force[2] + push[2]];
            }
        }
        if let Some((rotated, _)) = target_push {
            let neg = -*impulse;
            let push = [rotated[0] * neg, rotated[1] * neg, rotated[2] * neg];
            *impulse *= 0.89999997615814209;
            force = [force[0] + push[0], force[1] + push[1], force[2] + push[2]];
        }
        *force_out = [
            force[0] * force_scale,
            force[1] * force_scale,
            force[2] * force_scale,
            force_out[3],
        ];
    }
    *pending = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eigen_diagonal() {
        let mut m = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut d = [1.0, 2.0, 3.0];
        let mut s = [0.0, 0.0];
        assert!(eigen_tridiagonal_solve(&mut m, &mut d, &mut s));
    }

    #[test]
    fn quads_emit_four() {
        let mut out = Vec::new();
        particle_quads_emit(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            &[[0.0; 3]],
            None,
            &[1.0],
            &[1.0],
            None,
            &|a| a.sin_cos(),
            &mut out,
        );
        assert_eq!(out.len(), 4);
    }
}
