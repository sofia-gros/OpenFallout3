//! バッチ39: VA 00775d80（対話相手への注視）。

pub type V3 = [f32; 3];

fn vlen(a: V3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

const DEG: f32 = 0.01745329238474369;
const PI_F: f32 = 3.1415927410125732;
const TAU_F: f32 = 6.2831854820251465;

/// VA 00775d80 の状態。
#[derive(Default)]
pub struct FocusState {
    pub zoom_a: f32,
    pub zoom_b: f32,
    pub progress: f32,
    pub target_angle: f32,
    pub cached_a: f32,
    pub cached_b: f32,
    pub flag_pitch: bool,
    pub flag_yaw: bool,
    pub last_actor: Option<usize>,
    pub furniture_angle: f32,
    pub talking: bool,
    pub flag_5a8: bool,
}

/// VA 00775d80 の設定値。
pub struct FocusSettings {
    pub zoom_scale: f32,
    pub zoom_max: f32,
    pub rate_divisor: f32,
    pub pitch_threshold: f32,
    pub pitch_clear: f32,
    pub yaw_threshold: f32,
    pub yaw_clear: f32,
    pub turn_factor: f32,
    pub height_offset: f32,
    pub fov_base: f32,
    pub fov_divisor: f32,
    pub fov_scale: f32,
}

/// VA 00775d80: 対話相手への注視。相手の頭位置へ視点を寄せ、ズーム率を
/// 進める。
#[allow(clippy::too_many_arguments)]
pub fn focus_on_actor(
    state: &mut FocusState,
    actor: Option<usize>,
    mut rate: f32,
    skip: bool,
    settings: &FocusSettings,
    clock_value: f32,
    movement_delta: f32,
    node_pos: V3,
    mut exit_talking: impl FnMut(),
    mut toggle_culling: impl FnMut(bool),
    mut self_cell: impl FnMut() -> Option<usize>,
    mut cell_is_interior: impl FnMut(usize) -> bool,
    mut actor_cell: impl FnMut(usize) -> Option<usize>,
    mut self_worldspace: impl FnMut() -> Option<usize>,
    mut actor_worldspace: impl FnMut(usize) -> Option<usize>,
    mut is_talking_activator: impl FnMut(usize) -> bool,
    mut actor_progress: impl FnMut(usize) -> usize,
    mut actor_root: impl FnMut(usize) -> Option<usize>,
    mut actor_head: impl FnMut(usize) -> Option<usize>,
    mut find_named: impl FnMut(usize) -> Option<usize>,
    mut head_culled: impl FnMut(usize) -> bool,
    mut head_set_culled: impl FnMut(usize, bool),
    mut head_update: impl FnMut(usize),
    mut head_bound: impl FnMut(usize) -> (V3, f32),
    mut named_pos: impl FnMut(usize) -> V3,
    mut anim_data: impl FnMut() -> Option<usize>,
    mut report_no_head: impl FnMut(usize),
    mut pitch: impl FnMut() -> f32,
    mut apply_pitch_delta: impl FnMut(f32),
    mut apply_yaw_delta: impl FnMut(f32),
    mut yaw: impl FnMut() -> f32,
    mut in_furniture: impl FnMut() -> bool,
    mut furniture_base: impl FnMut() -> f32,
    mut finalize_focus: impl FnMut(&mut bool),
    mut heading_of: impl FnMut(V3) -> f32,
    mut set_fov: impl FnMut(f32),
    mut clamp_fn: impl FnMut(f32, f32) -> f32,
) {
    let actor = match actor {
        None => return,
        Some(a) => a,
    };
    if rate < 0.0 {
        rate = 0.0;
    }
    if rate > 1.0 {
        rate = 1.0;
    }
    if state.talking {
        exit_talking();
        toggle_culling(!state.flag_5a8);
    }
    if let Some(cell) = self_cell() {
        if cell_is_interior(cell) {
            if actor_cell(actor) != Some(cell) {
                return;
            }
        } else if actor_worldspace(actor) != self_worldspace() {
            return;
        }
    } else if actor_worldspace(actor) != self_worldspace() {
        return;
    }
    let mut offset = node_pos;
    let mut target: V3 = [0.0; 3];
    let mut face_gen = false;
    let root = if is_talking_activator(actor) {
        let progress = actor_progress(actor);
        actor_root(progress)
    } else {
        actor_root(actor)
    };
    let mut ok = true;
    if let Some(root_node) = root {
        let head = actor_head(actor);
        let named = if head.is_none() {
            find_named(root_node)
        } else {
            None
        };
        if head.is_some() || named.is_some() {
            if let Some(h) = head {
                if head_culled(h) {
                    head_set_culled(h, false);
                    head_update(h);
                    head_set_culled(h, true);
                }
            }
            let (center, radius) = match head {
                Some(h) => head_bound(h),
                None => (named_pos(named.unwrap()), 32.0),
            };
            target = center;
            target[2] = settings.height_offset + center[2];
            offset = [offset[0] - target[0], offset[1] - target[1], offset[2] - target[2]];
            if anim_data().is_some() {
                face_gen = true;
                if state.progress == 0.0 {
                    state.cached_a = settings.zoom_scale * radius / vlen(offset);
                    state.cached_b = state.cached_a.atan() * 100.0;
                    if state.cached_b > settings.zoom_max {
                        state.cached_b = settings.zoom_max;
                    }
                }
                let inv = 1.0 - state.progress as f64;
                let step = clamp_fn((clock_value / (settings.rate_divisor * inv as f32)), 1.0);
                state.zoom_a += step * (state.cached_b - state.zoom_a);
                state.zoom_b += step * (state.cached_b - state.zoom_b);
            }
        } else {
            if state.last_actor != Some(actor) {
                report_no_head(actor);
            }
            state.last_actor = Some(actor);
            ok = false;
        }
        if !skip && ok {
            let ratio = state.zoom_b / settings.zoom_max;
            let pitch_now = pitch();
            let f_pitch = (offset[2] / vlen(offset)).asin();
            let mut f_delta = f_pitch - pitch_now;
            if f_delta.abs() > settings.pitch_threshold * DEG * ratio {
                state.flag_pitch = true;
            }
            if state.progress < 1.0 {
                state.flag_pitch = true;
            }
            if state.flag_pitch {
                if state.progress < 1.0 {
                    let inv = 1.0 - state.progress as f64;
                    let step = clamp_fn(clock_value / (settings.rate_divisor * inv as f32), 1.0);
                    apply_pitch_delta(step * f_delta);
                } else {
                    apply_pitch_delta(f_delta * settings.turn_factor * movement_delta);
                }
                if f_delta.abs() < settings.pitch_clear * DEG * ratio {
                    state.flag_pitch = false;
                }
            }
            let neg = [-offset[0], -offset[1], -offset[2]];
            let heading = heading_of(neg);
            f_delta = heading - yaw();
            while f_delta > PI_F {
                f_delta -= TAU_F;
            }
            while f_delta < -PI_F {
                f_delta += TAU_F;
            }
            if f_delta.abs() > settings.yaw_threshold * DEG * ratio {
                state.flag_yaw = true;
            }
            if state.progress < 1.0 {
                state.flag_yaw = true;
            }
            if state.flag_yaw {
                if !in_furniture() {
                    if state.progress < 1.0 {
                        let inv = 1.0 - state.progress as f64;
                        let step = clamp_fn(clock_value / (settings.rate_divisor * inv as f32), 1.0);
                        apply_yaw_delta(step * f_delta);
                    } else {
                        apply_yaw_delta(f_delta * settings.turn_factor * movement_delta);
                    }
                } else {
                    let mut d = heading_of(neg) - furniture_base() - state.furniture_angle;
                    while d > PI_F {
                        d -= TAU_F;
                    }
                    while d < -PI_F {
                        d += TAU_F;
                    }
                    if state.progress < 1.0 {
                        let inv = 1.0 - state.progress as f64;
                        let step = clamp_fn(clock_value / (settings.rate_divisor * inv as f32), 1.0);
                        state.furniture_angle += step * d;
                    } else {
                        state.furniture_angle += d * settings.turn_factor * movement_delta;
                    }
                    f_delta = d;
                }
                if f_delta.abs() < settings.yaw_clear * DEG * ratio {
                    state.flag_yaw = false;
                }
            }
            finalize_focus(&mut state.flag_5a8);
        }
        if !face_gen {
            let i_fov = 15
                - ((vlen(offset) - settings.fov_base) / settings.fov_divisor * settings.fov_scale)
                    as i32;
            set_fov(i_fov as f32);
        }
    }
    state.progress = rate;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_state_defaults() {
        let s = FocusState::default();
        assert_eq!(s.progress, 0.0);
    }
}
