//! Vehicle instance small bodies: serialization, driver-input
//! update, wheel initialization and state copies.

/// The vehicle serialization: two twelve-byte blocks are written
/// from offsets 4 and 0x10, then the target's reference id (or
/// zero) as four bytes — all through the global writer object.
pub fn vehicle_serialize(
    object: usize,
    target: usize,
    write_block: &mut dyn FnMut(usize, i32),
    read_ref_id: &mut dyn FnMut(usize) -> u32,
    write_id: &mut dyn FnMut(u32, i32),
) {
    write_block(object + 4, 12);
    write_block(object + 0x10, 12);
    let mut ref_id = 0u32;
    if target != 0 {
        ref_id = read_ref_id(target);
    }
    write_id(ref_id, 4);
}

/// The driver-input update: the instance byte at 0xb0 is copied
/// into the filtered output byte at 0x0d, the device status word
/// at 0x9c and the driver-input pointer at 0x20 are read, the
/// update runs, and the byte is copied back.
pub fn driver_input_update(
    instance_byte: &mut u8,
    filtered_byte: &mut u8,
    device_status: u32,
    driver_input: usize,
    dt: f32,
    this_object: usize,
    filtered: usize,
    update: &mut dyn FnMut(usize, f32, usize, u32, usize),
) {
    *filtered_byte = *instance_byte;
    update(driver_input, dt, this_object, device_status, filtered);
    *instance_byte = *filtered_byte;
}

/// The transmission step: the pair is built from the two stored
/// points (B from 0xb8, A from 0xb4), the target runs, and the
/// pair is written back in the same order.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PointPair {
    pub point_a: [f32; 4],
    pub point_b: [f32; 4],
}

pub fn transmission_step(
    point_b_field: &mut [f32; 4],
    point_a_field: &mut [f32; 4],
    dt: f32,
    this_object: usize,
    filtered: usize,
    transmission: usize,
    target: usize,
    call: &mut dyn FnMut(usize, f32, usize, usize, usize, &mut PointPair),
) {
    let mut pair = PointPair { point_b: *point_b_field, point_a: *point_a_field };
    call(target, dt, this_object, filtered, transmission, &mut pair);
    *point_b_field = pair.point_b;
    *point_a_field = pair.point_a;
}

/// The wheel initialization values: two global vectors, a zeroed
/// set, the (1,0,0,0) set, and the scalar defaults.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct WheelInitState {
    pub vec_0x00: [f32; 4],
    pub vec_0x10: [f32; 4],
    pub field_0x20: f32,
    pub word_0x24: i32,
    pub word_0x28: i32,
    pub pad_0x2c: [u8; 0x04],
    pub vec_0x30: [f32; 4],
    pub pad_0x40: [u8; 0x10],
    pub vec_0x50: [f32; 4],
    pub vec_0x60: [f32; 4],
    pub field_0x70: f32,
    pub pad_0x74: [u8; 0x0c],
    pub vec_0x80: [f32; 4],
    pub vec_0x90: [f32; 4],
    pub vec_0xa0: [f32; 4],
    pub vec_0xb0: [f32; 4],
    pub field_0xc0: f32,
    pub field_0xc4: f32,
    pub field_0xc8: f32,
    pub field_0xcc: f32,
    pub field_0xd0: f32,
    pub field_0xd4: f32,
}

pub fn init_wheel_state(global_a: [f32; 4], global_normal: [f32; 4], global_b: [f32; 4]) -> WheelInitState {
    let mut s = WheelInitState::default();
    s.vec_0x00 = global_a;
    s.vec_0x10 = global_normal;
    s.vec_0x10[3] = 1.0;
    s.vec_0x50 = [0.0; 4];
    s.field_0x20 = 0.0;
    s.vec_0x60 = [0.0; 4];
    s.field_0x70 = 0.0;
    s.vec_0x80 = [0.0; 4];
    s.vec_0xa0 = [0.0; 4];
    s.vec_0x90 = [1.0, 0.0, 0.0, 0.0];
    s.word_0x24 = 0;
    s.word_0x28 = -1;
    s.vec_0xb0 = global_b;
    s
}

/// The vehicle state initialization: scalar zeroed, active set,
/// and all seven vectors zeroed.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct VehicleStateInit {
    pub pad_0x00: [u8; 0x08],
    pub scalar_0x08: f32,
    pub pad_0x0c: [u8; 0x03],
    pub active: u8,
    pub vectors_0x10: [[f32; 4]; 7],
}

pub fn init_vehicle_state(state: &mut VehicleStateInit) {
    state.scalar_0x08 = 0.0;
    state.active = 1;
    state.vectors_0x10 = [[0.0; 4]; 7];
}

/// The speed computation: length of the data vector, divided by
/// the mile constant and multiplied by 3600.
pub fn vehicle_speed(data: &[f32; 4]) -> f32 {
    let sq = data[0] * data[0] + data[1] * data[1] + data[2] * data[2] + data[3] * data[3];
    sq.sqrt() / 1609.300048828125 * 3600.0
}

