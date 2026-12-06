// Chunked-record load traces (ESM-style subrecord loops).

/// Shared chunk-file seam.
pub trait ChunkFile {
    fn begin(&mut self); // 0x00448cc0
    fn type_id(&mut self) -> u32; // 0x00448cc0 return (00509150)
    fn next_chunk(&mut self) -> u32; // 0x004487d0
    fn chunk_size(&self) -> usize;
    fn read_bytes(&mut self, out: &mut [u8], limit: usize); // 0x00447d60
    fn read_u32(&mut self) -> u32; // 0x00448800
    fn advance(&mut self) -> bool; // 0x00447020
    fn swapped(&self) -> bool;
    fn endian_flag(&self) -> bool;
    fn version(&self) -> u32;
    fn file_name(&self) -> String;
}

fn read_text(file: &mut dyn ChunkFile, limit: usize) -> String {
    let n = file.chunk_size();
    let mut buf = vec![0u8; n];
    file.read_bytes(&mut buf, limit);
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

/// VA 0050d410: sub-record load with optional byte swap. Field word
/// indices are offset/4; the canon swap order is 00,04,08,0C,18,10,14,20
/// (offset 0x1C is read but never swapped).
pub fn load_0050d410(fields: &mut [u32; 9], read: &mut dyn FnMut(&mut [u8], usize), swapped: bool) {
    let mut raw = [0u8; 0x24];
    read(&mut raw, 0x24);
    for i in 0..9 {
        fields[i] = u32::from_le_bytes([raw[i * 4], raw[i * 4 + 1], raw[i * 4 + 2], raw[i * 4 + 3]]);
    }
    if swapped {
        for idx in [0usize, 1, 2, 3, 6, 4, 5, 8] {
            fields[idx] = fields[idx].swap_bytes();
        }
    }
}

/// VA 0050a580: image-settings subrecord dispatch.
pub fn load_0050a580(
    chunk_id: u32,
    read: &mut dyn FnMut(&mut [u8]),
    swapped: bool,
    image_parameters: &mut [u8; 300],
    apply: &mut dyn FnMut(u32, u32, u32),
) {
    match chunk_id {
        0x46504d49 => {
            read(image_parameters);
        }
        0x53504d49 => {
            let mut raw = [0u8; 12];
            read(&mut raw);
            let mut v = [0u32; 3];
            for i in 0..3 {
                v[i] = u32::from_le_bytes([raw[i * 4], raw[i * 4 + 1], raw[i * 4 + 2], raw[i * 4 + 3]]);
            }
            if swapped {
                for x in v.iter_mut() {
                    *x = x.swap_bytes();
                }
            }
            apply(v[0], v[1], v[2]);
        }
        _ => {}
    }
}

/// VA 0050b300: message record load.
pub struct MsgState {
    pub flags: u32,
    pub display_duration: u32,
}
pub trait MsgHandlers {
    fn register(&mut self); // 0x00454410
    fn set_global_flag(&mut self, v: bool); // 0x00454240
    fn set_editor_id(&mut self, text: &str);
    fn obnd(&mut self);
    fn description(&mut self);
    fn full_name(&mut self);
    fn set_icon(&mut self, form_id: u32);
    fn add_button(&mut self, text: &str) -> usize;
    fn button_conditions(&mut self, button: usize);
}
pub fn load_0050b300(file: &mut dyn ChunkFile, state: &mut MsgState, h: &mut dyn MsgHandlers) -> bool {
    file.begin();
    h.register();
    h.set_global_flag(false);
    let mut current_button: Option<usize> = None;
    loop {
        let chunk = file.next_chunk();
        if chunk == 0 {
            break;
        }
        match chunk {
            0x44494445 => {
                let text = read_text(file, 0x200);
                h.set_editor_id(&text);
            }
            0x444e424f => h.obnd(),
            0x43534544 => h.description(),
            0x4c4c5546 => h.full_name(),
            0x4d414e49 => {
                let v = file.read_u32();
                h.set_icon(v);
            }
            0x4d414e44 => {
                state.flags = file.read_u32();
            }
            0x4d414e54 => {
                state.display_duration = file.read_u32();
            }
            0x54585449 => {
                let text = read_text(file, 0);
                let b = h.add_button(&text);
                current_button = Some(b);
            }
            0x41445443 => {
                if let Some(b) = current_button {
                    h.button_conditions(b);
                }
            }
            _ => {}
        }
        if !file.advance() {
            break;
        }
    }
    true
}

/// VA 00509150 data block (bit patterns; f32 fields kept as bits).
#[derive(Default, Clone, Copy)]
pub struct Data509150 {
    pub f00: u32,
    pub i04: u32,
    pub f08: u32,
    pub f0c: u32,
    pub i10: u32,
}
#[derive(Default, Clone, Copy)]
pub struct Sub509150 {
    pub f00: u32,
    pub f04: u32,
    pub f08: u32,
    pub f0c: u32,
    pub f10: u32,
    pub f14: u32,
    pub f18: u32,
    pub b1c: u8,
    pub b1d: u8,
    pub i20: u32,
}
/// Old-format DATA payload (pre-version-0xa layout), named as in canon.
#[derive(Default, Clone, Copy)]
pub struct OldData509150 {
    pub f00: u32,
    pub f04: u32,
    pub f08: u32,
    pub b10: u8,
    pub b11: u8,
    pub f14: u32,
    pub f18: u32,
    pub f1c: u32,
    pub f20: u32,
    pub f24: u32,
    pub f28: u32,
    pub f2c: u32,
    pub i0c: u32,
    pub i30: u32,
    pub i34: u32,
}
pub struct Owner509150 {
    pub data: Data509150,
    pub sub: Sub509150,
    pub sub_record: [u32; 9],
    pub unk18: u32,
    pub unk48: u32,
    pub unk4c: u32,
    pub unk50: u32,
}
pub trait OwnerHandlers509150 {
    fn register(&mut self); // 0x00454410
    fn read_old(&mut self, old: &mut OldData509150); // 0x00454d10 old layout
    fn old_swap(&mut self, old: &mut OldData509150); // 0x00508e60
    fn read_data(&mut self, data: &mut Data509150); // 0x00454d10 new layout
    fn data_swap(&mut self, data: &mut Data509150); // 0x00508ed0
    fn set_editor_id(&mut self, text: &str); // vtable[77]
    fn obnd(&mut self); // vtable[56]
    fn lod_read(&mut self, file: &mut dyn ChunkFile); // 0x00458210 on unk18
}
pub fn load_00509150(
    file: &mut dyn ChunkFile,
    owner: &mut Owner509150,
    h: &mut dyn OwnerHandlers509150,
) -> bool {
    if file.type_id() != 0x5E {
        return false;
    }
    h.register();
    if file.endian_flag() {
        owner.data.f00 = owner.data.f00.swap_bytes();
        owner.data.i04 = owner.data.i04.swap_bytes();
        owner.data.f08 = owner.data.f08.swap_bytes();
        owner.data.f0c = owner.data.f0c.swap_bytes();
        owner.data.i10 = owner.data.i10.swap_bytes();
    }
    loop {
        let chunk = file.next_chunk();
        if chunk == 0 {
            break;
        }
        match chunk {
            0x41544144 => {
                if file.version() < 0xa {
                    let mut old = OldData509150::default();
                    h.read_old(&mut old);
                    if file.endian_flag() {
                        h.old_swap(&mut old);
                    }
                    owner.data = Data509150::default();
                    owner.data.f00 = old.f04;
                    owner.data.i04 = old.i0c;
                    owner.data.f08 = old.f28;
                    owner.data.f0c = old.f2c;
                    owner.data.i10 = old.i34;
                    owner.sub.f00 = old.f00;
                    owner.sub.f04 = old.f14;
                    owner.sub.f08 = old.f1c;
                    owner.sub.f0c = old.f20;
                    owner.sub.f10 = old.f18;
                    owner.sub.f14 = old.f24;
                    owner.sub.f18 = old.f08;
                    owner.sub.b1c = old.b11;
                    owner.sub.b1d = old.b10;
                    owner.sub.i20 = old.i30;
                } else {
                    owner.data = Data509150::default();
                    let mut d = owner.data;
                    h.read_data(&mut d);
                    owner.data = d;
                    if file.endian_flag() {
                        let mut d = owner.data;
                        h.data_swap(&mut d);
                        owner.data = d;
                    }
                }
            }
            0x314d414e => {
                owner.unk50 = file.read_u32();
            }
            0x44494445 => {
                let text = read_text(file, 0x200);
                h.set_editor_id(&text);
            }
            0x444e424f => h.obnd(),
            0x4d414e53 => {
                owner.unk4c = file.read_u32();
            }
            0x4d414e44 => {
                owner.unk48 = file.read_u32();
            }
            0x54444f44 => {
                let swapped = file.swapped();
                load_0050d410(&mut owner.sub_record, &mut |buf, _limit| {
                    file.read_bytes(buf, 0)
                }, swapped);
            }
            0x54444f4d | 0x4c444f4d => {
                h.lod_read(file);
            }
            _ => {}
        }
        if !file.advance() {
            break;
        }
    }
    true
}

/// VA 00516150: record-history load. `record` holds 3 words; history is a
/// stack of previous records (head first).
pub struct State516150 {
    pub record: Option<[u32; 3]>,
    pub history: Vec<[u32; 3]>,
    pub description: String,
}
pub trait Handlers516150 {
    fn register(&mut self); // 0x00454410
    fn set_global_flag(&mut self, v: u32); // 0x00454240(0)
    fn obnd(&mut self); // Slot0e0
    fn set_editor_id(&mut self, text: &str); // Slot134
    fn fnam_log(&mut self, file_name: &str, slot130: u32, form_id: u32);
    fn slot130(&self) -> u32;
    fn form_id(&self) -> u32;
    fn icon_load(&mut self, file: &mut dyn ChunkFile); // 0x0045bab0 on icon
}
pub fn load_00516150(
    file: &mut dyn ChunkFile,
    state: &mut State516150,
    h: &mut dyn Handlers516150,
) -> bool {
    h.register();
    h.set_global_flag(0);
    let mut code = file.next_chunk();
    while code != 0 {
        match code {
            0x444e424f => h.obnd(),
            0x44494445 => {
                let text = read_text(file, 512);
                h.set_editor_id(&text);
            }
            0x43534544 => {
                let text = read_text(file, 0);
                state.description = text;
            }
            0x4d414e46 => {
                let name = file.file_name();
                h.fnam_log(&name, h.slot130(), h.form_id());
            }
            0x4e4f4349 => {
                h.icon_load(file);
            }
            0x4d414e4c => {
                let mut raw = [0u8; 12];
                file.read_bytes(&mut raw, 12);
                let mut data = [0u32; 3];
                for i in 0..3 {
                    data[i] = u32::from_le_bytes([raw[i * 4], raw[i * 4 + 1], raw[i * 4 + 2], raw[i * 4 + 3]]);
                }
                if file.swapped() {
                    for x in data.iter_mut() {
                        *x = x.swap_bytes();
                    }
                }
                if let Some(prev) = state.record {
                    state.history.insert(0, prev);
                }
                state.record = Some(data);
            }
            _ => {}
        }
        if !file.advance() {
            break;
        }
        code = file.next_chunk();
    }
    true
}
