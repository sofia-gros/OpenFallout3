// ---------- 0x005a6440 ----------
pub struct LocationInfo {
    pub radius_calls: Vec<i32>, // successive seam results (canon calls twice)
    pub found_ref: Option<RefInfo>,
    pub kind: i32,
}

#[derive(Clone, Copy)]
pub struct RefInfo {
    pub is_marker: bool,
    pub is_actor: bool,
    pub sit_sleep: i32,
    pub size: f32,
    pub form: u32,
}

pub fn search_radius(
    second_loc: bool,
    location: Option<LocationInfo>,
    alt_location: Option<LocationInfo>,
    form_a: u32,
    form_b: u32,
    global_default: i32,
) -> f32 {
    let loc = if second_loc { alt_location } else { location };
    let mut radius: i32 = 0;
    if let Some(loc) = loc {
        let mut calls = loc.radius_calls.iter();
        if let Some(v) = calls.next() {
            radius = *v;
        }
        if let Some(v) = calls.next() {
            radius = *v;
        }
        if radius == 0 {
            match loc.found_ref {
                Some(r) => {
                    if r.is_marker {
                        radius = 10;
                    } else if r.is_actor {
                        if r.sit_sleep == 9 {
                            radius = 90;
                        } else {
                            radius = r.size as i32 + 20;
                        }
                    } else if r.form == form_a || r.form == form_b {
                        radius = 20;
                    } else {
                        radius = r.size as i32 + 20;
                    }
                    if radius < 0 {
                        radius = 0;
                    }
                }
                None => {
                    if loc.kind == 3 {
                        radius = 10;
                    }
                }
            }
        }
        if radius == 0 {
            radius = global_default;
        }
    }
    radius as f32
}

