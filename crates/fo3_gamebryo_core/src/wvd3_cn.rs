// WV-D3 continuation: one routine (0x00665b00).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const TILE_MAP: u32 = 0x0056_c7f0;
pub const MAP_ACTIVE: u32 = 0x007a_1750;
pub const MENU_GET: u32 = 0x007a_1480;
pub const PLAYER_WIDE: u32 = 0x0057_5d10;
pub const PLAYER_REGION: u32 = 0x0057_5d70;
pub const CHAIN_A: u32 = 0x0058_6170;
pub const CHAIN_B: u32 = 0x0043_b230;
pub const CHAIN_FLAG: u32 = 0x0045_6610;
pub const CHAIN_SET: u32 = 0x0045_0f90;
pub const RENDERER_GET: u32 = 0x0062_95a0;
pub const RENDER_SET: u32 = 0x0062_1610;
pub const PLAYER_SUB: u32 = 0x008d_6f30;
pub const SUB_TRANSFORM: u32 = 0x0055_5b10;
pub const SUB_SET_TILE: u32 = 0x0055_6ef0;
pub const GUARD_GET: u32 = 0x0043_c4b0;
pub const GUARD_ON: u32 = 0x004a_0370;
pub const GUARD_OFF: u32 = 0x004a_03c0;
pub const SUB_FILL_A: u32 = 0x0054_e750;
pub const SUB_FILL_B: u32 = 0x0054_e640;
pub const SUB_BIND: u32 = 0x004d_b330;
pub const REGION_GET: u32 = 0x0058_75a0;
pub const SUB_CALL: u32 = 0x0055_5bc0;
pub const PATH_INNER: u32 = 0x005f_36f0;
pub const PATH_OUTER: u32 = 0x004f_d3e0;
pub const FIND_OBJ2: u32 = 0x0042_4d50;
pub const WRITE_PNG: u32 = 0x00c2_0826;
pub const LOCAL_INNER: u32 = 0x0055_9450;
pub const LOCAL_INNER2: u32 = 0x0059_bb30;
pub const HEIGHT_AT: u32 = 0x004d_7c50;
pub const RENDER_FN_A: u32 = 0x0061_e250;
pub const RENDER_FN_B: u32 = 0x0061_e2a0;
pub const FX_SET_A: u32 = 0x00bb_7a10;
pub const FX_SET_B: u32 = 0x008c_c6d0;
pub const LOCAL_CALL: u32 = 0x0066_b0d0;
pub const MESH_ATTACH: u32 = 0x0043_9410;
pub const FX2_SET_A: u32 = 0x0043_9340;
pub const FX2_SET_B: u32 = 0x0043_9390;
pub const FX2_SET_C: u32 = 0x0049_ed90;
pub const MESH_RESET: u32 = 0x00ad_e300;
pub const MESH_PLACE: u32 = 0x004b_c1f0;
pub const MESH_CALL: u32 = 0x00a5_a040;
pub const TILE_SET2: u32 = 0x007a_1400;
pub const TILE_CALL4: u32 = 0x00a0_7530;
pub const TILE_CALL5: u32 = 0x0070_0320;
pub const TILE_SET3: u32 = 0x00be_e190;
pub const MK_CALL: u32 = 0x0043_d410;
pub const MAP_CALL: u32 = 0x00a5_9c60;
pub const GRID_SIZE_S: u32 = 0xFFFF_0180;
pub const STEP_S: u32 = 0x006f_0300;
pub const DIR_CALL_S: u32 = 0xFFFF_0177;
pub const NAME_OF_S: u32 = 0xFFFF_0178;
pub const V039_S: u32 = 0xFFFF_0179;
pub const MESH_CTOR_S: u32 = 0xFFFF_017a;
pub const SET_NAV_S: u32 = 0xFFFF_017b;
pub const SET_FLAG_S: u32 = 0xFFFF_017c;
pub const V055_S: u32 = 0xFFFF_017d;
pub const UPDATE_MAP_S: u32 = 0xFFFF_017e;
pub const PLAYER_POS_S: u32 = 0xFFFF_0176;

