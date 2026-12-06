// ---------- 0x005bf8e0 ----------
use crate::reatk_b1_5a0000a::mod_a_005bd410::Point3;
pub struct GridSeams {
    pub dim: u32,
    pub cell_w: f32,
    pub cell_h: f32,
    pub bounds_min: Point3,
    pub corner: Box<dyn Fn(u32, u32) -> Point3>,
    pub height_probe: Box<dyn Fn(u16, Point3) -> bool>,
    pub segments_intersect: Box<dyn Fn(Point3, Point3, Point3, Point3) -> bool>,
}

pub fn build_triangle_grid(
    triangles: &[[u16; 3]],
    vertices: &[Point3],
    seams: &GridSeams,
    added: &mut Vec<(u16, u32, u32)>,
    events: &mut Vec<String>,
) {
    events.push("reset_grid".into());
    if triangles.is_empty() {
        return;
    }
    events.push("init_grid".into());
    let dim = seams.dim;
    for (t, tri) in triangles.iter().enumerate() {
        let mut verts = [Point3 { x: 0.0, y: 0.0, z: 0.0 }; 3];
        let mut min_x = f32::MAX;
        let mut max_x = -f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_y = -f32::MAX;
        let mut cells = [(0u32, 0u32); 3];
        for v in 0..3 {
            let p = vertices[tri[v] as usize];
            verts[v] = p;
            if p.x < min_x { min_x = p.x; }
            if p.x > max_x { max_x = p.x; }
            if p.y < min_y { min_y = p.y; }
            if p.y > max_y { max_y = p.y; }
            let mut cx = ((p.x - seams.bounds_min.x) / seams.cell_w).floor() as u32;
            let mut cy = ((p.y - seams.bounds_min.y) / seams.cell_h).floor() as u32;
            if cx >= dim { cx = dim - 1; }
            if cy >= dim { cy = dim - 1; }
            cells[v] = (cx, cy);
        }
        let _ = (min_x, max_x, min_y, max_y);
        let min_cx = cells.iter().map(|c| c.0).min().unwrap();
        let max_cx = cells.iter().map(|c| c.0).max().unwrap();
        let min_cy = cells.iter().map(|c| c.1).min().unwrap();
        let max_cy = cells.iter().map(|c| c.1).max().unwrap();
        if min_cx == max_cx && min_cy == max_cy {
            added.push((t as u16, min_cx, min_cy));
            continue;
        }
        for x in min_cx..=max_cx {
            for y in min_cy..=max_cy {
                if cells.contains(&(x, y)) {
                    added.push((t as u16, x, y));
                    continue;
                }
                let corner = (seams.corner)(x, y);
                let right = (seams.corner)(x + 1, y);
                let upper = (seams.corner)(x, y + 1);
                let upper_right = (seams.corner)(x + 1, y + 1);
                // Canon's second vertex test uses vertices[2].y for the lower bound (as written).
                let inside = |idx: usize, low_y: f32| {
                    verts[idx].x <= upper_right.x && verts[idx].y <= upper_right.y
                        && verts[idx].x >= corner.x && low_y >= corner.y
                };
                if inside(0, verts[0].y) || inside(1, verts[2].y) || inside(2, verts[2].y) {
                    added.push((t as u16, x, y));
                    continue;
                }
                let corners = [corner, right, upper, upper_right];
                if corners.iter().any(|c| (seams.height_probe)(t as u16, *c)) {
                    added.push((t as u16, x, y));
                    continue;
                }
                let cell_edges = [(corner, right), (right, upper_right), (upper_right, upper), (upper, corner)];
                let tri_edges = [(verts[0], verts[1]), (verts[1], verts[2]), (verts[2], verts[0])];
                let mut hit = false;
                for (cs, ce) in cell_edges {
                    for (ts, te) in tri_edges {
                        if (seams.segments_intersect)(cs, ce, ts, te) {
                            hit = true;
                            break;
                        }
                    }
                    if hit { break; }
                }
                if hit {
                    added.push((t as u16, x, y));
                }
            }
        }
    }
}
