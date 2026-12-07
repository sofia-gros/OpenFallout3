// WV-D3 bundle A continued: moon constructor, tile value update,
// sound one-shot and the map-path drawing routine
// (0x00577xxx-0x00660xxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// String build for the moon constructor.
pub const STRING_BUILD: u32 = 0x0040_3a00;
/// Tile value query (returns double bits).
pub const TILE_VALUE: u32 = 0x00be_cf40;
/// Player value set (direct call).
pub const PLAYER_SET: u32 = 0x0076_b860;
/// Resolve an object to its info block.
pub const RESOLVE_INFO: u32 = 0x0054_5190;
/// Sound create / play.
pub const SOUND_CREATE: u32 = 0x00bc_fbb0;
pub const SOUND_PLAY: u32 = 0x00bd_00c0;
/// Map-position conversion.
pub const MAP_CONVERT: u32 = 0x0065_d600;
/// Reference worldspace query.
pub const REF_WORLDSPACE: u32 = 0x004e_8880;
/// Reference holder / inner / flag chain.
pub const REF_HOLDER: u32 = 0x004e_74a0;
pub const HOLDER_INNER: u32 = 0x0042_37e0;
pub const REF_FLAG: u32 = 0x004e_8840;
/// Tile factory create.
pub const TILE_CREATE: u32 = 0x00bf_d250;
/// Tile float setter.
pub const TILE_SET_FLOAT: u32 = 0x00be_e190;
/// Tile parent flag query.
pub const TILE_PARENT_FLAG: u32 = 0x00be_cf80;
/// Tile parent call.
pub const TILE_PARENT_CALL: u32 = 0x00bf_11a0;
/// List append.
pub const LIST_APPEND: u32 = 0x0061_c430;
/// Named seams: reference release, tile integer set.
pub const SEAM_REF_RELEASE: u32 = 0xFFFF_00c0;
pub const SEAM_TILE_SET: u32 = 0xFFFF_00c1;

/// Reset one constructor-pointer member of the moon: when it holds a
/// reference, decrement its count (at reference +0x00); at zero run
/// its release (named seam); zero the member.
fn moon_reset(seam: Seam, obj: &mut Obj, off: usize, refs: &mut [Obj]) {
    let p = obj.word(off);
    if p != 0 {
        let r = &mut refs[(p - 1) as usize];
        let count = (r.word(0x00) as i32).wrapping_sub(1);
        r.set_word(0x00, count as u32);
        if count == 0 {
            seam_call(seam, SEAM_REF_RELEASE, r, &[]);
        }
        obj.set_word(off, 0);
    }
}

/// 0x005770f0 - moon constructor: under a constructor-context scope
/// of 33 (premise), build the eight name strings through 0x00403a00
/// in the order string 3, 5, 2, 6, 1, 7, 0 (string 4 is not built),
/// each with the premise common part, the prefix and its own suffix
/// part (premise string ids, passed in call order). Then store the
/// five floats at +0x58..+0x68, the mode at +0x6c, 0.0 at +0x74 and
/// the premise float at +0x78; reset the four constructor pointers at
/// +0x04, +0x08, +0x0c, +0x10 (in that order); store 0 at +0x70.
pub fn und_5770f0(
    seam: Seam,
    obj: &mut Obj,
    refs: &mut [Obj],
    prefix_id: i64,
    common_id: i64,
    suffixes: [i64; 7],
    values: [f32; 5],
    mode: i64,
    default_float: f32,
) {
    const ORDER: [usize; 7] = [3, 5, 2, 6, 1, 7, 0];
    for (k, s) in ORDER.iter().enumerate() {
        seam_call(seam, STRING_BUILD, obj, &[*s as i64, common_id, prefix_id, suffixes[k]]);
    }
    for (k, v) in values.iter().enumerate() {
        obj.set_f32(0x58 + k * 4, *v);
    }
    obj.set_word(0x6c, mode as u32);
    obj.set_f32(0x74, 0.0);
    obj.set_f32(0x78, default_float);
    moon_reset(seam, obj, 0x04, refs);
    moon_reset(seam, obj, 0x08, refs);
    moon_reset(seam, obj, 0x0c, refs);
    moon_reset(seam, obj, 0x10, refs);
    obj.set_word(0x70, 0);
}

