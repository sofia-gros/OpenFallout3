//! Accessor bodies held at the identification gate, now drafted from
//! their canon bodies: field loads, address-of-field, byte-offset pointer
//! returns, global loads, constant returns and identity returns.
/// Subobject field at offset 0x70c (4 bytes).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldSubobjectAt070cState {
    _pad_before: [u8; 1804],
    pub field: [u8; 4],
}


impl Default for HeldSubobjectAt070cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldSubobjectAt070cState {
    /// Return a pointer to the subobject field at offset 0x70c.
    pub fn field_ptr(&mut self) -> *mut u8 {
        self.field.as_mut_ptr()
    }
}
/// Model of one global u32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUintGlobalCell {
    pub value: u32,
}


impl Default for HeldUintGlobalCell {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUintGlobalCell {
    /// Return the global cell value.
    pub fn load(&self) -> u32 {
        self.value
    }
}
/// Field offset 0x140, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0140State {
    _pad_before: [u8; 320],
    pub field: i32,
}


impl Default for HeldIntFieldAt0140State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0140State {
    /// Return the field at offset 0x140.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Model of one global f32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatGlobalCell {
    pub value: f32,
}


impl Default for HeldFloatGlobalCell {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatGlobalCell {
    /// Return the global cell value.
    pub fn load(&self) -> f32 {
        self.value
    }
}
/// Return the object pointer advanced by 128 bytes.
pub fn held_byte_offset_ptr_80(object: *mut u8) -> *mut u8 {
    unsafe { object.add(128) }
}
/// Field offset 0x74, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0074State {
    _pad_before: [u8; 116],
    pub field: i32,
}


impl Default for HeldIntFieldAt0074State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Return the field at offset 0x74 of the pointed-to object.
pub fn held_indirect_field_load(target: &HeldIntFieldAt0074State) -> i32 {
    target.field
}
/// Return the element of the global array at the given index.
pub fn held_global_index_load(cells: &[i32], index: usize) -> i32 {
    cells[index]
}
/// Field offset 0xbc, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt00bcState {
    _pad_before: [u8; 188],
    pub field: i32,
}


impl Default for HeldIntFieldAt00bcState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Return the field at offset 0xbc of the pointed-to object.
pub fn held_indirect_field_load_1(target: &HeldIntFieldAt00bcState) -> i32 {
    target.field
}
/// Field offset 0xc0, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt00c0State {
    _pad_before: [u8; 192],
    pub field: i32,
}


impl Default for HeldIntFieldAt00c0State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Return the field at offset 0xc0 of the pointed-to object.
pub fn held_indirect_field_load_2(target: &HeldIntFieldAt00c0State) -> i32 {
    target.field
}
/// Return the constant 5.
pub fn held_constant_return() -> i32 {
    5
}
/// Return the constant 13.
pub fn held_constant_return_1() -> i32 {
    13
}
/// Return the constant 12.
pub fn held_constant_return_2() -> i32 {
    12
}
/// Field offset 0x8c, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt008cState {
    _pad_before: [u8; 140],
    pub field: f32,
}


impl Default for HeldFloatFieldAt008cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt008cState {
    /// Return the field at offset 0x8c.
    pub fn field_value(&self) -> f32 {
        self.field
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell {
    pub value: i32,
}


impl Default for HeldIntGlobalCell {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell {
    /// Return the global cell value.
    pub fn load(&self) -> i32 {
        self.value
    }
}
/// Return the constant 0.
pub fn held_constant_return_3() -> i32 {
    0
}
/// Return the constant 2.
pub fn held_constant_return_4() -> i32 {
    2
}
/// Field offset 0x1c, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt001cState {
    _pad_before: [u8; 28],
    pub field: f32,
}


impl Default for HeldFloatFieldAt001cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt001cState {
    /// Return the field at offset 0x1c.
    pub fn field_value(&self) -> f32 {
        self.field
    }
}
/// Return the object pointer advanced by 32 bytes.
pub fn held_byte_offset_ptr_20(object: *mut u8) -> *mut u8 {
    unsafe { object.add(32) }
}
/// Return the object pointer advanced by 44 bytes.
pub fn held_byte_offset_ptr_2c(object: *mut u8) -> *mut u8 {
    unsafe { object.add(44) }
}
/// Field offset 0x2c, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt002cState {
    _pad_before: [u8; 44],
    pub field: i32,
}


impl Default for HeldIntFieldAt002cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt002cState {
    /// Return the field at offset 0x2c.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Field offset 0x4c, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt004cState {
    _pad_before: [u8; 76],
    pub field: i32,
}


impl Default for HeldIntFieldAt004cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt004cState {
    /// Return the field at offset 0x4c.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_3 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_3 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_3 {
    /// Return the global cell value.
    pub fn load(&self) -> i32 {
        self.value
    }
}
/// Field offset 0x50, type u16.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldUshortFieldAt0050State {
    _pad_before: [u8; 80],
    pub field: u16,
}


