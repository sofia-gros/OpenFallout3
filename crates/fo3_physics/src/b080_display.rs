//! B080 デバッグ表示形状系: 箱・矢印・接触点・円弧・錐体などの線分生成。
//! 生成順序と本数はトレース通り。描画先は LineHandler シーム。

use crate::b080_core::*;

/// 容量フラグ付きベクトル配列。
#[derive(Clone, Debug, Default)]
pub struct VecArray {
    /// 要素。
    pub data: Vec<Vec4>,
    /// 容量とフラグ。
    pub capacity_and_flags: u32,
    /// 成長要求 (要素数, 要素サイズ) の記録シーム。
    pub grow_requests: Vec<(u32, u32)>,
}
impl VecArray {
    /// 容量。
    pub fn capacity(&self) -> u32 { capacity_of(self.capacity_and_flags) }
    /// 成長シーム: 要求を記録し容量を確保する。
    pub fn grow_to(&mut self, want: u32, elem: u32) {
        self.grow_requests.push((want, elem));
        if self.capacity() < want {
            self.capacity_and_flags = (self.capacity_and_flags & 0xc000_0000) | want;
            self.data.resize(want as usize, Vec4::zero());
        }
    }
    /// サイズを設定する (確保済み前提で切り詰め/延長)。
    pub fn set_size(&mut self, n: usize) { self.data.resize(n, Vec4::zero()); }
}

/// 箱の辺24点を生成する (G032:85)。
pub fn display_box(half_extents: &Vec4, transform: &Transform, lines: &mut VecArray) {
    let capacity = lines.capacity();
    if capacity < 24 {
        let grow = capacity * 2;
        lines.grow_to(if grow > 24 { grow } else { 24 }, 16);
    }
    lines.set_size(24);
    let mut corners = [Vec4::zero(); 8];
    for i in 0..8 {
        let mut v = *half_extents;
        if i & 1 != 0 { v.v[0] *= -1.0; }
        if i & 2 != 0 { v.v[1] *= -1.0; }
        if i & 4 != 0 { v.v[2] *= -1.0; }
        corners[i] = transform.transform_pos(&v);
    }
    let mut k = 0usize;
    for i in 0..8 {
        let mut bit = 1usize;
        while bit < 8 {
            let j = bit ^ i;
            if i < j {
                lines.data[k] = corners[i]; k += 1;
                lines.data[k] = corners[j]; k += 1;
            }
            bit += bit;
        }
    }
}

/// 矢印を表示する (G032:88)。方向が微小なら何もしない。
pub fn display_arrow<H: LineHandler>(from: &Vec4, dir: &Vec4, handler: &mut H, color: u32, id: i32) {
    let d = *dir;
    if d.length_squared3() < 1.1920928955078125e-07 { return; }
    let to = from.add4(&d);
    let mut ort = calculate_perpendicular_vector(&d);
    ort = ort.normalize3();
    ort = ort.mul4(d.length3());
    let c = 0.85f32;
    let p = Vec4::interpolate4(from, &to, c);
    let left = p.add_mul4(&ort, 1.0 - c);
    let right = p.add_mul4(&ort, c - 1.0);
    handler.display_line(from, &to, color, id);
    handler.display_line(&to, &left, color, id);
    handler.display_line(&to, &right, color, id);
}

/// 接触点 (位置と分離法線)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ContactPointView {
    /// 位置。
    pub position: Vec4,
    /// 法線。
    pub normal: Vec4,
}

/// アイランド内の単純拘束マネージャの接触点を矢印表示する (G032:89)。
pub fn display_island_contacts<H: LineHandler>(
    managers: &[Option<&Vec<ContactPointView>>], handler: &mut H, color: u32, tag: i32,
) {
    for m in managers {
        if let Some(points) = m {
            for p in points.iter() {
                display_arrow(&p.position, &p.normal, handler, color, tag);
            }
        }
    }
}

/// 三角形描画シーム。
pub trait TriangleDrawer {
    /// 中心と2点で三角形辺を描く。
    fn draw_tri_edge(&mut self, center: &Vec4, a: &Vec4, b: &Vec4, color: u32, opacity: f32);
}

