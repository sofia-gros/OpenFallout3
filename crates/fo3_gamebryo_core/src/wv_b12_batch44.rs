//! バッチ44: VA 0077a870（プレイヤーの初期化）。

pub type V3 = [f32; 3];

/// VA 0077a870 で初期化される状態。
pub struct PlayerInitState {
    pub pos_a: V3,
    pub pos_b: V3,
    pub values_a: [f32; 0x49],
    pub values_b: [f32; 0x49],
    pub values_c: [f32; 0x49],
    pub value_448: f32,
    pub ints_a: [i32; 24],
    pub floats_a: [f32; 16],
    pub bools: [bool; 32],
    pub counters: [i32; 5],
    pub slots: [Option<usize>; 16],
    pub handles_cleared: u32,
    pub distance: f32,
    pub fov: f32,
    pub tick: u32,
    pub time_value: i32,
    pub setting_a: f32,
    pub setting_b: f32,
}

impl Default for PlayerInitState {
    fn default() -> Self {
        Self {
            pos_a: [0.0; 3],
            pos_b: [0.0; 3],
            values_a: [0.0; 0x49],
            values_b: [0.0; 0x49],
            values_c: [0.0; 0x49],
            value_448: 0.0,
            ints_a: [0; 24],
            floats_a: [0.0; 16],
            bools: [false; 32],
            counters: [0; 5],
            slots: [None; 16],
            handles_cleared: 0,
            distance: 0.0,
            fov: 0.0,
            tick: 0,
            time_value: 0,
            setting_a: 0.0,
            setting_b: 0.0,
        }
    }
}

