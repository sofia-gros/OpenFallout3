// 0x00be9c50: enqueue one rumble event twice and drive the motors.
// Event record is 36 bytes: time at +0 (u32), value at +4, a at +8, b at +12,
// state byte at +16, next at +20, prev at +28. Queue counts sit at queue+0x0c
// and queue+0x20. Owner enabled byte at +0x1b88, queue pointer at +0x1b80.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RumbleEventRec {
    pub time: u32,
    pub value: i32,
    pub a: i32,
    pub b: i32,
    pub state: u8,
    pub next: i32,
    pub prev: i32,
}

#[derive(Default)]
pub struct RumbleOut {
    // Seam: (queue selector, event snapshot) per enqueue call, in order.
    pub enqueued: Vec<(i32, RumbleEventRec)>,
    // Seam: motor arrays passed to the device call, in order.
    pub device_calls: Vec<[u16; 2]>,
}

pub fn motor_value(x: f32) -> u16 {
    if (x as u16) > 1 {
        65535
    } else {
        // Canon cast converts through a 32-bit int and truncates to 16 bits
        // (formally undefined in C when the product exceeds 65535, which is
        // exactly the 1.0 < x < 2.0 band; the binary's result is the
        // truncated one and the draft reproduces it).
        (x * 65535.0) as i32 as u16
    }
}

#[allow(clippy::too_many_arguments)]
pub fn set_rumble(
    enabled: bool,
    force: bool,
    count_a: i32,
    count_b: i32,
    left: f32,
    right: f32,
    a: i32,
    b: i32,
    value: i32,
    state_byte: u8,
    alloc_ok: bool,
    out: &mut RumbleOut,
) {
    if !enabled {
        return;
    }
    if !force {
        if count_a + count_b != 0 {
            return;
        }
    }
    // Allocation seam: on failure the canon dereferences the null event
    // (undefined behaviour, excluded); the draft stops here instead.
    if !alloc_ok {
        return;
    }
    let mut event = RumbleEventRec::default(); // zeroed 36-byte record
    event.a = a;
    event.b = b;
    event.value = value;
    event.state = state_byte;
    event.next = 0;
    event.prev = 0;
    event.time = (right * 65535.0) as u32;
    out.enqueued.push((1, event));
    event.time = (left * 65535.0) as u32;
    out.enqueued.push((0, event));
    let motors: [u16; 2] = [motor_value(left), motor_value(right)];
    out.device_calls.push(motors);
}
