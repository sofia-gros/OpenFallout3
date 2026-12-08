//! Short accessor rows, wave 4 (modelled home in this crate).
//!
//! Each function reproduces, element for element, one original function from
//! the six wave-4 families: bit-field extracts, null-guarded pointer getters,
//! conditional field selects, bounded array setters, float round-trips
//! through a referenced record, and flag set/clear switches (a true argument sets the bit, a false argument clears it). Parameters were
//! read from the original binary itself; object fields and globals are
//! accessed through [`Short4RowMemory`], an address-keyed byte model, so
//! every offset, address, width and immediate below is exactly the value in
//! the binary. Rows whose bodies contain a call or a tail jump to an
//! unmodelled function, or whose ledger trace disagrees with the binary
//! body, are not in this file; they are held and named in the lane status.

/// Address-keyed byte memory model for these rows: unset bytes read as 0,
/// multi-byte accesses are little-endian, matching the original 32-bit layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Short4RowMemory {
    bytes: std::collections::BTreeMap<u32, u8>,
}

impl Short4RowMemory {
    pub fn new() -> Self { Self::default() }
    pub fn read_u8(&self, address: u32) -> u8 { self.bytes.get(&address).copied().unwrap_or(0) }
    pub fn write_u8(&mut self, address: u32, value: u8) { self.bytes.insert(address, value); }
    pub fn read_u16(&self, address: u32) -> u16 { u16::from_le_bytes([self.read_u8(address), self.read_u8(address.wrapping_add(1))]) }
    pub fn write_u16(&mut self, address: u32, value: u16) { for (i, b) in value.to_le_bytes().iter().enumerate() { self.write_u8(address.wrapping_add(i as u32), *b); } }
    pub fn read_u32(&self, address: u32) -> u32 { u32::from_le_bytes([self.read_u8(address), self.read_u8(address.wrapping_add(1)), self.read_u8(address.wrapping_add(2)), self.read_u8(address.wrapping_add(3))]) }
    pub fn write_u32(&mut self, address: u32, value: u32) { for (i, b) in value.to_le_bytes().iter().enumerate() { self.write_u8(address.wrapping_add(i as u32), *b); } }
    pub fn read_f32(&self, address: u32) -> f32 { f32::from_bits(self.read_u32(address)) }
    pub fn write_f32(&mut self, address: u32, value: f32) { self.write_u32(address, value.to_bits()); }
}

/// Number of stack arguments the original function at 0x00422820 ignores (its body never reads them).
pub const SHORT4_00422820_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00422820 cleans up on return (`ret 4`).
pub const SHORT4_00422820_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00422850 ignores (its body never reads them).
pub const SHORT4_00422850_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00422850 cleans up on return (`ret 4`).
pub const SHORT4_00422850_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x004229d0 ignores (its body never reads them).
pub const SHORT4_004229D0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x004229d0 cleans up on return (`ret 4`).
pub const SHORT4_004229D0_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x004229f0 ignores (its body never reads them).
pub const SHORT4_004229F0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x004229f0 cleans up on return (`ret 4`).
pub const SHORT4_004229F0_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00432c90 ignores (its body never reads them).
pub const SHORT4_00432C90_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00432c90 cleans up on return (`ret 4`).
pub const SHORT4_00432C90_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x004b7c40 ignores (its body never reads them).
pub const SHORT4_004B7C40_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x004b7c40 cleans up on return (`ret 4`).
pub const SHORT4_004B7C40_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x004d3320 ignores (its body never reads them).
pub const SHORT4_004D3320_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x004d3320 cleans up on return (`ret 4`).
pub const SHORT4_004D3320_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x004d3b40 ignores (its body never reads them).
pub const SHORT4_004D3B40_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x004d3b40 cleans up on return (`ret 4`).
pub const SHORT4_004D3B40_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00501140 ignores (its body never reads them).
pub const SHORT4_00501140_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00501140 cleans up on return (`ret 4`).
pub const SHORT4_00501140_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x005a3b30 ignores (its body never reads them).
pub const SHORT4_005A3B30_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x005a3b30 cleans up on return (`ret 4`).
pub const SHORT4_005A3B30_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x005a4a00 ignores (its body never reads them).
pub const SHORT4_005A4A00_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x005a4a00 cleans up on return (`ret 4`).
pub const SHORT4_005A4A00_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x0062ddd0 ignores (its body never reads them).
pub const SHORT4_0062DDD0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x0062ddd0 cleans up on return (`ret 8`).
pub const SHORT4_0062DDD0_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x00630c90 ignores (its body never reads them).
pub const SHORT4_00630C90_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00630c90 cleans up on return (`ret 8`).
pub const SHORT4_00630C90_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x006312b0 ignores (its body never reads them).
pub const SHORT4_006312B0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x006312b0 cleans up on return (`ret 8`).
pub const SHORT4_006312B0_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x00633e90 ignores (its body never reads them).
pub const SHORT4_00633E90_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00633e90 cleans up on return (`ret 8`).
pub const SHORT4_00633E90_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x00636510 ignores (its body never reads them).
pub const SHORT4_00636510_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00636510 cleans up on return (`ret 8`).
pub const SHORT4_00636510_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x0063e330 ignores (its body never reads them).
pub const SHORT4_0063E330_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x0063e330 cleans up on return (`ret 8`).
pub const SHORT4_0063E330_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x00641f80 ignores (its body never reads them).
pub const SHORT4_00641F80_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00641f80 cleans up on return (`ret 8`).
pub const SHORT4_00641F80_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x006538f0 ignores (its body never reads them).
pub const SHORT4_006538F0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x006538f0 cleans up on return (`ret 8`).
pub const SHORT4_006538F0_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x00656b60 ignores (its body never reads them).
pub const SHORT4_00656B60_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00656b60 cleans up on return (`ret 8`).
pub const SHORT4_00656B60_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x0065a150 ignores (its body never reads them).
pub const SHORT4_0065A150_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x0065a150 cleans up on return (`ret 8`).
pub const SHORT4_0065A150_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x00666c80 ignores (its body never reads them).
pub const SHORT4_00666C80_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00666c80 cleans up on return (`ret 8`).
pub const SHORT4_00666C80_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x00668b90 ignores (its body never reads them).
pub const SHORT4_00668B90_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00668b90 cleans up on return (`ret 8`).
pub const SHORT4_00668B90_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x0066cdf0 ignores (its body never reads them).
pub const SHORT4_0066CDF0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x0066cdf0 cleans up on return (`ret 8`).
pub const SHORT4_0066CDF0_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x00672980 ignores (its body never reads them).
pub const SHORT4_00672980_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00672980 cleans up on return (`ret 8`).
pub const SHORT4_00672980_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x006743b0 ignores (its body never reads them).
pub const SHORT4_006743B0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x006743b0 cleans up on return (`ret 8`).
pub const SHORT4_006743B0_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x006744e0 ignores (its body never reads them).
pub const SHORT4_006744E0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x006744e0 cleans up on return (`ret 8`).
pub const SHORT4_006744E0_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x0067f5a0 ignores (its body never reads them).
pub const SHORT4_0067F5A0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x0067f5a0 cleans up on return (`ret 8`).
pub const SHORT4_0067F5A0_IGNORED_STACK_ARG_BYTES: u32 = 8;

/// Number of stack arguments the original function at 0x006a8f80 ignores (its body never reads them).
pub const SHORT4_006A8F80_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x006a8f80 cleans up on return (`ret 4`).
pub const SHORT4_006A8F80_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x006f5f50 ignores (its body never reads them).
pub const SHORT4_006F5F50_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x006f5f50 cleans up on return (`ret 4`).
pub const SHORT4_006F5F50_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x006fa6a0 ignores (its body never reads them).
pub const SHORT4_006FA6A0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x006fa6a0 cleans up on return (`ret 4`).
pub const SHORT4_006FA6A0_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x008d0620 ignores (its body never reads them).
pub const SHORT4_008D0620_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x008d0620 cleans up on return (`ret 4`).
pub const SHORT4_008D0620_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00984190 ignores (its body never reads them).
pub const SHORT4_00984190_IGNORED_STACK_ARGS: usize = 1;
/// Stack bytes the original function at 0x00984190 cleans up on return (`ret 12`).
pub const SHORT4_00984190_IGNORED_STACK_ARG_BYTES: u32 = 12;

/// Number of stack arguments the original function at 0x00aca300 ignores (its body never reads them).
pub const SHORT4_00ACA300_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00aca300 cleans up on return (`ret 4`).
pub const SHORT4_00ACA300_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00aca410 ignores (its body never reads them).
pub const SHORT4_00ACA410_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00aca410 cleans up on return (`ret 4`).
pub const SHORT4_00ACA410_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00aca510 ignores (its body never reads them).
pub const SHORT4_00ACA510_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00aca510 cleans up on return (`ret 4`).
pub const SHORT4_00ACA510_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00aca610 ignores (its body never reads them).
pub const SHORT4_00ACA610_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00aca610 cleans up on return (`ret 4`).
pub const SHORT4_00ACA610_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00acad20 ignores (its body never reads them).
pub const SHORT4_00ACAD20_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00acad20 cleans up on return (`ret 4`).
pub const SHORT4_00ACAD20_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00acba00 ignores (its body never reads them).
pub const SHORT4_00ACBA00_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00acba00 cleans up on return (`ret 4`).
pub const SHORT4_00ACBA00_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00acbb50 ignores (its body never reads them).
pub const SHORT4_00ACBB50_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00acbb50 cleans up on return (`ret 4`).
pub const SHORT4_00ACBB50_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00acbc70 ignores (its body never reads them).
pub const SHORT4_00ACBC70_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00acbc70 cleans up on return (`ret 4`).
pub const SHORT4_00ACBC70_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00acf850 ignores (its body never reads them).
pub const SHORT4_00ACF850_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00acf850 cleans up on return (`ret 4`).
pub const SHORT4_00ACF850_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00ad0a80 ignores (its body never reads them).
pub const SHORT4_00AD0A80_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00ad0a80 cleans up on return (`ret 4`).
pub const SHORT4_00AD0A80_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00ad0c30 ignores (its body never reads them).
pub const SHORT4_00AD0C30_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00ad0c30 cleans up on return (`ret 4`).
pub const SHORT4_00AD0C30_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00b466f0 ignores (its body never reads them).
pub const SHORT4_00B466F0_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00b466f0 cleans up on return (`ret 4`).
pub const SHORT4_00B466F0_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// Number of stack arguments the original function at 0x00b46b60 ignores (its body never reads them).
pub const SHORT4_00B46B60_IGNORED_STACK_ARGS: usize = 0;
/// Stack bytes the original function at 0x00b46b60 cleans up on return (`ret 4`).
pub const SHORT4_00B46B60_IGNORED_STACK_ARG_BYTES: u32 = 4;

/// bit-field extract: the dword field at +0x00000024 shifted right by 9, masked with 0x0000000f (original address 0x0074a010).
pub fn short4_0074a010(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u32(object.wrapping_add(0x00000024)) as u32 >> 9) & 0x0000000f }

/// bit-field extract: the dword field at +0x00000024 shifted right by 13, masked with 0x00003fff (original address 0x0074a020).
pub fn short4_0074a020(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u32(object.wrapping_add(0x00000024)) as u32 >> 13) & 0x00003fff }

/// indexed bit extract through two pointer arguments: index from the second argument's pointee, element from the third argument's pointee array (original address 0x00984190; cleans 12 stack bytes, the first of its three stack arguments is ignored).
pub fn short4_00984190(memory: &Short4RowMemory, _ignored_stack_arg: u32, second: u32, third: u32) -> u32 { let first = memory.read_u32(second); let index = memory.read_u32(first.wrapping_add(0x0c)); let base = memory.read_u32(third); let value = memory.read_u32(base.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x110)); (value >> 9) & 1 }

