// 0x005693d0: arrange up to four bodies in a 2x2 grid; always returns false.
pub fn arrange_grid(
    world_present: bool,
    child_count: usize,
    first_has_owner: bool,
    pos: [f32; 3],
    events: &mut Vec<String>,
) -> bool {
    if !world_present {
        return false;
    }
    if child_count == 0 {
        return false;
    }
    let angle = 0.7853982f32;
    let (sin, cos) = (angle.sin(), angle.cos());
    events.push(format!("quat:{}:0:0:{}", sin, cos));
    let mut child = 0usize;
    let mut y_off = 0.0f32;
    for _ in 0..2 {
        let mut x_off = -2048.0f32;
        for _ in 0..2 {
            if child < child_count {
                events.push(format!("place:{}:{}:{}", child, pos[0] + x_off, pos[1] + y_off));
            }
            child += 1;
            x_off += 2048.0;
        }
        y_off += 2048.0;
    }
    if !first_has_owner {
        for j in 0..child_count {
            events.push(format!("add_to_world:{}", j));
            events.push("register_color".into());
        }
    }
    false
}