/// Builds the delta-time block from the step info and calls the
/// step worker with the data at +0xa4 and the object at +0x54.
pub fn vehicle_step(
    time_step: f32,
    inverse_delta: f32,
    data_plus_a4: usize,
    arg: usize,
    object54: usize,
    worker: &mut dyn FnMut(f32, f32, usize, usize, usize),
) {
    worker(time_step, inverse_delta, data_plus_a4, arg, object54);
}

/// The vehicle instance construction: the base takes the chassis
/// and zero; all twelve component pointers start null.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct VehicleInstancePointers {
    pub data: usize,
    pub driver_input: usize,
    pub steering: usize,
    pub engine: usize,
    pub transmission: usize,
    pub brake: usize,
    pub suspension: usize,
    pub aerodynamics: usize,
    pub wheel_collide: usize,
    pub tyremarks_info: usize,
    pub velocity_damper: usize,
    pub driver_input_status: usize,
}

pub fn new_vehicle_instance(chassis: usize, base_ctor: &mut dyn FnMut(usize, i32)) -> VehicleInstancePointers {
    base_ctor(chassis, 0);
    VehicleInstancePointers::default()
}

/// The basis transform: the third input vector is broadcast-
/// multiplied by the three basis vectors and summed, the result
/// goes to the first virtual, and the second input to the second.
pub fn basis_transform(
    inputs: &[[f32; 4]; 3],
    c0: &[f32; 4],
    c1: &[f32; 4],
    c2: &[f32; 4],
    call_first: &mut dyn FnMut(&[f32; 4]),
    call_second: &mut dyn FnMut(&[f32; 4]),
) {
    let v = &inputs[2];
    let mut result = [0f32; 4];
    for i in 0..4 {
        result[i] = v[1] * c1[i] + v[0] * c0[i] + v[2] * c2[i];
    }
    call_first(&result);
    call_second(&inputs[1]);
}

/// The vehicle data copy assignment: every field copied in
/// offset order.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct VehicleDataCopy {
    pub vec_0x00: [f32; 4],
    pub vec_0x10: [f32; 4],
    pub vec_0x20: [f32; 4],
    pub word_0x24: i32,
    pub word_0x28: i32,
    pub word_0x2c: i32,
    pub vec_0x30: [f32; 4],
    pub word_0x34: i32,
    pub word_0x38: i32,
    pub word_0x3c: i32,
    pub word_0x40: i32,
    pub word_0x44: i32,
    pub pad_0x48: [u8; 0x08],
    pub vec_0x50: [f32; 4],
    pub vec_0x60: [f32; 4],
    pub vec_0x70: [f32; 4],
    pub vec_0x80: [f32; 4],
    pub vec_0x90: [f32; 4],
    pub vec_0xa0: [f32; 4],
    pub vec_0xb0: [f32; 4],
    pub vec_0xc0: [f32; 4],
    pub word_0xc4: i32,
    pub word_0xc8: i32,
    pub word_0xcc: i32,
    pub word_0xd0: i32,
    pub word_0xd4: i32,
}

impl VehicleDataCopy {
    pub fn copy_from(&mut self, src: &VehicleDataCopy) {
        self.vec_0x00 = src.vec_0x00;
        self.vec_0x10 = src.vec_0x10;
        self.vec_0x20 = src.vec_0x20;
        self.word_0x24 = src.word_0x24;
        self.word_0x28 = src.word_0x28;
        self.word_0x2c = src.word_0x2c;
        self.vec_0x30 = src.vec_0x30;
        self.word_0x34 = src.word_0x34;
        self.word_0x38 = src.word_0x38;
        self.word_0x3c = src.word_0x3c;
        self.word_0x40 = src.word_0x40;
        self.word_0x44 = src.word_0x44;
        self.vec_0x50 = src.vec_0x50;
        self.vec_0x60 = src.vec_0x60;
        self.vec_0x70 = src.vec_0x70;
        self.vec_0x80 = src.vec_0x80;
        self.vec_0x90 = src.vec_0x90;
        self.vec_0xa0 = src.vec_0xa0;
        self.vec_0xb0 = src.vec_0xb0;
        self.vec_0xc0 = src.vec_0xc0;
        self.word_0xc4 = src.word_0xc4;
        self.word_0xc8 = src.word_0xc8;
        self.word_0xcc = src.word_0xcc;
        self.word_0xd0 = src.word_0xd0;
        self.word_0xd4 = src.word_0xd4;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_value() {
        assert_eq!(vehicle_speed(&[1609.300048828125, 0.0, 0.0, 0.0]), 3600.0);
    }

    #[test]
    fn wheel_init_defaults() {
        let s = init_wheel_state([9.0; 4], [0.0, 1.0, 0.0, 0.0], [7.0; 4]);
        assert_eq!(s.vec_0x10[3], 1.0);
        assert_eq!(s.word_0x28, -1);
        assert_eq!(s.vec_0x90, [1.0, 0.0, 0.0, 0.0]);
    }
}
