//! Per-frame input device polling (canon at 0x00be8fd0). See MAPPING.md.
//! Device access and the gamepad query are seams (traits / closure); the byte
//! copies and zero-fills canon delegates to helper callees are performed here
//! directly, since their observable effect is exactly the copy / fill.

/// Gamepad state record (16 bytes): packet number, buttons, triggers, axes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GamepadState {
    pub packet_number: u32,
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub left_x: i16,
    pub left_y: i16,
    pub right_x: i16,
    pub right_y: i16,
}

/// One polled device behind the seam (acquire / poll / read-state interface).
pub trait PollDevice {
    fn acquire(&mut self) -> i32;
    fn poll(&mut self);
    fn get_device_state(&mut self, size: u32, out: &mut [u8]);
}

/// A keyboard slot: its device plus current/previous 80-byte state buffers.
pub struct KbSlot {
    pub device: Box<dyn PollDevice>,
    pub current: [u8; 80],
    pub previous: [u8; 80],
}

/// The poller's observable state, laid out after the canon field offsets
/// (noted per field; the wide/mouse device handles are the null-checked ones).
pub struct PollState {
    /// Low byte of the handler word at offset 0.
    pub flag_byte0: u8,
    /// Keyboard slots: device array at offset 0x0c, state pairs at 0x34,
    /// count field at 0x18f4 (= keyboards.len() here).
    pub keyboards: Vec<KbSlot>,
    /// 256-byte state buffer at offset 0x18f8 and its previous copy at 0x19f8.
    pub wide_current: [u8; 256],
    pub wide_previous: [u8; 256],
    /// Device handle at offset 0x2c.
    pub wide_device: Option<Box<dyn PollDevice>>,
    /// Device handle at offset 0x30.
    pub mouse_device: Option<Box<dyn PollDevice>>,
    /// 20-byte mouse state at offset 0x1b24 (5 x i32).
    pub mouse_current: [u8; 20],
    /// Previous mouse words at offsets 0x1b38..0x1b48.
    pub mouse_previous: [i32; 5],
    /// 8 bytes at offset 0x1b58, zeroed on each poll when a mouse is present.
    pub mouse_tail: [u8; 8],
    pub gamepad_current: GamepadState,
    pub gamepad_previous: GamepadState,
    /// Global flag written by the gamepad step.
    pub gamepad_flag: bool,
}

impl Default for PollState {
    fn default() -> Self {
        PollState {
            flag_byte0: 0,
            keyboards: Vec::new(),
            wide_current: [0u8; 256],
            wide_previous: [0u8; 256],
            wide_device: None,
            mouse_device: None,
            mouse_current: [0u8; 20],
            mouse_previous: [0; 5],
            mouse_tail: [0u8; 8],
            gamepad_current: GamepadState::default(),
            gamepad_previous: GamepadState::default(),
            gamepad_flag: false,
        }
    }
}

impl PollState {
    pub fn add_keyboard(&mut self, device: Box<dyn PollDevice>, current: [u8; 80]) {
        self.keyboards.push(KbSlot { device, current, previous: [0u8; 80] });
    }
}

/// Poll every device once, in canon order. `query_gamepad` is the gamepad
/// state-query seam, called with user index 0.
pub fn poll_input(state: &mut PollState, query_gamepad: &mut dyn FnMut(u32, &mut GamepadState) -> i32) {
    state.gamepad_previous = state.gamepad_current;
    let result = query_gamepad(0, &mut state.gamepad_current);
    state.gamepad_flag = result == 0 && state.flag_byte0 == 0;

    for slot in state.keyboards.iter_mut() {
        slot.previous = slot.current;
        let r = slot.device.acquire();
        if r == 0 || r == 1 {
            slot.device.poll();
            slot.device.get_device_state(80, &mut slot.current);
        } else {
            slot.current = [0u8; 80];
        }
    }

    if state.wide_device.is_some() {
        state.wide_previous = state.wide_current;
        let device = state.wide_device.as_mut().unwrap();
        let r = device.acquire();
        if r == 0 || r == 1 {
            device.poll();
            device.get_device_state(256, &mut state.wide_current);
        } else {
            state.wide_current = [0u8; 256];
        }
    }

    if state.mouse_device.is_some() {
        for k in 0..5 {
            state.mouse_previous[k] =
                i32::from_le_bytes(state.mouse_current[k * 4..k * 4 + 4].try_into().unwrap());
        }
        state.mouse_tail = [0u8; 8];
        let device = state.mouse_device.as_mut().unwrap();
        let r = device.acquire();
        if r == 0 || r == 1 {
            device.poll();
            device.get_device_state(20, &mut state.mouse_current);
        } else {
            state.mouse_current = [0u8; 20];
        }
    }
}
