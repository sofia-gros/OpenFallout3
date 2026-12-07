//! B080 拘束デバッグ描画系: チェーン・プーリー・平面・ホイール等の線分生成。
//! 変換済みピボット等の入力は引数で受け、線分の計算順序はトレース通り。

use crate::b080_core::*;

/// 汎用リスナ (シーム)。
pub trait FireListener {
    /// 2点と色で発火する。
    fn fire(&mut self, a: &Vec4, b: &Vec4, color: u32, tag: i32);
}

/// チェーンの各リンクを描く (G032:118)。
///
/// pivots は (種別, ピボットA, ピボットB) の列。種別 100/101/102 のみ対象。
pub fn draw_chain<H: LineHandler>(
    handler: &mut H, listener: &mut dyn FireListener,
    bodies: &[(Transform, Transform)], pivots: &[(i32, Vec4, Vec4)], tag: i32,
) {
    let pair_count = if bodies.is_empty() { 0 } else { bodies.len() - 1 };
    for i in 0..pair_count {
        let (ta, tb) = (&bodies[i].0, &bodies[i + 1].0);
        let _ = (ta, tb);
        let (kind, pa, pb) = &pivots[i];
        if !(100..=102).contains(kind) { continue; }
        let wb = bodies[i + 1].1.transform_pos(pb);
        let wa = bodies[i].1.transform_pos(pa);
        listener.fire(&wa, &wb, 0xffff0000, tag);
        let _ = handler;
    }
}

/// プーリーを描く (G032:119)。
pub fn draw_pulley<H: LineHandler>(
    handler: &mut H, pivot_a_world: &Vec4, pivot_b_world: &Vec4,
    fixed_a: &Vec4, fixed_b: &Vec4, leverage_b: f32, rotation_b: &Rotation, tag: i32,
) {
    handler.display_line(fixed_a, fixed_b, COLOR_GREY75, tag);
    handler.display_line(pivot_a_world, fixed_a, COLOR_WHITE, tag);
    let num_lines = leverage_b.max(1.0) as i32;
    let shift0 = Vec4::new(0.07, 0.0, 0.0, 0.0);
    let shift = rotation_b.rotate_dir(&shift0);
    let base = shift.mul4(-0.5 * (num_lines - 1) as f32);
    for i in 0..num_lines {
        let this_shift = base.add_mul4(&shift, i as f32);
        let a = pivot_b_world.add4(&this_shift);
        let b = fixed_b.add4(&this_shift);
        handler.display_line(&a, &b, COLOR_WHITE, tag);
    }
}

/// 点-平面拘束を描く (G032:120)。`other_factor` はトレースの係数データ値。
pub fn draw_point_to_plane<H: LineHandler>(
    handler: &mut H, pivot_b_world: &Vec4, pivot_a_world: &Vec4, body_a_pos: &Vec4,
    rotation_b: &Rotation, transform_b: &Transform, axis_index: usize, other_factor: f32, tag: i32,
) {
    let col = |i: usize| transform_b.rotation.column(i);
    let perp0 = rotation_b.rotate_dir(&col((axis_index + 1) % 3));
    let perp1 = rotation_b.rotate_dir(&col((axis_index + 2) % 3));
    let mut lines = [(Vec4::zero(), Vec4::zero()); 6];
    for j in 0..2 {
        for i in -1i32..=1 {
            let (v0, v1) = if j == 1 { (perp0, perp1) } else { (perp1, perp0) };
            let idx = (j * 3 + i + 1) as usize;
            let mut a = *pivot_b_world;
            let mut b = *pivot_b_world;
            a = a.add_mul4(&v0, 2.0);
            b = b.add_mul4(&v0, -2.0);
            a = a.add_mul4(&v1, i as f32 * other_factor);
            b = b.add_mul4(&v1, i as f32 * other_factor);
            lines[idx] = (a, b);
        }
    }
    let grey = color_from_rgba(0.8, 0.8, 0.8, 1.0);
    for l in lines { handler.display_line(&l.0, &l.1, grey, tag); }
    let blue = color_from_rgba(0.3, 0.3, 0.8, 1.0);
    handler.display_line(pivot_a_world, body_a_pos, blue, tag);
}

