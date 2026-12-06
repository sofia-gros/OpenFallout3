//! Topic response loader and script cache loader.
//! Addresses (evidence): 0x00566170, 0x005669e0.

pub const TAG_TRDT: u32 = 0x5444_5254;
pub const TAG_NAM1: u32 = 0x314D_414E;
pub const TAG_SNAM: u32 = 0x4D41_4E53;
pub const TAG_LNAM: u32 = 0x4D41_4E4C;
pub const TAG_SCRO: u32 = 0x4F52_4353;
pub const TAG_SCDA: u32 = 0x4144_4353;
pub const TAG_SCHR: u32 = 0x5248_4353;
pub const TAG_SCRV: u32 = 0x5652_4353;
pub const TAG_NEXT: u32 = 0x5458_454E;
pub const TAG_SLSD: u32 = 0x4453_4C53;
pub const TAG_VRCS: u32 = 0x5256_4353;

// ---------- 0x00566170 topic response loader ----------
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Response {
    pub loaded: bool,
    pub bound: bool,
    pub text: Vec<u8>,
    pub speaker: Option<u32>,
    pub listener: Option<u32>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct ResponseList {
    pub head: u32,
    pub items: Vec<Response>,
    pub reset_count: u32,
}

pub trait ChunkReader {
    fn seek_record(&mut self) -> bool;
    fn form_byte(&mut self) -> u8;
    fn next_chunk(&mut self) -> u32;
    fn chunk_size(&self) -> u32;
    fn read_bytes(&mut self, n: u32) -> Vec<u8>;
    fn read_form_id(&mut self) -> u32;
    fn resolve_form_id(&mut self, id: u32);
    fn lookup_form(&mut self, id: u32) -> Option<(u32, u8)>; // (form id, form type)
    fn advance(&mut self) -> bool;
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum ListTarget { Out, Global }

pub struct TopicLoader {
    pub is_global_singleton: bool,
    pub record_present: bool,
}

pub fn load_topic_responses(
    loader: &TopicLoader,
    out: Option<&mut ResponseList>,
    global: &mut ResponseList,
    reader: Option<&mut dyn ChunkReader>,
) -> ListTarget {
    if loader.is_global_singleton {
        match out {
            Some(o) => {
                o.head = global.head;
                return ListTarget::Out;
            }
            None => return ListTarget::Global,
        }
    }
    let mut out_is_none = out.is_none();
    if out_is_none {
        global.reset_count += 1; // global becomes singleton; its list ctor/reset seam
    }
    let fallback = if out_is_none { ListTarget::Global } else { ListTarget::Out };
    let reader = match reader {
        None => return fallback,
        Some(r) => r,
    };
    if !loader.record_present {
        return fallback;
    }
    // derived-reader seam is identity in this model
    if !reader.seek_record() {
        return fallback;
    }
    if reader.form_byte() != 0x46 {
        return fallback;
    }
    let mut current: Option<Response> = None;
    let mut flush = |resp: Response,
                     out: &mut Option<&mut ResponseList>,
                     global: &mut ResponseList,
                     out_is_none: bool| {
        if out_is_none {
            global.items.push(resp);
        } else if let Some(o) = out.as_deref_mut() {
            o.items.push(resp);
        }
    };
    let mut out_slot = out;
    let mut chunk = reader.next_chunk();
    while chunk != 0 {
        match chunk {
            TAG_TRDT => {
                if let Some(r) = current.take() {
                    flush(r, &mut out_slot, global, out_is_none);
                }
                current = Some(Response { loaded: true, bound: true, ..Default::default() });
            }
            TAG_NAM1 => {
                if let Some(r) = current.as_mut() {
                    let size = reader.chunk_size();
                    let text = reader.read_bytes(size);
                    r.text = text; // set-text seam with length flag 0
                }
            }
            TAG_SNAM | TAG_LNAM => {
                if let Some(r) = current.as_mut() {
                    let mut form_id = 0u32;
                    form_id = reader.read_form_id();
                    reader.resolve_form_id(form_id);
                    let idle = match reader.lookup_form(form_id) {
                        Some((fid, 72)) => Some(fid),
                        _ => None,
                    };
                    if chunk == TAG_SNAM {
                        r.speaker = idle;
                    } else {
                        r.listener = idle;
                    }
                }
            }
            _ => {}
        }
        if !reader.advance() {
            break;
        }
        chunk = reader.next_chunk();
    }
    if let Some(r) = current.take() {
        flush(r, &mut out_slot, global, out_is_none);
    }
    let _ = &mut out_is_none;
    fallback
}

// ---------- 0x005669e0 script cache loader ----------
#[derive(Clone, PartialEq, Debug, Default)]
pub struct ScriptCache {
    pub changed: bool,
    pub reset_count: u32,
    pub finalise_count: u32,
    pub ref_reads: Vec<bool>, // false = object ref, true = variable ref
    pub data: Vec<u8>,
    pub header18: u32,
    pub post_process_count: u32,
    pub vars: Vec<u32>,
    pub clear_count: u32,
}

pub trait ScriptReader {
    fn seek_record(&mut self) -> bool;
    fn form_byte(&mut self) -> u8;
    fn next_chunk(&mut self) -> u32;
    fn chunk_size(&self) -> u32;
    fn read_bytes(&mut self, cap: u32) -> Vec<u8>;
    fn read_u32(&mut self) -> u32;
    fn flag_word(&self) -> u32;
    fn advance(&mut self) -> bool;
}

pub struct ScriptOwner {
    pub is_singleton: bool,
    pub flags: u32,
    pub record_present: bool,
}

pub fn load_script_cache(
    owner: &ScriptOwner,
    caches: &mut [ScriptCache; 2],
    index: usize,
    reader: Option<&mut dyn ScriptReader>,
    next_var_id: &mut u32,
    current_var_name: &mut Option<Vec<u8>>,
) -> usize {
    if owner.is_singleton {
        return index;
    }
    for c in caches.iter_mut() {
        c.reset_count += 1; // copy-assign from temporary + reset seam, per cache in order
        c.changed = false;
    }
    if (owner.flags >> 13) & 1 == 1 {
        for c in caches.iter_mut() {
            c.clear_count += 1;
        }
        if let Some(reader) = reader {
            if owner.record_present
                && reader.seek_record()
                && reader.form_byte() == 0x46
            {
                let mut chunk = reader.next_chunk();
                if chunk != 0 {
                    let mut script_index: usize = 0;
                    loop {
                        match chunk {
                            TAG_SCRO => {
                                if let Some(c) = caches.get_mut(script_index) {
                                    c.ref_reads.push(false);
                                }
                            }
                            TAG_SCDA => {
                                let n = reader.chunk_size();
                                let data = reader.read_bytes(0);
                                if let Some(c) = caches.get_mut(script_index) {
                                    c.data = vec![0u8; n as usize];
                                    let _ = data;
                                }
                            }
                            TAG_SCHR => {
                                let v = reader.read_u32();
                                if let Some(c) = caches.get_mut(script_index) {
                                    c.header18 = v;
                                    if (reader.flag_word() >> 8) & 0xff != 0 {
                                        c.post_process_count += 1;
                                    }
                                }
                            }
                            TAG_SCRV => {
                                if let Some(c) = caches.get_mut(script_index) {
                                    c.ref_reads.push(true);
                                }
                            }
                            TAG_NEXT => {
                                script_index += 1;
                            }
                            TAG_SLSD | TAG_VRCS => {
                                let inner = reader.next_chunk();
                                if inner == TAG_SLSD {
                                    *next_var_id += 1;
                                    let var_id = *next_var_id;
                                    *current_var_name = Some(Vec::new());
                                    if let Some(c) = caches.get_mut(script_index) {
                                        c.vars.push(var_id);
                                    }
                                } else if current_var_name.is_some() {
                                    let data = reader.read_bytes(0x200);
                                    *current_var_name = Some(data);
                                }
                            }
                            _ => {}
                        }
                        if !reader.advance() {
                            break;
                        }
                        chunk = reader.next_chunk();
                        if chunk == 0 {
                            break;
                        }
                    }
                }
                for c in caches.iter_mut() {
                    c.finalise_count += 1;
                }
            }
        }
    }
    index
}