/// 2つの三角形 (6辺) を描く (G032:98)。
#[allow(clippy::too_many_arguments)]
pub fn display_two_triangles<D: TriangleDrawer>(
    drawer: &mut D, center_a: &Vec4, center_b: &Vec4,
    a: &[Vec4; 3], b: &[Vec4; 3], opacity: f32,
) {
    let c0 = color_from_rgba(1.0, 1.0, 0.0, 1.0);
    let c1 = color_from_rgba(1.0, 0.5, 0.0, 1.0);
    let c2 = color_from_rgba(1.0, 0.0, 1.0, 1.0);
    drawer.draw_tri_edge(center_a, &a[0], &a[1], 0xffff0000, opacity);
    drawer.draw_tri_edge(center_a, &a[1], &a[2], 0xff008000, opacity);
    drawer.draw_tri_edge(center_a, &a[2], &a[0], 0xff0000ff, opacity);
    drawer.draw_tri_edge(center_b, &b[0], &b[1], c0, opacity);
    drawer.draw_tri_edge(center_b, &b[1], &b[2], c1, opacity);
    drawer.draw_tri_edge(center_b, &b[2], &b[0], c2, opacity);
}

/// 円弧の点列を生成する (G032:102)。
pub fn display_arc(
    center: &Vec4, axis: &Vec4, start_dir: &Vec4, radius: f32,
    start_angle: f32, end_angle: f32, num_segments: i32, points: &mut VecArray,
) {
    let step = (end_angle - start_angle) / num_segments as f32;
    let rotation = Quat::from_axis_angle(axis, start_angle);
    let mut current = start_dir.mul4(radius);
    current = Rotation::from_quat(&rotation).rotate_dir(&current);
    current = current.add4(center);
    let step_rotation = Rotation::from_quat(&Quat::from_axis_angle(axis, step));
    let count = num_segments + 2;
    let capacity = points.capacity();
    if (capacity as i32) < count {
        let grow = capacity * 2;
        points.grow_to(if count as u32 > grow { count as u32 } else { grow }, 16);
    }
    points.set_size(count as usize);
    points.data[0] = current;
    let origin = *center;
    let mut previous = current;
    for i in 0..=num_segments {
        let mut next = previous.sub4(&origin);
        next = step_rotation.rotate_dir(&next);
        next = next.add4(&origin);
        points.data[(i + 1) as usize] = next;
        current = next;
        previous = current;
    }
}

/// 4点保持体 (G032:107)。引数の受取り順は a, c, b, d (b と c が入れ替わる)。
#[derive(Clone, Copy, Debug, Default)]
pub struct FourPoints {
    /// 基底種別 (7)。
    pub base_kind: i32,
    /// a = 第1引数。
    pub a: Vec4,
    /// b = 第3引数。
    pub b: Vec4,
    /// c = 第2引数。
    pub c: Vec4,
    /// d = 第4引数。
    pub d: Vec4,
}
impl FourPoints {
    /// 生成する。
    pub fn new(pa: &Vec4, pb: &Vec4, pc: &Vec4, pd: &Vec4) -> Self {
        Self { base_kind: 7, a: *pa, b: *pc, c: *pb, d: *pd }
    }
}

/// 4x4行列から12本のベクトルへ複写パターンを適用する (G032:109)。
pub fn fill_matrix_vectors(m: &[f32; 16], out: &mut VecArray) {
    let capacity = out.capacity();
    if capacity < 12 {
        let mut want = capacity + capacity;
        if want <= 12 { want = 12; }
        out.grow_to(want, 0x10);
    }
    out.set_size(12);
    // トレースの書込み順: 行0, 行1, 行1, 行2, 行2, 行3, 行3, 行0, 行0, 行2, 行1, 行3
    let order = [0usize, 1, 1, 2, 2, 3, 3, 0, 0, 2, 1, 3];
    for (i, row) in order.iter().enumerate() {
        let s = row * 4;
        out.data[i] = Vec4::new(m[s], m[s + 1], m[s + 2], m[s + 3]);
    }
}

/// 値保持体のセッタ (G032:111)。代入順: f1, b0..b3, a0..a3, mode, f2。
#[derive(Clone, Copy, Debug, Default)]
pub struct ValueHolder {
    /// 第1浮動小数。
    pub f1: f32,
    /// b 配列。
    pub b: [f32; 4],
    /// a 配列。
    pub a: [f32; 4],
    /// 種別。
    pub mode: i32,
    /// 第2浮動小数。
    pub f2: f32,
}
impl ValueHolder {
    /// 値を設定する。
    pub fn set_values(&mut self, first: f32, second: f32, kind: i32, a: &[f32; 4], b: &[f32; 4]) {
        self.f1 = first;
        self.b = *b;
        self.a = *a;
        self.mode = kind;
        self.f2 = second;
    }
}