/// The mesh arrays built by 0x00665b00.
pub struct MeshData {
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colours: Vec<[f32; 4]>,
    pub indices: Vec<i64>,
}

/// 0x00665b00 - build the local map tile mesh: without the
/// menu, its tile map (0x0056c7f0 on the tile word at +0x30) or
/// an active map (0x007a1750), return. The base position is the
/// player's position (premise) with z raised by 10. The world
/// size is 0x800 when the player is in a wide area (0x00575d10)
/// else 0x400; the grid is 16 cells of size/16 steps with 17
/// vertices per side. The grid size comes from the premise
/// proxy call; the step float is 0x006f0300 (premise result).
/// Save the render colour/byte globals (premise slots on the
/// globals object at +0x00/+0x04), install the defaults and run
/// the renderer setup (0x006295a0 then 0x00621610 with (4, the
/// colour slot) - the premise colour is its result). The flag
/// starts true; through the player's region chain (0x00575d70,
/// 0x00586170, 0x0043b230 - each re-evaluated as written) a
/// present inner object supplies the flag (0x00456610) and is
/// set (0x00450f90 with 1). The menu object (0x007a1480) is set
/// (0x00450f90 with 1) when its flag (0x00456610) is clear. The
/// cell is the menu's counter word (+0x128) split by the grid
/// size. In the wide branch, the player's sub object
/// (0x008d6f30) transforms the position (0x00555b10; the
/// adjusted position is a premise), the tile indices are the
/// shifted adjusted coordinates, the base becomes the tile
/// origin plus 0x800, and the sub object is bound (0x00556ef0,
/// the guard pair 0x004a0370/0x004a03c0 around 0x0054e750, and
/// 0x004db330 with the menu's field at +0xe0 when the cell is
/// the origin). In the narrow branch the tile indices come from
/// the position directly and the region (0x005875a0 on the
/// player's region object) supplies the sub object (then
/// 0x00555bc0, the guard pair around 0x0054e640, and the bind).
/// With the dump flag (param_1), the screenshot path is built
/// (premise directory/path seams; the name comes from the path
/// source's interior (0x005f36f0) or exterior (0x004fd3e0)
/// object) and written (0x00c20826 with (path kind, 3, the
/// resolved object's value seam, 0)); the counter grows and the
/// function returns. Otherwise the mesh arrays are computed
/// exactly as written (vertex grid, up normals, uv grid,
/// per-vertex heights through 0x004d7c50 when the menu's height
/// flag word at +0x12c is set - the sample point is (j * step,
/// i * step, 0) offset by the base, folded into the seam args -
/// with colour alpha height / 4, and the checkerboard index
/// pattern), the mesh is created (modelled seam with the two
/// renderer function results 0x0061e250 / 0x0061e2a0), the two
/// premise fx objects are configured (0x00bb7a10 with the
/// local's inner value (0x00559450), 0x008cc6d0 with 0, the nav
/// info and flag modelled seams, the local call 0x0066b0d0 with
/// 0, attach 0x00439410; then 0x00439340 with 6, 0x00439390
/// with 0, 0x0049ed90 with 1, attach again), reset (0x00ade300
/// with (mesh, 0, 0)), placed (0x004bc1f0 with the cell-scaled
/// coordinates) and called (0x00a5a040). The map receives the
/// mesh (modelled seam), the tile is set (0x007a1400 with
/// 0x20), the globals are restored, the chain and menu flags
/// are restored when they were clear, the tile calls run
/// (0x00a07530 with 0x108; 0x00700320 with (0xfcd, size * grid)
/// and (0xfce, size * grid); 0x00bee190 with (0xfb2, red * 255,
/// 1), (0xfb3, green * 255, 1), (0xfb4, blue * 255, 1)), the
/// maker call runs (0x0043d410 with (0.0, 0, 0)) and the map
/// call (0x00a59c60), the counter grows, and when the map is no
/// longer active and the menu's field at +0x84 names the tile,
/// the menu updates (modelled seam). The float-to-int helper is
/// modelled as a truncating cast.
#[allow(clippy::too_many_arguments)]
pub fn und_665b00(
    seam: Seam,
    heap: &mut Obj,
    globals: &mut Obj,
    menu: &mut Obj,
    tile_obj: &mut Obj,
    map_obj: &mut Obj,
    player: &mut Obj,
    chains: &mut [Obj],
    local: &mut Obj,
    path_src: &mut Obj,
    param_1: i64,
    player_pos: [f32; 3],
    adj_pos: [f32; 3],
    base_pos: [f32; 3],
    colour4: [f32; 4],
    fx1: i64,
    fx2: i64,
    default_colour: i64,
) -> Option<MeshData> {
    if seam_call(seam, TILE_MAP, tile_obj, &[]) == 0 {
        return None;
    }
    if seam_call(seam, MAP_ACTIVE, heap, &[]) == 0 {
        return None;
    }
    let mut pos = player_pos;
    pos[2] += 10.0;
    let wide = seam_call(seam, PLAYER_WIDE, player, &[]) != 0;
    let size: i64 = if wide { 0x800 } else { 0x400 };
    let n2: i64 = 0x10;
    let n25: i64 = n2 * n2;
    let step: i64 = size / n2;
    let m10: i64 = 0x11;
    let m23: i64 = m10 * m10;
    let grid_size = seam_call(seam, GRID_SIZE_S, heap, &[]);
    let total_size: i64 = size * grid_size;
    let f_step = f32::from_bits(seam_call(seam, STEP_S, heap, &[]) as u32);
    let saved_colour = globals.word(0x00) as i64;
    globals.set_word(0x00, default_colour as u32);
    let saved_byte = globals.byte(0x04);
    globals.set_byte(0x04, 1);
    let renderer = seam_call(seam, RENDERER_GET, heap, &[]);
    if renderer != 0 {
        seam_call(seam, RENDER_SET, heap, &[4, colour4[0].to_bits() as i64]);
    }
    let mut c_flag = true;
    if seam_call(seam, PLAYER_REGION, player, &[]) != 0 {
        let r1 = seam_call(seam, PLAYER_REGION, player, &[]);
        let r2 = seam_call(seam, CHAIN_A, &mut chains[(r1 - 1) as usize], &[]);
        if r2 != 0 {
            let r3 = seam_call(seam, CHAIN_B, &mut chains[(r2 - 1) as usize], &[]);
            if r3 != 0 {
                let r1 = seam_call(seam, PLAYER_REGION, player, &[]);
                let r2 = seam_call(seam, CHAIN_A, &mut chains[(r1 - 1) as usize], &[]);
                let r3 = seam_call(seam, CHAIN_B, &mut chains[(r2 - 1) as usize], &[]);
                c_flag = seam_call(seam, CHAIN_FLAG, &mut chains[(r3 - 1) as usize], &[]) != 0;
                let r1 = seam_call(seam, PLAYER_REGION, player, &[]);
                let r2 = seam_call(seam, CHAIN_A, &mut chains[(r1 - 1) as usize], &[]);
                let r3 = seam_call(seam, CHAIN_B, &mut chains[(r2 - 1) as usize], &[]);
                seam_call(seam, CHAIN_SET, &mut chains[(r3 - 1) as usize], &[1]);
            }
        }
    }
    let p_menu = seam_call(seam, MENU_GET, heap, &[]);
    let c_menu_ok = p_menu != 0 && seam_call(seam, CHAIN_FLAG, &mut chains[(p_menu - 1) as usize], &[]) != 0;
    if !c_menu_ok && p_menu != 0 {
        seam_call(seam, CHAIN_SET, &mut chains[(p_menu - 1) as usize], &[1]);
    }
    let counter = menu.word(0x128) as i64;
    let cell_x = counter % grid_size;
    let cell_y = counter / grid_size;
    let mut base = base_pos;
    let mut p_sub = 0i64;
    if seam_call(seam, PLAYER_WIDE, player, &[]) != 0 {
        p_sub = seam_call(seam, PLAYER_SUB, player, &[]);
        if p_sub != 0 {
            seam_call(seam, SUB_TRANSFORM, &mut chains[(p_sub - 1) as usize], &[0, 1]);
            let ex = ((adj_pos[0] as i32) - 0x800) >> 0xc;
            let ey = ((adj_pos[1] as i32) - 0x800) >> 0xc;
            let inside_x = ex as i64 + cell_x - (grid_size >> 1);
            let inside_y = ey as i64 + cell_y - (grid_size >> 1);
            base = [((inside_x << 0xc) + 0x800) as f32, ((inside_y << 0xc) + 0x800) as f32, 0.0];
            seam_call(seam, SUB_SET_TILE, &mut chains[(p_sub - 1) as usize], &[inside_x, inside_y, 0]);
            let guard = seam_call(seam, GUARD_GET, heap, &[]);
            if guard != 0 {
                seam_call(seam, GUARD_ON, heap, &[]);
            }
            seam_call(seam, SUB_FILL_A, &mut chains[(p_sub - 1) as usize], &[inside_x, inside_y, 0]);
            if guard != 0 {
                seam_call(seam, GUARD_OFF, heap, &[]);
            }
            if cell_x == 0 && cell_y == 0 {
                seam_call(seam, SUB_BIND, &mut chains[(p_sub - 1) as usize], &[0xe0]);
            }
        }
    } else {
        let p_reg = seam_call(seam, PLAYER_REGION, player, &[]);
        let wx = (pos[0] as i32) >> 0xc;
        let wy = (pos[1] as i32) >> 0xc;
        let out_x = wx as i64 + cell_x - (grid_size >> 1);
        let out_y = wy as i64 + cell_y - (grid_size >> 1);
        base = [(out_x << 0xc) as f32, (out_y << 0xc) as f32, 0.0];
        if p_reg != 0 {
            p_sub = seam_call(seam, REGION_GET, &mut chains[(p_reg - 1) as usize], &[out_x, out_y]);
        }
        if p_sub != 0 {
            seam_call(seam, SUB_CALL, &mut chains[(p_sub - 1) as usize], &[]);
            let guard = seam_call(seam, GUARD_GET, heap, &[]);
            if guard != 0 {
                seam_call(seam, GUARD_ON, heap, &[]);
            }
            seam_call(seam, SUB_FILL_B, &mut chains[(p_sub - 1) as usize], &[0]);
            if guard != 0 {
                seam_call(seam, GUARD_OFF, heap, &[]);
            }
            seam_call(seam, SUB_BIND, &mut chains[(p_sub - 1) as usize], &[0xe0]);
        }
    }
    if param_1 as u8 != 0 {
        seam_call(seam, DIR_CALL_S, heap, &[0]);
        seam_call(seam, DIR_CALL_S, heap, &[1]);
        seam_call(seam, DIR_CALL_S, heap, &[2]);
        let inner = seam_call(seam, PATH_INNER, path_src, &[]);
        if inner != 0 {
            seam_call(seam, NAME_OF_S, &mut chains[(inner - 1) as usize], &[]);
            seam_call(seam, DIR_CALL_S, heap, &[3, cell_x, cell_y]);
            seam_call(seam, DIR_CALL_S, heap, &[5, cell_x, cell_y]);
        } else {
            let outer = seam_call(seam, PATH_OUTER, path_src, &[]);
            if outer != 0 {
                seam_call(seam, NAME_OF_S, &mut chains[(outer - 1) as usize], &[]);
            }
            let gx = (pos[0] as i32) >> 0xc;
            let gy = (pos[1] as i32) >> 0xc;
            seam_call(seam, DIR_CALL_S, heap, &[4, gx as i64 + cell_x, gy as i64 + cell_y]);
            seam_call(seam, DIR_CALL_S, heap, &[6, gx as i64 + cell_x, gy as i64 + cell_y]);
        }
        let inner_val = seam_call(seam, LOCAL_INNER, local, &[]);
        let inner2 = seam_call(seam, LOCAL_INNER2, &mut chains[(inner_val - 1) as usize], &[]);
        let p39 = seam_call(seam, FIND_OBJ2, heap, &[0x0108_ed88, inner2]);
        if p39 != 0 {
            let v = seam_call(seam, V039_S, &mut chains[(p39 - 1) as usize], &[]);
            seam_call(seam, WRITE_PNG, heap, &[5, 3, v, 0]);
        }
        menu.set_word(0x128, (counter + 1) as u32);
        return None;
    }
    // mesh arrays
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut i = 0i64;
    while i < m10 {
        let mut j = 0i64;
        while j < m10 {
            vertices.push([(j * step) as f32 - size as f32 / 2.0, 0.0, (i * step) as f32 - size as f32 / 2.0]);
            j += 1;
        }
        i += 1;
    }
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut colours: Vec<[f32; 4]> = Vec::new();
    i = 0;
    while i < m10 {
        let mut j = 0i64;
        while j < m10 {
            normals.push([0.0, 1.0, 0.0]);
            uvs.push([j as f32 / m10 as f32, 1.0 - i as f32 / m10 as f32]);
            let mut hgt = 4.0f32;
            if menu.word(0x12c) != 0 {
                let bits = seam_call(seam, HEIGHT_AT, heap, &[
                    (j as f32 * f_step + base[0]).to_bits() as i64,
                    (i as f32 * f_step + base[1]).to_bits() as i64,
                    base[2].to_bits() as i64,
                ]);
                hgt = bits as f32;
            }
            colours.push([1.0, 1.0, 1.0, hgt / 4.0]);
            j += 1;
        }
        i += 1;
    }
    let mut indices: Vec<i64> = Vec::new();
    i = 0;
    while i < n2 {
        let mut j = 0i64;
        while j < n2 {
            let a = (i + 1) * m10 + j;
            let b = i * m10 + j;
            let c = i * m10 + j + 1;
            let d = (i + 1) * m10 + j + 1;
            if (i % 2) ^ (j % 2) != 0 {
                indices.extend([a, b, c, c, d, a]);
            } else {
                indices.extend([d, a, b, b, c, d]);
            }
            j += 1;
        }
        i += 1;
    }
    let fn_a = seam_call(seam, RENDER_FN_A, heap, &[]);
    let fn_b = seam_call(seam, RENDER_FN_B, heap, &[]);
    let mesh = seam_call(seam, MESH_CTOR_S, heap, &[m23, n25 << 1, fn_a, fn_b]);
    let local_inner = seam_call(seam, LOCAL_INNER, local, &[]);
    seam_call(seam, FX_SET_A, &mut chains[(fx1 - 1) as usize], &[local_inner]);
    seam_call(seam, FX_SET_B, &mut chains[(fx1 - 1) as usize], &[0]);
    seam_call(seam, SET_NAV_S, &mut chains[(fx1 - 1) as usize], &[colour4[0].to_bits() as i64, colour4[1].to_bits() as i64, colour4[2].to_bits() as i64, colour4[3].to_bits() as i64]);
    seam_call(seam, SET_FLAG_S, &mut chains[(fx1 - 1) as usize], &[1]);
    seam_call(seam, LOCAL_CALL, local, &[0]);
    seam_call(seam, MESH_ATTACH, &mut chains[(mesh - 1) as usize], &[fx1]);
    seam_call(seam, FX2_SET_A, &mut chains[(fx2 - 1) as usize], &[6]);
    seam_call(seam, FX2_SET_B, &mut chains[(fx2 - 1) as usize], &[0]);
    seam_call(seam, FX2_SET_C, &mut chains[(fx2 - 1) as usize], &[1]);
    seam_call(seam, MESH_ATTACH, &mut chains[(mesh - 1) as usize], &[fx2]);
    seam_call(seam, MESH_RESET, heap, &[mesh, 0, 0]);
    seam_call(seam, MESH_PLACE, &mut chains[(mesh - 1) as usize], &[
        ((size * cell_x) as f32 + size as f32 / 2.0).to_bits() as i64,
        0,
        ((size * cell_y) as f32 + size as f32 / 2.0 - total_size as f32).to_bits() as i64,
    ]);
    seam_call(seam, MESH_CALL, &mut chains[(mesh - 1) as usize], &[]);
    seam_call(seam, V055_S, map_obj, &[mesh, 1]);
    seam_call(seam, TILE_SET2, tile_obj, &[0x20]);
    globals.set_word(0x00, saved_colour as u32);
    globals.set_byte(0x04, saved_byte);
    if !c_flag {
        let r1 = seam_call(seam, PLAYER_REGION, player, &[]);
        if r1 != 0 {
            let r2 = seam_call(seam, CHAIN_A, &mut chains[(r1 - 1) as usize], &[]);
            if r2 != 0 {
                let r3 = seam_call(seam, CHAIN_B, &mut chains[(r2 - 1) as usize], &[]);
                if r3 != 0 {
                    seam_call(seam, CHAIN_SET, &mut chains[(r3 - 1) as usize], &[0]);
                }
            }
        }
    }
    if !c_menu_ok && p_menu != 0 {
        seam_call(seam, CHAIN_SET, &mut chains[(p_menu - 1) as usize], &[0]);
    }
    seam_call(seam, TILE_CALL4, tile_obj, &[0x108]);
    seam_call(seam, TILE_CALL5, tile_obj, &[0xfcd, size * grid_size]);
    seam_call(seam, TILE_CALL5, tile_obj, &[0xfce, size * grid_size]);
    seam_call(seam, TILE_SET3, tile_obj, &[0xfb2, (colour4[0] * 255.0).to_bits() as i64, 1]);
    seam_call(seam, TILE_SET3, tile_obj, &[0xfb3, (colour4[1] * 255.0).to_bits() as i64, 1]);
    seam_call(seam, TILE_SET3, tile_obj, &[0xfb4, (colour4[2] * 255.0).to_bits() as i64, 1]);
    seam_call(seam, MK_CALL, heap, &[0, 0, 0]);
    seam_call(seam, MAP_CALL, map_obj, &[0]);
    menu.set_word(0x128, (counter + 1) as u32);
    if seam_call(seam, MAP_ACTIVE, heap, &[]) == 0 {
        if menu.word(0x84) == menu.word(0x30) {
            seam_call(seam, UPDATE_MAP_S, menu, &[]);
        }
    }
    Some(MeshData { vertices, normals, uvs, colours, indices })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b00_no_map() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut heap = Obj::new(None);
        let mut globals = Obj::new(None);
        let mut menu = Obj::new(None);
        let mut tile = Obj::new(None);
        let mut map = Obj::new(None);
        let mut player = Obj::new(None);
        let mut chains: Vec<Obj> = Vec::new();
        let mut local = Obj::new(None);
        let mut path_src = Obj::new(None);
        let r = und_665b00(&mut seam, &mut heap, &mut globals, &mut menu, &mut tile, &mut map, &mut player, &mut chains, &mut local, &mut path_src, 0, [0.0; 3], [0.0; 3], [0.0; 3], [0.0; 4], 0, 0, 0);
        assert!(r.is_none());
    }
}
