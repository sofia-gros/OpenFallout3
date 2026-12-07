//! Batch AD drafts (250-600-line bodies).
use crate::Log;

// 0x007cf5f0: place the target light: if actor virtual (0x100) and
// actor rec present and the light pointer present and actor process
// present: center = rec position (fallback-aware); dir = camera pos -
// actor pos; build the X-rotation matrix from the global angle; dir
// normalize; dir = matrix * dir (the free multiply helper); dir *=
// global offset vector (component-wise in canon's operator); center =
// center + dir; center.z += global z offset. color = (global r, g, b).
// spawn = actor pos + (0, 0, actor height helper). scale = shadow
// scene query (spawn, &out, &fa, &fb, camera pos, light) * 100. range
// = curve (1, clamp helper (0, lerp (1, 0, global a, global b,
// scale))). color *= range. diff = center - rec position; light set
// translate (center); radius = length2d-ish helper (diff) * 2; light
// set specular (radius, 0, 0); light set diffuse (color); light set
// app-culled false.
pub struct LightPlacement {
    pub center: [f32; 3],
    pub color: [f32; 3],
    pub radius: f32,
}
pub fn place_target_light(
    actor_virtual: bool,
    has_rec: bool,
    has_light: bool,
    has_process: bool,
    rec_pos: [f32; 3],
    camera_pos: [f32; 3],
    actor_pos: [f32; 3],
    global_angle: f32,
    offset_vec: [f32; 3],
    z_offset: f32,
    color_globals: [f32; 3],
    actor_height: f32,
    shadow_scale: f32,
    lerp_a: f32,
    lerp_b: f32,
    mat_mul: impl Fn([f32; 3], f32) -> [f32; 3],
    normalize: impl Fn([f32; 3]) -> [f32; 3],
    log: &mut Log,
) -> Option<LightPlacement> {
    if !(actor_virtual && has_rec && has_light && has_process) {
        return None;
    }
    let mut center = rec_pos;
    let dir_raw = [camera_pos[0] - actor_pos[0], camera_pos[1] - actor_pos[1], camera_pos[2] - actor_pos[2]];
    let dir = mat_mul(normalize(dir_raw), global_angle);
    let dir = [dir[0] * offset_vec[0], dir[1] * offset_vec[1], dir[2] * offset_vec[2]];
    center = [center[0] + dir[0], center[1] + dir[1], center[2] + dir[2]];
    center[2] += z_offset;
    let _spawn = [actor_pos[0], actor_pos[1], actor_pos[2] + actor_height];
    log.rec("shadow_scene_query(spawn,&out,&fa,&fb,camera,light)");
    let scale = shadow_scale * 100.0;
    let t = lerp_a + (lerp_b - lerp_a) * scale;
    let lerped = 1.0 + (0.0 - 1.0) * t;
    let clamped = if lerped < 0.0 { 0.0 } else { lerped };
    let range = clamped;
    let _ = range;
    let color = [color_globals[0] * range, color_globals[1] * range, color_globals[2] * range];
    let diff = [center[0] - rec_pos[0], center[1] - rec_pos[1], center[2] - rec_pos[2]];
    let radius = (diff[0] * diff[0] + diff[1] * diff[1]).sqrt() * 2.0;
    log.rec("light_set_translate(center)");
    log.rec("light_set_specular(radius,0,0)");
    log.rec("light_set_diffuse(color)");
    log.rec("light_set_app_culled(false)");
    Some(LightPlacement { center, color, radius })
}

