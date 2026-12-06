// ---- 0x005be830: remove a triangle range from the grid --------------------
#[derive(Clone, Copy, Default)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy)]
pub struct TriangleIdx {
    pub a: u16,
    pub b: u16,
    pub c: u16,
}

pub trait GridSeams {
    fn locate(&mut self, p: &Point3) -> (u32, u32); // -> (row, column)
    fn cell_find(&mut self, row: u32, column: u32, triangle: u32) -> i32;
    fn cell_remove_fast(&mut self, row: u32, column: u32, index: i32, count: i32);
}

fn include_point(min: &mut Point3, max: &mut Point3, p: Point3) {
    if p.x < min.x { min.x = p.x; }
    if p.y < min.y { min.y = p.y; }
    if p.z < min.z { min.z = p.z; }
    if p.x > max.x { max.x = p.x; }
    if p.y > max.y { max.y = p.y; }
    if p.z > max.z { max.z = p.z; }
}

// 0x005be830. Include() itself is a seam-level helper in canon; the min/max
// fold order (a, b, c) and per-component compare order follow the canon
// helper's observed use. z of min/max starts at 0.0 each iteration.
pub fn remove_triangle_range<S: GridSeams>(
    triangles: &[TriangleIdx],
    vertices: &[Point3],
    first: u16,
    last: u16,
    seams: &mut S,
) -> bool {
    let mut triangle = first as u32;
    if triangle <= last as u32 {
        // canon sets z once, before the loop; only x/y reset per iteration.
        let mut minimum = Point3 { x: 0.0, y: 0.0, z: 0.0 };
        let mut maximum = Point3 { x: 0.0, y: 0.0, z: 0.0 };
        loop {
            minimum.x = f32::MAX;
            minimum.y = f32::MAX;
            maximum.x = -f32::MAX;
            maximum.y = -f32::MAX;
            let t = triangles[triangle as usize];
            include_point(&mut minimum, &mut maximum, vertices[t.a as usize]);
            include_point(&mut minimum, &mut maximum, vertices[t.b as usize]);
            include_point(&mut minimum, &mut maximum, vertices[t.c as usize]);
            let (min_row, min_column) = seams.locate(&minimum);
            let (max_row, max_column) = seams.locate(&maximum);
            let column_limit = max_column;
            let mut row = min_row;
            while row <= max_row {
                let mut column = min_column;
                while column <= column_limit {
                    let index = seams.cell_find(row, column, triangle);
                    seams.cell_remove_fast(row, column, index, 1);
                    column += 1;
                }
                row += 1;
            }
            triangle += 1;
            if !(triangle <= last as u32) { break; }
        }
    }
    true
}