/// bit-field extract: the byte field at +0x0000000c shifted right by 1, masked with 1 (original address 0x00422840).
pub fn short4_00422840(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000000c)) >> 1) & 1) as u8 }

/// bit-field extract: the byte field at +0x0000000c shifted right by 2, masked with 1 (original address 0x00422870).
pub fn short4_00422870(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000000c)) >> 2) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000084 shifted right by 30, masked with 1 (original address 0x004add30).
pub fn short4_004add30(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000084)) >> 30) & 1) as u8 }

/// bit-field extract: the byte field at +0x00000064 shifted right by 1, masked with 1 (original address 0x004ae450).
pub fn short4_004ae450(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x00000064)) >> 1) & 1) as u8 }

/// bit-field extract: the byte field at +0x00000064 shifted right by 2, masked with 1 (original address 0x004ae480).
pub fn short4_004ae480(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x00000064)) >> 2) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000008 shifted right by 28, masked with 0x00000001 (original address 0x004b3a80).
pub fn short4_004b3a80(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u32(object.wrapping_add(0x00000008)) as u32 >> 28) & 0x00000001 }

/// bit-field extract: the dword field at +0x00000008 shifted right by 13, masked with 0x00000001 (original address 0x004b3a90).
pub fn short4_004b3a90(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u32(object.wrapping_add(0x00000008)) as u32 >> 13) & 0x00000001 }

/// bit-field extract: the byte field at +0x00000084 shifted right by 2, masked with 1 (original address 0x004b7c20).
pub fn short4_004b7c20(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x00000084)) >> 2) & 1) as u8 }

/// bit-field extract: the byte field at +0x00000084 shifted right by 3, masked with 1 (original address 0x004b7c30).
pub fn short4_004b7c30(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x00000084)) >> 3) & 1) as u8 }

/// bit-field extract: the byte field at +0x00000084 shifted right by 4, masked with 1 (original address 0x004b7c60).
pub fn short4_004b7c60(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x00000084)) >> 4) & 1) as u8 }

/// bit-field extract: the byte field at +0x00000024 shifted right by 4, masked with 1 (original address 0x004d3b30).
pub fn short4_004d3b30(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x00000024)) >> 4) & 1) as u8 }

/// bit 8 of the dword field at +8, but only when the byte at +4 of the record referenced from +0x1c is not 0x1c; otherwise 0 (original address 0x004e69d0).
pub fn short4_004e69d0(memory: &Short4RowMemory, object: u32) -> u8 { let target = memory.read_u32(object.wrapping_add(0x1c)); if memory.read_u8(target.wrapping_add(4)) != 0x1c { ((memory.read_u32(object.wrapping_add(8)) >> 8) & 1) as u8 } else { 0 } }

/// bit-field extract: the dword field at +0x00000008 shifted right by 18, masked with 1 (original address 0x004e6a80).
pub fn short4_004e6a80(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000008)) >> 18) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000008 shifted right by 10, masked with 1 (original address 0x004e6b10).
pub fn short4_004e6b10(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000008)) >> 10) & 1) as u8 }

/// bit-field extract: the byte field at +0x0000004c shifted right by 1, masked with 1 (original address 0x00501110).
pub fn short4_00501110(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000004c)) >> 1) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000008 shifted right by 19, masked with 1 (original address 0x00501120).
pub fn short4_00501120(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000008)) >> 19) & 1) as u8 }

/// bit-field extract: the byte field at +0x0000004c shifted right by 3, masked with 1 (original address 0x00501130).
pub fn short4_00501130(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000004c)) >> 3) & 1) as u8 }

/// bit-field extract: the byte field at +0x0000004c shifted right by 4, masked with 1 (original address 0x00501160).
pub fn short4_00501160(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000004c)) >> 4) & 1) as u8 }

/// bit-field extract: the byte field at +0x0000004c shifted right by 5, masked with 1 (original address 0x00501170).
pub fn short4_00501170(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000004c)) >> 5) & 1) as u8 }

/// bit-field extract: the byte field at +0x00000028 shifted right by 1, masked with 1 (original address 0x005063c0).
pub fn short4_005063c0(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x00000028)) >> 1) & 1) as u8 }

/// bit 5 of the dword field at +0x00000034, but only when the type byte at +4 equals 0x0000002b; otherwise 0 (original address 0x0054a8f0).
pub fn short4_0054a8f0(memory: &Short4RowMemory, object: u32) -> u8 { if memory.read_u8(object.wrapping_add(4)) == 0x0000002b { ((memory.read_u32(object.wrapping_add(0x00000034)) >> 5) & 1) as u8 } else { 0 } }

/// bit 23 of the dword field at +0x00000034, but only when the type byte at +4 equals 0x0000002b; otherwise 0 (original address 0x0054a910).
pub fn short4_0054a910(memory: &Short4RowMemory, object: u32) -> u8 { if memory.read_u8(object.wrapping_add(4)) == 0x0000002b { ((memory.read_u32(object.wrapping_add(0x00000034)) >> 23) & 1) as u8 } else { 0 } }

/// bit 4 of the dword field at +0x00000034, but only when the type byte at +4 equals 0x0000002a; otherwise 0 (original address 0x0054a950).
pub fn short4_0054a950(memory: &Short4RowMemory, object: u32) -> u8 { if memory.read_u8(object.wrapping_add(4)) == 0x0000002a { ((memory.read_u32(object.wrapping_add(0x00000034)) >> 4) & 1) as u8 } else { 0 } }

/// bits 12.. of the single argument, masked with 0x00000007 (original address 0x0054b750).
pub fn short4_0054b750(argument: u32) -> u32 { (argument >> 12) & 0x00000007 }

/// bits 8.. of the single argument, masked with 0x0000000f (original address 0x0054b760).
pub fn short4_0054b760(argument: u32) -> u32 { (argument >> 8) & 0x0000000f }

/// bit-field extract: the word field at +0x00000010 shifted right by 12, masked with 0x00000007 (original address 0x0054bed0).
pub fn short4_0054bed0(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u16(object.wrapping_add(0x00000010)) as u32 >> 12) & 0x00000007 }

/// bit-field extract: the word field at +0x00000010 shifted right by 8, masked with 0x0000000f (original address 0x0054bee0).
pub fn short4_0054bee0(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u16(object.wrapping_add(0x00000010)) as u32 >> 8) & 0x0000000f }

/// bit-field extract: the byte field at +0x00000054 shifted right by 1, masked with 1 (original address 0x0054d490).
pub fn short4_0054d490(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x00000054)) >> 1) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000004 shifted right by 11, masked with 1 (original address 0x0054de30).
pub fn short4_0054de30(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000004)) >> 11) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000004 shifted right by 17, masked with 1 (original address 0x0054de60).
pub fn short4_0054de60(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000004)) >> 17) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000004 shifted right by 19, masked with 1 (original address 0x0054de80).
pub fn short4_0054de80(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000004)) >> 19) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000034 shifted right by 25, masked with 1 (original address 0x0054dea0).
pub fn short4_0054dea0(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000034)) >> 25) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000004 shifted right by 12, masked with 1 (original address 0x005556b0).
pub fn short4_005556b0(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000004)) >> 12) & 1) as u8 }

/// bit-field extract: the dword field at +0x00000004 shifted right by 15, masked with 1 (original address 0x0055a010).
pub fn short4_0055a010(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x00000004)) >> 15) & 1) as u8 }

/// bit-field extract: the byte field at +0x0000001c shifted right by 3, masked with 1 (original address 0x005a3b50).
pub fn short4_005a3b50(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000001c)) >> 3) & 1) as u8 }

/// bit-field extract: the byte field at +0x0000001c shifted right by 6, masked with 1 (original address 0x005a3b60).
pub fn short4_005a3b60(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000001c)) >> 6) & 1) as u8 }

/// bit-field extract: the byte field at +0x0000001c shifted right by 4, masked with 1 (original address 0x005a3b70).
pub fn short4_005a3b70(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000001c)) >> 4) & 1) as u8 }

/// bit-field extract: the byte field at +0x0000001c shifted right by 5, masked with 1 (original address 0x005a3b90).
pub fn short4_005a3b90(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u8(object.wrapping_add(0x0000001c)) >> 5) & 1) as u8 }

/// bit-field extract: the dword field at +0x0000001c shifted right by 8, masked with 1 (original address 0x005a3ba0).
pub fn short4_005a3ba0(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x0000001c)) >> 8) & 1) as u8 }

/// bit-field extract: the dword field at +0x0000001c shifted right by 10, masked with 1 (original address 0x005a3bb0).
pub fn short4_005a3bb0(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x0000001c)) >> 10) & 1) as u8 }

/// bit-field extract: the dword field at +0x0000001c shifted right by 11, masked with 1 (original address 0x005a49a0).
pub fn short4_005a49a0(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x0000001c)) >> 11) & 1) as u8 }

/// bit-field extract: the dword field at +0x0000001c shifted right by 14, masked with 1 (original address 0x005a49f0).
pub fn short4_005a49f0(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x0000001c)) >> 14) & 1) as u8 }

/// bit-field extract: the dword field at +0x0000001c shifted right by 15, masked with 1 (original address 0x005a4a20).
pub fn short4_005a4a20(memory: &Short4RowMemory, object: u32) -> u8 { ((memory.read_u32(object.wrapping_add(0x0000001c)) >> 15) & 1) as u8 }

/// bit 3 of a dword reached through a pointer field at +0x1c and offset +0x34 (original address 0x006f4a40).
pub fn short4_006f4a40(memory: &Short4RowMemory, object: u32) -> u8 { let inner = memory.read_u32(object.wrapping_add(0x1c)); let value = memory.read_u32(inner.wrapping_add(0x34)); ((value >> 3) & 1) as u8 }

/// type byte of the referenced record selects bit 0x1d of its dword at +8 for kinds 0x15, 0x27 and 0x30; every other kind returns 1 (original address 0x006f5f50; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_006f5f50(memory: &Short4RowMemory, argument: u32) -> u8 { let inner = memory.read_u32(argument.wrapping_add(0x1c)); let kind = memory.read_u8(inner.wrapping_add(4)); if kind == 0x15 || kind == 0x27 || kind == 0x30 { ((memory.read_u32(inner.wrapping_add(8)) >> 0x1d) & 1) as u8 } else { 1 } }

/// bit-field extract: the byte field at +0x00000030 shifted right by 1, masked with 0x00000001 (original address 0x0073ae30).
pub fn short4_0073ae30(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u8(object.wrapping_add(0x00000030)) as u32 >> 1) & 0x00000001 }

/// bit-field extract: the byte field at +0x00000030 shifted right by 4, masked with 0x00000001 (original address 0x0073ae40).
pub fn short4_0073ae40(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u8(object.wrapping_add(0x00000030)) as u32 >> 4) & 0x00000001 }

/// bit-field extract: the byte field at +0x00000030 shifted right by 2, masked with 0x00000001 (original address 0x0073ae70).
pub fn short4_0073ae70(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u8(object.wrapping_add(0x00000030)) as u32 >> 2) & 0x00000001 }

/// bit-field extract: the byte field at +0x00000030 shifted right by 5, masked with 0x00000001 (original address 0x0073af10).
pub fn short4_0073af10(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u8(object.wrapping_add(0x00000030)) as u32 >> 5) & 0x00000001 }

/// bit-field extract: the byte field at +0x00000030 shifted right by 3, masked with 0x00000001 (original address 0x0073af70).
pub fn short4_0073af70(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u8(object.wrapping_add(0x00000030)) as u32 >> 3) & 0x00000001 }

