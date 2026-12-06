//! Setter bodies held at the identification gate, now drafted from their
//! canon bodies: argument stores, constant stores and global stores. Each
//! store happens unconditionally, in the order written.
/// Field offset 0x154, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0154State {
    _pad_before: [u8; 340],
    pub field: i32,
}


impl Default for HeldIntFieldAt0154State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0154State {
    /// Store the argument into the field at offset 0x154.
    pub fn set_field(&mut self, value: i32) {
        self.field = value;
    }
}
/// Field offset 0x6b8, type i8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldByteFieldAt06b8State {
    _pad_before: [u8; 1720],
    pub field: i8,
}


impl Default for HeldByteFieldAt06b8State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldByteFieldAt06b8State {
    /// Store the argument into the field at offset 0x6b8.
    pub fn set_field(&mut self, value: i8) {
        self.field = value;
    }
}
/// Model of one global i8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldByteGlobalCell {
    pub value: i8,
}


impl Default for HeldByteGlobalCell {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldByteGlobalCell {
    /// Store the argument into the global cell.
    pub fn store(&mut self, value: i8) {
        self.value = value;
    }
}
/// Field offset 0x7a4, type u8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteFieldAt07a4State {
    _pad_before: [u8; 1956],
    pub field: u8,
}


impl Default for HeldUbyteFieldAt07a4State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteFieldAt07a4State {
    /// Store the constant 0 into the field at offset 0x7a4.
    pub fn store_constant(&mut self) {
        self.field = 0;
    }
}
/// Field offset 0x76, type i8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldByteFieldAt0076State {
    _pad_before: [u8; 118],
    pub field: i8,
}


impl Default for HeldByteFieldAt0076State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldByteFieldAt0076State {
    /// Store the argument into the field at offset 0x76.
    pub fn set_field(&mut self, value: i8) {
        self.field = value;
    }
}
/// Field offset 0x21, type u8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteFieldAt0021State {
    _pad_before: [u8; 33],
    pub field: u8,
}


impl Default for HeldUbyteFieldAt0021State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteFieldAt0021State {
    /// Store the constant 1 into the field at offset 0x21.
    pub fn store_constant(&mut self) {
        self.field = 1;
    }
}
/// Field offset 0x3b8, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt03b8State {
    _pad_before: [u8; 952],
    pub field: i32,
}


impl Default for HeldIntFieldAt03b8State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt03b8State {
    /// Store the argument into the field at offset 0x3b8.
    pub fn set_field(&mut self, value: i32) {
        self.field = value;
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_1 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_1 {
    /// Store the argument into the global cell.
    pub fn store(&mut self, value: i32) {
        self.value = value;
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_2 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_2 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_2 {
    /// Store the argument into the global cell.
    pub fn store(&mut self, value: i32) {
        self.value = value;
    }
}
/// Field offset 0xbe, type u8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteFieldAt00beState {
    _pad_before: [u8; 190],
    pub field: u8,
}


impl Default for HeldUbyteFieldAt00beState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteFieldAt00beState {
    /// Store the argument into the field at offset 0xbe.
    pub fn set_field(&mut self, value: u8) {
        self.field = value;
    }
}
/// Field offset 0x84, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0084State {
    _pad_before: [u8; 132],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0084State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0084State {
    /// Store the argument into the field at offset 0x84.
    pub fn set_field(&mut self, value: f32) {
        self.field = value;
    }
}
/// Field offset 0x88, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0088State {
    _pad_before: [u8; 136],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0088State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0088State {
    /// Store the argument into the field at offset 0x88.
    pub fn set_field(&mut self, value: f32) {
        self.field = value;
    }
}
/// Field offset 0xf8, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt00f8State {
    _pad_before: [u8; 248],
    pub field: f32,
}


impl Default for HeldFloatFieldAt00f8State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt00f8State {
    /// Store the argument into the field at offset 0xf8.
    pub fn set_field(&mut self, value: f32) {
        self.field = value;
    }
}
/// Model of one global i8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldByteGlobalCell_1 {
    pub value: i8,
}


impl Default for HeldByteGlobalCell_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldByteGlobalCell_1 {
    /// Store the argument into the global cell.
    pub fn store(&mut self, value: i8) {
        self.value = value;
    }
}
/// Field offset 0x18, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0018State {
    _pad_before: [u8; 24],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0018State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0018State {
    /// Store the argument into the field at offset 0x18.
    pub fn set_field(&mut self, value: f32) {
        self.field = value;
    }
}
/// Field offset 0x10, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0010State {
    _pad_before: [u8; 16],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0010State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0010State {
    /// Store the argument into the field at offset 0x10.
    pub fn set_field(&mut self, value: f32) {
        self.field = value;
    }
}
/// Field offset 0x14, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0014State {
    _pad_before: [u8; 20],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0014State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0014State {
    /// Store the argument into the field at offset 0x14.
    pub fn set_field(&mut self, value: f32) {
        self.field = value;
    }
}
/// Field offset 0x61, type u8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteFieldAt0061State {
    _pad_before: [u8; 97],
    pub field: u8,
}


