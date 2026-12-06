//! Task/message dispatch family: each function builds one 32-byte message
//! (a type word plus a 28-byte payload), optionally bumps a reference
//! count, then either submits it to the queue (calling the break hook when
//! submission fails) or hands it to the direct processor when queue mode
//! is off. Payload bytes that the canon leaves unwritten are modelled as
//! zero; every written field sits at its canon offset.

/// One built message: type word plus payload bytes.
#[derive(Clone, PartialEq, Debug)]
pub struct Message {
    pub kind: u32,
    pub payload: [u8; 28],
}

impl Message {
    pub fn new(kind: u32) -> Self {
        Message {
            kind,
            payload: [0; 28],
        }
    }
    pub fn put_id(&mut self, offset: usize, id: u32) {
        self.payload[offset..offset + 4].copy_from_slice(&id.to_le_bytes());
    }
    pub fn put_float(&mut self, offset: usize, value: f32) {
        self.payload[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    pub fn put_byte(&mut self, offset: usize, value: u8) {
        self.payload[offset] = value;
    }
}

/// The dispatch environment: queue mode flag and the three exits.
pub trait Dispatch {
    fn queue_mode(&self) -> bool;
    fn submit(&mut self, message: &Message) -> bool;
    fn direct(&mut self, message: &Message);
    fn break_hook(&mut self);
}

fn dispatch(env: &mut dyn Dispatch, message: &Message) {
    if env.queue_mode() {
        if !env.submit(message) {
            env.break_hook();
        }
    } else {
        env.direct(message);
    }
}

/// A reference-counted object handle used by this family.
#[derive(Clone, Copy)]
pub struct RefObj {
    pub id: u32,
    pub refs: i32,
}

impl RefObj {
    pub fn inc(&mut self) {
        self.refs = self.refs.wrapping_add(1);
    }
}

/// Type 4, no payload; the handler exit is used in queue mode.
pub fn dispatch_simple(env: &mut dyn Dispatch, handler: &mut dyn FnMut(&Message) -> bool) {
    let message = Message::new(4);
    if env.queue_mode() {
        if !handler(&message) {
            env.break_hook();
        }
    } else {
        env.direct(&message);
    }
}

/// Type 6 with one referenced object; the count is bumped before dispatch.
pub fn dispatch_with_ref(env: &mut dyn Dispatch, object: &mut RefObj) {
    let mut message = Message::new(6);
    message.put_id(0, object.id);
    object.inc();
    dispatch(env, &message);
}

/// Type 7 with two referenced objects and two flag bytes at offsets 8 and
/// 12; both counts are bumped, first object first.
pub fn dispatch_pair_refs(
    env: &mut dyn Dispatch,
    first: &mut RefObj,
    second: &mut RefObj,
    mode: bool,
    option: bool,
) {
    let mut message = Message::new(7);
    message.put_id(0, first.id);
    message.put_id(4, second.id);
    message.put_byte(8, mode as u8);
    message.put_byte(12, option as u8);
    first.inc();
    second.inc();
    dispatch(env, &message);
}

/// Type 8 with one optional referenced object; nothing happens without it.
pub fn dispatch_optional_ref(env: &mut dyn Dispatch, object: Option<&mut RefObj>) {
    if let Some(object) = object {
        let mut message = Message::new(8);
        message.put_id(0, object.id);
        object.inc();
        dispatch(env, &message);
    }
}

/// Type 0x2f with one referenced object; absent object returns at once.
/// The count is bumped after the message fields are set.
pub fn dispatch_object_message(env: &mut dyn Dispatch, object: Option<&mut RefObj>) {
    let Some(object) = object else { return };
    let mut message = Message::new(0x2f);
    message.put_id(0, object.id);
    object.inc();
    dispatch(env, &message);
}

/// Type 0x0b with a target id in the second slot and a referenced object.
pub fn dispatch_targeted_object(
    env: &mut dyn Dispatch,
    target: u32,
    object: Option<&mut RefObj>,
) {
    let Some(object) = object else { return };
    let mut message = Message::new(0x0b);
    message.put_id(0, target);
    message.put_id(4, object.id);
    object.inc();
    dispatch(env, &message);
}

/// Type 0x12 with one plain value; absent value returns at once, and no
/// reference count is touched.
pub fn dispatch_value(env: &mut dyn Dispatch, value: Option<u32>) {
    if let Some(value) = value {
        let mut message = Message::new(0x12);
        message.put_id(0, value);
        dispatch(env, &message);
    }
}

/// Type 48 with a value and an option byte at offset 4.
pub fn dispatch_value_option(env: &mut dyn Dispatch, value: Option<u32>, option: bool) {
    if let Some(value) = value {
        let mut message = Message::new(48);
        message.put_id(0, value);
        message.put_byte(4, option as u8);
        dispatch(env, &message);
    }
}

/// Type 14 with three ints, only when the first is nonzero; the argument
/// block is copied as a unit before the gate is tested.
pub fn dispatch_triple(env: &mut dyn Dispatch, a: i32, b: i32, c: i32) {
    let args = [a, b, c];
    if args[0] != 0 {
        let mut message = Message::new(14);
        for (i, v) in args.iter().enumerate() {
            message.put_id(i * 4, *v as u32);
        }
        dispatch(env, &message);
    }
}

/// Type 0x10 with a target and four floats; absent target returns at once.
pub fn dispatch_transform(
    env: &mut dyn Dispatch,
    target: Option<u32>,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
) {
    let Some(target) = target else { return };
    let mut message = Message::new(0x10);
    message.put_id(0, target);
    message.put_float(4, x);
    message.put_float(8, y);
    message.put_float(12, z);
    message.put_float(16, w);
    dispatch(env, &message);
}

/// Type 0x13: the count is bumped before the message is built.
pub fn dispatch_pre_incremented(env: &mut dyn Dispatch, object: Option<&mut RefObj>) {
    if let Some(object) = object {
        object.inc();
        let mut message = Message::new(0x13);
        message.put_id(0, object.id);
        dispatch(env, &message);
    }
}

/// Type 0x14: same pre-increment shape with its own type word.
pub fn dispatch_pre_incremented_b(env: &mut dyn Dispatch, object: Option<&mut RefObj>) {
    if let Some(object) = object {
        object.inc();
        let mut message = Message::new(0x14);
        message.put_id(0, object.id);
        dispatch(env, &message);
    }
}

/// Type 0x2c with one int parameter; zero returns at once.
pub fn dispatch_parameter(env: &mut dyn Dispatch, param: i32) {
    if param != 0 {
        let mut message = Message::new(0x2c);
        message.put_id(0, param as u32);
        dispatch(env, &message);
    }
}

/// Type 0x22 with a referenced object and an extra word value stored after
/// the object slot.
pub fn dispatch_object_with_word(
    env: &mut dyn Dispatch,
    object: Option<&mut RefObj>,
    word: i32,
) {
    let Some(object) = object else { return };
    object.inc();
    let mut message = Message::new(0x22);
    message.put_id(0, object.id);
    message.put_id(4, word as u32);
    dispatch(env, &message);
}

/// Type 0x2d with one argument value; no gate and no reference count.
pub fn dispatch_argument(env: &mut dyn Dispatch, arg: u32) {
    let mut message = Message::new(0x2d);
    message.put_id(0, arg);
    dispatch(env, &message);
}

/// Type 42 with the value field of the argument at payload offset 0.
pub fn dispatch_field_value(env: &mut dyn Dispatch, value: i32) {
    let mut message = Message::new(42);
    message.put_id(0, value as u32);
    dispatch(env, &message);
}

/// Type 0x15 with two ints at offsets 0 and 4.
pub fn dispatch_two_ints(env: &mut dyn Dispatch, first: i32, second: i32) {
    let mut message = Message::new(0x15);
    message.put_id(0, first as u32);
    message.put_id(4, second as u32);
    dispatch(env, &message);
}

/// Type 0x18 with an object, two ints and two bytes; the second byte lands
/// at payload offset 16 (the canon writes the field at struct offset 0x14,
/// four bytes past the first byte at 0x10).
pub fn dispatch_mixed(
    env: &mut dyn Dispatch,
    object: u32,
    a: i32,
    b: i32,
    c: u8,
    d: u8,
) {
    let mut message = Message::new(0x18);
    message.put_id(0, object);
    message.put_id(4, a as u32);
    message.put_id(8, b as u32);
    message.put_byte(12, c);
    message.put_byte(16, d);
    dispatch(env, &message);
}

/// Type 0x1a with two ints and a float.
pub fn dispatch_ints_float(env: &mut dyn Dispatch, first: i32, second: i32, value: f32) {
    let mut message = Message::new(0x1a);
    message.put_id(0, first as u32);
    message.put_id(4, second as u32);
    message.put_float(8, value);
    dispatch(env, &message);
}

/// Type 33 with an id and a 3-vector copied into the coordinates area; a
/// failed submission calls the break hook and returns immediately (the
/// canon's early return after the hook).
pub fn dispatch_position(env: &mut dyn Dispatch, id: u32, vector: [f32; 3]) {
    let mut message = Message::new(33);
    message.put_id(0, id);
    for (i, v) in vector.iter().enumerate() {
        message.put_float(4 + i * 4, *v);
    }
    if env.queue_mode() {
        if !env.submit(&message) {
            env.break_hook();
            return;
        }
    } else {
        env.direct(&message);
    }
}

/// Type 0x26 with an object and two bytes at offsets 4 and 8 of the data
/// area (struct offsets 8 and 0x0c minus the type/object words).
pub fn dispatch_object_bytes(env: &mut dyn Dispatch, object: u32, first: u8, second: u8) {
    let mut message = Message::new(0x26);
    message.put_id(0, object);
    message.put_byte(4, first);
    message.put_byte(8, second);
    dispatch(env, &message);
}
