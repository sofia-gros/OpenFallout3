// 0x0056ff70: material value with type-based scaling.
pub fn material_value(
    list_values: Option<&[f32]>,
    shape_type: u32,
    flags: u32,
    type_value: &dyn Fn(u32) -> f32,
    scale_a: f32,
    scale_b: f32,
) -> f32 {
    let mut value = match list_values {
        Some(list) => {
            let mut total = 0.0f32;
            let mut count = 0i32;
            for &t in list {
                total += type_value(t as u32);
                count += 1;
            }
            total / count as f32
        }
        None => type_value(shape_type & 0x1f),
    };
    let ty = flags & 0x7f;
    if ty == 8 || ty == 29 {
        let mut scale = 1.0f32;
        if value > 0.0 {
            match (flags >> 8) & 0x1f {
                1 | 2 | 3 | 4 | 5 | 8 | 11 | 14 => scale = scale_a,
                6 | 7 | 9 | 10 | 12 | 13 | 15 | 16 | 22 => scale = scale_b,
                17 | 18 | 19 | 20 | 21 => scale = 0.0,
                _ => {}
            }
        } else {
            scale = scale_a;
        }
        value *= scale;
    }
    value
}