/// bit 4 of the dword field at +0x16c when the global at 0x01069088 equals 1; for any other global value the result is whether that global is nonzero (original address 0x00bc8770).
pub fn short4_00bc8770(memory: &Short4RowMemory, object: u32) -> u8 { let gate = memory.read_u32(0x01069088); if gate == 1 { ((memory.read_u32(object.wrapping_add(0x16c)) >> 4) & 1) as u8 } else { (gate != 0) as u8 } }

/// bit 5 of the dword field at +0x16c when the global at 0x0106908c equals 1; for any other global value the result is whether that global is nonzero (original address 0x00bc8790).
pub fn short4_00bc8790(memory: &Short4RowMemory, object: u32) -> u8 { let gate = memory.read_u32(0x0106908c); if gate == 1 { ((memory.read_u32(object.wrapping_add(0x16c)) >> 5) & 1) as u8 } else { (gate != 0) as u8 } }

/// bit-field extract: the dword field at +0x00000008 shifted right by 1, masked with 0x00000001 (original address 0x00bd7880).
pub fn short4_00bd7880(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u32(object.wrapping_add(0x00000008)) as u32 >> 1) & 0x00000001 }

/// bit-field extract: the dword field at +0x00000010 shifted right by 5, masked with 0x00000001 (original address 0x00bd7c40).
pub fn short4_00bd7c40(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u32(object.wrapping_add(0x00000010)) as u32 >> 5) & 0x00000001 }

/// bit-field extract: the dword field at +0x00000010 shifted right by 19, masked with 0x00000001 (original address 0x00bd7c50).
pub fn short4_00bd7c50(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u32(object.wrapping_add(0x00000010)) as u32 >> 19) & 0x00000001 }

/// bit-field extract: the dword field at +0x00000010 shifted right by 6, masked with 0x00000001 (original address 0x00bd7c60).
pub fn short4_00bd7c60(memory: &Short4RowMemory, object: u32) -> u32 { (memory.read_u32(object.wrapping_add(0x00000010)) as u32 >> 6) & 0x00000001 }

/// dword at +0x00000018 of the pointer stored at +0x00000118, or 0x00000000 when that pointer is null (original address 0x00756610).
pub fn short4_00756610(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000118)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000018)) } else { 0x00000000 } }

/// dword at +0x00000028 of the pointer stored at +0x00000060, or 0xffffffff when that pointer is null (original address 0x007650b0).
pub fn short4_007650b0(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000060)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000028)) } else { 0xffffffff } }

/// dword at +0x00000010 of the pointer stored at +0x00000918, or 0x00000000 when that pointer is null (original address 0x007706a0).
pub fn short4_007706a0(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000918)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000010)) } else { 0x00000000 } }

/// three-stage guarded value fetch: the field at +0x00000024 leads to a value at +0x0000000c; failing that, the pointer at +0x38 leads through +0x00000064 to a pointed-to value; failing that, the pointer at +0x3c leads through +0x00000054; otherwise 0 (original address 0x0082f100).
pub fn short4_0082f100(memory: &Short4RowMemory, object: u32) -> u32 { let first = memory.read_u32(object.wrapping_add(0x00000024)); if first != 0 { return memory.read_u32(first.wrapping_add(0x0000000c)); } let second = memory.read_u32(object.wrapping_add(0x38)); if second != 0 { let inner = memory.read_u32(second.wrapping_add(0x00000064)); return memory.read_u32(inner); } let third = memory.read_u32(object.wrapping_add(0x3c)); if third != 0 { let inner = memory.read_u32(third.wrapping_add(0x00000054)); return memory.read_u32(inner); } 0 }

/// three-stage guarded value fetch: the field at +0x00000024 leads to a value at +0x00000010; failing that, the pointer at +0x38 leads through +0x00000068 to a pointed-to value; failing that, the pointer at +0x3c leads through +0x00000058; otherwise 0 (original address 0x0082f130).
pub fn short4_0082f130(memory: &Short4RowMemory, object: u32) -> u32 { let first = memory.read_u32(object.wrapping_add(0x00000024)); if first != 0 { return memory.read_u32(first.wrapping_add(0x00000010)); } let second = memory.read_u32(object.wrapping_add(0x38)); if second != 0 { let inner = memory.read_u32(second.wrapping_add(0x00000068)); return memory.read_u32(inner); } let third = memory.read_u32(object.wrapping_add(0x3c)); if third != 0 { let inner = memory.read_u32(third.wrapping_add(0x00000058)); return memory.read_u32(inner); } 0 }

/// dword at +0x00000008 of the pointer stored at +0x00000084, or 0x00000000 when that pointer is null (original address 0x00b35590).
pub fn short4_00b35590(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000084)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000008)) } else { 0x00000000 } }

/// dword at +0x00000008 of the pointer stored at +0x00000088, or 0x00000000 when that pointer is null (original address 0x00b35650).
pub fn short4_00b35650(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000088)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000008)) } else { 0x00000000 } }

/// dword at +0x00000008 of the pointer stored at +0x00000104, or 0x00000000 when that pointer is null (original address 0x00b35c70).
pub fn short4_00b35c70(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000104)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000008)) } else { 0x00000000 } }

/// dword at +0x0000003c of the pointer stored at +0x00000000, or 0x00000000 when that pointer is null (original address 0x00423840).
pub fn short4_00423840(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000000)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x0000003c)) } else { 0x00000000 } }

/// dword at +0x00000194 of the pointer held in the global at 0x010762b4, or 0x00000000 when that pointer is null (original address 0x00432f50).
pub fn short4_00432f50(memory: &Short4RowMemory) -> u32 { let pointer = memory.read_u32(0x010762b4); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000194)) } else { 0x00000000 } }

/// dword at +0x00000310 of the pointer argument, or 0x00000000 when the argument is null (original address 0x005685e0).
pub fn short4_005685e0(memory: &Short4RowMemory, argument: u32) -> u32 { if argument != 0 { memory.read_u32(argument.wrapping_add(0x00000310)) } else { 0x00000000 } }

/// dword at +0x0000006c of the pointer held in the global at 0x010760a4, or 0x00000000 when that pointer is null (original address 0x00619b50).
pub fn short4_00619b50(memory: &Short4RowMemory) -> u32 { let pointer = memory.read_u32(0x010760a4); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x0000006c)) } else { 0x00000000 } }

/// dword at +0x00000080 of the pointer held in the global at 0x01076138, or 0x00000000 when that pointer is null (original address 0x0063d270).
pub fn short4_0063d270(memory: &Short4RowMemory) -> u32 { let pointer = memory.read_u32(0x01076138); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000080)) } else { 0x00000000 } }

/// dword at +0x00000000 of the pointer stored at +0x00000008, or 0x00000000 when that pointer is null (original address 0x006c6fc0).
pub fn short4_006c6fc0(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000008)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000000)) } else { 0x00000000 } }

/// dword at +0x00000000 of the pointer stored at +0x00000020, or 0x00000000 when that pointer is null (original address 0x006c7e70).
pub fn short4_006c7e70(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000020)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000000)) } else { 0x00000000 } }

/// dword at +0x00000000 of the pointer stored at +0x00000000, or 0x00000000 when that pointer is null (original address 0x006c7ea0).
pub fn short4_006c7ea0(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000000)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000000)) } else { 0x00000000 } }

/// dword at +0x00000010 of the pointer held in the global at 0x0107a0d4, or 0x00000000 when that pointer is null (original address 0x006e24c0).
pub fn short4_006e24c0(memory: &Short4RowMemory) -> u32 { let pointer = memory.read_u32(0x0107a0d4); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000010)) } else { 0x00000000 } }

/// dword at +0x0000000c of the pointer stored at +0x00000060, or 0x00000000 when that pointer is null (original address 0x006f55f0).
pub fn short4_006f55f0(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000060)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x0000000c)) } else { 0x00000000 } }

/// dword at +0x00000008 of the pointer stored at +0x00000038, or 0x00000000 when that pointer is null (original address 0x00728c30).
pub fn short4_00728c30(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000038)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x00000008)) } else { 0x00000000 } }

/// dword at +0x0000002c of the pointer stored at +0x00000118, or 0x00000000 when that pointer is null (original address 0x00731a50).
pub fn short4_00731a50(memory: &Short4RowMemory, object: u32) -> u32 { let pointer = memory.read_u32(object.wrapping_add(0x00000118)); if pointer != 0 { memory.read_u32(pointer.wrapping_add(0x0000002c)) } else { 0x00000000 } }

/// the dword field at +0x5e8 when the byte flag at +0x5a9 is zero, otherwise the dword field at +0x1a0 (original address 0x0076fed0).
pub fn short4_0076fed0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x5a9)) == 0 { memory.read_u32(object.wrapping_add(0x5e8)) } else { memory.read_u32(object.wrapping_add(0x1a0)) } }

/// the dword field at +0x0000006c when the byte at +0x0000007c equals 0, otherwise 0 (original address 0x00545190).
pub fn short4_00545190(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x0000007c)) == 0 { memory.read_u32(object.wrapping_add(0x0000006c)) } else { 0 } }

/// the dword field at +0x0000006c when the byte at +0x0000007c equals 2, otherwise 0 (original address 0x005451a0).
pub fn short4_005451a0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x0000007c)) == 2 { memory.read_u32(object.wrapping_add(0x0000006c)) } else { 0 } }

/// the dword field at +0x0000006c when the byte at +0x0000007c equals 1, otherwise 0 (original address 0x005451b0).
pub fn short4_005451b0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x0000007c)) == 1 { memory.read_u32(object.wrapping_add(0x0000006c)) } else { 0 } }

/// the dword field at +0x0000006c when the byte at +0x0000007c equals 3, otherwise 0 (original address 0x005451c0).
pub fn short4_005451c0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x0000007c)) == 3 { memory.read_u32(object.wrapping_add(0x0000006c)) } else { 0 } }

/// the dword field at +0x00000070 when the byte at +0x0000007c equals 3, otherwise 0 (original address 0x005451d0).
pub fn short4_005451d0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x0000007c)) == 3 { memory.read_u32(object.wrapping_add(0x00000070)) } else { 0 } }

/// the dword field at +0x00000028 when the byte at +0x00000020 equals 16, otherwise 0 (original address 0x005a50b0).
pub fn short4_005a50b0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000020)) == 16 { memory.read_u32(object.wrapping_add(0x00000028)) } else { 0 } }

/// the dword field at +0x00000028 when the byte at +0x00000020 equals 13, otherwise 0 (original address 0x005a50c0).
pub fn short4_005a50c0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000020)) == 13 { memory.read_u32(object.wrapping_add(0x00000028)) } else { 0 } }

/// the dword field at +0x00000028 when the byte at +0x00000020 equals 1, otherwise 0 (original address 0x005a50d0).
pub fn short4_005a50d0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000020)) == 1 { memory.read_u32(object.wrapping_add(0x00000028)) } else { 0 } }

/// the dword field at +0x00000028 when the byte at +0x00000020 equals 14, otherwise 0 (original address 0x005a50e0).
pub fn short4_005a50e0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000020)) == 14 { memory.read_u32(object.wrapping_add(0x00000028)) } else { 0 } }

/// the dword field at +0x00000028 when the byte at +0x00000020 equals 2, otherwise 0 (original address 0x005a50f0).
pub fn short4_005a50f0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000020)) == 2 { memory.read_u32(object.wrapping_add(0x00000028)) } else { 0 } }

/// the dword field at +0x00000008 when the byte at +0x00000000 equals 0, otherwise 0 (original address 0x005acd80).
pub fn short4_005acd80(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000000)) == 0 { memory.read_u32(object.wrapping_add(0x00000008)) } else { 0 } }

