// ---- 0x005a6f80: save-object load -------------------------------------------
// Trace: when the manager rejects this id, only flag merging happens:
// buffer sign bit -> flags 0x8000, buffer flag30 -> flags 0x10000, return.
// Otherwise: read the 12-byte flag block, read a 1-byte mask, conditionally
// create+load part A (bit 0), part B (bit 1), run the loader (bit 2), then
// read the 4-byte field at +0x18.
pub trait LoadSeams {
    fn manager_accepts(&mut self, id: i32) -> bool;
    fn buffer_flags(&mut self) -> u32;
    fn buffer_flag30(&mut self) -> bool;
    fn read_flag_block(&mut self) -> [u8; 12];
    fn read_u8(&mut self) -> u8;
    fn read_u32(&mut self) -> u32;
    fn make_part_a(&mut self) -> usize;
    fn load_part_a(&mut self, part: usize);
    fn make_part_b(&mut self) -> usize;
    fn load_part_b(&mut self, part: usize);
    fn loader_load(&mut self);
}

pub struct SaveObject {
    pub id: i32, // +0x0C
    pub flags: u32,
    // canon reads 12 bytes starting at &flags; the full block is kept here
    pub flag_block: [u8; 12],
    pub part_a: usize,
    pub part_b: usize,
    pub field18: u32, // +0x18
}

// 0x005a6f80
pub fn save_object_load<S: LoadSeams>(obj: &mut SaveObject, seams: &mut S) {
    let id = obj.id;
    if !seams.manager_accepts(id) {
        if seams.buffer_flags() & 0x8000_0000 != 0 {
            obj.flags |= 0x8000;
        }
        if seams.buffer_flag30() {
            obj.flags |= 0x10000;
        }
        return;
    }
    let block = seams.read_flag_block();
    obj.flag_block = block;
    obj.flags = u32::from_le_bytes([block[0], block[1], block[2], block[3]]);
    let mask = seams.read_u8();
    if mask & 1 != 0 {
        obj.part_a = seams.make_part_a();
        let p = obj.part_a;
        seams.load_part_a(p);
    }
    if mask & 2 != 0 {
        obj.part_b = seams.make_part_b();
        let p = obj.part_b;
        seams.load_part_b(p);
    }
    if mask & 4 != 0 {
        seams.loader_load();
    }
    obj.field18 = seams.read_u32();
}