/// 錐体の周点列を生成する (G032:114)。
pub fn display_cone_points(
    start_pos: &Vec4, direction: &Vec4, cone_height: f32, cone_angle: f32,
    num_segments: i32, cone_points: &mut VecArray,
) {
    cone_points.set_size(num_segments as usize);
    let mut perp = calculate_perpendicular_vector(direction);
    perp = perp.normalize3();
    let q1 = Quat::from_axis_angle(&perp, cone_angle);
    // 周方向の刻み角は原典の倍精度定数 6.2831854820251465 を区間数で割り単精度化する。
    let q2 = Quat::from_axis_angle(direction, (6.2831854820251465f64 / num_segments as f64) as f32);
    let mut offset_dir = Rotation::from_quat(&q1).rotate_dir(direction);
    let step_rot = Rotation::from_quat(&q2);
    for i in 0..num_segments {
        let mut p = *start_pos;
        p = p.add_mul4(&offset_dir, cone_height);
        cone_points.data[i as usize] = p;
        offset_dir = step_rot.rotate_dir(&offset_dir);
    }
}

/// 錐体扇形の点列を組み立てる (G032:115・部分)。
///
/// 錐体周点 (シーム入力) を使い、各区間につき 中心点・周点・周点・次周点 を並べる。
pub fn assemble_cone_fan(center: &Vec4, cone_points: &[Vec4], out: &mut VecArray) {
    let n = cone_points.len() as i32 * 4;
    let cap = out.capacity() as i32;
    if cap < n {
        let mut g = cap * 2;
        if n >= g { g = n; }
        out.grow_to(g as u32, 16);
    }
    out.set_size(n as usize);
    let count = cone_points.len();
    for i in 0..count {
        let base = i * 4;
        out.data[base] = *center;
        out.data[base + 1] = cone_points[i];
        out.data[base + 2] = cone_points[i];
        out.data[base + 3] = cone_points[(i + 1) % count.max(1)];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn box_lines_24() {
        let mut lines = VecArray::default();
        display_box(&Vec4::new(1.0, 2.0, 3.0, 0.0), &Transform::identity(), &mut lines);
        assert_eq!(lines.data.len(), 24);
        assert_eq!(lines.data[0], Vec4::new(1.0, 2.0, 3.0, 0.0));
    }
    #[test]
    fn arrow_three_lines() {
        let mut h = RecordedLines::default();
        display_arrow(&Vec4::zero(), &Vec4::new(1.0, 0.0, 0.0, 0.0), &mut h, 7, 3);
        assert_eq!(h.lines.len(), 3);
        let mut h2 = RecordedLines::default();
        display_arrow(&Vec4::zero(), &Vec4::zero(), &mut h2, 7, 3);
        assert_eq!(h2.lines.len(), 0);
    }
    #[test]
    fn four_points_swap() {
        let f = FourPoints::new(&Vec4::new(1.0,0.0,0.0,0.0), &Vec4::new(2.0,0.0,0.0,0.0), &Vec4::new(3.0,0.0,0.0,0.0), &Vec4::new(4.0,0.0,0.0,0.0));
        assert_eq!(f.b.x(), 3.0); assert_eq!(f.c.x(), 2.0); assert_eq!(f.base_kind, 7);
    }
    #[test]
    fn arc_count() {
        let mut pts = VecArray::default();
        display_arc(&Vec4::zero(), &Vec4::new(0.0,0.0,1.0,0.0), &Vec4::new(1.0,0.0,0.0,0.0), 2.0, 0.0, 1.0, 4, &mut pts);
        assert_eq!(pts.data.len(), 6);
        assert_eq!(pts.data[0], Vec4::new(2.0, 0.0, 0.0, 0.0));
    }
    #[test]
    fn matrix_fill_order() {
        let m: [f32; 16] = [0.0,1.0,2.0,3.0, 4.0,5.0,6.0,7.0, 8.0,9.0,10.0,11.0, 12.0,13.0,14.0,15.0];
        let mut out = VecArray::default();
        fill_matrix_vectors(&m, &mut out);
        assert_eq!(out.data.len(), 12);
        assert_eq!(out.data[2], Vec4::new(4.0, 5.0, 6.0, 7.0));
        assert_eq!(out.data[11], Vec4::new(12.0, 13.0, 14.0, 15.0));
    }
}
