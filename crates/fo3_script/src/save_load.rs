// Save/load serialization traces (Event var block write, Script var block
// read, TLS reset).

/// VA 00516580: TLS context reset.
pub struct Tls516580 {
    pub context: usize,
    pub index: u32,
    pub owner: usize,
}
pub fn reset_00516580(tls: &mut Tls516580) {
    tls.context = 0;
    tls.index = 0xffffffff;
    tls.owner = 0;
}

/// Byte sink modelling the save writer. Two canon write entry points
/// (006db460 / 006defa0) both append to the same stream; positions are
/// byte offsets, and count/size fields are patched back in place.
pub struct SaveSink {
    pub buf: Vec<u8>,
}
impl SaveSink {
    pub fn new() -> Self {
        SaveSink { buf: Vec::new() }
    }
    pub fn cur(&self) -> usize {
        self.buf.len()
    }
    pub fn write_a(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }
    pub fn write_b(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }
    pub fn patch_u16(&mut self, pos: usize, value: u16) {
        self.buf[pos..pos + 2].copy_from_slice(&value.to_le_bytes());
    }
}

/// VA 00516af0: Event::save variable block.
/// vars: linked-list items, None = null item (skipped by the value test
/// only via the null check in canon: `var && var->value != 0.0`).
/// script_ref_ids: None = no script; otherwise the ref id list searched
/// in order (order matters only for the found flag).
/// form88: (form id, name, flag bytes) for the debug-size log.
pub fn save_00516af0(
    sink: &mut SaveSink,
    debug_mode: bool,
    verbose_flag: bool,
    vars: &[Option<(u32, f64)>],
    script_ref_ids: Option<&[u32]>,
    extra: Option<&[u8; 8]>,
    form88: Option<(u32, String, u32)>,
    log: &mut Vec<String>,
) {
    let mut block_size: u16 = 0;
    let mut debug_start = sink.cur();
    let mut size_pos = 0usize;
    debug_start = sink.cur();
    if verbose_flag {
        debug_start = sink.cur();
    }
    if debug_mode {
        let tag: u32 = 0x424C4F4B; // 'BLOK'
        sink.write_a(&tag.to_le_bytes());
        size_pos = sink.cur();
        sink.write_a(&block_size.to_le_bytes());
    }
    let mut count: u32 = 0;
    let count_pos = sink.cur();
    sink.write_a(&(count as u16).to_le_bytes());
    for var in vars {
        if let Some((id, value)) = var {
            if *value != 0.0 {
                let mut found = false;
                if let Some(refs) = script_ref_ids {
                    for r in refs {
                        if *r == *id {
                            found = true;
                            break;
                        }
                    }
                }
                if found {
                    let vbits = (value.to_bits() & 0xffff_ffff) as u32;
                    let flagged = id | 0x80000000;
                    sink.write_a(&flagged.to_le_bytes());
                    sink.write_b(&vbits.to_le_bytes());
                } else {
                    sink.write_a(&id.to_le_bytes());
                    sink.write_a(&value.to_le_bytes());
                }
                count += 1;
            }
        }
    }
    sink.patch_u16(count_pos, count as u16);
    let has_extra = extra.is_some();
    sink.write_a(&[has_extra as u8]);
    if let Some(e) = extra {
        sink.write_a(e);
    }
    if verbose_flag {
        let end = sink.cur();
        if let Some((form_id, name, flags)) = &form88 {
            log.push(format!(
                "00516af0 size={} form={:08X} name={} flags={:08X} line=0x2b1",
                end - debug_start,
                form_id,
                name,
                flags
            ));
        }
    }
    if debug_mode {
        let end = sink.cur();
        if end > size_pos + 0xffff {
            log.push("00516af0 block too large line=0x2b1".to_string());
        }
        block_size = (end - size_pos) as u16;
        sink.patch_u16(size_pos, block_size);
    }
}

/// Form info seam for the load-side error logs.
pub struct FormInfo516d00 {
    pub form_id: u32,
    pub editor_id: String,
    pub version: u32,
    pub flags: u32,
}

