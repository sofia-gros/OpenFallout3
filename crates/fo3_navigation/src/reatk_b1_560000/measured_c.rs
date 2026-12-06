// 00571ff0: height query. Null ref/character -> false. Out-of-radius
// (radius < squared distance, strict): maybe notify, false. Height from the
// source origin, else the grid cell (float-to-int >> 12 minus origins; the
// single-cell case uses (0,0)). Then height + offset < pos.z decides via the
// character flag query; otherwise true.
pub fn height_query_00571ff0(has_ref: bool, has_char: bool, dist_sq: f32, radius: f32,
                             char_flag: bool, notify_result: bool, source_z: Option<f32>,
                             cells: i32, grid: &dyn Fn(i32, i32) -> f32,
                             cell_xy: (i32, i32), offset: f32, pos_z: f32,
                             log: &mut Vec<&'static str>) -> (bool, Option<f32>) {
    if !has_ref || !has_char { return (false, None); }
    if radius < dist_sq {
        if char_flag && notify_result { log.push("char_update_00571c20"); }
        return (false, None);
    }
    let height = if let Some(z) = source_z { z }
        else if cells > 1 { grid(cell_xy.0, cell_xy.1) } else { grid(0, 0) };
    if height + offset < pos_z { (char_flag, Some(height)) } else { (true, Some(height)) }
}
