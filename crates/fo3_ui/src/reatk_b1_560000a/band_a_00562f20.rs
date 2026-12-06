// 0x00562f20: resolve four stored form references, reporting unresolved ones.
pub struct ResolveField {
    pub stored: u32,
    pub wanted_type: u8,
}
pub fn resolve_references(
    fields: &mut [ResolveField; 4],
    convert: &mut dyn FnMut(u32) -> u32,
    lookup: &dyn Fn(u32) -> Option<u8>,
    report: &mut dyn FnMut(usize, u32),
    tail_field_present: bool,
    shared_counter: u32,
    tail_slot: &mut u32,
) {
    for idx in 0..4 {
        if fields[idx].stored != 0 {
            let mut id = fields[idx].stored;
            id = convert(id);
            match lookup(id) {
                Some(t) if t == fields[idx].wanted_type => {
                    fields[idx].stored = id;
                }
                _ => {
                    fields[idx].stored = 0;
                }
            }
            if fields[idx].stored == 0 {
                report(idx, id);
            }
        }
    }
    if tail_field_present {
        *tail_slot = shared_counter;
    }
}
