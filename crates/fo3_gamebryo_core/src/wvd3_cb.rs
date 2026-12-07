// WV-D3 continuation: one recursive routine (0x00726970).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const GET_COLLISION: u32 = 0x0042_4fe0;
pub const FILTER_INFO: u32 = 0x0042_4270;
pub const TYPE_CHECK: u32 = 0x0042_4d20;
pub const WORLD_BLENDABLE: u32 = 0x0072_6810;
pub const BUILD_TRANSFORM: u32 = 0x004e_5e40;
pub const COMBINE_TRANSFORM: u32 = 0x0092_51b0;
pub const OUTPUT_HAS_HIT: u32 = 0x0057_40c0;
pub const GET_WORLD_OBJ: u32 = 0xFFFF_0132;
pub const GET_SHAPE: u32 = 0xFFFF_0133;
pub const GET_SCALE: u32 = 0xFFFF_0134;
pub const GET_TRANSFORM: u32 = 0xFFFF_0135;
pub const CAST_RAY: u32 = 0xFFFF_0136;
pub const AS_NODE: u32 = 0xFFFF_0137;
pub const ARRAY_COUNT: u32 = 0xFFFF_0138;
pub const TYPE_ID_A: i64 = 0x10f2_ee0;
pub const TYPE_ID_B: i64 = 0x10f3_3b4;

/// 0x00726970 - recursive ray cast over a scene graph: with no
/// object, return 0. Take the object's collision (0x00424fe0);
/// when it exists, take its world object and shape (premise
/// getters). When a shape exists and the world filter
/// (0x00424270, queried per use as written) reports layer 8,
/// group not 0x12, group not 0x13 and (not ignoring or group
/// not 1): build the ray from the start point and the end point
/// start + direction * *length (recomputed per visit, as
/// written). When the collision passes the first type check
/// (0x00424d20 with the first premise type id): when the world
/// is not blendable (0x00726810) or the collision scale is 1.0
/// (premise getter), build the transform from the object
/// (0x004e5e40) and, when the world passes the second type
/// check, combine it with the body's local transform
/// (0x009251b0); otherwise take the world's transform
/// (premise getter). When the type check fails, also take the
/// world's transform. Cast the ray through the shape (premise
/// seam; the endpoint transform application and the shape's
/// physics object are inside the seam boundary); when the
/// output reports a hit (0x005740c0), scale *length by the
/// output fraction and mark the hit. Then, when the object is
/// a node (premise getter), recurse into each child (premise
/// child lists) in order and return the first found object.
/// Finally return the object itself when this visit hit, else
/// 0.
#[allow(clippy::too_many_arguments)]
pub fn und_726970(
    seam: Seam,
    heap: &mut Obj,
    objects: &[Obj],
    collisions: &mut [Obj],
    worlds: &mut [Obj],
    shapes: &mut [Obj],
    children: &std::collections::HashMap<i64, Vec<i64>>,
    object: i64,
    start: [f32; 3],
    direction: [f32; 3],
    length: &mut f32,
    ignore: bool,
) -> i64 {
    let mut hit = false;
    if object != 0 {
        let collision = seam_call(seam, GET_COLLISION, &mut { objects[(object - 1) as usize].clone() }, &[]);
        if collision != 0 {
            let world = seam_call(seam, GET_WORLD_OBJ, &mut collisions[(collision - 1) as usize], &[]);
            let shape = if world != 0 {
                seam_call(seam, GET_SHAPE, &mut worlds[(world - 1) as usize], &[])
            } else {
                0
            };
            if shape != 0 {
                let layer = seam_call(seam, FILTER_INFO, &mut worlds[(world - 1) as usize], &[]) >> 32;
                if layer == 8 {
                    let group = seam_call(seam, FILTER_INFO, &mut worlds[(world - 1) as usize], &[]) & 0xffff_ffff;
                    if group != 0x12 {
                        let group = seam_call(seam, FILTER_INFO, &mut worlds[(world - 1) as usize], &[]) & 0xffff_ffff;
                        if group != 0x13 {
                            let group = seam_call(seam, FILTER_INFO, &mut worlds[(world - 1) as usize], &[]) & 0xffff_ffff;
                            if !ignore || group != 1 {
                                let end = [
                                    start[0] + direction[0] * *length,
                                    start[1] + direction[1] * *length,
                                    start[2] + direction[2] * *length,
                                ];
                                if seam_call(seam, TYPE_CHECK, heap, &[TYPE_ID_A, collision]) != 0 {
                                    let scale = f32::from_bits(seam_call(seam, GET_SCALE, &mut collisions[(collision - 1) as usize], &[]) as u32);
                                    if seam_call(seam, WORLD_BLENDABLE, &mut worlds[(world - 1) as usize], &[]) == 0 || scale == 1.0 {
                                        seam_call(seam, BUILD_TRANSFORM, heap, &[object]);
                                        if seam_call(seam, TYPE_CHECK, heap, &[TYPE_ID_B, world]) != 0 {
                                            seam_call(seam, COMBINE_TRANSFORM, heap, &[world]);
                                        }
                                    } else {
                                        seam_call(seam, GET_TRANSFORM, &mut worlds[(world - 1) as usize], &[]);
                                    }
                                } else {
                                    seam_call(seam, GET_TRANSFORM, &mut worlds[(world - 1) as usize], &[]);
                                }
                                let mut args: Vec<i64> = Vec::new();
                                for v in start.iter().chain(end.iter()) {
                                    args.push(v.to_bits() as i64);
                                }
                                let fraction_bits = seam_call(seam, CAST_RAY, &mut shapes[(shape - 1) as usize], &args);
                                if seam_call(seam, OUTPUT_HAS_HIT, &mut shapes[(shape - 1) as usize], &[]) != 0 {
                                    *length *= f32::from_bits(fraction_bits as u32);
                                    hit = true;
                                }
                            }
                        }
                    }
                }
            }
        }
        let node = seam_call(seam, AS_NODE, &mut { objects[(object - 1) as usize].clone() }, &[]);
        if node != 0 {
            let count = seam_call(seam, ARRAY_COUNT, heap, &[node]);
            let empty: Vec<i64> = Vec::new();
            let list = children.get(&node).unwrap_or(&empty);
            let mut i = 0i64;
            while i < count {
                let child = list[i as usize];
                let found = und_726970(seam, heap, objects, collisions, worlds, shapes, children, child, start, direction, length, ignore);
                if found != 0 {
                    return found;
                }
                i += 1;
            }
        }
    }
    if hit {
        object
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_null() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut heap = Obj::new(None);
        let objects: Vec<Obj> = Vec::new();
        let mut collisions: Vec<Obj> = Vec::new();
        let mut worlds: Vec<Obj> = Vec::new();
        let mut shapes: Vec<Obj> = Vec::new();
        let children = std::collections::HashMap::new();
        let mut len = 10.0f32;
        let r = und_726970(&mut seam, &mut heap, &objects, &mut collisions, &mut worlds, &mut shapes, &children, 0, [0.0; 3], [1.0, 0.0, 0.0], &mut len, false);
        assert_eq!(r, 0);
    }
}