/// the dword field at +0x00000008 when the byte at +0x00000000 equals 1, otherwise 0 (original address 0x005acda0).
pub fn short4_005acda0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000000)) == 1 { memory.read_u32(object.wrapping_add(0x00000008)) } else { 0 } }

/// the dword field at +0x00000008 when the byte at +0x00000000 equals 4, otherwise 0 (original address 0x005acdc0).
pub fn short4_005acdc0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000000)) == 4 { memory.read_u32(object.wrapping_add(0x00000008)) } else { 0 } }

/// the dword field at +0x00000008 when the byte at +0x00000000 equals 5, otherwise 0 (original address 0x005acdd0).
pub fn short4_005acdd0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000000)) == 5 { memory.read_u32(object.wrapping_add(0x00000008)) } else { 0 } }

/// the dword field at +0x00000004 when the byte at +0x00000000 equals 0, otherwise 0 (original address 0x005ad6c0).
pub fn short4_005ad6c0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000000)) == 0 { memory.read_u32(object.wrapping_add(0x00000004)) } else { 0 } }

/// the dword field at +0x00000004 when the byte at +0x00000000 equals 1, otherwise 0 (original address 0x005ad6d0).
pub fn short4_005ad6d0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000000)) == 1 { memory.read_u32(object.wrapping_add(0x00000004)) } else { 0 } }

/// the dword field at +0x00000004 when the byte at +0x00000000 equals 2, otherwise 0 (original address 0x005ad6e0).
pub fn short4_005ad6e0(memory: &Short4RowMemory, object: u32) -> u32 { if memory.read_u8(object.wrapping_add(0x00000000)) == 2 { memory.read_u32(object.wrapping_add(0x00000004)) } else { 0 } }

/// bounded array store: writes the value into the dword array at +0x0000010c when the index is at most 7, otherwise does nothing (original address 0x00641f80; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_00641f80(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 7 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x0000010c), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 13, otherwise does nothing (original address 0x006538f0; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_006538f0(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 13 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x0000002c when the index is at most 8, otherwise does nothing (original address 0x00656b60; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_00656b60(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 8 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x0000002c), value); } }

/// bounded array store: writes the value into the dword array at +0x0000002c when the index is at most 15, otherwise does nothing (original address 0x0065a150; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_0065a150(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 15 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x0000002c), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 17, otherwise does nothing (original address 0x00666c80; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_00666c80(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 17 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 4, otherwise does nothing (original address 0x00668b90; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_00668b90(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 4 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x00000078 when the index is at most 5, otherwise does nothing (original address 0x0066cdf0; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_0066cdf0(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 5 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000078), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 12, otherwise does nothing (original address 0x00672980; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_00672980(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 12 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 15, otherwise does nothing (original address 0x006743b0; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_006743b0(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 15 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 5, otherwise does nothing (original address 0x006744e0; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_006744e0(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 5 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 20, otherwise does nothing (original address 0x0067f5a0; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_0067f5a0(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 20 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 2, otherwise does nothing (original address 0x0062ddd0; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_0062ddd0(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 2 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 7, otherwise does nothing (original address 0x00630c90; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_00630c90(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 7 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x00000074 when the index is at most 45, otherwise does nothing (original address 0x006312b0; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_006312b0(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 45 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000074), value); } }

/// bounded array store: writes the value into the dword array at +0x00000028 when the index is at most 16, otherwise does nothing (original address 0x00633e90; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_00633e90(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 16 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000028), value); } }

/// bounded array store: writes the value into the dword array at +0x0000002c when the index is at most 6, otherwise does nothing (original address 0x00636510; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_00636510(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 6 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x0000002c), value); } }

/// bounded array store: writes the value into the dword array at +0x00000030 when the index is at most 3, otherwise does nothing (original address 0x0063e330; cleans 8 stack bytes, both stack arguments are used).
pub fn short4_0063e330(memory: &mut Short4RowMemory, object: u32, index: u32, value: u32) { if index <= 3 { memory.write_u32(object.wrapping_add(index.wrapping_mul(4)).wrapping_add(0x00000030), value); } }

/// float round-trip: copies the float at +0x00000040 of the record referenced from +0x0000002c into the float pointed to by the argument (original address 0x00b466f0; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00b466f0(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000002c)); let value = memory.read_f32(inner.wrapping_add(0x00000040)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x000000e0 of the record referenced from +0x0000002c into the float pointed to by the argument (original address 0x00b46b60; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00b46b60(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000002c)); let value = memory.read_f32(inner.wrapping_add(0x000000e0)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x0000003c of the record referenced from +0x0000002c into the float pointed to by the argument (original address 0x008d0620; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_008d0620(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000002c)); let value = memory.read_f32(inner.wrapping_add(0x0000003c)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x0000001c of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00aca300; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00aca300(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x0000001c)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x00000018 of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00aca410; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00aca410(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x00000018)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x00000024 of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00aca510; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00aca510(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x00000024)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x00000020 of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00aca610; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00aca610(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x00000020)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x0000002c of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00acad20; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00acad20(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x0000002c)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x00000028 of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00acba00; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00acba00(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x00000028)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x00000048 of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00acbb50; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00acbb50(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x00000048)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x00000040 of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00acbc70; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00acbc70(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x00000040)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x00000064 of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00acf850; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00acf850(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x00000064)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x0000005c of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00ad0a80; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00ad0a80(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x0000005c)); memory.write_f32(out, value); }

/// float round-trip: copies the float at +0x00000058 of the record referenced from +0x0000003c into the float pointed to by the argument (original address 0x00ad0c30; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00ad0c30(memory: &mut Short4RowMemory, object: u32, out: u32) { let inner = memory.read_u32(object.wrapping_add(0x0000003c)); let value = memory.read_f32(inner.wrapping_add(0x00000058)); memory.write_f32(out, value); }

/// flag set/clear: when the boolean argument is true, ORs 0x00000001 into the byte field at +0x0000000c; when it is false, ANDs 0x000000fe into the same field, clearing that bit (original address 0x00422820; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00422820(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x0000000c); let current = memory.read_u8(address); if enabled { memory.write_u8(address, current | 0x00000001); } else { memory.write_u8(address, current & 0x000000fe); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00000002 into the byte field at +0x0000000c; when it is false, ANDs 0x000000fd into the same field, clearing that bit (original address 0x00422850; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00422850(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x0000000c); let current = memory.read_u8(address); if enabled { memory.write_u8(address, current | 0x00000002); } else { memory.write_u8(address, current & 0x000000fd); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00000001 into the word field at +0x00000018; when it is false, ANDs 0x0000fffe into the same field, clearing that bit (original address 0x004229d0; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_004229d0(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x00000018); let current = memory.read_u16(address); if enabled { memory.write_u16(address, current | 0x00000001); } else { memory.write_u16(address, current & 0x0000fffe); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00000200 into the word field at +0x00000018; when it is false, ANDs 0x0000fdff into the same field, clearing that bit (original address 0x004229f0; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_004229f0(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x00000018); let current = memory.read_u16(address); if enabled { memory.write_u16(address, current | 0x00000200); } else { memory.write_u16(address, current & 0x0000fdff); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00000001 into the dword field at +0x00000030; when it is false, ANDs 0xfffffffe into the same field, clearing that bit (original address 0x00432c90; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00432c90(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x00000030); let current = memory.read_u32(address); if enabled { memory.write_u32(address, current | 0x00000001); } else { memory.write_u32(address, current & 0xfffffffe); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00000008 into the byte field at +0x00000084; when it is false, ANDs 0x000000f7 into the same field, clearing that bit (original address 0x004b7c40; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_004b7c40(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x00000084); let current = memory.read_u8(address); if enabled { memory.write_u8(address, current | 0x00000008); } else { memory.write_u8(address, current & 0x000000f7); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00000001 into the byte field at +0x00000024; when it is false, ANDs 0x000000fe into the same field, clearing that bit (original address 0x004d3320; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_004d3320(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x00000024); let current = memory.read_u8(address); if enabled { memory.write_u8(address, current | 0x00000001); } else { memory.write_u8(address, current & 0x000000fe); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00000010 into the byte field at +0x00000024; when it is false, ANDs 0x000000ef into the same field, clearing that bit (original address 0x004d3b40; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_004d3b40(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x00000024); let current = memory.read_u8(address); if enabled { memory.write_u8(address, current | 0x00000010); } else { memory.write_u8(address, current & 0x000000ef); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00000008 into the byte field at +0x0000004c; when it is false, ANDs 0x000000f7 into the same field, clearing that bit (original address 0x00501140; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_00501140(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x0000004c); let current = memory.read_u8(address); if enabled { memory.write_u8(address, current | 0x00000008); } else { memory.write_u8(address, current & 0x000000f7); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00100000 into the dword field at +0x0000001c; when it is false, ANDs 0xffefffff into the same field, clearing that bit (original address 0x005a3b30; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_005a3b30(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x0000001c); let current = memory.read_u32(address); if enabled { memory.write_u32(address, current | 0x00100000); } else { memory.write_u32(address, current & 0xffefffff); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00004000 into the dword field at +0x0000001c; when it is false, ANDs 0xffffbfff into the same field, clearing that bit (original address 0x005a4a00; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_005a4a00(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x0000001c); let current = memory.read_u32(address); if enabled { memory.write_u32(address, current | 0x00004000); } else { memory.write_u32(address, current & 0xffffbfff); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00100000 into the dword field at +0x00000294; when it is false, ANDs 0xffefffff into the same field, clearing that bit (original address 0x006a8f80; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_006a8f80(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x00000294); let current = memory.read_u32(address); if enabled { memory.write_u32(address, current | 0x00100000); } else { memory.write_u32(address, current & 0xffefffff); } }

