// ---- 0x005a0210: chained lookup through a smart pointer ----------------------
// Trace: result 0; holder from the virtual seam; if present, take the
// smart-pointer field; if its object is present, look the object's +0x10
// field up in the global map (seam) and return that; else 0.
pub trait ChainSeams {
    fn holder(&mut self) -> Option<(bool, usize)>; // (object present, +0x10 field)
    fn map_lookup(&mut self, item: usize) -> usize;
}

// 0x005a0210
pub fn chained_lookup<S: ChainSeams>(seams: &mut S) -> usize {
    let mut result = 0usize;
    if let Some((object_present, field10)) = seams.holder() {
        if object_present {
            result = seams.map_lookup(field10);
        }
    }
    result
}

