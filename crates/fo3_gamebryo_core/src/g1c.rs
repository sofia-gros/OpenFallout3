//! g1c: 0054ecd0 (creature record load, chunk dispatch).
use crate::common::*;
use std::collections::HashMap;

pub struct CreatureLoadIn {
    pub form_type: u8,
    pub version: u32,
    pub endian: bool,
    pub speed_byte: u8,
    /// Process-global container stash carried into this record: the stash
    /// is not reset at record boundaries, so a trailing container-entry
    /// chunk of one record can pair with the next record's extra chunk.
    pub stash_present: bool,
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
    let mut stash = inp.stash_present;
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
                // The bounds pair's swap helper exchanges only the first
                // word; the second word keeps its raw file value.
                let a = if inp.endian { bswap32(c.value) } else { c.value };
                ev(&mut t, format!("bounds:{}:{}", a, c.value2));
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
            // Container entry / extra chunks are independent sequential
            // chunks: the handler re-peeks the current chunk id (peeking
            // never advances the stream), so the inner dispatch always
            // matches the outer tag. No lookahead, no extra consumption;
            // the loop tail advances past this chunk itself.
            0x4f544e43 => {
                let (w0, w1) = if inp.endian {
                    (bswap32(c.value), bswap32(c.value2))
                } else {
                    (c.value, c.value2)
                };
                // Entry node layout: node+4 = first word, node+0 = second
                // word, node+8 = 0. The returned pointer overwrites the
                // process-global stash unconditionally.
                ev(&mut t, format!("container:entry:node0={}:node4={}:node8=0", w1, w0));
                stash = true;
                ev(&mut t, "stash:set".into());
            }
            0x44454f43 => {
                if stash {
                    // Extra record starts as {0, 0, 1.0f}; the 12-byte
                    // payload then overwrites all three words (all three
                    // byte-swapped when the endian flag is set), stored as
                    // {int, int, float}.
                    let (w0, w1, w2) = if inp.endian {
                        (bswap32(c.value), bswap32(c.value2), bswap32(c.value3))
                    } else {
                        (c.value, c.value2, c.value3)
                    };
                    ev(
                        &mut t,
                        format!(
                            "container:extra:init=0,0,1:store={}:{}:{}",
                            w0 as i32,
                            w1 as i32,
                            f32::from_bits(w2)
                        ),
                    );
                    stash = false;
                    ev(&mut t, "stash:clear".into());
                }
                // No stash: the payload is not read at all; the loop tail
                // skips the whole chunk.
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
    // The stash is process-global: report its state at record end so a
    // following record (modelled by the next call's stash_present) can
    // pair with it.
    ev(&mut t, format!("stash:out:{}", stash as u8));
    (true, t, f)
}
