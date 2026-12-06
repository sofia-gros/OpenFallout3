// ---- 0x005b3740: one-shot pair validation --------------------------------------
// Trace: only when the first object's +0xBC field is nonzero: if not done
// and both refcounts exceed 1, follow first's link to its check object and
// run the valid path (vtable check true) or the invalid path; then set
// done and release both smart pointers (in that order).
pub trait PairSeams {
    fn link_check(&mut self, first: usize) -> usize;
    fn check_valid(&mut self, check: usize) -> bool;
    fn run_valid_path(&mut self);
    fn run_invalid_path(&mut self);
}

pub struct PairOwner {
    pub first: usize,
    pub first_refs: u32,
    pub first_field_bc: i32,
    pub second: usize,
    pub second_refs: u32,
    pub done: bool,
}

// 0x005b3740
pub fn pair_validate_once<S: PairSeams>(owner: &mut PairOwner, seams: &mut S) {
    if owner.first_field_bc != 0 {
        if !owner.done && owner.second_refs > 1 && owner.first_refs > 1 {
            let check = seams.link_check(owner.first);
            if check != 0 && seams.check_valid(check) {
                seams.run_valid_path();
            } else {
                seams.run_invalid_path();
            }
        }
        owner.done = true;
        owner.first = 0;
        owner.second = 0;
    }
}

