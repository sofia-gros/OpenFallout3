// ---- 0x005ba540: collect grid cells under a triangle ----------------------------
// Trace: clear the output array (no shrink); fold min/max row/column over
// the 3 vertices' grid coords (max starts 0, min starts 0xFFFFFFFF); scan
// rows min..=max and columns min..=max, adding width*r+c when the grid test
// passes; return the array size. Cell index arithmetic: width (u32
// elements) * r + c — element units, not bytes.
pub trait CellCollectSeams {
    fn vertex(&mut self, triangle: u16, i: u32) -> usize;
    fn cell_coords(&mut self, vertex: usize) -> (u32, u32);
    fn grid_test(&mut self, triangle: u16, cell: u32) -> bool;
    fn grid_width(&mut self) -> u32;
}

// 0x005ba540
pub fn collect_triangle_cells<S: CellCollectSeams>(triangle: u16, seams: &mut S) -> Vec<u32> {
    let mut cells: Vec<u32> = Vec::new();
    let mut max_row = 0u32;
    let mut min_row = 0xffff_ffffu32;
    let mut max_column = 0u32;
    let mut min_column = 0xffff_ffffu32;
    for i in 0..3u32 {
        let v = seams.vertex(triangle, i);
        let (row, column) = seams.cell_coords(v);
        if row > max_row { max_row = row; }
        if row < min_row { min_row = row; }
        if column > max_column { max_column = column; }
        if column < min_column { min_column = column; }
    }
    let width = seams.grid_width();
    let mut r = min_row;
    while r < max_row + 1 {
        let mut c = min_column;
        while c < max_column + 1 {
            let cell = width * r + c;
            if seams.grid_test(triangle, cell) {
                cells.push(cell);
            }
            c += 1;
        }
        r += 1;
    }
    cells
}
