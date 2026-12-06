//! g1c: 0054ecd0 (creature record load, chunk dispatch).
use crate::common::*;
use std::collections::HashMap;

pub struct CreatureLoadIn {
    pub form_type: u8,
    pub version: u32,
    pub endian: bool,
    pub speed_byte: u8,
    pub stream: ChunkStream,
}

pub fn creature_load(mut inp: CreatureLoadIn) -> (bool, Trace, HashMap<u32, u32>) {
    let mut t = Vec::new();
    let mut f: HashMap<u32, u32> = HashMap::new();
    if inp.form_type != 0x2b {
        return (false, t, f);
    }
    ev(&mut t, "load:header".into());
    ev(&mut t, "mark:0".into());
    let mut script_index: u32 = u32::MAX;
    let mut last_entry = false;
    let s = &mut inp.stream;
    loop {
        let c = match s.cur() {
            Some(c) => c.clone(),
            None => break,
        };
        if c.id == 0 {
            break;
        }
        let mut consumed = false;
        match c.id {
            0x304d414e | 0x314d414e => {
                if c.size > 0 {
                    ev(&mut t, "read:name-text".into());
                }
            }
            0x344d414e => {
                f.insert(0x148, c.value);
            }
            0x354d414e => {
                f.insert(0x154, if c.value > 3 { 1 } else { c.value });
            }
            0x41544144 => {
                f.insert(0x12c, c.value);
                ev(&mut t, "read:data:4".into());
            }
            0x44494445 => ev(&mut t, "editor-id".into()),
            0x44494b50 => ev(&mut t, format!("ai:package:{}", c.value)),
            0x444e424f => ev(&mut t, "load:obnd".into()),
            0x49524353 => {
                f.insert(0x0f8, c.value);
                ev(&mut t, "scriptable:init".into());
            }
            0x46445343 | 0x49445343 => {
                ev(&mut t, format!("script-data:{}", script_index));
                if !c.script_ok {
                    consumed = true; // canon goto next_tag (skips advance call; sub-load consumed)
                }
            }
            0x4b435456 => {
                f.insert(0x050, c.value);
            }
            0x4c4c5546 => ev(&mut t, "load:fullname".into()),
            0x4d414e42 => {
                f.insert(0x13c, c.value);
            }
            0x4d414e43 => {
                f.insert(0x14c, c.value);
            }
            0x4d414e49 => {
                f.insert(0x04c, c.value);
            }
            0x4d414e50 => {
                f.insert(0x144, c.value);
            }
            0x4d414e53 => {
                let (a, b) = if inp.endian {
                    (bswap32(c.value), bswap32(c.value2))
                } else {
                    (c.value, c.value2)
                };
                ev(&mut t, format!("bounds:{}:{}", a, b));
            }
            0x4d414e57 => {
                f.insert(0x138, c.value);
            }
            0x4d414e54 => {
                f.insert(0x134, c.value);
            }
            0x4d414e52 => {
                let v = if c.size == 4 {
                    c.value & 0xff
                } else {
                    c.value & 0xff
                };
                f.insert(0x130, v);
            }
            0x4d414e5a => ev(&mut t, format!("vcall:combat-style:{}", c.value)),
            0x4d544945 => {
                f.insert(0x074, c.value);
            }
            0x4f4c5053 => ev(&mut t, format!("spell:add:{}", c.value)),
            0x44454f43 | 0x4f544e43 => {
                // nested switch on the NEXT chunk id
                let nested = s.chunks.get(s.pos + 1).map(|n| n.id).unwrap_or(0);
                match nested {
                    0x4f544e43 => {
                        last_entry = true;
                        ev(&mut t, "container:entry".into());
                        s.consume(); // the nested chunk is consumed by the peeked dispatch
                    }
                    0x44454f43 => {
                        if last_entry {
                            ev(&mut t, "container:extra".into());
                            last_entry = false;
                        }
                        s.consume();
                    }
                    _ => {}
                }
            }
            0x52435343 => ev(&mut t, format!("script-ref:{}", c.value)),
            0x53424341 => {
                ev(&mut t, "read:acbs:24".into());
                if inp.endian {
                    ev(&mut t, "endian:acbs".into());
                }
                if inp.version < 8 {
                    f.insert(0x04a, 0);
                }
                f.insert(0x03a, 0);
            }
            0x54444941 => {
                let (a, m, cf) = ai_remap(inp.version, c.aggr, c.mood, c.conf);
                f.insert(0x90, (a << 16) | (m << 8) | cf);
                ev(&mut t, format!("ai:set:{}:{}:{}", a, m, cf));
            }
            0x54445343 => {
                script_index = c.value;
            }
            0x4c444f4d | 0x54444f4d => ev(&mut t, "load:model".into()),
            0x544c5054 => {
                f.insert(0x054, c.value);
            }
            0x544d4145 => {
                f.insert(0x078, c.value & 0xffff);
            }
            0x44545344 | 0x54534544 => ev(&mut t, "load:destructible".into()),
            0x5446494e | 0x5a46494e => ev(&mut t, "load:anim".into()),
            0x5a46464b => ev(&mut t, "load:anim2".into()),
            0x4d414e4c => {
                f.insert(0x158, c.value);
            }
            _ => {}
        }
        if consumed {
            s.consume();
        } else if !s.advance() {
            break;
        }
    }
    if inp.speed_byte == 0 {
        ev(&mut t, "warn:speed-zero".into());
    }
    (true, t, f)
}