/// flag set/clear: when the boolean argument is true, ORs 0x00040000 into the dword field at +0x00000294; when it is false, ANDs 0xfffbffff into the same field, clearing that bit (original address 0x006fa6a0; cleans 4 stack bytes, its one stack argument is used).
pub fn short4_006fa6a0(memory: &mut Short4RowMemory, object: u32, enabled: bool) { let address = object.wrapping_add(0x00000294); let current = memory.read_u32(address); if enabled { memory.write_u32(address, current | 0x00040000); } else { memory.write_u32(address, current & 0xfffbffff); } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn t_short4_0074a010() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000024, 0xa5c31234); assert_eq!(short4_0074a010(&m, 0x20000000), 9); m.write_u32(0x20000024, 0x5a3ce187); assert_eq!(short4_0074a010(&m, 0x20000000), 0); }

    #[test] fn t_short4_0074a020() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000024, 0xa5c31234); assert_eq!(short4_0074a020(&m, 0x20000000), 11800); m.write_u32(0x20000024, 0x5a3ce187); assert_eq!(short4_0074a020(&m, 0x20000000), 4583); }

    #[test] fn t_short4_00984190() { let mut m = Short4RowMemory::new(); m.write_u32(0x30000000, 0x38000000); m.write_u32(0x3800000c, 3); m.write_u32(0x30000000, 0x38000000); let third = 0x30000100; m.write_u32(third, 0x38000400); m.write_u32(0x3800051c, 0xa5c31034); assert_eq!(short4_00984190(&m, 0xdeadbeef, 0x30000000, third), 0); m.write_u32(0x3800051c, 0xa5c31234); assert_eq!(short4_00984190(&m, 0xdeadbeef, 0x30000000, third), 1); m.write_u32(0x3800051c, 0x00000200); assert_eq!(short4_00984190(&m, 0xdeadbeef, 0x30000000, third), 1); }

    #[test] fn t_short4_00422840() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000000c, 0xa5c31234); assert_eq!(short4_00422840(&m, 0x20000000), 0); m.write_u32(0x2000000c, 0x5a3ce187); assert_eq!(short4_00422840(&m, 0x20000000), 1); }

    #[test] fn t_short4_00422870() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000000c, 0xa5c31234); assert_eq!(short4_00422870(&m, 0x20000000), 1); m.write_u32(0x2000000c, 0x5a3ce187); assert_eq!(short4_00422870(&m, 0x20000000), 1); }

    #[test] fn t_short4_004add30() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000084, 0xa5c31234); assert_eq!(short4_004add30(&m, 0x20000000), 0); m.write_u32(0x20000084, 0x5a3ce187); assert_eq!(short4_004add30(&m, 0x20000000), 1); }

    #[test] fn t_short4_004ae450() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000064, 0xa5c31234); assert_eq!(short4_004ae450(&m, 0x20000000), 0); m.write_u32(0x20000064, 0x5a3ce187); assert_eq!(short4_004ae450(&m, 0x20000000), 1); }

    #[test] fn t_short4_004ae480() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000064, 0xa5c31234); assert_eq!(short4_004ae480(&m, 0x20000000), 1); m.write_u32(0x20000064, 0x5a3ce187); assert_eq!(short4_004ae480(&m, 0x20000000), 1); }

    #[test] fn t_short4_004b3a80() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_004b3a80(&m, 0x20000000), 0); m.write_u32(0x20000008, 0x5a3ce187); assert_eq!(short4_004b3a80(&m, 0x20000000), 1); }

    #[test] fn t_short4_004b3a90() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_004b3a90(&m, 0x20000000), 0); m.write_u32(0x20000008, 0x5a3ce187); assert_eq!(short4_004b3a90(&m, 0x20000000), 1); }

    #[test] fn t_short4_004b7c20() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000084, 0xa5c31234); assert_eq!(short4_004b7c20(&m, 0x20000000), 1); m.write_u32(0x20000084, 0x5a3ce187); assert_eq!(short4_004b7c20(&m, 0x20000000), 1); }

    #[test] fn t_short4_004b7c30() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000084, 0xa5c31234); assert_eq!(short4_004b7c30(&m, 0x20000000), 0); m.write_u32(0x20000084, 0x5a3ce187); assert_eq!(short4_004b7c30(&m, 0x20000000), 0); }

    #[test] fn t_short4_004b7c60() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000084, 0xa5c31234); assert_eq!(short4_004b7c60(&m, 0x20000000), 1); m.write_u32(0x20000084, 0x5a3ce187); assert_eq!(short4_004b7c60(&m, 0x20000000), 0); }

    #[test] fn t_short4_004d3b30() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000024, 0xa5c31234); assert_eq!(short4_004d3b30(&m, 0x20000000), 1); m.write_u32(0x20000024, 0x5a3ce187); assert_eq!(short4_004d3b30(&m, 0x20000000), 0); }

    #[test] fn t_short4_004e69d0() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0x30000000); m.write_u8(0x30000004, 0x00); m.write_u32(0x20000008, 0x00000100); assert_eq!(short4_004e69d0(&m, 0x20000000), 1); m.write_u8(0x30000004, 0x1c); assert_eq!(short4_004e69d0(&m, 0x20000000), 0); m.write_u8(0x30000004, 0x00); m.write_u32(0x20000008, 0xfffffeff); assert_eq!(short4_004e69d0(&m, 0x20000000), 0); }

    #[test] fn t_short4_004e6a80() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_004e6a80(&m, 0x20000000), 0); m.write_u32(0x20000008, 0x5a3ce187); assert_eq!(short4_004e6a80(&m, 0x20000000), 1); }

    #[test] fn t_short4_004e6b10() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_004e6b10(&m, 0x20000000), 0); m.write_u32(0x20000008, 0x5a3ce187); assert_eq!(short4_004e6b10(&m, 0x20000000), 0); }

    #[test] fn t_short4_00501110() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000004c, 0xa5c31234); assert_eq!(short4_00501110(&m, 0x20000000), 0); m.write_u32(0x2000004c, 0x5a3ce187); assert_eq!(short4_00501110(&m, 0x20000000), 1); }

    #[test] fn t_short4_00501120() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_00501120(&m, 0x20000000), 0); m.write_u32(0x20000008, 0x5a3ce187); assert_eq!(short4_00501120(&m, 0x20000000), 1); }

    #[test] fn t_short4_00501130() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000004c, 0xa5c31234); assert_eq!(short4_00501130(&m, 0x20000000), 0); m.write_u32(0x2000004c, 0x5a3ce187); assert_eq!(short4_00501130(&m, 0x20000000), 0); }

    #[test] fn t_short4_00501160() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000004c, 0xa5c31234); assert_eq!(short4_00501160(&m, 0x20000000), 1); m.write_u32(0x2000004c, 0x5a3ce187); assert_eq!(short4_00501160(&m, 0x20000000), 0); }

    #[test] fn t_short4_00501170() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000004c, 0xa5c31234); assert_eq!(short4_00501170(&m, 0x20000000), 1); m.write_u32(0x2000004c, 0x5a3ce187); assert_eq!(short4_00501170(&m, 0x20000000), 0); }

    #[test] fn t_short4_005063c0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0xa5c31234); assert_eq!(short4_005063c0(&m, 0x20000000), 0); m.write_u32(0x20000028, 0x5a3ce187); assert_eq!(short4_005063c0(&m, 0x20000000), 1); }

    #[test] fn t_short4_0054a8f0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000004, 0x0000002b); m.write_u32(0x20000034, 0x00001234); assert_eq!(short4_0054a8f0(&m, 0x20000000), 1); m.write_u8(0x20000004, 0x0000002c); assert_eq!(short4_0054a8f0(&m, 0x20000000), 0); m.write_u8(0x20000004, 0x0000002b); m.write_u32(0x20000034, 0xffffffdf); assert_eq!(short4_0054a8f0(&m, 0x20000000), 0); }

    #[test] fn t_short4_0054a910() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000004, 0x0000002b); m.write_u32(0x20000034, 0x00801234); assert_eq!(short4_0054a910(&m, 0x20000000), 1); m.write_u8(0x20000004, 0x0000002c); assert_eq!(short4_0054a910(&m, 0x20000000), 0); m.write_u8(0x20000004, 0x0000002b); m.write_u32(0x20000034, 0xff7fffff); assert_eq!(short4_0054a910(&m, 0x20000000), 0); }

    #[test] fn t_short4_0054a950() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000004, 0x0000002a); m.write_u32(0x20000034, 0x00001234); assert_eq!(short4_0054a950(&m, 0x20000000), 1); m.write_u8(0x20000004, 0x0000002b); assert_eq!(short4_0054a950(&m, 0x20000000), 0); m.write_u8(0x20000004, 0x0000002a); m.write_u32(0x20000034, 0xffffffef); assert_eq!(short4_0054a950(&m, 0x20000000), 0); }

    #[test] fn t_short4_0054b750() { assert_eq!(short4_0054b750(0xa5c31234), 0x00000001); assert_eq!(short4_0054b750(0x5a3ce187), 0x00000006); }

    #[test] fn t_short4_0054b760() { assert_eq!(short4_0054b760(0xa5c31234), 0x00000002); assert_eq!(short4_0054b760(0x5a3ce187), 0x00000001); }

    #[test] fn t_short4_0054bed0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000010, 0xa5c31234); assert_eq!(short4_0054bed0(&m, 0x20000000), 1); m.write_u32(0x20000010, 0x5a3ce187); assert_eq!(short4_0054bed0(&m, 0x20000000), 6); }

    #[test] fn t_short4_0054bee0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000010, 0xa5c31234); assert_eq!(short4_0054bee0(&m, 0x20000000), 2); m.write_u32(0x20000010, 0x5a3ce187); assert_eq!(short4_0054bee0(&m, 0x20000000), 1); }

    #[test] fn t_short4_0054d490() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000054, 0xa5c31234); assert_eq!(short4_0054d490(&m, 0x20000000), 0); m.write_u32(0x20000054, 0x5a3ce187); assert_eq!(short4_0054d490(&m, 0x20000000), 1); }

    #[test] fn t_short4_0054de30() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000004, 0xa5c31234); assert_eq!(short4_0054de30(&m, 0x20000000), 0); m.write_u32(0x20000004, 0x5a3ce187); assert_eq!(short4_0054de30(&m, 0x20000000), 0); }

    #[test] fn t_short4_0054de60() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000004, 0xa5c31234); assert_eq!(short4_0054de60(&m, 0x20000000), 1); m.write_u32(0x20000004, 0x5a3ce187); assert_eq!(short4_0054de60(&m, 0x20000000), 0); }

    #[test] fn t_short4_0054de80() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000004, 0xa5c31234); assert_eq!(short4_0054de80(&m, 0x20000000), 0); m.write_u32(0x20000004, 0x5a3ce187); assert_eq!(short4_0054de80(&m, 0x20000000), 1); }

    #[test] fn t_short4_0054dea0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000034, 0xa5c31234); assert_eq!(short4_0054dea0(&m, 0x20000000), 0); m.write_u32(0x20000034, 0x5a3ce187); assert_eq!(short4_0054dea0(&m, 0x20000000), 1); }

    #[test] fn t_short4_005556b0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000004, 0xa5c31234); assert_eq!(short4_005556b0(&m, 0x20000000), 1); m.write_u32(0x20000004, 0x5a3ce187); assert_eq!(short4_005556b0(&m, 0x20000000), 0); }

    #[test] fn t_short4_0055a010() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000004, 0xa5c31234); assert_eq!(short4_0055a010(&m, 0x20000000), 0); m.write_u32(0x20000004, 0x5a3ce187); assert_eq!(short4_0055a010(&m, 0x20000000), 1); }

    #[test] fn t_short4_005a3b50() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); assert_eq!(short4_005a3b50(&m, 0x20000000), 0); m.write_u32(0x2000001c, 0x5a3ce187); assert_eq!(short4_005a3b50(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a3b60() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); assert_eq!(short4_005a3b60(&m, 0x20000000), 0); m.write_u32(0x2000001c, 0x5a3ce187); assert_eq!(short4_005a3b60(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a3b70() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); assert_eq!(short4_005a3b70(&m, 0x20000000), 1); m.write_u32(0x2000001c, 0x5a3ce187); assert_eq!(short4_005a3b70(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a3b90() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); assert_eq!(short4_005a3b90(&m, 0x20000000), 1); m.write_u32(0x2000001c, 0x5a3ce187); assert_eq!(short4_005a3b90(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a3ba0() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); assert_eq!(short4_005a3ba0(&m, 0x20000000), 0); m.write_u32(0x2000001c, 0x5a3ce187); assert_eq!(short4_005a3ba0(&m, 0x20000000), 1); }

    #[test] fn t_short4_005a3bb0() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); assert_eq!(short4_005a3bb0(&m, 0x20000000), 0); m.write_u32(0x2000001c, 0x5a3ce187); assert_eq!(short4_005a3bb0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a49a0() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); assert_eq!(short4_005a49a0(&m, 0x20000000), 0); m.write_u32(0x2000001c, 0x5a3ce187); assert_eq!(short4_005a49a0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a49f0() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); assert_eq!(short4_005a49f0(&m, 0x20000000), 0); m.write_u32(0x2000001c, 0x5a3ce187); assert_eq!(short4_005a49f0(&m, 0x20000000), 1); }

    #[test] fn t_short4_005a4a20() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); assert_eq!(short4_005a4a20(&m, 0x20000000), 0); m.write_u32(0x2000001c, 0x5a3ce187); assert_eq!(short4_005a4a20(&m, 0x20000000), 1); }

    #[test] fn t_short4_006f4a40() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0x30000000); m.write_u32(0x30000034, 0xa5c31234); assert_eq!(short4_006f4a40(&m, 0x20000000), 0); m.write_u32(0x30000034, 0x00000008); assert_eq!(short4_006f4a40(&m, 0x20000000), 1); }

    #[test] fn t_short4_006f5f50() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0x30000000); m.write_u32(0x30000008, 0x20000000); m.write_u8(0x30000004, 0x15); assert_eq!(short4_006f5f50(&m, 0x20000000), 1); m.write_u32(0x30000008, 0xdfffffff); assert_eq!(short4_006f5f50(&m, 0x20000000), 0); m.write_u8(0x30000004, 0x30); assert_eq!(short4_006f5f50(&m, 0x20000000), 0); m.write_u8(0x30000004, 0x99); assert_eq!(short4_006f5f50(&m, 0x20000000), 1); }

    #[test] fn t_short4_0073ae30() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000030, 0xa5c31234); assert_eq!(short4_0073ae30(&m, 0x20000000), 0); m.write_u32(0x20000030, 0x5a3ce187); assert_eq!(short4_0073ae30(&m, 0x20000000), 1); }

    #[test] fn t_short4_0073ae40() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000030, 0xa5c31234); assert_eq!(short4_0073ae40(&m, 0x20000000), 1); m.write_u32(0x20000030, 0x5a3ce187); assert_eq!(short4_0073ae40(&m, 0x20000000), 0); }

    #[test] fn t_short4_0073ae70() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000030, 0xa5c31234); assert_eq!(short4_0073ae70(&m, 0x20000000), 1); m.write_u32(0x20000030, 0x5a3ce187); assert_eq!(short4_0073ae70(&m, 0x20000000), 1); }

    #[test] fn t_short4_0073af10() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000030, 0xa5c31234); assert_eq!(short4_0073af10(&m, 0x20000000), 1); m.write_u32(0x20000030, 0x5a3ce187); assert_eq!(short4_0073af10(&m, 0x20000000), 0); }

    #[test] fn t_short4_0073af70() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000030, 0xa5c31234); assert_eq!(short4_0073af70(&m, 0x20000000), 0); m.write_u32(0x20000030, 0x5a3ce187); assert_eq!(short4_0073af70(&m, 0x20000000), 0); }

    #[test] fn t_short4_00bc8770() { let mut m = Short4RowMemory::new(); m.write_u32(0x01069088, 1); m.write_u32(0x2000016c, 0x00000010); assert_eq!(short4_00bc8770(&m, 0x20000000), 1); m.write_u32(0x01069088, 0); assert_eq!(short4_00bc8770(&m, 0x20000000), 0); m.write_u32(0x01069088, 2); assert_eq!(short4_00bc8770(&m, 0x20000000), 1); m.write_u32(0x01069088, 1); m.write_u32(0x2000016c, 0xffffffef); assert_eq!(short4_00bc8770(&m, 0x20000000), 0); }

    #[test] fn t_short4_00bc8790() { let mut m = Short4RowMemory::new(); m.write_u32(0x0106908c, 1); m.write_u32(0x2000016c, 0x00000020); assert_eq!(short4_00bc8790(&m, 0x20000000), 1); m.write_u32(0x0106908c, 0); assert_eq!(short4_00bc8790(&m, 0x20000000), 0); m.write_u32(0x0106908c, 2); assert_eq!(short4_00bc8790(&m, 0x20000000), 1); m.write_u32(0x0106908c, 1); m.write_u32(0x2000016c, 0xffffffdf); assert_eq!(short4_00bc8790(&m, 0x20000000), 0); }

    #[test] fn t_short4_00bd7880() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_00bd7880(&m, 0x20000000), 0); m.write_u32(0x20000008, 0x5a3ce187); assert_eq!(short4_00bd7880(&m, 0x20000000), 1); }

    #[test] fn t_short4_00bd7c40() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000010, 0xa5c31234); assert_eq!(short4_00bd7c40(&m, 0x20000000), 1); m.write_u32(0x20000010, 0x5a3ce187); assert_eq!(short4_00bd7c40(&m, 0x20000000), 0); }

    #[test] fn t_short4_00bd7c50() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000010, 0xa5c31234); assert_eq!(short4_00bd7c50(&m, 0x20000000), 0); m.write_u32(0x20000010, 0x5a3ce187); assert_eq!(short4_00bd7c50(&m, 0x20000000), 1); }

    #[test] fn t_short4_00bd7c60() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000010, 0xa5c31234); assert_eq!(short4_00bd7c60(&m, 0x20000000), 0); m.write_u32(0x20000010, 0x5a3ce187); assert_eq!(short4_00bd7c60(&m, 0x20000000), 0); }

    #[test] fn t_short4_00756610() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000118, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000018, 0xa5c31234); assert_eq!(short4_00756610(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_00756610(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_007650b0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000060, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000028, 0xa5c31234); assert_eq!(short4_007650b0(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_007650b0(&m, 0x20000000), 0xffffffff); }

    #[test] fn t_short4_007706a0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000918, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000010, 0xa5c31234); assert_eq!(short4_007706a0(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_007706a0(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_0082f100() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000024, 0x30000000); m.write_u32(0x3000000c, 0x11223344); assert_eq!(short4_0082f100(&m, 0x20000000), 0x11223344); let mut m = Short4RowMemory::new(); m.write_u32(0x20000038, 0x30000000); m.write_u32(0x30000064, 0x38000000); m.write_u32(0x38000000, 0x55667788); assert_eq!(short4_0082f100(&m, 0x20000000), 0x55667788); let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000054, 0x38000000); m.write_u32(0x38000000, 0x99aabbcc); assert_eq!(short4_0082f100(&m, 0x20000000), 0x99aabbcc); let m = Short4RowMemory::new(); assert_eq!(short4_0082f100(&m, 0x20000000), 0); }

    #[test] fn t_short4_0082f130() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000024, 0x30000000); m.write_u32(0x30000010, 0x11223344); assert_eq!(short4_0082f130(&m, 0x20000000), 0x11223344); let mut m = Short4RowMemory::new(); m.write_u32(0x20000038, 0x30000000); m.write_u32(0x30000068, 0x38000000); m.write_u32(0x38000000, 0x55667788); assert_eq!(short4_0082f130(&m, 0x20000000), 0x55667788); let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000058, 0x38000000); m.write_u32(0x38000000, 0x99aabbcc); assert_eq!(short4_0082f130(&m, 0x20000000), 0x99aabbcc); let m = Short4RowMemory::new(); assert_eq!(short4_0082f130(&m, 0x20000000), 0); }

    #[test] fn t_short4_00b35590() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000084, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000008, 0xa5c31234); assert_eq!(short4_00b35590(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_00b35590(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_00b35650() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000088, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000008, 0xa5c31234); assert_eq!(short4_00b35650(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_00b35650(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_00b35c70() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000104, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000008, 0xa5c31234); assert_eq!(short4_00b35c70(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_00b35c70(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_00423840() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000000, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x3000003c, 0xa5c31234); assert_eq!(short4_00423840(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_00423840(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_00432f50() { let mut m = Short4RowMemory::new(); m.write_u32(0x010762b4, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000194, 0xa5c31234); assert_eq!(short4_00432f50(&m), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_00432f50(&m), 0x00000000); }

    #[test] fn t_short4_005685e0() { let mut m = Short4RowMemory::new(); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000310, 0xa5c31234); assert_eq!(short4_005685e0(&m, 0x30000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_005685e0(&m, 0), 0x00000000); }

    #[test] fn t_short4_00619b50() { let mut m = Short4RowMemory::new(); m.write_u32(0x010760a4, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x3000006c, 0xa5c31234); assert_eq!(short4_00619b50(&m), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_00619b50(&m), 0x00000000); }

    #[test] fn t_short4_0063d270() { let mut m = Short4RowMemory::new(); m.write_u32(0x01076138, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000080, 0xa5c31234); assert_eq!(short4_0063d270(&m), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_0063d270(&m), 0x00000000); }

    #[test] fn t_short4_006c6fc0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000008, 0x30000000); m.write_u32(0x30000000, 0xa5c31234); assert_eq!(short4_006c6fc0(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_006c6fc0(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_006c7e70() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000020, 0x30000000); m.write_u32(0x30000000, 0xa5c31234); assert_eq!(short4_006c7e70(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_006c7e70(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_006c7ea0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000000, 0x30000000); m.write_u32(0x30000000, 0xa5c31234); assert_eq!(short4_006c7ea0(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_006c7ea0(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_006e24c0() { let mut m = Short4RowMemory::new(); m.write_u32(0x0107a0d4, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000010, 0xa5c31234); assert_eq!(short4_006e24c0(&m), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_006e24c0(&m), 0x00000000); }

    #[test] fn t_short4_006f55f0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000060, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x3000000c, 0xa5c31234); assert_eq!(short4_006f55f0(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_006f55f0(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_00728c30() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000038, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x30000008, 0xa5c31234); assert_eq!(short4_00728c30(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_00728c30(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_00731a50() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000118, 0x30000000); m.write_u32(0x30000000, 0xdeadbeef); m.write_u32(0x3000002c, 0xa5c31234); assert_eq!(short4_00731a50(&m, 0x20000000), 0xa5c31234); let mut m = Short4RowMemory::new(); m.write_u32(0x00000000, 0xdeadbeef); assert_eq!(short4_00731a50(&m, 0x20000000), 0x00000000); }

    #[test] fn t_short4_0076fed0() { let mut m = Short4RowMemory::new(); m.write_u32(0x200005e8, 0xa5c31234); m.write_u32(0x200001a0, 0x0badf00d); assert_eq!(short4_0076fed0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x200005a9, 1); assert_eq!(short4_0076fed0(&m, 0x20000000), 0x0badf00d); }

    #[test] fn t_short4_00545190() { let mut m = Short4RowMemory::new(); m.write_u8(0x2000007c, 0); m.write_u32(0x2000006c, 0xa5c31234); assert_eq!(short4_00545190(&m, 0x20000000), 0xa5c31234); m.write_u8(0x2000007c, 1); assert_eq!(short4_00545190(&m, 0x20000000), 0); }

    #[test] fn t_short4_005451a0() { let mut m = Short4RowMemory::new(); m.write_u8(0x2000007c, 2); m.write_u32(0x2000006c, 0xa5c31234); assert_eq!(short4_005451a0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x2000007c, 3); assert_eq!(short4_005451a0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005451b0() { let mut m = Short4RowMemory::new(); m.write_u8(0x2000007c, 1); m.write_u32(0x2000006c, 0xa5c31234); assert_eq!(short4_005451b0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x2000007c, 2); assert_eq!(short4_005451b0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005451c0() { let mut m = Short4RowMemory::new(); m.write_u8(0x2000007c, 3); m.write_u32(0x2000006c, 0xa5c31234); assert_eq!(short4_005451c0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x2000007c, 4); assert_eq!(short4_005451c0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005451d0() { let mut m = Short4RowMemory::new(); m.write_u8(0x2000007c, 3); m.write_u32(0x20000070, 0xa5c31234); assert_eq!(short4_005451d0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x2000007c, 4); assert_eq!(short4_005451d0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a50b0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000020, 16); m.write_u32(0x20000028, 0xa5c31234); assert_eq!(short4_005a50b0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000020, 17); assert_eq!(short4_005a50b0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a50c0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000020, 13); m.write_u32(0x20000028, 0xa5c31234); assert_eq!(short4_005a50c0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000020, 14); assert_eq!(short4_005a50c0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a50d0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000020, 1); m.write_u32(0x20000028, 0xa5c31234); assert_eq!(short4_005a50d0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000020, 2); assert_eq!(short4_005a50d0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a50e0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000020, 14); m.write_u32(0x20000028, 0xa5c31234); assert_eq!(short4_005a50e0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000020, 15); assert_eq!(short4_005a50e0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005a50f0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000020, 2); m.write_u32(0x20000028, 0xa5c31234); assert_eq!(short4_005a50f0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000020, 3); assert_eq!(short4_005a50f0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005acd80() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000000, 0); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_005acd80(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000000, 1); assert_eq!(short4_005acd80(&m, 0x20000000), 0); }

    #[test] fn t_short4_005acda0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000000, 1); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_005acda0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000000, 2); assert_eq!(short4_005acda0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005acdc0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000000, 4); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_005acdc0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000000, 5); assert_eq!(short4_005acdc0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005acdd0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000000, 5); m.write_u32(0x20000008, 0xa5c31234); assert_eq!(short4_005acdd0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000000, 6); assert_eq!(short4_005acdd0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005ad6c0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000000, 0); m.write_u32(0x20000004, 0xa5c31234); assert_eq!(short4_005ad6c0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000000, 1); assert_eq!(short4_005ad6c0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005ad6d0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000000, 1); m.write_u32(0x20000004, 0xa5c31234); assert_eq!(short4_005ad6d0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000000, 2); assert_eq!(short4_005ad6d0(&m, 0x20000000), 0); }

    #[test] fn t_short4_005ad6e0() { let mut m = Short4RowMemory::new(); m.write_u8(0x20000000, 2); m.write_u32(0x20000004, 0xa5c31234); assert_eq!(short4_005ad6e0(&m, 0x20000000), 0xa5c31234); m.write_u8(0x20000000, 3); assert_eq!(short4_005ad6e0(&m, 0x20000000), 0); }

    #[test] fn t_short4_00641f80() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000010c, 0x11111111); m.write_u32(0x20000110, 0x22222222); short4_00641f80(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x20000110), 0xa5c31234); assert_eq!(m.read_u32(0x2000010c), 0x11111111); short4_00641f80(&mut m, 0x20000000, 7, 0x0badf00d); assert_eq!(m.read_u32(0x20000128), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000012c, 0x33333333); short4_00641f80(&mut m, 0x20000000, 8, 0xa5c31234); assert_eq!(m.read_u32(0x2000012c), 0x33333333); short4_00641f80(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x2000012c), 0x33333333); }

    #[test] fn t_short4_006538f0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_006538f0(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_006538f0(&mut m, 0x20000000, 13, 0x0badf00d); assert_eq!(m.read_u32(0x2000005c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000060, 0x33333333); short4_006538f0(&mut m, 0x20000000, 14, 0xa5c31234); assert_eq!(m.read_u32(0x20000060), 0x33333333); short4_006538f0(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000060), 0x33333333); }

    #[test] fn t_short4_00656b60() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000002c, 0x11111111); m.write_u32(0x20000030, 0x22222222); short4_00656b60(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x20000030), 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0x11111111); short4_00656b60(&mut m, 0x20000000, 8, 0x0badf00d); assert_eq!(m.read_u32(0x2000004c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000050, 0x33333333); short4_00656b60(&mut m, 0x20000000, 9, 0xa5c31234); assert_eq!(m.read_u32(0x20000050), 0x33333333); short4_00656b60(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000050), 0x33333333); }

    #[test] fn t_short4_0065a150() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000002c, 0x11111111); m.write_u32(0x20000030, 0x22222222); short4_0065a150(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x20000030), 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0x11111111); short4_0065a150(&mut m, 0x20000000, 15, 0x0badf00d); assert_eq!(m.read_u32(0x20000068), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000006c, 0x33333333); short4_0065a150(&mut m, 0x20000000, 16, 0xa5c31234); assert_eq!(m.read_u32(0x2000006c), 0x33333333); short4_0065a150(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x2000006c), 0x33333333); }

    #[test] fn t_short4_00666c80() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_00666c80(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_00666c80(&mut m, 0x20000000, 17, 0x0badf00d); assert_eq!(m.read_u32(0x2000006c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000070, 0x33333333); short4_00666c80(&mut m, 0x20000000, 18, 0xa5c31234); assert_eq!(m.read_u32(0x20000070), 0x33333333); short4_00666c80(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000070), 0x33333333); }

    #[test] fn t_short4_00668b90() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_00668b90(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_00668b90(&mut m, 0x20000000, 4, 0x0badf00d); assert_eq!(m.read_u32(0x20000038), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x33333333); short4_00668b90(&mut m, 0x20000000, 5, 0xa5c31234); assert_eq!(m.read_u32(0x2000003c), 0x33333333); short4_00668b90(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x2000003c), 0x33333333); }

    #[test] fn t_short4_0066cdf0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000078, 0x11111111); m.write_u32(0x2000007c, 0x22222222); short4_0066cdf0(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000007c), 0xa5c31234); assert_eq!(m.read_u32(0x20000078), 0x11111111); short4_0066cdf0(&mut m, 0x20000000, 5, 0x0badf00d); assert_eq!(m.read_u32(0x2000008c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000090, 0x33333333); short4_0066cdf0(&mut m, 0x20000000, 6, 0xa5c31234); assert_eq!(m.read_u32(0x20000090), 0x33333333); short4_0066cdf0(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000090), 0x33333333); }

    #[test] fn t_short4_00672980() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_00672980(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_00672980(&mut m, 0x20000000, 12, 0x0badf00d); assert_eq!(m.read_u32(0x20000058), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000005c, 0x33333333); short4_00672980(&mut m, 0x20000000, 13, 0xa5c31234); assert_eq!(m.read_u32(0x2000005c), 0x33333333); short4_00672980(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x2000005c), 0x33333333); }

    #[test] fn t_short4_006743b0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_006743b0(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_006743b0(&mut m, 0x20000000, 15, 0x0badf00d); assert_eq!(m.read_u32(0x20000064), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000068, 0x33333333); short4_006743b0(&mut m, 0x20000000, 16, 0xa5c31234); assert_eq!(m.read_u32(0x20000068), 0x33333333); short4_006743b0(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000068), 0x33333333); }

    #[test] fn t_short4_006744e0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_006744e0(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_006744e0(&mut m, 0x20000000, 5, 0x0badf00d); assert_eq!(m.read_u32(0x2000003c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000040, 0x33333333); short4_006744e0(&mut m, 0x20000000, 6, 0xa5c31234); assert_eq!(m.read_u32(0x20000040), 0x33333333); short4_006744e0(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000040), 0x33333333); }

    #[test] fn t_short4_0067f5a0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_0067f5a0(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_0067f5a0(&mut m, 0x20000000, 20, 0x0badf00d); assert_eq!(m.read_u32(0x20000078), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000007c, 0x33333333); short4_0067f5a0(&mut m, 0x20000000, 21, 0xa5c31234); assert_eq!(m.read_u32(0x2000007c), 0x33333333); short4_0067f5a0(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x2000007c), 0x33333333); }

    #[test] fn t_short4_0062ddd0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_0062ddd0(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_0062ddd0(&mut m, 0x20000000, 2, 0x0badf00d); assert_eq!(m.read_u32(0x20000030), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000034, 0x33333333); short4_0062ddd0(&mut m, 0x20000000, 3, 0xa5c31234); assert_eq!(m.read_u32(0x20000034), 0x33333333); short4_0062ddd0(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000034), 0x33333333); }

    #[test] fn t_short4_00630c90() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_00630c90(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_00630c90(&mut m, 0x20000000, 7, 0x0badf00d); assert_eq!(m.read_u32(0x20000044), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000048, 0x33333333); short4_00630c90(&mut m, 0x20000000, 8, 0xa5c31234); assert_eq!(m.read_u32(0x20000048), 0x33333333); short4_00630c90(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000048), 0x33333333); }

    #[test] fn t_short4_006312b0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000074, 0x11111111); m.write_u32(0x20000078, 0x22222222); short4_006312b0(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x20000078), 0xa5c31234); assert_eq!(m.read_u32(0x20000074), 0x11111111); short4_006312b0(&mut m, 0x20000000, 45, 0x0badf00d); assert_eq!(m.read_u32(0x20000128), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000012c, 0x33333333); short4_006312b0(&mut m, 0x20000000, 46, 0xa5c31234); assert_eq!(m.read_u32(0x2000012c), 0x33333333); short4_006312b0(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x2000012c), 0x33333333); }

    #[test] fn t_short4_00633e90() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000028, 0x11111111); m.write_u32(0x2000002c, 0x22222222); short4_00633e90(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0xa5c31234); assert_eq!(m.read_u32(0x20000028), 0x11111111); short4_00633e90(&mut m, 0x20000000, 16, 0x0badf00d); assert_eq!(m.read_u32(0x20000068), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000006c, 0x33333333); short4_00633e90(&mut m, 0x20000000, 17, 0xa5c31234); assert_eq!(m.read_u32(0x2000006c), 0x33333333); short4_00633e90(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x2000006c), 0x33333333); }

    #[test] fn t_short4_00636510() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000002c, 0x11111111); m.write_u32(0x20000030, 0x22222222); short4_00636510(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x20000030), 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0x11111111); short4_00636510(&mut m, 0x20000000, 6, 0x0badf00d); assert_eq!(m.read_u32(0x20000044), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000048, 0x33333333); short4_00636510(&mut m, 0x20000000, 7, 0xa5c31234); assert_eq!(m.read_u32(0x20000048), 0x33333333); short4_00636510(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000048), 0x33333333); }

    #[test] fn t_short4_0063e330() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000030, 0x11111111); m.write_u32(0x20000034, 0x22222222); short4_0063e330(&mut m, 0x20000000, 1, 0xa5c31234); assert_eq!(m.read_u32(0x20000034), 0xa5c31234); assert_eq!(m.read_u32(0x20000030), 0x11111111); short4_0063e330(&mut m, 0x20000000, 3, 0x0badf00d); assert_eq!(m.read_u32(0x2000003c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000040, 0x33333333); short4_0063e330(&mut m, 0x20000000, 4, 0xa5c31234); assert_eq!(m.read_u32(0x20000040), 0x33333333); short4_0063e330(&mut m, 0x20000000, 0xffffffff, 0xa5c31234); assert_eq!(m.read_u32(0x20000040), 0x33333333); }

    #[test] fn t_short4_00b466f0() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000002c, 0x30000000); m.write_u32(0x30000040, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00b466f0(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x30000040, 0x3fc00000); short4_00b466f0(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00b46b60() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000002c, 0x30000000); m.write_u32(0x300000e0, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00b46b60(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x300000e0, 0x3fc00000); short4_00b46b60(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_008d0620() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000002c, 0x30000000); m.write_u32(0x3000003c, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_008d0620(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x3000003c, 0x3fc00000); short4_008d0620(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00aca300() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x3000001c, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00aca300(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x3000001c, 0x3fc00000); short4_00aca300(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00aca410() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000018, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00aca410(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x30000018, 0x3fc00000); short4_00aca410(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00aca510() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000024, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00aca510(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x30000024, 0x3fc00000); short4_00aca510(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00aca610() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000020, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00aca610(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x30000020, 0x3fc00000); short4_00aca610(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00acad20() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x3000002c, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00acad20(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x3000002c, 0x3fc00000); short4_00acad20(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00acba00() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000028, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00acba00(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x30000028, 0x3fc00000); short4_00acba00(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00acbb50() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000048, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00acbb50(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x30000048, 0x3fc00000); short4_00acbb50(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00acbc70() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000040, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00acbc70(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x30000040, 0x3fc00000); short4_00acbc70(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00acf850() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000064, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00acf850(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x30000064, 0x3fc00000); short4_00acf850(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00ad0a80() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x3000005c, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00ad0a80(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x3000005c, 0x3fc00000); short4_00ad0a80(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00ad0c30() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000003c, 0x30000000); m.write_u32(0x30000058, 0xc1480000); m.write_u32(0x38000000, 0x11111111); short4_00ad0c30(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0xc1480000); m.write_u32(0x30000058, 0x3fc00000); short4_00ad0c30(&mut m, 0x20000000, 0x38000000); assert_eq!(m.read_u32(0x38000000), 0x3fc00000); }

    #[test] fn t_short4_00422820() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000000c, 0xa5c31234); m.write_u32(0x20000014, 0x0badf00d); short4_00422820(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x2000000c), 0xa5c31235); assert_eq!(m.read_u32(0x20000014), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000000c, 0xa5c31235); short4_00422820(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x2000000c), 0xa5c31234); }

    #[test] fn t_short4_00422850() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000000c, 0xa5c31234); m.write_u32(0x20000014, 0x0badf00d); short4_00422850(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x2000000c), 0xa5c31236); assert_eq!(m.read_u32(0x20000014), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000000c, 0xa5c31236); short4_00422850(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x2000000c), 0xa5c31234); }

    #[test] fn t_short4_004229d0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000018, 0xa5c31234); m.write_u32(0x20000020, 0x0badf00d); short4_004229d0(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x20000018), 0xa5c31235); assert_eq!(m.read_u32(0x20000020), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000018, 0xa5c31235); short4_004229d0(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x20000018), 0xa5c31234); }

    #[test] fn t_short4_004229f0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000018, 0xa5c31034); m.write_u32(0x20000020, 0x0badf00d); short4_004229f0(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x20000018), 0xa5c31234); assert_eq!(m.read_u32(0x20000020), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000018, 0xa5c31234); short4_004229f0(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x20000018), 0xa5c31034); }

    #[test] fn t_short4_00432c90() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000030, 0xa5c31234); m.write_u32(0x20000038, 0x0badf00d); short4_00432c90(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x20000030), 0xa5c31235); assert_eq!(m.read_u32(0x20000038), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000030, 0xa5c31235); short4_00432c90(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x20000030), 0xa5c31234); }

    #[test] fn t_short4_004b7c40() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000084, 0xa5c31234); m.write_u32(0x2000008c, 0x0badf00d); short4_004b7c40(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x20000084), 0xa5c3123c); assert_eq!(m.read_u32(0x2000008c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000084, 0xa5c3123c); short4_004b7c40(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x20000084), 0xa5c31234); }

    #[test] fn t_short4_004d3320() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000024, 0xa5c31234); m.write_u32(0x2000002c, 0x0badf00d); short4_004d3320(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x20000024), 0xa5c31235); assert_eq!(m.read_u32(0x2000002c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000024, 0xa5c31235); short4_004d3320(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x20000024), 0xa5c31234); }

    #[test] fn t_short4_004d3b40() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000024, 0xa5c31224); m.write_u32(0x2000002c, 0x0badf00d); short4_004d3b40(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x20000024), 0xa5c31234); assert_eq!(m.read_u32(0x2000002c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000024, 0xa5c31234); short4_004d3b40(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x20000024), 0xa5c31224); }

    #[test] fn t_short4_00501140() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000004c, 0xa5c31234); m.write_u32(0x20000054, 0x0badf00d); short4_00501140(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x2000004c), 0xa5c3123c); assert_eq!(m.read_u32(0x20000054), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000004c, 0xa5c3123c); short4_00501140(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x2000004c), 0xa5c31234); }

    #[test] fn t_short4_005a3b30() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); m.write_u32(0x20000024, 0x0badf00d); short4_005a3b30(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x2000001c), 0xa5d31234); assert_eq!(m.read_u32(0x20000024), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5d31234); short4_005a3b30(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x2000001c), 0xa5c31234); }

    #[test] fn t_short4_005a4a00() { let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c31234); m.write_u32(0x20000024, 0x0badf00d); short4_005a4a00(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x2000001c), 0xa5c35234); assert_eq!(m.read_u32(0x20000024), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x2000001c, 0xa5c35234); short4_005a4a00(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x2000001c), 0xa5c31234); }

    #[test] fn t_short4_006a8f80() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000294, 0xa5c31234); m.write_u32(0x2000029c, 0x0badf00d); short4_006a8f80(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x20000294), 0xa5d31234); assert_eq!(m.read_u32(0x2000029c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000294, 0xa5d31234); short4_006a8f80(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x20000294), 0xa5c31234); }

    #[test] fn t_short4_006fa6a0() { let mut m = Short4RowMemory::new(); m.write_u32(0x20000294, 0xa5c31234); m.write_u32(0x2000029c, 0x0badf00d); short4_006fa6a0(&mut m, 0x20000000, true); assert_eq!(m.read_u32(0x20000294), 0xa5c71234); assert_eq!(m.read_u32(0x2000029c), 0x0badf00d); let mut m = Short4RowMemory::new(); m.write_u32(0x20000294, 0xa5c71234); short4_006fa6a0(&mut m, 0x20000000, false); assert_eq!(m.read_u32(0x20000294), 0xa5c31234); }

    #[test] fn short4_ignored_stack_args_match_ret_n() { assert_eq!(vec![(SHORT4_00422820_IGNORED_STACK_ARGS, SHORT4_00422820_IGNORED_STACK_ARG_BYTES), (SHORT4_00422850_IGNORED_STACK_ARGS, SHORT4_00422850_IGNORED_STACK_ARG_BYTES), (SHORT4_004229D0_IGNORED_STACK_ARGS, SHORT4_004229D0_IGNORED_STACK_ARG_BYTES), (SHORT4_004229F0_IGNORED_STACK_ARGS, SHORT4_004229F0_IGNORED_STACK_ARG_BYTES), (SHORT4_00432C90_IGNORED_STACK_ARGS, SHORT4_00432C90_IGNORED_STACK_ARG_BYTES), (SHORT4_004B7C40_IGNORED_STACK_ARGS, SHORT4_004B7C40_IGNORED_STACK_ARG_BYTES), (SHORT4_004D3320_IGNORED_STACK_ARGS, SHORT4_004D3320_IGNORED_STACK_ARG_BYTES), (SHORT4_004D3B40_IGNORED_STACK_ARGS, SHORT4_004D3B40_IGNORED_STACK_ARG_BYTES), (SHORT4_00501140_IGNORED_STACK_ARGS, SHORT4_00501140_IGNORED_STACK_ARG_BYTES), (SHORT4_005A3B30_IGNORED_STACK_ARGS, SHORT4_005A3B30_IGNORED_STACK_ARG_BYTES), (SHORT4_005A4A00_IGNORED_STACK_ARGS, SHORT4_005A4A00_IGNORED_STACK_ARG_BYTES), (SHORT4_0062DDD0_IGNORED_STACK_ARGS, SHORT4_0062DDD0_IGNORED_STACK_ARG_BYTES), (SHORT4_00630C90_IGNORED_STACK_ARGS, SHORT4_00630C90_IGNORED_STACK_ARG_BYTES), (SHORT4_006312B0_IGNORED_STACK_ARGS, SHORT4_006312B0_IGNORED_STACK_ARG_BYTES), (SHORT4_00633E90_IGNORED_STACK_ARGS, SHORT4_00633E90_IGNORED_STACK_ARG_BYTES), (SHORT4_00636510_IGNORED_STACK_ARGS, SHORT4_00636510_IGNORED_STACK_ARG_BYTES), (SHORT4_0063E330_IGNORED_STACK_ARGS, SHORT4_0063E330_IGNORED_STACK_ARG_BYTES), (SHORT4_00641F80_IGNORED_STACK_ARGS, SHORT4_00641F80_IGNORED_STACK_ARG_BYTES), (SHORT4_006538F0_IGNORED_STACK_ARGS, SHORT4_006538F0_IGNORED_STACK_ARG_BYTES), (SHORT4_00656B60_IGNORED_STACK_ARGS, SHORT4_00656B60_IGNORED_STACK_ARG_BYTES), (SHORT4_0065A150_IGNORED_STACK_ARGS, SHORT4_0065A150_IGNORED_STACK_ARG_BYTES), (SHORT4_00666C80_IGNORED_STACK_ARGS, SHORT4_00666C80_IGNORED_STACK_ARG_BYTES), (SHORT4_00668B90_IGNORED_STACK_ARGS, SHORT4_00668B90_IGNORED_STACK_ARG_BYTES), (SHORT4_0066CDF0_IGNORED_STACK_ARGS, SHORT4_0066CDF0_IGNORED_STACK_ARG_BYTES), (SHORT4_00672980_IGNORED_STACK_ARGS, SHORT4_00672980_IGNORED_STACK_ARG_BYTES), (SHORT4_006743B0_IGNORED_STACK_ARGS, SHORT4_006743B0_IGNORED_STACK_ARG_BYTES), (SHORT4_006744E0_IGNORED_STACK_ARGS, SHORT4_006744E0_IGNORED_STACK_ARG_BYTES), (SHORT4_0067F5A0_IGNORED_STACK_ARGS, SHORT4_0067F5A0_IGNORED_STACK_ARG_BYTES), (SHORT4_006A8F80_IGNORED_STACK_ARGS, SHORT4_006A8F80_IGNORED_STACK_ARG_BYTES), (SHORT4_006F5F50_IGNORED_STACK_ARGS, SHORT4_006F5F50_IGNORED_STACK_ARG_BYTES), (SHORT4_006FA6A0_IGNORED_STACK_ARGS, SHORT4_006FA6A0_IGNORED_STACK_ARG_BYTES), (SHORT4_008D0620_IGNORED_STACK_ARGS, SHORT4_008D0620_IGNORED_STACK_ARG_BYTES), (SHORT4_00984190_IGNORED_STACK_ARGS, SHORT4_00984190_IGNORED_STACK_ARG_BYTES), (SHORT4_00ACA300_IGNORED_STACK_ARGS, SHORT4_00ACA300_IGNORED_STACK_ARG_BYTES), (SHORT4_00ACA410_IGNORED_STACK_ARGS, SHORT4_00ACA410_IGNORED_STACK_ARG_BYTES), (SHORT4_00ACA510_IGNORED_STACK_ARGS, SHORT4_00ACA510_IGNORED_STACK_ARG_BYTES), (SHORT4_00ACA610_IGNORED_STACK_ARGS, SHORT4_00ACA610_IGNORED_STACK_ARG_BYTES), (SHORT4_00ACAD20_IGNORED_STACK_ARGS, SHORT4_00ACAD20_IGNORED_STACK_ARG_BYTES), (SHORT4_00ACBA00_IGNORED_STACK_ARGS, SHORT4_00ACBA00_IGNORED_STACK_ARG_BYTES), (SHORT4_00ACBB50_IGNORED_STACK_ARGS, SHORT4_00ACBB50_IGNORED_STACK_ARG_BYTES), (SHORT4_00ACBC70_IGNORED_STACK_ARGS, SHORT4_00ACBC70_IGNORED_STACK_ARG_BYTES), (SHORT4_00ACF850_IGNORED_STACK_ARGS, SHORT4_00ACF850_IGNORED_STACK_ARG_BYTES), (SHORT4_00AD0A80_IGNORED_STACK_ARGS, SHORT4_00AD0A80_IGNORED_STACK_ARG_BYTES), (SHORT4_00AD0C30_IGNORED_STACK_ARGS, SHORT4_00AD0C30_IGNORED_STACK_ARG_BYTES), (SHORT4_00B466F0_IGNORED_STACK_ARGS, SHORT4_00B466F0_IGNORED_STACK_ARG_BYTES), (SHORT4_00B46B60_IGNORED_STACK_ARGS, SHORT4_00B46B60_IGNORED_STACK_ARG_BYTES)], vec![(0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 8), (0, 4), (0, 4), (0, 4), (0, 4), (1, 12), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4), (0, 4)]); }
}
