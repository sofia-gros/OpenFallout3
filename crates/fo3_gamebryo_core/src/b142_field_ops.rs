//! Field initialisation and byte-swap bodies drafted from canon bodies.

/// Holder for VA 00505ff0 (fields at offsets 0x30, 0x34, 0x38).
pub struct RecordReset {
    pub value30: u32,
    pub value34: u32,
    pub value38: u32,
}

impl RecordReset {
    /// VA 00505ff0: value30 = 0; value34 = 0; value38 = 1, in that order.
    pub fn reset(&mut self) {
        self.value30 = 0;
        self.value34 = 0;
        self.value38 = 1;
    }
}

/// Holder for VA 00506380 (fields at offsets 0x28, 0x30, 0x34).
pub struct RecordClear {
    pub value28: u8,
    pub value30: u32,
    pub value34: u32,
}

impl RecordClear {
    /// VA 00506380: value28 = 0; value30 = 0; value34 = 0, in that order.
    pub fn clear(&mut self) {
        self.value28 = 0;
        self.value30 = 0;
        self.value34 = 0;
    }
}

/// Holder for VA 00507740.
#[derive(Default)]
pub struct OwnerInit {
    pub f38: i32,
    pub f3c: i32,
    pub f40: i32,
    pub f44: i32,
    pub f48: f32,
    pub f4c: f32,
    pub f50: f32,
    pub f54: f32,
    pub f58: f32,
    pub f5c: f32,
}

impl OwnerInit {
    /// VA 00507740: assignments in canon order.
    pub fn init(&mut self) {
        self.f50 = 1.0;
        self.f38 = 2;
        self.f3c = 2;
        self.f48 = 0.0;
        self.f40 = 0;
        self.f4c = 0.0;
        self.f44 = 3;
        self.f54 = 0.0;
        self.f58 = 0.0;
        self.f5c = 0.0;
    }
}

/// Holder for VA 0050b050 (fields at offsets 0x2c, 0x38, 0x3c).
pub struct RoutineInit {
    pub value02c: u32,
    pub value038: u32,
    pub value03c: u32,
}

impl RoutineInit {
    /// VA 0050b050: value02C = 0; value038 = 1; value03C = 2, in that order.
    pub fn init(&mut self) {
        self.value02c = 0;
        self.value038 = 1;
        self.value03c = 2;
    }
}

/// Holder for VA 0050c070 (fields at offsets 0x18, 0x1c).
pub struct PairClear {
    pub value018: u32,
    pub value01c: u32,
}

impl PairClear {
    /// VA 0050c070: value018 = 0; value01C = 0, in that order.
    pub fn clear_pair(&mut self) {
        self.value018 = 0;
        self.value01c = 0;
    }
}

/// Holder for VA 0051e050: an `enabled` flag byte and a `state` byte.
pub struct EnabledGate {
    pub enabled: bool,
    pub state: u8,
}

impl EnabledGate {
    /// VA 0051e050: result = (enabled && input) ? 1 : 0; state = result as
    /// unsigned char; return result.
    pub fn gate(&mut self, input: bool) -> i32 {
        let result: i32 = if self.enabled && input { 1 } else { 0 };
        self.state = result as u8;
        result
    }
}

/// Holder for VA 00500f00.
pub struct SwapRecord {
    pub v00: u32,
    pub v04: u32,
    pub v08: u16,
    pub v0a: u16,
    pub v0c: u16,
    pub v0e: u16,
}

impl SwapRecord {
    /// VA 00500f00: byte-swap the two 32-bit fields, then the four 16-bit
    /// fields, in canon order.
    pub fn swap_all(&mut self) {
        self.v00 = self.v00.swap_bytes();
        self.v04 = self.v04.swap_bytes();
        self.v08 = self.v08.swap_bytes();
        self.v0a = self.v0a.swap_bytes();
        self.v0c = self.v0c.swap_bytes();
        self.v0e = self.v0e.swap_bytes();
    }
}

/// Holder for VA 005076b0: eight 32-bit words at offsets 0x00..0x1c.
pub struct SwapEight {
    pub w: [u32; 8],
}

impl SwapEight {
    /// VA 005076b0: byte-swap in canon order 0x10, 0x14, 0x00, 0x04, 0x08,
    /// 0x0c, 0x18, 0x1c (word indices 4, 5, 0, 1, 2, 3, 6, 7).
    pub fn swap_all(&mut self) {
        for idx in [4usize, 5, 0, 1, 2, 3, 6, 7] {
            self.w[idx] = self.w[idx].swap_bytes();
        }
    }
}

/// Holder for VA 005076f0: ten 32-bit words at offsets 0x00..0x24.
pub struct SwapTen {
    pub w: [u32; 10],
}

impl SwapTen {
    /// VA 005076f0: byte-swap in canon order 0x10, 0x14, 0x18, 0x00, 0x04,
    /// 0x08, 0x0c, 0x1c, 0x20, 0x24 (word indices 4, 5, 6, 0, 1, 2, 3, 7, 8, 9).
    pub fn swap_all(&mut self) {
        for idx in [4usize, 5, 6, 0, 1, 2, 3, 7, 8, 9] {
            self.w[idx] = self.w[idx].swap_bytes();
        }
    }
}

/// Holder for VA 0050d7d0 (fields at offsets 0x000, 0x504, 0x708).
pub struct StateCtor {
    pub f000: i32,
    pub f504: i32,
    pub f708: i32,
}

impl StateCtor {
    /// VA 0050d7d0: f504 = -1; f708 = -1; f000 = 0, in that order; the canon
    /// body returns the receiver, which Rust models as &mut self use.
    pub fn construct(&mut self) {
        self.f504 = -1;
        self.f708 = -1;
        self.f000 = 0;
    }
}
