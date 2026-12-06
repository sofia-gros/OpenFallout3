// 0x00568be0: ray cast hit acceptance scan.
pub struct RayHit {
    pub form_type: u32,
    pub ref_state: Option<bool>, // Some(ref flag bit0)
    pub skip_via_item: bool,     // resolved shared-block skip decision
    pub point: [f32; 3],
}
pub fn ray_accept(
    owner_present: bool,
    world_present: bool,
    hits: &[RayHit],
    mode: bool,
    out_point: &mut [f32; 3],
) -> bool {
    if !owner_present {
        return false;
    }
    if !world_present {
        return false;
    }
    for hit in hits {
        let ty = hit.form_type & 0x7f;
        if ty != 0x11 && (hit.ref_state.is_none() || hit.ref_state == Some(true)) {
            continue;
        }
        match ty {
            5 | 8 | 29 => {
                if mode && hit.skip_via_item {
                    continue;
                }
            }
            19 | 20 | 25 | 30 | 32 => {
                if hit.skip_via_item {
                    continue;
                }
            }
            _ => {}
        }
        *out_point = hit.point;
        return true;
    }
    false
}
