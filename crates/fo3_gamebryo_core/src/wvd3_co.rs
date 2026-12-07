// WV-D3 continuation: one routine (0x007348d0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ACTOR_SCALE: u32 = 0x004e_6d80;
pub const LOD_SET: u32 = 0x00aa_f610;
pub const SHAPES_COUNT: u32 = 0x00aa_e090;
pub const SCENE_GRAPH_S: u32 = 0xFFFF_0182;
pub const GRAPH_AT_S: u32 = 0xFFFF_0183;
pub const GRAPH_CAMERA_S: u32 = 0xFFFF_0184;
pub const FLAG20_S: u32 = 0xFFFF_0185;
pub const FLAG1_S: u32 = 0xFFFF_0186;
pub const SET_FLAG1_S: u32 = 0xFFFF_0187;
pub const GET_PARENT_S: u32 = 0xFFFF_0188;
pub const PARENT_COUNT_S: u32 = 0xFFFF_0181;

/// 0x007348d0 - update the actor's animation LOD group: the
/// delta is the actor's position (premise positions; the
/// actor's position virtual is at byte offset 0x1f4) minus the
/// scene graph's first child's translation (the graph and
/// child are premise getters); scaled by the actor's scale
/// call (0x004e6d80), the LOD is (int)(12.0 * |scaled| * the
/// camera's field float at +0x110 / (premise float A * premise
/// float B)). When it reaches the bone controller's limit word
/// (+0x38; the controller is this word at +0x2dc), the LOD
/// becomes -1; else, when the actor has a 3D (virtual at byte
/// offset 0x1d0) with flag bit 20 (premise getter) and the
/// spell state byte (+0x35c) is clear, it becomes -1; else,
/// when the actor is not the player: the single check reads
/// the 3D's parent (premise getter) - for the first premise
/// kind, the owner holder count (premise getter) must be 1;
/// for the second, the shapes count (0x00aae090) must be 1 -
/// and a non-single actor without the spell state also becomes
/// -1. When the LOD differs from the stored group word
/// (+0x2e0): set the controller (0x00aaf610 with the LOD); when
/// all three premise objects (this words at +0x778, +0x780,
/// +0x788) exist, copy the third's parent's flag bit 1 (premise
/// getters) onto the first two (premise setter); store the
/// group.
pub fn und_7348d0(
    seam: Seam,
    this: &mut Obj,
    actor: &mut Obj,
    heap: &mut Obj,
    objs: &mut [Obj],
    controllers: &mut [Obj],
    cameras: &[Obj],
    positions: &[[f32; 3]],
    actor_id: i64,
    player_id: i64,
    denom_a: f32,
    denom_b: f32,
    parent_kind: i64,
) {
    let graph = seam_call(seam, SCENE_GRAPH_S, this, &[]);
    let child = seam_call(seam, GRAPH_AT_S, &mut objs[(graph - 1) as usize], &[0]);
    let ap = positions[(actor_id - 1) as usize];
    let cp = positions[(child - 1) as usize];
    let delta = [ap[0] - cp[0], ap[1] - cp[1], ap[2] - cp[2]];
    let scale = f32::from_bits(seam_call(seam, ACTOR_SCALE, actor, &[]) as u32);
    let scaled = [delta[0] / scale, delta[1] / scale, delta[2] / scale];
    let length = (scaled[0] * scaled[0] + scaled[1] * scaled[1] + scaled[2] * scaled[2]).sqrt();
    let camera = seam_call(seam, GRAPH_CAMERA_S, &mut objs[(graph - 1) as usize], &[]);
    let field = cameras[(camera - 1) as usize].f32_at(0x110);
    let mut ilod = (12.0 * length.abs() * field / (denom_a * denom_b)) as i64;
    let controller = this.word(0x2dc) as i64;
    let spell = this.byte(0x35c) != 0;
    if ilod >= controllers[(controller - 1) as usize].word(0x38) as i64 {
        ilod = -1;
    } else {
        let td = vdispatch(seam, actor, 0x1d0, &[]);
        if td != 0 && seam_call(seam, FLAG20_S, &mut objs[(td - 1) as usize], &[]) != 0 && !spell {
            ilod = -1;
        } else if actor_id != player_id {
            let mut single = true;
            if td != 0 {
                let parent = seam_call(seam, GET_PARENT_S, &mut objs[(td - 1) as usize], &[]);
                if parent != 0 {
                    if parent_kind == 1 {
                        single = seam_call(seam, PARENT_COUNT_S, &mut objs[(parent - 1) as usize], &[]) == 1;
                    } else if parent_kind == 2 {
                        single = seam_call(seam, SHAPES_COUNT, &mut objs[(parent - 1) as usize], &[]) == 1;
                    }
                }
            }
            if !single && !spell {
                ilod = -1;
            }
        }
    }
    if ilod != this.word(0x2e0) as i64 {
        seam_call(seam, LOD_SET, &mut controllers[(controller - 1) as usize], &[ilod]);
        let first = this.word(0x778) as i64;
        let second = this.word(0x780) as i64;
        let third = this.word(0x788) as i64;
        if third != 0 && first != 0 && second != 0 {
            let parent = seam_call(seam, GET_PARENT_S, &mut objs[(third - 1) as usize], &[]);
            if parent != 0 {
                let set = seam_call(seam, FLAG1_S, &mut objs[(parent - 1) as usize], &[]);
                seam_call(seam, SET_FLAG1_S, &mut objs[(first - 1) as usize], &[set]);
                seam_call(seam, SET_FLAG1_S, &mut objs[(second - 1) as usize], &[set]);
            }
        }
        this.set_word(0x2e0, ilod as u32);
    }
    let _ = heap;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d0_same_group() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 1 };
        let mut this = Obj::new(None);
        let mut actor = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut objs: Vec<Obj> = vec![Obj::new(None), Obj::new(None)];
        let mut controllers: Vec<Obj> = vec![Obj::new(None)];
        let cameras: Vec<Obj> = vec![Obj::new(None)];
        let positions: Vec<[f32; 3]> = vec![[0.0; 3], [0.0; 3]];
        this.set_word(0x2dc, 1);
        und_7348d0(&mut seam, &mut this, &mut actor, &mut heap, &mut objs, &mut controllers, &cameras, &positions, 1, 9, 1.0, 1.0, 0);
    }
}