impl Default for HeldUbyteFieldAt0061State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteFieldAt0061State {
    /// Store the argument into the field at offset 0x61.
    pub fn set_field(&mut self, value: u8) {
        self.field = value;
    }
}
/// Field offset 0xc, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt000cState {
    _pad_before: [u8; 12],
    pub field: i32,
}


impl Default for HeldIntFieldAt000cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt000cState {
    /// Store the constant 0 into the field at offset 0xc.
    pub fn store_constant(&mut self) {
        self.field = 0;
    }
}
/// Field offset 0xc, type u8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteFieldAt000cState {
    _pad_before: [u8; 12],
    pub field: u8,
}


impl Default for HeldUbyteFieldAt000cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteFieldAt000cState {
    /// Store the argument into the field at offset 0xc.
    pub fn set_field(&mut self, value: u8) {
        self.field = value;
    }
}
/// Field offset 0x84, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0084State {
    _pad_before: [u8; 132],
    pub field: i32,
}


impl Default for HeldIntFieldAt0084State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0084State {
    /// Store the argument into the field at offset 0x84.
    pub fn set_field(&mut self, value: i32) {
        self.field = value;
    }
}
/// Field offset 0x90, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0090State {
    _pad_before: [u8; 144],
    pub field: i32,
}


impl Default for HeldIntFieldAt0090State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0090State {
    /// Store the argument into the field at offset 0x90.
    pub fn set_field(&mut self, value: i32) {
        self.field = value;
    }
}
/// Field offset 0x6c, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt006cState {
    _pad_before: [u8; 108],
    pub field: i32,
}


impl Default for HeldIntFieldAt006cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt006cState {
    /// Store the argument into the field at offset 0x6c.
    pub fn set_field(&mut self, value: i32) {
        self.field = value;
    }
}
/// Field offset 0x5c, type u8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteFieldAt005cState {
    _pad_before: [u8; 92],
    pub field: u8,
}


impl Default for HeldUbyteFieldAt005cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteFieldAt005cState {
    /// Store the argument into the field at offset 0x5c.
    pub fn set_field(&mut self, value: u8) {
        self.field = value;
    }
}
/// Model of one global i8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldByteGlobalCell_2 {
    pub value: i8,
}


impl Default for HeldByteGlobalCell_2 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldByteGlobalCell_2 {
    /// Store the argument into the global cell.
    pub fn store(&mut self, value: i8) {
        self.value = value;
    }
}
/// Field offset 0x80, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0080State_1 {
    _pad_before: [u8; 128],
    pub field: i32,
}


impl Default for HeldIntFieldAt0080State_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0080State_1 {
    /// Store the argument into the field at offset 0x80.
    pub fn set_field(&mut self, value: i32) {
        self.field = value;
    }
}
/// Model of one global i8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldByteGlobalCell_3 {
    pub value: i8,
}


impl Default for HeldByteGlobalCell_3 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldByteGlobalCell_3 {
    /// Store the argument into the global cell.
    pub fn store(&mut self, value: i8) {
        self.value = value;
    }
}
/// Model of one global i8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldByteGlobalCell_4 {
    pub value: i8,
}


impl Default for HeldByteGlobalCell_4 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldByteGlobalCell_4 {
    /// Store the argument into the global cell.
    pub fn store(&mut self, value: i8) {
        self.value = value;
    }
}
/// Model of one global i8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldByteGlobalCell_5 {
    pub value: i8,
}


impl Default for HeldByteGlobalCell_5 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldByteGlobalCell_5 {
    /// Store the argument into the global cell.
    pub fn store(&mut self, value: i8) {
        self.value = value;
    }
}
/// Model of one global u32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUintGlobalCell_4 {
    pub value: u32,
}


impl Default for HeldUintGlobalCell_4 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUintGlobalCell_4 {
    /// Store the constant 131072 into the global cell.
    pub fn store_constant(&mut self) {
        self.value = 131072;
    }
}
/// Field offset 0x40, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0040State {
    _pad_before: [u8; 64],
    pub field: i32,
}


impl Default for HeldIntFieldAt0040State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0040State {
    /// Store the argument into the field at offset 0x40.
    pub fn set_field(&mut self, value: i32) {
        self.field = value;
    }
}
/// Field offset 0x28, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0028State {
    _pad_before: [u8; 40],
    pub field: i32,
}