/// シーン点列を線で結ぶ (G032:121)。色は (0, green, 1, 1) の詰め込みで green はデータ値。
pub fn draw_scene_points_colored<H: LineHandler>(
    handler: &mut H, world: &Transform, points: &[Vec4], green: f32, id: i32,
) {
    let color = color_from_rgba(0.0, green, 1.0, 1.0);
    for i in 1..points.len() {
        let a = world.transform_pos(&points[i]);
        let b = world.transform_pos(&points[i - 1]);
        handler.display_line(&a, &b, color, id);
    }
}

/// ホイール拘束を描く (G032:122)。
#[allow(clippy::too_many_arguments)]
pub fn draw_wheel<H: LineHandler>(
    handler: &mut H, pivot_a: &Vec4, pivot_b: &Vec4, line_length: f32,
    rotation_a: &Rotation, rotation_b: &Rotation,
    suspension_axis_b: &Vec4, perp_suspension_b: &Vec4, steering_axis_b: &Vec4, axle_a: &Vec4,
    suspension_min: f32, suspension_max: f32, tag: i32,
) {
    handler.display_line(pivot_a, pivot_b, COLOR_RED, tag);
    let suspension_axis = rotation_b.rotate_dir(suspension_axis_b);
    let p1 = suspension_axis.mul4(line_length * -0.5).add4(pivot_b);
    let p2 = suspension_axis.mul4(line_length * 0.5).add4(pivot_b);
    handler.display_line(&p1, &p2, COLOR_GREEN, tag);
    let perp = rotation_b.rotate_dir(perp_suspension_b);
    for limit in [suspension_max, suspension_min] {
        let base = suspension_axis.mul4(limit).add4(pivot_b);
        let start = perp.mul4(line_length * 0.1).add4(&base);
        let end = perp.mul4(line_length * -0.1).add4(&base);
        handler.display_line(&start, &end, COLOR_WHITE, tag);
    }
    let steering = rotation_b.rotate_dir(steering_axis_b);
    let p1 = steering.mul4(line_length * -0.5).add4(pivot_b);
    let p2 = steering.mul4(line_length * 0.5).add4(pivot_b);
    handler.display_line(&p1, &p2, COLOR_YELLOW, tag);
    let axle = rotation_a.rotate_dir(axle_a);
    let p1 = axle.mul4(line_length * -0.5).add4(pivot_a);
    let p2 = axle.mul4(line_length * 0.5).add4(pivot_a);
    handler.display_line(&p1, &p2, color_from_rgba(0.0, 0.0, 1.0, 1.0), tag);
}

/// 始点から方向へ半径分進んだ点を経由して終点へ描く (G032:123)。
pub fn draw_radius_line<H: LineHandler>(
    handler: &mut H, start: &Vec4, end: &Vec4, radius: f32, tag: i32,
) {
    let mut dir = end.sub4(start);
    let len_sq = dir.v[0]*dir.v[0] + dir.v[1]*dir.v[1] + dir.v[2]*dir.v[2];
    let inv = if len_sq != 0.0 { 1.0 / len_sq.sqrt() } else { 0.0 };
    for i in 0..4 { dir.v[i] *= inv; }
    for i in 0..4 { dir.v[i] *= radius; }
    let mid = start.add4(&dir);
    let color = color_from_rgba(0.0, 0.5, 1.0, 1.0);
    handler.display_line(start, &mid, color, tag);
    handler.display_line(&mid, end, 0xffff0000, tag);
}