/// VA 0077a870: プレイヤーの初期化。全フィールドを既定値へ戻し、
/// プロセスとコントローラを作り直す。
#[allow(clippy::too_many_arguments)]
pub fn init_player(
    state: &mut PlayerInitState,
    zero_vec: V3,
    distance_default: f32,
    fov_default: f32,
    flag_default: bool,
    vec_default_a: V3,
    vec_default_b: V3,
    settings_pair: (f32, f32),
    mut base_init: impl FnMut(i32),
    mut sub_init_a: impl FnMut(),
    mut sub_init_b: impl FnMut(),
    mut create_process: impl FnMut(Option<usize>) -> usize,
    mut scene_attach: impl FnMut(usize),
    mut self_ref: impl FnMut() -> usize,
    mut create_list: impl FnMut() -> usize,
    mut sub_init_c: impl FnMut(),
    mut create_controller: impl FnMut() -> Option<usize>,
    mut controller_parts: impl FnMut(usize) -> [Option<usize>; 3],
    mut part_call: impl FnMut(usize),
    mut global_call_a: impl FnMut(i32),
    mut create_shape: impl FnMut() -> usize,
    mut apply_fov: impl FnMut(f32),
    mut apply_fov_b: impl FnMut(f32),
    mut tick_count: impl FnMut() -> u32,
    mut time_now: impl FnMut() -> i32,
    mut list_clear: impl FnMut(),
    mut process_call: impl FnMut(),
    mut sub_init_d: impl FnMut(),
    mut global_call_b: impl FnMut(),
    mut create_box: impl FnMut() -> usize,
) {
    base_init(0);
    state.pos_a = zero_vec;
    state.pos_b = zero_vec;
    sub_init_a();
    sub_init_b();
    state.distance = distance_default;
    state.bools[0] = false;
    for i in 0..0x49 {
        state.values_a[i] = 0.0;
        state.values_b[i] = 0.0;
        state.values_c[i] = 0.0;
    }
    state.value_448 = 0.0;
    state.ints_a[0] = 0;
    state.floats_a[0] = 0.0;
    state.ints_a[1] = 0;
    state.ints_a[2] = 0;
    state.floats_a[1] = 0.0;
    state.floats_a[2] = 0.0;
    state.bools[1] = false;
    state.bools[2] = true;
    state.bools[3] = false;
    state.bools[4] = true;
    state.ints_a[3] = 0x49;
    state.ints_a[4] = 0;
    state.ints_a[5] = 0;
    state.ints_a[6] = 0;
    state.pos_a = zero_vec;
    state.ints_a[7] = 0;
    state.bools[5] = false;
    state.ints_a[8] = 0;
    state.bools[6] = false;
    state.ints_a[9] = 0;
    state.ints_a[10] = 0;
    state.bools[7] = true;
    let old_process = state.slots[0];
    let process = create_process(old_process);
    scene_attach(self_ref());
    state.slots[0] = Some(process);
    scene_attach(self_ref());
    state.ints_a[11] = 0;
    state.ints_a[12] = 0;
    state.slots[1] = Some(create_list());
    sub_init_c();
    let mut shape: Option<usize> = None;
    match create_controller() {
        Some(controller) => {
            let parts = controller_parts(controller);
            global_call_a(1);
            for p in parts {
                if let Some(part) = p {
                    part_call(part);
                }
            }
            shape = parts[0];
            state.slots[2] = Some(create_shape());
        }
        None => {
            state.slots[2] = None;
        }
    }
    let _ = shape;
    state.bools[8] = false;
    state.bools[9] = false;
    state.bools[10] = false;
    state.bools[11] = false;
    state.bools[12] = false;
    state.bools[13] = false;
    state.bools[14] = false;
    state.bools[15] = flag_default;
    state.bools[16] = false;
    state.fov = fov_default;
    state.floats_a[3] = fov_default;
    apply_fov(state.floats_a[3]);
    apply_fov_b(fov_default);
    state.ints_a[13] = 0;
    state.ints_a[14] = 0;
    state.ints_a[15] = 0;
    state.floats_a[4] = 118.0;
    state.slots[3] = None;
    state.slots[4] = None;
    state.floats_a[5] = 0.0;
    state.pos_b = zero_vec;
    state.bools[17] = false;
    state.floats_a[6] = 5.0;
    state.floats_a[7] = 0.0;
    state.bools[18] = false;
    state.bools[19] = false;
    state.ints_a[16] = 0;
    state.bools[20] = false;
    state.ints_a[17] = 0;
    state.bools[21] = false;
    state.bools[22] = false;
    state.ints_a[18] = 0;
    state.ints_a[19] = 0;
    state.ints_a[20] = 0;
    state.ints_a[21] = 0;
    state.slots[5] = Some(create_list());
    state.ints_a[22] = 0;
    state.ints_a[23] = 0;
    state.floats_a[8] = 0.0;
    state.floats_a[9] = 0.0;
    state.bools[23] = false;
    state.bools[24] = false;
    state.ints_a[3] = state.ints_a[3];
    state.tick = tick_count();
    for c in state.counters.iter_mut() {
        *c = 0;
    }
    state.time_value = time_now();
    state.bools[25] = false;
    state.bools[26] = false;
    state.bools[27] = false;
    state.bools[28] = false;
    state.pos_a = vec_default_a;
    state.ints_a[4] = 0;
    state.ints_a[5] = 0;
    state.ints_a[6] = 0;
    state.pos_b = vec_default_b;
    state.floats_a[10] = 0.0;
    state.floats_a[11] = 0.0;
    state.ints_a[7] = 0;
    state.bools[29] = false;
    state.bools[30] = false;
    state.bools[31] = false;
    state.bools[16] = false;
    state.ints_a[8] = 0;
    state.ints_a[9] = 0;
    state.pos_a = zero_vec;
    state.bools[7] = true;
    state.handles_cleared = 7;
    state.ints_a[10] = 0;
    list_clear();
    state.bools[17] = false;
    state.floats_a[12] = 0.0;
    state.floats_a[13] = 0.0;
    state.floats_a[14] = 0.0;
    state.ints_a[11] |= 0x400;
    state.setting_a = settings_pair.0;
    state.setting_b = settings_pair.1;
    process_call();
    sub_init_d();
    state.floats_a[15] = 0.0;
    state.ints_a[12] = 0;
    state.floats_a[5] = -1.0;
    state.ints_a[13] = 0;
    state.floats_a[6] = -1.0;
    state.slots[6] = None;
    state.slots[7] = None;
    state.bools[18] = false;
    state.floats_a[7] = 0.0;
    state.ints_a[14] = 0;
    state.ints_a[15] = 0;
    state.ints_a[16] = 0;
    state.pos_b = zero_vec;
    state.bools[19] = false;
    state.ints_a[17] = 0;
    state.ints_a[18] = 0;
    state.ints_a[19] = 0;
    state.ints_a[20] = 0;
    state.bools[20] = false;
    state.bools[21] = false;
    state.floats_a[8] = 0.0;
    state.floats_a[9] = 0.0;
    state.ints_a[21] = 0;
    global_call_b();
    state.bools[22] = false;
    state.slots[8] = Some(create_box());
    state.slots[9] = Some(create_box());
    state.floats_a[10] = 0.0;
    state.ints_a[22] = 0;
    state.bools[23] = false;
    state.ints_a[23] = 0;
    state.ints_a[0] = 0;
    state.bools[24] = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_state_defaults() {
        let s = PlayerInitState::default();
        assert_eq!(s.values_a.len(), 0x49);
    }
}