/// 0x006358d0 - tile value update: when the menu global exists, its
/// flag byte (at menu +0x54) is set and its word at +0x28 is zero,
/// dispatch the player at byte offset 0x390 with the code and the
/// float sum of the tile value for the premise key74 and the player's
/// current value for the code (virtual at byte offset 0x00 on the
/// player), and return. Otherwise call the player's set function
/// (0x0076b860) with the code and the sum of the tile values for
/// key60 and key74 (in that order). Tile values are doubles.
#[allow(clippy::too_many_arguments)]
pub fn und_6358d0(
    seam: Seam,
    tile: &mut Obj,
    player: &mut Obj,
    menu: &Obj,
    menu_present: bool,
    code: i64,
    key60: i64,
    key74: i64,
) {
    if menu_present && menu.byte(0x54) != 0 && menu.word(0x28) == 0 {
        let t = seam_call(seam, TILE_VALUE, tile, &[key74]);
        let cur = vdispatch(seam, player, 0x00, &[code]);
        let sum = (f64::from_bits(t as u64) + cur as f64) as f32;
        vdispatch(seam, player, 0x390, &[code, sum.to_bits() as i64]);
        return;
    }
    let a = seam_call(seam, TILE_VALUE, tile, &[key60]);
    let b = seam_call(seam, TILE_VALUE, tile, &[key74]);
    let sum = (f64::from_bits(a as u64) + f64::from_bits(b as u64)) as f32;
    seam_call(seam, PLAYER_SET, player, &[code, sum.to_bits() as i64]);
}

/// 0x00636d00 - one-shot sound: resolve the object's info
/// (0x00545190), take its word at +0x0c, create the sound on the
/// global manager (0x00bcfbb0 with (value, 0x101, 0)) and play the
/// resulting handle (0x00bd00c0).
pub fn und_636d00(seam: Seam, obj: &mut Obj, info: &Obj, manager: &mut Obj, handle: &mut Obj) {
    seam_call(seam, RESOLVE_INFO, obj, &[]);
    let value = info.word(0x0c) as i64;
    seam_call(seam, SOUND_CREATE, manager, &[value, 0x101, 0]);
    seam_call(seam, SOUND_PLAY, handle, &[]);
}

/// Convert one reference's position to map coordinates into `out`
/// (x at +0x00, y at +0x04), through the premise-filled scratch.
fn map_pos(seam: Seam, refs: &mut [Obj], ref_id: i64, scratch: &mut Obj, out: &mut [f32; 2]) {
    let r = &mut refs[(ref_id - 1) as usize];
    vdispatch(seam, r, 0x00, &[]);
    let ws = seam_call(seam, REF_WORLDSPACE, r, &[]);
    seam_call(seam, MAP_CONVERT, scratch, &[ref_id, ws]);
    out[0] = scratch.f32_at(0x00);
    out[1] = scratch.f32_at(0x04);
}

fn inner_of(seam: Seam, holder: &mut Obj, ref_id: i64) -> i64 {
    seam_call(seam, REF_HOLDER, holder, &[ref_id]);
    seam_call(seam, HOLDER_INNER, holder, &[])
}

fn make_tile(
    seam: Seam,
    factory: &mut Obj,
    parent_id: i64,
    name_id: i64,
    tiles: &mut [Obj],
) -> (usize, i64) {
    let id = seam_call(seam, TILE_CREATE, factory, &[parent_id, name_id, 0]);
    (0, id)
}