/// リミット軸と両端バーを描く (G032:124)。
#[allow(clippy::too_many_arguments)]
pub fn draw_limit_axis<H: LineHandler>(
    handler: &mut H, point_b: &Vec4, point_a: &Vec4, axis: &Vec4, perp: &Vec4,
    minimum: f32, maximum: f32, unbounded_value: f32, scale: f32, tag: i32,
) {
    handler.display_line(point_a, point_b, 0xffff0000, tag);
    let color = color_from_rgba(0.0, 0.5, 1.0, 1.0);
    if maximum != unbounded_value {
        let p1 = axis.mul4(maximum).add4(point_b);
        let p0 = axis.mul4(minimum).add4(point_b);
        handler.display_line(&p0, &p1, color, tag);
    } else {
        let p1 = axis.mul4(scale).add4(point_b);
        let p0 = axis.mul4(-scale).add4(point_b);
        handler.display_line(&p0, &p1, color, tag);
    }
    for value in [minimum, maximum] {
        let point = axis.mul4(value).add4(point_b);
        let bar_a = perp.mul4(scale * 0.5).add4(&point);
        let bar_b = perp.mul4(scale * -0.5).add4(&point);
        handler.display_line(&bar_a, &bar_b, 0xffffffff, tag);
    }
}

/// 方向バーを描く (G032:126)。
pub fn draw_direction_bar<H: LineHandler>(
    handler: &mut H, point_a: &Vec4, point_b: &Vec4, dir: &Vec4, scale: f32, tag: i32,
) {
    handler.display_line(point_a, point_b, 0xffff0000, tag);
    let a = dir.mul4(scale * 0.5).add4(point_b);
    let b = dir.mul4(scale * -0.5).add4(point_b);
    let color = color_from_rgba(0.0, 0.5, 1.0, 1.0);
    handler.display_line(&b, &a, color, tag);
}

/// 項目テーブル経由で値4つを各宛先へ書く (G032:132)。
///
/// 宛先は (データ添字 * 0x50 + オフセット + 0x20) バイトの位置を
/// フラットな f32 領域の添字に換算したものとして表す。
pub fn write_entry_values(
    arena: &mut [f32], pairs: &[(usize, usize)], entry_index: usize, entry_count: usize,
    values: &[f32; 4],
) {
    for i in 0..entry_count {
        let (data, offset) = pairs[entry_index + i];
        let dest = (data * 0x50 + offset + 0x20) / 4;
        arena[dest] = values[0];
        arena[dest + 1] = values[1];
        arena[dest + 2] = values[2];
        arena[dest + 3] = values[3];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn radius_line_zero_dir() {
        let mut h = RecordedLines::default();
        draw_radius_line(&mut h, &Vec4::new(1.0,0.0,0.0,0.0), &Vec4::new(1.0,0.0,0.0,0.0), 2.0, 1);
        assert_eq!(h.lines.len(), 2);
        assert_eq!(h.lines[0].1, Vec4::new(1.0,0.0,0.0,0.0));
    }
    #[test]
    fn pulley_lines() {
        let mut h = RecordedLines::default();
        draw_pulley(&mut h, &Vec4::zero(), &Vec4::zero(), &Vec4::new(1.0,0.0,0.0,0.0), &Vec4::new(2.0,0.0,0.0,0.0), 2.7, &Rotation::identity(), 1);
        // 固定線1 + 白線1 + leverage 由来2 = 4
        assert_eq!(h.lines.len(), 4);
    }
    #[test]
    fn entry_write() {
        let mut arena = vec![0.0f32; 64];
        write_entry_values(&mut arena, &[(0, 0)], 0, 1, &[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(&arena[8..12], &[1.0, 2.0, 3.0, 4.0]);
    }
    #[test]
    fn wheel_lines() {
        let mut h = RecordedLines::default();
        draw_wheel(&mut h, &Vec4::zero(), &Vec4::new(1.0,0.0,0.0,0.0), 2.0, &Rotation::identity(), &Rotation::identity(),
            &Vec4::new(0.0,1.0,0.0,0.0), &Vec4::new(1.0,0.0,0.0,0.0), &Vec4::new(0.0,0.0,1.0,0.0), &Vec4::new(1.0,0.0,0.0,0.0), -1.0, 1.0, 1);
        assert_eq!(h.lines.len(), 6);
    }
}