impl Default for HeldIntFieldAt0028State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0028State {
    /// Store the argument into the field at offset 0x28.
    pub fn set_field(&mut self, value: i32) {
        self.field = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn set_field_at_154_stores() {
        let mut s = HeldIntFieldAt0154State::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn set_field_at_6b8_stores() {
        let mut s = HeldByteFieldAt06b8State::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn global_store_cell() {
        let mut c = HeldByteGlobalCell::default();
        c.store(7);
        assert_eq!(c.value, 7);
    }
    #[test]
    fn raw_store_constant_at_7a4() {
        let mut s = HeldUbyteFieldAt07a4State::default();
        s.store_constant();
        assert_eq!(s.field, 0);
    }
    #[test]
    fn set_field_at_76_stores() {
        let mut s = HeldByteFieldAt0076State::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn store_constant_at_21() {
        let mut s = HeldUbyteFieldAt0021State::default();
        s.store_constant();
        assert_eq!(s.field, 1);
    }
    #[test]
    fn raw_store_at_3b8() {
        let mut s = HeldIntFieldAt03b8State::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn global_store_cell_dup2() {
        let mut c = HeldIntGlobalCell_1::default();
        c.store(7);
        assert_eq!(c.value, 7);
    }
    #[test]
    fn global_store_cell_dup3() {
        let mut c = HeldIntGlobalCell_2::default();
        c.store(7);
        assert_eq!(c.value, 7);
    }
    #[test]
    fn raw_store_at_be() {
        let mut s = HeldUbyteFieldAt00beState::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn set_field_at_84_stores() {
        let mut s = HeldFloatFieldAt0084State::default();
        s.set_field(1.5);
        assert_eq!(s.field, 1.5);
    }
    #[test]
    fn set_field_at_88_stores() {
        let mut s = HeldFloatFieldAt0088State::default();
        s.set_field(1.5);
        assert_eq!(s.field, 1.5);
    }
    #[test]
    fn raw_store_at_f8() {
        let mut s = HeldFloatFieldAt00f8State::default();
        s.set_field(1.5);
        assert_eq!(s.field, 1.5);
    }
    #[test]
    fn global_store_cell_dup4() {
        let mut c = HeldByteGlobalCell_1::default();
        c.store(7);
        assert_eq!(c.value, 7);
    }
    #[test]
    fn set_field_at_18_stores() {
        let mut s = HeldFloatFieldAt0018State::default();
        s.set_field(1.5);
        assert_eq!(s.field, 1.5);
    }
    #[test]
    fn offset_named_store_at_10() {
        let mut s = HeldFloatFieldAt0010State::default();
        s.set_field(1.5);
        assert_eq!(s.field, 1.5);
    }
    #[test]
    fn offset_named_store_at_14() {
        let mut s = HeldFloatFieldAt0014State::default();
        s.set_field(1.5);
        assert_eq!(s.field, 1.5);
    }
    #[test]
    fn set_field_at_61_stores() {
        let mut s = HeldUbyteFieldAt0061State::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn offset_named_const_store_at_c() {
        let mut s = HeldIntFieldAt000cState::default();
        s.store_constant();
        assert_eq!(s.field, 0);
    }
    #[test]
    fn set_field_at_c_stores() {
        let mut s = HeldUbyteFieldAt000cState::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn raw_store_at_84() {
        let mut s = HeldIntFieldAt0084State::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn raw_store_at_90() {
        let mut s = HeldIntFieldAt0090State::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn offset_named_store_at_6c() {
        let mut s = HeldIntFieldAt006cState::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn raw_store3_at_5c() {
        let mut s = HeldUbyteFieldAt005cState::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn global_store_cell_dup5() {
        let mut c = HeldByteGlobalCell_2::default();
        c.store(7);
        assert_eq!(c.value, 7);
    }
    #[test]
    fn raw_store_at_80() {
        let mut s = HeldIntFieldAt0080State_1::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn global_store_cell_dup6() {
        let mut c = HeldByteGlobalCell_3::default();
        c.store(7);
        assert_eq!(c.value, 7);
    }
    #[test]
    fn global_store_cell_dup7() {
        let mut c = HeldByteGlobalCell_4::default();
        c.store(7);
        assert_eq!(c.value, 7);
    }
    #[test]
    fn global_store_cell_dup8() {
        let mut c = HeldByteGlobalCell_5::default();
        c.store(7);
        assert_eq!(c.value, 7);
    }
    #[test]
    fn global_const_store() {
        let mut c = HeldUintGlobalCell_4::default();
        c.store_constant();
        assert_eq!(c.value, 131072);
    }
    #[test]
    fn set_field_at_40_stores() {
        let mut s = HeldIntFieldAt0040State::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
    #[test]
    fn offset_named_store_at_28() {
        let mut s = HeldIntFieldAt0028State::default();
        s.set_field(7);
        assert_eq!(s.field, 7);
    }
}
