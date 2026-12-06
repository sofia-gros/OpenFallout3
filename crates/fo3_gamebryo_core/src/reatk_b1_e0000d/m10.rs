//! Group 10: grass generation (0x004fd4e0), stage record application
//! (0x004fe520), weather comparison (0x004ff770).

#[derive(Default, Clone, Copy)]
pub struct BaseInfo {
    pub w1a0: u16,
    pub count: i32,
    pub flag190: u8,
    pub flag188: u8,
}

#[derive(Default, Clone)]
pub struct Entry {
    pub matches_packed: bool,
    pub base: Option<BaseInfo>,
}

#[derive(Default, Clone)]
pub struct Sample {
    pub x: i32,
    pub y: i32,
    pub pos: [f32; 3],
    pub packed: i32,
    pub entries: Vec<Entry>,
}

#[derive(Default, Clone)]
pub struct GrassCell {
    pub present: bool,
    pub bound_center: [f32; 3],
    pub bound_radius: f32,
    pub state: i32,
    pub in_frustum: bool,
    pub samples: Vec<Sample>,
}

#[derive(Default)]
pub struct GrassState {
    pub disabled: bool,
    pub mgr_present: bool,
    pub has_other: bool,
    pub has_data: bool,
    pub step: i32,
    pub scale: f32,
    pub grid_x: i32,
    pub lod: i32,
    pub renderer_w: f32,
    pub renderer_h: f32,
    pub scene_fov: f32,
    pub cam_far: f32,
    pub cam_near: f32,
    pub offset: f32,
    pub cells: [Option<GrassCell>; 4],
}

/// 0x004fd4e0: grass generation over the four quadrant cells. Builds the
/// widened frustum (fov doubled, tangent seam = f32::tan), then per cell
/// either generates placements for visible/near samples (entry loop
/// capped at 0x10, base parameters persisting across samples) or clears
/// hidden samples. The model list is cleared after every quadrant.
pub fn generate_grass(
    s: &mut GrassState,
    ak_pos: [f32; 3],
    _ak_dir: [f32; 3],
    ai_param: i32,
    radius: f32,
    fov_in: f32,
    log: &mut Vec<String>,
) {
    if s.disabled {
        return;
    }
    let step = s.step;
    let delta = step * 2;
    if !s.mgr_present || !s.has_other || !s.has_data {
        return;
    }
    let fov = fov_in * 2.0;
    let w = s.renderer_w;
    let h = s.renderer_h;
    let aspect = w / h;
    let factor_b = 0.75 / (w / h);
    let theta = s.scene_fov * 0.01745329238474369 * 0.5 + fov;
    let left = -theta.tan() * factor_b;
    let right = theta.tan() * factor_b;
    let bottom = -theta.tan() * aspect * factor_b;
    let top = theta.tan() * aspect * factor_b;
    log.push(format!("frustum:{}:{}:{}:{}:{}:{}", left, right, bottom, top, s.cam_near, s.cam_far));
    let mut us_w: u16 = 0;
    let mut count2: i32 = 8;
    let mut flag_b: u8 = 0;
    let mut flag_a6: u8 = 0;
    for quad in 0..4usize {
        if let Some(cell) = &s.cells[quad] {
            if cell.present {
                log.push("sample0".to_string());
                let d = [
                    ak_pos[0] - cell.bound_center[0],
                    ak_pos[1] - cell.bound_center[1],
                    ak_pos[2] - cell.bound_center[2],
                ];
                let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() - cell.bound_radius;
                if (cell.state == 1 || cell.state == 0 || cell.in_frustum) && dist < radius {
                    let mut x = step;
                    while x < 0x10 {
                        let mut y = step;
                        while y < 0x10 {
                            if let Some(sample) = cell.samples.iter().find(|sm| sm.x == x && sm.y == y) {
                                let mut pos = sample.pos;
                                pos[2] = ak_pos[2];
                                pos[0] -= s.offset;
                                pos[1] -= s.offset;
                                for (ei, e) in sample.entries.iter().enumerate() {
                                    if ei >= 0x10 {
                                        break;
                                    }
                                    if !e.matches_packed {
                                        if let Some(b) = &e.base {
                                            us_w = b.w1a0;
                                            count2 = b.count;
                                            flag_b = b.flag190;
                                            flag_a6 = b.flag188;
                                        }
                                        log.push(format!(
                                            "gen:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}",
                                            s.grid_x, s.lod, quad, sample.packed,
                                            pos[0], pos[1], pos[2], us_w, count2, flag_b, flag_a6
                                        ));
                                        let _ = ai_param;
                                        let _ = s.scale;
                                    }
                                }
                            }
                            y += delta;
                        }
                        x += delta;
                    }
                } else {
                    let mut x = step;
                    while x < 0x10 {
                        let mut y = step;
                        while y < 0x10 {
                            if let Some(sample) = cell.samples.iter().find(|sm| sm.x == x && sm.y == y) {
                                log.push(format!("clear_sample:{}", sample.packed));
                            }
                            y += delta;
                        }
                        x += delta;
                    }
                }
            }
        }
        log.push("model_list_clear".to_string());
    }
}

#[derive(Default)]
pub struct StageApplyState {
    pub unk178: i32,
    pub object_present: bool,
    pub target_present: bool,
    pub v100: bool,
    pub amount: f32,
}

/// 0x004fe520: apply this stage record to the object's target. Amount
/// defaults to 1.0 and is recomputed through the seam call when the
/// object predicate holds.
pub fn apply_stage_record(s: &mut StageApplyState, log: &mut Vec<String>) -> bool {
    if s.unk178 != 0 && s.object_present && s.target_present {
        let mut amount = 1.0f32;
        if s.v100 {
            log.push("calc_amount".to_string());
            amount = s.amount;
        }
        log.push(format!("target_apply:{}", amount));
        return true;
    }
    false
}

#[derive(Default)]
pub struct WeatherState {
    pub sound_counts: (usize, usize),
    pub sound_pairs: Vec<bool>,
    pub cloud_counts: (usize, usize),
    pub cloud_cmps: Vec<bool>,
    pub base_pred: bool,
    pub model_cmp: bool,
    pub params_cmp: bool,
    pub sky_cmp: bool,
    pub fog_cmp: bool,
    pub speed_cmp: bool,
    pub color_cmp: bool,
    pub imagespace_cmp: bool,
}

#[derive(Default)]
pub struct WeatherOther;

/// 0x004ff770: return true when the other weather differs. A failed cast
/// (None) differs at once. Sound lists, cloud textures and the raw
/// parameter blocks are compared in canon order with short-circuiting;
/// each comparison result is a seam bool.
pub fn weather_differs(w: &WeatherState, other: Option<&WeatherOther>, _log: &mut Vec<String>) -> bool {
    if other.is_none() {
        return true;
    }
    if w.sound_counts.0 == w.sound_counts.1 {
        for eq in &w.sound_pairs {
            if !eq {
                return true;
            }
        }
    } else {
        return true;
    }
    if w.cloud_counts.0 == w.cloud_counts.1 {
        for differs in &w.cloud_cmps {
            if *differs {
                return true;
            }
        }
    } else {
        return true;
    }
    w.base_pred
        || w.model_cmp
        || w.params_cmp
        || w.sky_cmp
        || w.fog_cmp
        || w.speed_cmp
        || w.color_cmp
        || w.imagespace_cmp
}
