// ---- 0x005b8bc0: touch the four neighbour cells --------------------------------
// Trace: flag bit 0 set -> true immediately. Otherwise read the cell
// coordinates once and touch the grid cells at (x-1,y), (x+1,y), (x,y-1),
// (x,y+1) in that order; always returns true.
pub trait NeighborSeams {
    fn cell_coords(&mut self) -> (i32, i32);
    fn grid_cell(&mut self, x: i32, y: i32) -> usize;
    fn touch(&mut self, cell: usize);
}

// 0x005b8bc0
pub fn touch_neighbors<S: NeighborSeams>(cell_flags: u32, seams: &mut S) -> bool {
    if cell_flags & 1 != 0 {
        return true;
    }
    let (x, y) = seams.cell_coords();
    let west = seams.grid_cell(x - 1, y);
    seams.touch(west);
    let east = seams.grid_cell(x + 1, y);
    seams.touch(east);
    let south = seams.grid_cell(x, y - 1);
    seams.touch(south);
    let north = seams.grid_cell(x, y + 1);
    seams.touch(north);
    true
}