impl Default for HeldUshortFieldAt0050State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUshortFieldAt0050State {
    /// Return the field at offset 0x50.
    pub fn field_value(&self) -> u16 {
        self.field
    }
}
/// Return the constant 9.
pub fn held_constant_return_5() -> i32 {
    9
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_4 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_4 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_4 {
    /// Return the global cell value.
    pub fn load(&self) -> i32 {
        self.value
    }
}
/// Return the constant 0.
pub fn held_constant_return_6() -> i32 {
    0
}
/// Field offset 0x34, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0034State {
    _pad_before: [u8; 52],
    pub field: i32,
}


impl Default for HeldIntFieldAt0034State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0034State {
    /// Return the field at offset 0x34.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Model of one global u32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUintGlobalCell_1 {
    pub value: u32,
}


impl Default for HeldUintGlobalCell_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUintGlobalCell_1 {
    /// Return the global cell value.
    pub fn load(&self) -> u32 {
        self.value
    }
}
/// Return the constant 96.
pub fn held_constant_return_7() -> i32 {
    96
}
/// Return the constant 28.
pub fn held_constant_return_8() -> i32 {
    28
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Field offset 0x18c, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt018cState {
    _pad_before: [u8; 396],
    pub field: i32,
}


impl Default for HeldIntFieldAt018cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt018cState {
    /// Return the field at offset 0x18c.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Return the constant 22.
pub fn held_constant_return_9() -> i32 {
    22
}
/// Return the constant 1.
pub fn held_constant_return_10() -> i32 {
    1
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_5 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_5 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_5 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const i32 {
        &self.value
    }
}
/// Return the constant 20.
pub fn held_constant_return_11() -> i32 {
    20
}
/// Return the constant 64.
pub fn held_constant_return_12() -> i32 {
    64
}
/// Return the constant 32.
pub fn held_constant_return_13() -> i32 {
    32
}
/// Field offset 0xe8, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt00e8State {
    _pad_before: [u8; 232],
    pub field: i32,
}


impl Default for HeldIntFieldAt00e8State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt00e8State {
    /// Return the field at offset 0xe8.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Field offset 0x1c, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt001cState_1 {
    _pad_before: [u8; 28],
    pub field: f32,
}


impl Default for HeldFloatFieldAt001cState_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt001cState_1 {
    /// Return the field at offset 0x1c.
    pub fn field_value(&self) -> f32 {
        self.field
    }
}
/// Return the constant 4.
pub fn held_constant_return_14() -> i32 {
    4
}
/// Return the constant 5.
pub fn held_constant_return_15() -> i32 {
    5
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_6 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_6 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_6 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const i32 {
        &self.value
    }
}
/// Return the constant 96.
pub fn held_constant_return_16() -> i32 {
    96
}
/// Return the argument unchanged.
pub fn held_identity_return(value: i32) -> i32 {
    value
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_1 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_1 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_2 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_2 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_2 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Return the constant 0.
pub fn held_constant_return_17() -> i32 {
    0
}
/// Return the constant 0.
pub fn held_constant_return_18() -> i32 {
    0
}
/// Return the pointer argument advanced by 16 bytes.
pub fn held_arg_offset_ptr_10(object: *mut u8) -> *mut u8 {
    unsafe { object.add(16) }
}
/// Return the pointer argument advanced by 16 bytes.
pub fn held_arg_offset_ptr_10_1(object: *mut u8) -> *mut u8 {
    unsafe { object.add(16) }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_7 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_7 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_7 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const i32 {
        &self.value
    }
}
/// Field offset 0x10, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0010State_1 {
    _pad_before: [u8; 16],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0010State_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0010State_1 {
    /// Return the field at offset 0x10.
    pub fn field_value(&self) -> f32 {
        self.field
    }
}
/// Return the object pointer advanced by 80 bytes.
pub fn held_byte_offset_ptr_50(object: *mut u8) -> *mut u8 {
    unsafe { object.add(80) }
}
/// Field offset 0x40, type u32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldUintFieldAt0040State {
    _pad_before: [u8; 64],
    pub field: u32,
}


impl Default for HeldUintFieldAt0040State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUintFieldAt0040State {
    /// Return the field at offset 0x40.
    pub fn field_value(&self) -> u32 {
        self.field
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_3 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_3 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_3 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_4 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_4 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_4 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_5 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_5 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_5 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_8 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_8 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_8 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const i32 {
        &self.value
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_9 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_9 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_9 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const i32 {
        &self.value
    }
}
/// Return the address of the global cell as an integer.
pub fn held_global_address_return() -> i32 {
    0x1268c14i32
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_6 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_6 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_6 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_7 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_7 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_7 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_10 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_10 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_10 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const i32 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_8 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_8 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_8 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_9 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_9 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_9 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_10 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_10 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_10 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_11 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_11 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_11 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_11 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_11 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_11 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const i32 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_12 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_12 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_12 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_13 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_13 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_13 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Model of one global u8 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUbyteGlobalCell_14 {
    pub value: u8,
}


impl Default for HeldUbyteGlobalCell_14 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUbyteGlobalCell_14 {
    /// Return a pointer to the global cell.
    pub fn cell_ptr(&self) -> *const u8 {
        &self.value
    }
}
/// Return the argument unchanged.
pub fn held_identity_return_1(value: i32) -> i32 {
    value
}
/// Return the argument plus the constant 16.
pub fn held_arg_plus_const(value: i32) -> i32 {
    value + 16
}
/// Return the pointer argument advanced by 32 bytes.
pub fn held_arg_offset_ptr_20(object: *mut u8) -> *mut u8 {
    unsafe { object.add(32) }
}
/// Return the object pointer advanced by 96 bytes.
pub fn held_byte_offset_ptr_60(object: *mut u8) -> *mut u8 {
    unsafe { object.add(96) }
}
/// Return the object pointer advanced by 112 bytes.
pub fn held_byte_offset_ptr_70(object: *mut u8) -> *mut u8 {
    unsafe { object.add(112) }
}
/// Field offset 0x90, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0090State {
    _pad_before: [u8; 144],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0090State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0090State {
    /// Return the field at offset 0x90.
    pub fn field_value(&self) -> f32 {
        self.field
    }
}
/// Field offset 0x94, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0094State {
    _pad_before: [u8; 148],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0094State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0094State {
    /// Return the field at offset 0x94.
    pub fn field_value(&self) -> f32 {
        self.field
    }
}
/// Field offset 0x98, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0098State {
    _pad_before: [u8; 152],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0098State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0098State {
    /// Return the field at offset 0x98.
    pub fn field_value(&self) -> f32 {
        self.field
    }
}
/// Field offset 0x9c, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt009cState {
    _pad_before: [u8; 156],
    pub field: i32,
}


impl Default for HeldIntFieldAt009cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt009cState {
    /// Return the field at offset 0x9c.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Return the object pointer advanced by 96 bytes.
pub fn held_byte_offset_ptr_60_1(object: *mut u8) -> *mut u8 {
    unsafe { object.add(96) }
}
/// Return the pointer argument advanced by 112 bytes.
pub fn held_arg_offset_ptr_70(object: *mut u8) -> *mut u8 {
    unsafe { object.add(112) }
}
/// Return the object pointer advanced by 128 bytes.
pub fn held_byte_offset_ptr_80_1(object: *mut u8) -> *mut u8 {
    unsafe { object.add(128) }
}
/// Return the object pointer advanced by 144 bytes.
pub fn held_byte_offset_ptr_90(object: *mut u8) -> *mut u8 {
    unsafe { object.add(144) }
}
/// Field offset 0x80, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0080State {
    _pad_before: [u8; 128],
    pub field: i32,
}


impl Default for HeldIntFieldAt0080State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0080State {
    /// Return the field at offset 0x80.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Return the argument unchanged.
pub fn held_identity_return_2(value: u8) -> u8 {
    value
}
/// Return the object pointer advanced by 48 bytes.
pub fn held_byte_offset_ptr_30(object: *mut u8) -> *mut u8 {
    unsafe { object.add(48) }
}
/// Field offset 0x24, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0024State {
    _pad_before: [u8; 36],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0024State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldFloatFieldAt0024State {
    /// Return the field at offset 0x24.
    pub fn field_value(&self) -> f32 {
        self.field
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_12 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_12 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_12 {
    /// Return the global cell value.
    pub fn load(&self) -> i32 {
        self.value
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_13 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_13 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_13 {
    /// Return the global cell value.
    pub fn load(&self) -> i32 {
        self.value
    }
}
/// Pointer field at offset 0x90.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldPtrFieldAt0090State {
    _pad_before: [u8; 144],
    pub field: *mut u8,
}


impl Default for HeldPtrFieldAt0090State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldPtrFieldAt0090State {
    /// Return the pointer field at offset 0x90.
    pub fn field_value(&self) -> *mut u8 {
        self.field
    }
}
/// Return the constant 0.
pub fn held_constant_return_19() -> i32 {
    0
}
/// Field offset 0x7c, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt007cState {
    _pad_before: [u8; 124],
    pub field: i32,
}


impl Default for HeldIntFieldAt007cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt007cState {
    /// Return the field at offset 0x7c.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Field offset 0x8c, type u32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldUintFieldAt008cState {
    _pad_before: [u8; 140],
    pub field: u32,
}


impl Default for HeldUintFieldAt008cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUintFieldAt008cState {
    /// Return the field at offset 0x8c.
    pub fn field_value(&self) -> u32 {
        self.field
    }
}
/// Field offset 0x88, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt0088State {
    _pad_before: [u8; 136],
    pub field: i32,
}


impl Default for HeldIntFieldAt0088State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt0088State {
    /// Return the field at offset 0x88.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Model of one global u32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUintGlobalCell_2 {
    pub value: u32,
}


impl Default for HeldUintGlobalCell_2 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUintGlobalCell_2 {
    /// Return the global cell value.
    pub fn load(&self) -> u32 {
        self.value
    }
}
/// Model of one global u32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUintGlobalCell_3 {
    pub value: u32,
}


impl Default for HeldUintGlobalCell_3 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUintGlobalCell_3 {
    /// Return the global cell value.
    pub fn load(&self) -> u32 {
        self.value
    }
}
/// Field offset 0x3c, type i8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldByteFieldAt003cState {
    _pad_before: [u8; 60],
    pub field: i8,
}


impl Default for HeldByteFieldAt003cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldByteFieldAt003cState {
    /// Return the field at offset 0x3c.
    pub fn field_value(&self) -> i8 {
        self.field
    }
}
/// Field offset 0x11c, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt011cState {
    _pad_before: [u8; 284],
    pub field: f32,
}


impl Default for HeldFloatFieldAt011cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Return the field at offset 0x11c of the object obtained from the
/// singleton accessor.
pub fn held_singleton_field_load(singleton: impl Fn() -> *const HeldFloatFieldAt011cState) -> f32 {
    unsafe { (*singleton()).field }
}
/// Field offset 0x120, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0120State {
    _pad_before: [u8; 288],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0120State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Return the field at offset 0x120 of the object obtained from the
/// singleton accessor.
pub fn held_singleton_field_load_1(singleton: impl Fn() -> *const HeldFloatFieldAt0120State) -> f32 {
    unsafe { (*singleton()).field }
}
/// Field offset 0x124, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0124State {
    _pad_before: [u8; 292],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0124State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Return the field at offset 0x124 of the object obtained from the
/// singleton accessor.
pub fn held_singleton_field_load_2(singleton: impl Fn() -> *const HeldFloatFieldAt0124State) -> f32 {
    unsafe { (*singleton()).field }
}
/// Field offset 0x128, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0128State {
    _pad_before: [u8; 296],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0128State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Return the field at offset 0x128 of the object obtained from the
/// singleton accessor.
pub fn held_singleton_field_load_3(singleton: impl Fn() -> *const HeldFloatFieldAt0128State) -> f32 {
    unsafe { (*singleton()).field }
}
/// Field offset 0x12c, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt012cState {
    _pad_before: [u8; 300],
    pub field: f32,
}


impl Default for HeldFloatFieldAt012cState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Return the field at offset 0x12c of the object obtained from the
/// singleton accessor.
pub fn held_singleton_field_load_4(singleton: impl Fn() -> *const HeldFloatFieldAt012cState) -> f32 {
    unsafe { (*singleton()).field }
}
/// Field offset 0x130, type f32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldFloatFieldAt0130State {
    _pad_before: [u8; 304],
    pub field: f32,
}