/// Byte source modelling the load reader (006db490; the refID read in
/// canon uses a different entry point, 006dcdd0, kept as read_ref).
pub trait LoadSource {
    fn debug_mode(&self) -> bool;
    fn read(&mut self, n: usize) -> Vec<u8>;
    fn read_ref(&mut self, n: usize) -> Vec<u8>;
    fn version(&self) -> u32;
    fn buffer_position(&self) -> u32;
    fn current_form_info(&mut self) -> Option<FormInfo516d00>;
}

fn rd_u16(src: &mut dyn LoadSource) -> u16 {
    let b = src.read(2);
    u16::from_le_bytes([b[0], b[1]])
}
fn rd_u32(src: &mut dyn LoadSource) -> u32 {
    let b = src.read(4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn rd_f64(src: &mut dyn LoadSource) -> f64 {
    let b = src.read(8);
    f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

/// VA 00516d00: Script::load variable block. `set_var` records each
/// (varID, value) in canon order; `extra_out` receives the optional
/// 8-byte tail block. Version threshold is the canon char literal 'u'.
pub fn load_00516d00(
    src: &mut dyn LoadSource,
    set_var: &mut dyn FnMut(u32, f64),
    extra_out: &mut Option<[u8; 8]>,
    log: &mut Vec<String>,
) {
    let mut us_length: u16 = 0;
    let mut dw_start: u32 = 0;
    if src.debug_mode() {
        let marker = rd_u32(src);
        if marker != 0x424C4F4B {
            if let Some(info) = src.current_form_info() {
                log.push(format!(
                    "00516d00 bad marker form={:08X} editor={} version={} flags={:08X} line=695",
                    info.form_id, info.editor_id, info.version, info.flags
                ));
            } else {
                log.push(format!(
                    "00516d00 bad marker version={} line=695",
                    src.version()
                ));
            }
        }
        dw_start = src.buffer_position();
        us_length = rd_u16(src);
    }
    let us_num = rd_u16(src);
    for _ in 0..us_num {
        let mut d_value: f64 = 0.0;
        let mut var_id: u32 = 0;
        if src.version() >= 0x75 {
            var_id = rd_u32(src);
            if var_id & 0x80000000 != 0 {
                var_id &= 0x7fffffff;
                let b = src.read_ref(4);
                let ref_id = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                d_value = f64::from_bits(ref_id as u64);
            } else {
                d_value = rd_f64(src);
            }
        }
        if src.version() < 0x75 {
            var_id = rd_u32(src);
            d_value = rd_f64(src);
        }
        set_var(var_id, d_value);
    }
    let has_data = src.read(1)[0];
    if has_data != 0 {
        let b = src.read(8);
        let mut arr = [0u8; 8];
        arr.copy_from_slice(&b);
        *extra_out = Some(arr);
    }
    if src.debug_mode() {
        let dw_end = src.buffer_position();
        let expect = us_length as u32 + dw_start;
        if let Some(info) = src.current_form_info() {
            if dw_end > expect {
                log.push(format!(
                    "00516d00 overrun {} form={:08X} editor={} version={} flags={:08X} line=742",
                    dw_end - expect,
                    info.form_id,
                    info.editor_id,
                    info.version,
                    info.flags
                ));
            } else if dw_end < expect {
                log.push(format!(
                    "00516d00 underrun {} form={:08X} editor={} version={} flags={:08X} line=742",
                    expect - dw_end,
                    info.form_id,
                    info.editor_id,
                    info.version,
                    info.flags
                ));
            }
        } else {
            if dw_end > expect {
                log.push(format!(
                    "00516d00 overrun {} version={} line=742",
                    dw_end - expect,
                    src.version()
                ));
            } else if dw_end < expect {
                log.push(format!(
                    "00516d00 underrun {} version={} line=742",
                    expect - dw_end,
                    src.version()
                ));
            }
        }
    }
}
