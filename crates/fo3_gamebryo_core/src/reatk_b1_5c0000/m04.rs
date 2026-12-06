//! Numeric / geometry bodies.

/// 005d20a0: count field zero -> None; otherwise base + (count*15)*4 - 0x3c, count read once as unsigned.
pub fn v005d20a0(base: i32, count: u32) -> Option<i32> { if count == 0 { None } else { Some(base + (count as i32 * 15) * 4 - 0x3c) } }
/// 005cd9e0: weight = clamp(radius - distance(position, object_position), 0, radius); distance is the 3D length of the difference.
pub fn v005cd9e0(pos: (f32, f32, f32), obj: (f32, f32, f32), radius: f32) -> f32 {
    let d = ((obj.0 - pos.0).powi(2) + (obj.1 - pos.1).powi(2) + (obj.2 - pos.2).powi(2)).sqrt();
    let mut v = radius - d; if v > radius { v = radius; } else if v < 0.0 { v = 0.0; } v
}
#[derive(Debug, PartialEq)]
pub struct StepGrid { pub count: u32, pub step_x: f32, pub step_y: f32, pub alloc: u32 }
/// 005c3860: count = 1 when distance<=16 else clamp(distance/50+2, 2, 12) (upper checked first); steps are (end-start)/count, stored as absolute values; allocation is count*count elements.
pub fn v005c3860(start: (f32, f32), end: (f32, f32), distance: u32) -> StepGrid {
    let dx = end.0 - start.0; let dy = end.1 - start.1;
    let count = if distance <= 16 { 1 } else { let mut c = distance / 50 + 2; if c > 12 { c = 12; } else if c < 2 { c = 2; } c };
    let inv = 1.0f32 / count as f32;
    StepGrid { count, step_x: (inv * dx).abs(), step_y: (inv * dy).abs(), alloc: count * count }
}
/// 005cc250: with settings and time>100: horizontal dist2 < range*0.25*range and vertical dist2 < horizontal -> true. Otherwise identity equality (id and index).
/// Arguments: settings=(time,range), input_pos, self_pos, (input_id,input_index), (self_id,self_index).
pub fn v005cc250(settings: Option<(f32, f32)>, input_pos: (f32, f32, f32), self_pos: (f32, f32, f32), input_key: (i32, i32), self_key: (i32, i32)) -> bool {
    if let Some((time, range)) = settings {
        if time > 100.0 {
            let dx = self_pos.0 - input_pos.0; let dy = self_pos.1 - input_pos.1; let dz = self_pos.2 - input_pos.2;
            let horizontal = dx * dx + dy * dy;
            if horizontal < range * 0.25 * range { let vertical = dz * dz; if vertical < horizontal { return true; } }
        }
    }
    input_key.0 == self_key.0 && input_key.1 == self_key.1
}
/// 005c3660: outside the closed bounds -> None. Inside: cell indices are floor((p-min)/cell) clamped to count-1, index = iy*count+ix.
pub fn v005c3660(point: (f32, f32), min_x: f32, max_x: f32, min_y: f32, max_y: f32, cell_w: f32, cell_h: f32, count: u32) -> Option<usize> {
    if point.0 < min_x || point.0 > max_x || point.1 < min_y || point.1 > max_y { return None; }
    let mut ix = ((point.0 - min_x) / cell_w).floor() as u32;
    let mut iy = ((point.1 - min_y) / cell_h).floor() as u32;
    if ix >= count { ix = count - 1; } if iy >= count { iy = count - 1; }
    Some((iy * count + ix) as usize)
}
/// 005c29f0: mesh seam present (Some) is not modelled here (named seam in MAPPING); without mesh: inside the box -> the zero seam value; outside: per-axis (p-hi) / (p-lo) / 0.
pub fn v005c29f0(mesh_best: Option<(f32, f32, f32)>, p: (f32, f32, f32), lo: (f32, f32, f32), hi: (f32, f32, f32), _zero_seam: (f32, f32, f32)) -> (f32, f32, f32) {
    if let Some(best) = mesh_best { return (best.0 - p.0, best.1 - p.1, best.2 - p.2); }
    if p.0 >= lo.0 && p.0 <= hi.0 && p.1 >= lo.1 && p.1 <= hi.1 && p.2 >= lo.2 && p.2 <= hi.2 { return (0.0, 0.0, 0.0); }
    let axis = |v: f32, l: f32, h: f32| if v > h { v - h } else if v < l { v - l } else { 0.0 };
    (axis(p.0, lo.0, hi.0), axis(p.1, lo.1, hi.1), axis(p.2, lo.2, hi.2))
}
/// 005ce230: active+finder hit with matching target -> true; target==last -> false; horizontal dist2 < range^2 -> false; active and the stored point is closer (v.sq < u.sq) -> false; otherwise probe seam: absent -> true, present -> is_below result.
pub fn v005ce230(active: bool, finder_hit: Option<(i32, i16)>, target_pos: (f32, f32, f32), settings_pos: (f32, f32, f32), range: f32, target_is_last: bool, probe_below: Option<bool>, target_key: (i32, i16), stored_point: (f32, f32, f32)) -> bool {
    if active { if let Some(hit) = finder_hit { if target_key == hit { return true; } } }
    if target_is_last { return false; }
    let dx = settings_pos.0 - target_pos.0; let dy = settings_pos.1 - target_pos.1;
    let d2 = dx * dx + dy * dy;
    if d2 < range * range { return false; }
    if active {
        let ux = stored_point.0 - target_pos.0; let uy = stored_point.1 - target_pos.1; let uz = stored_point.2 - target_pos.2;
        let vx = settings_pos.0 - stored_point.0; let vy = settings_pos.1 - stored_point.1; let vz = settings_pos.2 - stored_point.2;
        if vx * vx + vy * vy + vz * vz < ux * ux + uy * uy + uz * uz { return false; }
    }
    match probe_below { None => true, Some(b) => b }
}
/// 005c87e0: flag-bit classification, checks in original order.
pub fn v005c87e0(flags: u32) -> i32 {
    let f = flags;
    if ((f >> 13) & 7) as u8 > 0 { return if ((f >> 8) & 1) as u8 != 0 { 12 } else { 11 }; }
    if ((f >> 6) & 1) as u8 != 0 { if f & 0x400 > 0 { return 5; } return if ((f >> 9) & 1) as u8 != 0 { 8 } else { 13 }; }
    if ((f >> 9) & 1) as u8 != 0 { return 7; }
    if ((f >> 4) & 1) as u8 != 0 { return 14; }
    if f & 0x400 > 0 { return 4; }
    if ((f >> 12) & 1) as u8 != 0 { return 9; }
    let mut result = 0; if ((f >> 31) & 1) as u8 != 0 { result = 16; } result
}
/// 005d1eb0: slot==2 -> unchanged. value clamped to 15. shift=slot*6+16; clear 0x3f<<shift; if value>0 set value<<shift, and when value>1 also flag bits at shift+4 and shift+5.
pub fn v005d1eb0(flags: u32, slot: u32, value_in: u32, flag4: bool, flag5: bool) -> u32 {
    if slot == 2 { return flags; }
    let mut value = value_in; if value > 15 { value = 15; }
    let shift = slot * 6 + 16;
    let mut flags = flags & !(0x3fu32 << shift);
    if value > 0 { let mut bits = value << shift; if value > 1 { let s2 = shift + 4; bits |= ((flag4 as u32) << s2) | ((flag5 as u32) << (s2 + 1)); } flags |= bits; }
    flags
}