impl Default for HeldFloatFieldAt0130State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Return the field at offset 0x130 of the object obtained from the
/// singleton accessor.
pub fn held_singleton_field_load_5(singleton: impl Fn() -> *const HeldFloatFieldAt0130State) -> f32 {
    unsafe { (*singleton()).field }
}
/// Model of one global u32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldUintGlobalCell_5 {
    pub value: u32,
}


impl Default for HeldUintGlobalCell_5 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldUintGlobalCell_5 {
    /// Return the global cell value.
    pub fn load(&self) -> u32 {
        self.value
    }
}
/// Field offset 0x14278, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt14278State {
    _pad_before: [u8; 82552],
    pub field: i32,
}


impl Default for HeldIntFieldAt14278State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt14278State {
    /// Return the field at offset 0x14278.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Field offset 0x1b08, type i32.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HeldIntFieldAt1b08State {
    _pad_before: [u8; 6920],
    pub field: i32,
}


impl Default for HeldIntFieldAt1b08State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntFieldAt1b08State {
    /// Return the field at offset 0x1b08.
    pub fn field_value(&self) -> i32 {
        self.field
    }
}
/// Model of one global i32 cell.
#[derive(Debug, Clone, Copy)]
pub struct HeldIntGlobalCell_14 {
    pub value: i32,
}


