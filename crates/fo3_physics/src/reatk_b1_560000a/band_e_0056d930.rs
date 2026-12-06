// 0x0056d930: process world objects passing shape/filter/readiness gates.
pub struct WorldObj {
    pub has_shape: bool,
    pub filter: u32,
    pub ref_present: bool,
    pub ref_ready: bool,
}
pub fn process_world_objects(
    objects: &[WorldObj],
    contained_and_outside: &dyn Fn(usize) -> bool,
    process: &mut dyn FnMut(usize),
) {
    for (i, obj) in objects.iter().enumerate() {
        if !obj.has_shape {
            continue;
        }
        if contained_and_outside(i) {
            continue;
        }
        if obj.filter & 0x7f != 0x1e {
            continue;
        }
        if !obj.ref_present {
            continue;
        }
        if !obj.ref_ready {
            continue;
        }
        process(i);
    }
}