// 0x007cfb90: manager state set: if new state != state: global camera
// manager pointer = player. Switch: 3: fields 40/44 = 0; if the global
// holder ref null: holder set (new object, true). 2: fields = 0;
// global helper chain call; if holder null: set (new, true). 4:
// fields 40/44/3c = 0; globals d01c/d020 = 0; byte d01a = false;
// effect = effect28; global d02c = false; if effect: release it;
// effect28 = null; if effect2c: release; null; build scale (0.5,
// 0.5); effect2c = create effect (0, four global floats, &scale, 0);
// if created: its flags |= 1. 0: if global alt manager: its virtual
// (1); clear it. Global time call (1, 1); globals d008/d00c/d010 = 0;
// if thing: thing reset call; global d000 = 0; fields 14/18 = 0;
// field0c = 0; thing = null; fields 1c/20 = 0; global d024 = 0; byte
// d01b = false; release effect28/effect2c if present; field38 = true;
// player calls (0,0,0) and (0); global subsystem call chain; if
// field40 nonzero: player call (field40, 1, field44, 0, 1, 1); fields
// 40/44 = 0. After the switch: global byte = (new state == 2); state
// = new state; if new state == 0: global call (1); global byte d018 =
// true. Then a second switch on new state: 0: if holder ref present:
// manager free (holder body); manager virtual (holder body); holder
// ref = null. 2/3: if the global target object present: call the
// light sibling (it).
pub struct ManagerState {
    pub state: i32,
    pub field40: i32,
    pub field44: i32,
    pub field3c: i32,
    pub has_effect28: bool,
    pub has_effect2c: bool,
    pub has_thing: bool,
    pub field38: bool,
}
pub fn manager_set_state(
    s: &mut ManagerState,
    new_state: i32,
    holder_null: bool,
    has_alt_manager: bool,
    effect_created: bool,
    has_holder_body: bool,
    has_global_target: bool,
    global_state_is2: &mut bool,
    log: &mut Log,
) {
    if new_state != s.state {
        log.rec("camera_manager_assign(player)");
        match new_state {
            3 => {
                s.field40 = 0;
                s.field44 = 0;
                if holder_null {
                    log.rec("holder_set(new,true)");
                }
            }
            2 => {
                s.field40 = 0;
                s.field44 = 0;
                log.rec("global_helper_chain()");
                if holder_null {
                    log.rec("holder_set(new,true)");
                }
            }
            4 => {
                s.field40 = 0;
                s.field44 = 0;
                s.field3c = 0;
                log.rec("globals_reset()");
                if s.has_effect28 {
                    log.rec("release_effect28()");
                    s.has_effect28 = false;
                }
                if s.has_effect2c {
                    log.rec("release_effect2c()");
                    s.has_effect2c = false;
                }
                log.rec("create_effect(scale_0.5)");
                if effect_created {
                    s.has_effect2c = true;
                    log.rec("effect_flags_or(1)");
                }
            }
            0 => {
                if has_alt_manager {
                    log.rec("alt_manager_virtual(1)");
                    log.rec("alt_manager_clear()");
                }
                log.rec("time_call(1,1)");
                if s.has_thing {
                    log.rec("thing_reset()");
                    s.has_thing = false;
                }
                log.rec("fields_reset()");
                if s.has_effect28 {
                    log.rec("release_effect28()");
                    s.has_effect28 = false;
                }
                if s.has_effect2c {
                    log.rec("release_effect2c()");
                    s.has_effect2c = false;
                }
                s.field38 = true;
                log.rec("player_call_a(0,0,0)");
                log.rec("player_call_b(0)");
                log.rec("subsystem_chain()");
                if s.field40 != 0 {
                    log.rec("player_call_c(field40,1,field44,0,1,1)");
                    s.field40 = 0;
                    s.field44 = 0;
                }
            }
            _ => {}
        }
        *global_state_is2 = new_state == 2;
        s.state = new_state;
        if new_state == 0 {
            log.rec("global_call(1)");
            log.rec("global_byte_set()");
        }
    }
    match new_state {
        0 => {
            if has_holder_body {
                log.rec("manager_free(body)");
                log.rec("manager_virtual(body)");
                log.rec("holder_clear()");
            }
        }
        2 | 3 => {
            if has_global_target {
                log.rec("light_sibling(global_target)");
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_math() {
        let mut log = Log::default();
        let out = place_target_light(true, true, true, true, [0.0; 3], [10.0, 0.0, 0.0], [0.0; 3], 0.0, [1.0; 3], 5.0, [1.0, 1.0, 1.0], 10.0, 0.0, 0.0, 0.0, |v, _a| v, |v| v, &mut log).unwrap();
        assert_eq!(out.center, [10.0, 0.0, 5.0]);
        assert_eq!(out.radius, 20.0);
    }

    #[test]
    fn state_zero_cleanup() {
        let mut log = Log::default();
        let mut s = ManagerState { state: 2, field40: 9, field44: 8, field3c: 0, has_effect28: true, has_effect2c: false, has_thing: true, field38: false };
        let mut g = true;
        manager_set_state(&mut s, 0, true, false, false, true, false, &mut g, &mut log);
        assert_eq!(s.state, 0);
        assert!(!g);
        assert!(s.field38);
        assert_eq!(s.field40, 0);
    }
}