impl Default for HeldIntGlobalCell_14 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl HeldIntGlobalCell_14 {
    /// Return the global cell value.
    pub fn load(&self) -> i32 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subobject_ptr_at_70c() {
        let mut s = HeldSubobjectAt070cState::default();
        let base = &s as *const HeldSubobjectAt070cState as usize;
        assert_eq!(s.field_ptr() as usize - base, 0x70c);
    }
    #[test]
    fn global_load() {
        let mut c = HeldUintGlobalCell::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn field_value_at_140() {
        let mut s = HeldIntFieldAt0140State::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn global_load_dup2() {
        let mut c = HeldFloatGlobalCell::default();
        c.value = 1.5;
        assert_eq!(c.load(), 1.5);
    }
    #[test]
    fn held_byte_offset_ptr_80_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_80(p) as usize - p as usize, 128);
    }
    #[test]
    fn indirect_load_at_74() {
        let mut s = HeldIntFieldAt0074State::default();
        s.field = 7;
        assert_eq!(held_indirect_field_load(&s), 7);
    }
    #[test]
    fn held_global_index_load_indexes() {
        let cells = [7, 7];
        assert_eq!(held_global_index_load(&cells, 1), 7);
    }
    #[test]
    fn indirect_load_at_bc() {
        let mut s = HeldIntFieldAt00bcState::default();
        s.field = 7;
        assert_eq!(held_indirect_field_load_1(&s), 7);
    }
    #[test]
    fn indirect_load_at_c0() {
        let mut s = HeldIntFieldAt00c0State::default();
        s.field = 7;
        assert_eq!(held_indirect_field_load_2(&s), 7);
    }
    #[test]
    fn held_constant_return_value() {
        assert_eq!(held_constant_return(), 5);
    }
    #[test]
    fn held_constant_return_1_value() {
        assert_eq!(held_constant_return_1(), 13);
    }
    #[test]
    fn held_constant_return_2_value() {
        assert_eq!(held_constant_return_2(), 12);
    }
    #[test]
    fn field_value_at_8c() {
        let mut s = HeldFloatFieldAt008cState::default();
        s.field = 1.5;
        assert_eq!(s.field_value(), 1.5);
    }
    #[test]
    fn global_load_dup3() {
        let mut c = HeldIntGlobalCell::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn held_constant_return_3_value() {
        assert_eq!(held_constant_return_3(), 0);
    }
    #[test]
    fn held_constant_return_4_value() {
        assert_eq!(held_constant_return_4(), 2);
    }
    #[test]
    fn field_value_at_1c() {
        let mut s = HeldFloatFieldAt001cState::default();
        s.field = 1.5;
        assert_eq!(s.field_value(), 1.5);
    }
    #[test]
    fn held_byte_offset_ptr_20_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_20(p) as usize - p as usize, 32);
    }
    #[test]
    fn held_byte_offset_ptr_2c_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_2c(p) as usize - p as usize, 44);
    }
    #[test]
    fn offset_named_load_at_2c() {
        let mut s = HeldIntFieldAt002cState::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn raw_load_at_4c() {
        let mut s = HeldIntFieldAt004cState::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn global_load_dup4() {
        let mut c = HeldIntGlobalCell_3::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn raw_load_at_50() {
        let mut s = HeldUshortFieldAt0050State::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn held_constant_return_5_value() {
        assert_eq!(held_constant_return_5(), 9);
    }
    #[test]
    fn global_load_dup5() {
        let mut c = HeldIntGlobalCell_4::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn held_constant_return_6_value() {
        assert_eq!(held_constant_return_6(), 0);
    }
    #[test]
    fn field_value_at_34() {
        let mut s = HeldIntFieldAt0034State::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn global_load_dup6() {
        let mut c = HeldUintGlobalCell_1::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn held_constant_return_7_value() {
        assert_eq!(held_constant_return_7(), 96);
    }
    #[test]
    fn held_constant_return_8_value() {
        assert_eq!(held_constant_return_8(), 28);
    }
    #[test]
    fn global_cell_ptr() {
        let c = HeldUbyteGlobalCell::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn field_value_at_18c() {
        let mut s = HeldIntFieldAt018cState::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn held_constant_return_9_value() {
        assert_eq!(held_constant_return_9(), 22);
    }
    #[test]
    fn held_constant_return_10_value() {
        assert_eq!(held_constant_return_10(), 1);
    }
    #[test]
    fn global_cell_ptr_dup2() {
        let c = HeldIntGlobalCell_5::default();
        assert_eq!(c.cell_ptr(), &c.value as *const i32);
    }
    #[test]
    fn held_constant_return_11_value() {
        assert_eq!(held_constant_return_11(), 20);
    }
    #[test]
    fn held_constant_return_12_value() {
        assert_eq!(held_constant_return_12(), 64);
    }
    #[test]
    fn held_constant_return_13_value() {
        assert_eq!(held_constant_return_13(), 32);
    }
    #[test]
    fn offset_named_load_at_e8() {
        let mut s = HeldIntFieldAt00e8State::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn field_value_at_1c_dup2() {
        let mut s = HeldFloatFieldAt001cState_1::default();
        s.field = 1.5;
        assert_eq!(s.field_value(), 1.5);
    }
    #[test]
    fn held_constant_return_14_value() {
        assert_eq!(held_constant_return_14(), 4);
    }
    #[test]
    fn held_constant_return_15_value() {
        assert_eq!(held_constant_return_15(), 5);
    }
    #[test]
    fn global_cell_ptr_dup3() {
        let c = HeldIntGlobalCell_6::default();
        assert_eq!(c.cell_ptr(), &c.value as *const i32);
    }
    #[test]
    fn held_constant_return_16_value() {
        assert_eq!(held_constant_return_16(), 96);
    }
    #[test]
    fn held_identity_return_identity() {
        assert_eq!(held_identity_return(7), 7);
    }
    #[test]
    fn global_cell_ptr_dup4() {
        let c = HeldUbyteGlobalCell_1::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup5() {
        let c = HeldUbyteGlobalCell_2::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn held_constant_return_17_value() {
        assert_eq!(held_constant_return_17(), 0);
    }
    #[test]
    fn held_constant_return_18_value() {
        assert_eq!(held_constant_return_18(), 0);
    }
    #[test]
    fn held_arg_offset_ptr_10_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_arg_offset_ptr_10(p) as usize - p as usize, 16);
    }
    #[test]
    fn held_arg_offset_ptr_10_1_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_arg_offset_ptr_10_1(p) as usize - p as usize, 16);
    }
    #[test]
    fn global_cell_ptr_dup6() {
        let c = HeldIntGlobalCell_7::default();
        assert_eq!(c.cell_ptr(), &c.value as *const i32);
    }
    #[test]
    fn field_value_at_10() {
        let mut s = HeldFloatFieldAt0010State_1::default();
        s.field = 1.5;
        assert_eq!(s.field_value(), 1.5);
    }
    #[test]
    fn held_byte_offset_ptr_50_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_50(p) as usize - p as usize, 80);
    }
    #[test]
    fn offset_named_load_at_40() {
        let mut s = HeldUintFieldAt0040State::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn global_cell_ptr_dup7() {
        let c = HeldUbyteGlobalCell_3::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup8() {
        let c = HeldUbyteGlobalCell_4::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup9() {
        let c = HeldUbyteGlobalCell_5::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup10() {
        let c = HeldIntGlobalCell_8::default();
        assert_eq!(c.cell_ptr(), &c.value as *const i32);
    }
    #[test]
    fn global_cell_ptr_dup11() {
        let c = HeldIntGlobalCell_9::default();
        assert_eq!(c.cell_ptr(), &c.value as *const i32);
    }
    #[test]
    fn held_global_address_return_value() {
        assert_eq!(held_global_address_return(), 0x1268c14i32);
    }
    #[test]
    fn global_cell_ptr_dup12() {
        let c = HeldUbyteGlobalCell_6::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup13() {
        let c = HeldUbyteGlobalCell_7::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup14() {
        let c = HeldIntGlobalCell_10::default();
        assert_eq!(c.cell_ptr(), &c.value as *const i32);
    }
    #[test]
    fn global_cell_ptr_dup15() {
        let c = HeldUbyteGlobalCell_8::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup16() {
        let c = HeldUbyteGlobalCell_9::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup17() {
        let c = HeldUbyteGlobalCell_10::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup18() {
        let c = HeldUbyteGlobalCell_11::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup19() {
        let c = HeldIntGlobalCell_11::default();
        assert_eq!(c.cell_ptr(), &c.value as *const i32);
    }
    #[test]
    fn global_cell_ptr_dup20() {
        let c = HeldUbyteGlobalCell_12::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup21() {
        let c = HeldUbyteGlobalCell_13::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn global_cell_ptr_dup22() {
        let c = HeldUbyteGlobalCell_14::default();
        assert_eq!(c.cell_ptr(), &c.value as *const u8);
    }
    #[test]
    fn held_identity_return_1_identity() {
        assert_eq!(held_identity_return_1(7), 7);
    }
    #[test]
    fn held_arg_plus_const_adds() {
        assert_eq!(held_arg_plus_const(0), 16);
    }
    #[test]
    fn held_arg_offset_ptr_20_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_arg_offset_ptr_20(p) as usize - p as usize, 32);
    }
    #[test]
    fn held_byte_offset_ptr_60_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_60(p) as usize - p as usize, 96);
    }
    #[test]
    fn held_byte_offset_ptr_70_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_70(p) as usize - p as usize, 112);
    }
    #[test]
    fn offset_named_load_at_90() {
        let mut s = HeldFloatFieldAt0090State::default();
        s.field = 1.5;
        assert_eq!(s.field_value(), 1.5);
    }
    #[test]
    fn offset_named_load_at_94() {
        let mut s = HeldFloatFieldAt0094State::default();
        s.field = 1.5;
        assert_eq!(s.field_value(), 1.5);
    }
    #[test]
    fn field_value_at_98() {
        let mut s = HeldFloatFieldAt0098State::default();
        s.field = 1.5;
        assert_eq!(s.field_value(), 1.5);
    }
    #[test]
    fn offset_named_load_at_9c() {
        let mut s = HeldIntFieldAt009cState::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn held_byte_offset_ptr_60_1_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_60_1(p) as usize - p as usize, 96);
    }
    #[test]
    fn held_arg_offset_ptr_70_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_arg_offset_ptr_70(p) as usize - p as usize, 112);
    }
    #[test]
    fn held_byte_offset_ptr_80_1_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_80_1(p) as usize - p as usize, 128);
    }
    #[test]
    fn held_byte_offset_ptr_90_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_90(p) as usize - p as usize, 144);
    }
    #[test]
    fn field_value_at_80() {
        let mut s = HeldIntFieldAt0080State::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn held_identity_return_2_identity() {
        assert_eq!(held_identity_return_2(7), 7);
    }
    #[test]
    fn held_byte_offset_ptr_30_advances() {
        let mut buf = [0u8; 512];
        let p = buf.as_mut_ptr();
        assert_eq!(held_byte_offset_ptr_30(p) as usize - p as usize, 48);
    }
    #[test]
    fn field_value_at_24() {
        let mut s = HeldFloatFieldAt0024State::default();
        s.field = 1.5;
        assert_eq!(s.field_value(), 1.5);
    }
    #[test]
    fn global_load_dup7() {
        let mut c = HeldIntGlobalCell_12::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn global_load_dup8() {
        let mut c = HeldIntGlobalCell_13::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn indexed_ptr_load_at_90() {
        let mut s = HeldPtrFieldAt0090State::default();
        s.field = 7 as *mut u8;
        assert_eq!(s.field_value(), 7 as *mut u8);
    }
    #[test]
    fn held_constant_return_19_value() {
        assert_eq!(held_constant_return_19(), 0);
    }
    #[test]
    fn field_value_at_7c() {
        let mut s = HeldIntFieldAt007cState::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn offset_named_load_at_8c() {
        let mut s = HeldUintFieldAt008cState::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn offset_named_load_at_88() {
        let mut s = HeldIntFieldAt0088State::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn global_load_dup9() {
        let mut c = HeldUintGlobalCell_2::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn global_load_dup10() {
        let mut c = HeldUintGlobalCell_3::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn field_value_at_3c() {
        let mut s = HeldByteFieldAt003cState::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn held_singleton_field_load_loads() {
        let mut s = HeldFloatFieldAt011cState::default();
        s.field = 1.5;
        let v = held_singleton_field_load(|| &s as *const HeldFloatFieldAt011cState);
        assert_eq!(v, 1.5);
    }
    #[test]
    fn held_singleton_field_load_1_loads() {
        let mut s = HeldFloatFieldAt0120State::default();
        s.field = 1.5;
        let v = held_singleton_field_load_1(|| &s as *const HeldFloatFieldAt0120State);
        assert_eq!(v, 1.5);
    }
    #[test]
    fn held_singleton_field_load_2_loads() {
        let mut s = HeldFloatFieldAt0124State::default();
        s.field = 1.5;
        let v = held_singleton_field_load_2(|| &s as *const HeldFloatFieldAt0124State);
        assert_eq!(v, 1.5);
    }
    #[test]
    fn held_singleton_field_load_3_loads() {
        let mut s = HeldFloatFieldAt0128State::default();
        s.field = 1.5;
        let v = held_singleton_field_load_3(|| &s as *const HeldFloatFieldAt0128State);
        assert_eq!(v, 1.5);
    }
    #[test]
    fn held_singleton_field_load_4_loads() {
        let mut s = HeldFloatFieldAt012cState::default();
        s.field = 1.5;
        let v = held_singleton_field_load_4(|| &s as *const HeldFloatFieldAt012cState);
        assert_eq!(v, 1.5);
    }
    #[test]
    fn held_singleton_field_load_5_loads() {
        let mut s = HeldFloatFieldAt0130State::default();
        s.field = 1.5;
        let v = held_singleton_field_load_5(|| &s as *const HeldFloatFieldAt0130State);
        assert_eq!(v, 1.5);
    }
    #[test]
    fn global_load_dup11() {
        let mut c = HeldUintGlobalCell_5::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
    #[test]
    fn field_value_at_14278() {
        let mut s = HeldIntFieldAt14278State::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn field_value_at_1b08() {
        let mut s = HeldIntFieldAt1b08State::default();
        s.field = 7;
        assert_eq!(s.field_value(), 7);
    }
    #[test]
    fn global_load_dup12() {
        let mut c = HeldIntGlobalCell_14::default();
        c.value = 7;
        assert_eq!(c.load(), 7);
    }
}
