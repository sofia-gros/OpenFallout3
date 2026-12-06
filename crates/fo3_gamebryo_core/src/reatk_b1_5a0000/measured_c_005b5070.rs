// ---- 0x005b5070: construct a helper object from fields ---------------------
// Argument order in canon: (fC4, fD0, fD8, fE8, fE0, 1, 0, fC8, fF0).
pub struct HelperFields {
    pub fc4: i32,
    pub fd0: i32,
    pub fd8: i32,
    pub fe8: i32,
    pub fe0: i32,
    pub fc8: i32,
    pub ff0: i32,
}

// 0x005b5070
pub fn make_helper<S: FnOnce([i32; 9]) -> usize>(fields: &HelperFields, make: S) -> usize {
    make([fields.fc4, fields.fd0, fields.fd8, fields.fe8, fields.fe0, 1, 0, fields.fc8, fields.ff0])
}