/// 0x00660030 - draw a map path: with any of start, end or path null,
/// return. Convert the start and end positions to map coordinates
/// (0x0065d600 over the reference position - virtual at byte offset
/// 0x00 - and its worldspace from 0x004e8880; the seam fills the
/// scratch block). Create the start tile from the map tile (factory
/// 0x00bfd250), set its x and y (0x00bee190 with the premise keys),
/// set key 0xfaa to the id and key 0xfa9 to 0.0; when the start's
/// base form type (base at ref +0x04, type byte at +0x04) is 0x1c and
/// its holder's inner reference reports the flag (0x004e8840), set
/// key 0x1004 to 1. Append it to the tile list. Scan the path's
/// waypoints (16-byte entries, ref id at +0x00; count at path +0x04)
/// for the first index after a start match and the last index before
/// an end match (matching either the ref itself or its holder's
/// inner ref). For each index in between, resolve the effective ref
/// (the waypoint ref when its flag is clear, else its holder's inner
/// ref); when it exists and its flag is clear, create a waypoint tile
/// the same way (setting key 0x1004 when the inner ref reports the
/// flag) and append it. Create and append the end tile. Then, with
/// the map tile's scales for keys 0xfcd and 0xfce (0 when no map
/// tile), walk consecutive tile pairs: create a line tile from the
/// current tile, set key 0xfaa to the id, set key 0x1004 to the
/// scaled distance sqrt(((ax-bx)*sx)^2 + ((ay-by)*sy)^2), set key
/// 0xffa to -atan2(ay-by, ax-bx), and when the line's parent reports
/// key 0x1004 (0x00becf80), run 0x00bf11a0 with (0xfcc, the premise
/// string, true) on the line.
#[allow(clippy::too_many_arguments)]
pub fn und_660030(
    seam: Seam,
    menu: &mut Obj,
    factory: &mut Obj,
    refs: &mut [Obj],
    holder: &mut Obj,
    path: &Obj,
    waypoints: &Obj,
    tiles: &mut [Obj],
    scratch: &mut Obj,
    start_id: i64,
    end_id: i64,
    path_id: i64,
    draw_id: i64,
    key_x: i64,
    key_y: i64,
    tile_name: i64,
    line_name: i64,
    line_str: i64,
) {
    if start_id == 0 || end_id == 0 || path_id == 0 {
        return;
    }
    let map_tile = menu.word(0x00) as i64;
    let mut list: Vec<i64> = Vec::new();
    // start tile
    let mut sp = [0.0f32; 2];
    map_pos(seam, refs, start_id, scratch, &mut sp);
    let (_, t) = make_tile(seam, factory, map_tile, tile_name, tiles);
    let tile_obj = &mut tiles[(t - 1) as usize];
    seam_call(seam, TILE_SET_FLOAT, tile_obj, &[key_x, sp[0].to_bits() as i64, 1]);
    seam_call(seam, TILE_SET_FLOAT, tile_obj, &[key_y, sp[1].to_bits() as i64, 1]);
    seam_call(seam, SEAM_TILE_SET, tile_obj, &[0xfaa, draw_id]);
    seam_call(seam, TILE_SET_FLOAT, tile_obj, &[0xfa9, 0, 1]);
    {
        let base_type = refs[(start_id - 1) as usize].word(0x04);
        if (base_type & 0xff) == 0x1c {
            let inner = inner_of(seam, holder, start_id);
            if inner != 0 {
                let f = seam_call(seam, REF_FLAG, &mut refs[(inner - 1) as usize], &[]);
                if f != 0 {
                    seam_call(seam, SEAM_TILE_SET, tile_obj, &[0x1004, 1]);
                }
            }
        }
    }
    seam_call(seam, LIST_APPEND, menu, &[t]);
    list.push(t);
    // scan waypoints
    let count = path.word(0x04) as i64;
    let mut first_index = 0i64;
    let mut last_index = count - 1;
    for i in 0..count {
        let rid = waypoints.word(i as usize * 16) as i64;
        if rid == start_id || inner_of(seam, holder, rid) == start_id {
            first_index = i + 1;
        }
        if rid == end_id || inner_of(seam, holder, rid) == end_id {
            last_index = i - 1;
        }
    }
    let mut j = first_index;
    while j <= last_index {
        let rid = waypoints.word(j as usize * 16) as i64;
        let flag = seam_call(seam, REF_FLAG, &mut refs[(rid - 1) as usize], &[]);
        let mut eff = if flag == 0 { rid } else { 0 };
        if eff == 0 {
            eff = inner_of(seam, holder, rid);
        }
        if eff != 0 {
            let f2 = seam_call(seam, REF_FLAG, &mut refs[(eff - 1) as usize], &[]);
            if f2 == 0 {
                let mut wp = [0.0f32; 2];
                map_pos(seam, refs, eff, scratch, &mut wp);
                let (_, wt) = make_tile(seam, factory, map_tile, tile_name, tiles);
                let wtile = &mut tiles[(wt - 1) as usize];
                seam_call(seam, TILE_SET_FLOAT, wtile, &[key_x, wp[0].to_bits() as i64, 1]);
                seam_call(seam, TILE_SET_FLOAT, wtile, &[key_y, wp[1].to_bits() as i64, 1]);
                seam_call(seam, SEAM_TILE_SET, wtile, &[0xfaa, draw_id]);
                let inner = inner_of(seam, holder, rid);
                if inner != 0 {
                    let f3 = seam_call(seam, REF_FLAG, &mut refs[(inner - 1) as usize], &[]);
                    if f3 != 0 {
                        seam_call(seam, SEAM_TILE_SET, wtile, &[0x1004, 1]);
                    }
                }
                seam_call(seam, LIST_APPEND, menu, &[wt]);
                list.push(wt);
            }
        }
        j += 1;
    }
    // end tile
    let mut ep = [0.0f32; 2];
    map_pos(seam, refs, end_id, scratch, &mut ep);
    let (_, et) = make_tile(seam, factory, map_tile, tile_name, tiles);
    let etile = &mut tiles[(et - 1) as usize];
    seam_call(seam, TILE_SET_FLOAT, etile, &[key_x, ep[0].to_bits() as i64, 1]);
    seam_call(seam, TILE_SET_FLOAT, etile, &[key_y, ep[1].to_bits() as i64, 1]);
    seam_call(seam, SEAM_TILE_SET, etile, &[0xfaa, draw_id]);
    seam_call(seam, TILE_SET_FLOAT, etile, &[0xfa9, 0, 1]);
    seam_call(seam, LIST_APPEND, menu, &[et]);
    list.push(et);
    // scales
    let (sx, sy) = if map_tile != 0 {
        let mt = &mut tiles[(map_tile - 1) as usize];
        let a = seam_call(seam, TILE_VALUE, mt, &[0xfcd]);
        let b = seam_call(seam, TILE_VALUE, mt, &[0xfce]);
        (f64::from_bits(a as u64) as f32, f64::from_bits(b as u64) as f32)
    } else {
        (0.0, 0.0)
    };
    // line segments
    for w in 0..list.len().saturating_sub(1) {
        let cur = list[w];
        let nxt = list[w + 1];
        let (_, line) = make_tile(seam, factory, cur, line_name, tiles);
        let (bx, by) = {
            let t = &mut tiles[(cur - 1) as usize];
            let x = seam_call(seam, TILE_VALUE, t, &[key_x]);
            let y = seam_call(seam, TILE_VALUE, t, &[key_y]);
            (f64::from_bits(x as u64) as f32, f64::from_bits(y as u64) as f32)
        };
        let (ax, ay) = {
            let t = &mut tiles[(nxt - 1) as usize];
            let x = seam_call(seam, TILE_VALUE, t, &[key_x]);
            let y = seam_call(seam, TILE_VALUE, t, &[key_y]);
            (f64::from_bits(x as u64) as f32, f64::from_bits(y as u64) as f32)
        };
        let lt = &mut tiles[(line - 1) as usize];
        seam_call(seam, SEAM_TILE_SET, lt, &[0xfaa, draw_id]);
        let dist = (((ax - bx) * sx).powi(2) + ((ay - by) * sy).powi(2)).sqrt();
        seam_call(seam, TILE_SET_FLOAT, lt, &[0x1004, dist.to_bits() as i64, 1]);
        let ang = -(ay - by).atan2(ax - bx);
        seam_call(seam, TILE_SET_FLOAT, lt, &[0xffa, ang.to_bits() as i64, 1]);
        let pf = seam_call(seam, TILE_PARENT_FLAG, lt, &[0x1004]);
        if pf != 0 {
            seam_call(seam, TILE_PARENT_CALL, lt, &[0xfcc, line_str, 1]);
        }
    }
    let _ = SEAM_CONSTRUCT;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moon_string_order() {
        let log = std::cell::RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            if c == STRING_BUILD {
                log.borrow_mut().push(a[0]);
            }
            0
        };
        let (mut obj, mut refs) = (Obj::new(None), vec![Obj::new(None)]);
        und_5770f0(
            &mut seam,
            &mut obj,
            &mut refs,
            1,
            2,
            [10, 11, 12, 13, 14, 15, 16],
            [1.0, 2.0, 3.0, 4.0, 5.0],
            7,
            0.5,
        );
        assert_eq!(log.borrow().clone(), vec![3, 5, 2, 6, 1, 7, 0]);
        assert_eq!(obj.f32_at(0x58), 1.0);
        assert_eq!(obj.word(0x6c), 7);
        assert_eq!(obj.f32_at(0x78), 0.5);
    }
}
