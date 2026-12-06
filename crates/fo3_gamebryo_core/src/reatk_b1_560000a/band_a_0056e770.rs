// 0x0056e770: collect forms whose bodies are not fully contained in the query box.
pub struct FilterBody {
    pub active: bool,
    pub location: [f32; 4],
    pub body_type: u8,
    pub form_offset: i8,
    pub form_present: bool,
    pub form_id: u32,
    pub form_type_byte: u8,
}

fn less_equal_mask(a: &[f32; 4], b: &[f32; 4]) -> u32 {
    (if a[0] <= b[0] { 8 } else { 0 })
        | (if a[1] <= b[1] { 4 } else { 0 })
        | (if a[2] <= b[2] { 2 } else { 0 })
        | (if a[3] <= b[3] { 1 } else { 0 })
}
fn greater_equal_mask(a: &[f32; 4], b: &[f32; 4]) -> u32 {
    (if a[0] >= b[0] { 8 } else { 0 })
        | (if a[1] >= b[1] { 4 } else { 0 })
        | (if a[2] >= b[2] { 2 } else { 0 })
        | (if a[3] >= b[3] { 1 } else { 0 })
}
fn all_but_low_bit(mask: u32) -> bool {
    (mask & 14) == 14
}

pub fn collect_uncontained_forms(
    query_min: [f32; 4],
    query_max: [f32; 4],
    nodes: &[Vec<FilterBody>],
    bounds_of: &dyn Fn(&[f32; 4]) -> ([f32; 4], [f32; 4]),
    related_of: &dyn Fn(u32) -> Vec<u32>,
) -> Vec<u32> {
    let mut candidates: Vec<u32> = Vec::new();
    for node in nodes {
        for body in node {
            if !body.active {
                continue;
            }
            let (bmin, bmax) = bounds_of(&body.location);
            let first = less_equal_mask(&query_min, &bmin) & less_equal_mask(&bmax, &query_max);
            if all_but_low_bit(first) {
                let second =
                    greater_equal_mask(&bmax, &query_min) & less_equal_mask(&bmin, &query_max);
                if all_but_low_bit(second) {
                    continue;
                }
            }
            if body.body_type != 1 {
                continue;
            }
            if !body.form_present {
                continue;
            }
            if body.form_type_byte == 6 || body.form_type_byte == 7 || body.form_type_byte == 9 {
                continue;
            }
            candidates.push(body.form_id);
        }
    }
    let mut handled: Vec<u32> = Vec::new();
    for &form in &candidates {
        if handled.contains(&form) {
            continue;
        }
        for related in related_of(form) {
            handled.push(related);
        }
    }
    handled
}
