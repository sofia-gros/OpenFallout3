//! g1d: 0055bc40 (NPC record load, chunk dispatch).
use crate::common::*;
use std::collections::HashMap;

pub struct NpcLoadIn {
    pub form_type: u8,
    pub version: u32,
    pub endian: bool,
    pub header_size: u32,
    pub speed_byte: u8,
    pub form_id: u32,
    pub player_present: bool,
    pub player_textures_queued: bool,
    pub face_floats: Vec<f32>,
    /// Process-global container stash for this record family. It is a
    /// different global from the creature loader's stash and is not reset
    /// at record boundaries.
    pub stash_present: bool,
    pub stream: ChunkStream,
}

pub struct NpcLoadOut {
    pub fields: HashMap<u32, u32>,
    pub face: Vec<(usize, usize, Vec<f32>)>,
}

pub fn npc_load(mut inp: NpcLoadIn) -> (bool, Trace, NpcLoadOut) {
    let mut t = Vec::new();
    let mut out = NpcLoadOut { fields: HashMap::new(), face: Vec::new() };
    if inp.form_type != 0x2a {
        return (false, t, out);
    }
    out.fields.insert(0x1c8, inp.version);
    ev(&mut t, "load:header".into());
    ev(&mut t, "mark:0".into());
    let mut found = false;
    let mut stash = inp.stash_present;
    let mut face_cursor = 0usize;
    let s = &mut inp.stream;
    loop {
        let c = match s.cur() {
            Some(c) => c.clone(),
            None => break,
        };
        if c.id == 0 {
            break;
        }
        match c.id {
            0x44494445 => ev(&mut t, "editor-id".into()),
            0x444e424f => ev(&mut t, "load:obnd".into()),
            0x4c4c5546 => ev(&mut t, "load:fullname".into()),
            0x4c444f4d | 0x54444f4d => ev(&mut t, "load:model".into()),
            0x49524353 => {
                out.fields.insert(0x0f8, c.value);
                ev(&mut t, "scriptable:init".into());
            }
            // Independent sequential chunks, as in the creature loader:
            // the re-peek returns the current chunk id, so the inner
            // dispatch always matches the outer tag. No lookahead and no
            // extra consumption.
            0x4f544e43 => {
                let (w0, w1) = if inp.endian {
                    (bswap32(c.value), bswap32(c.value2))
                } else {
                    (c.value, c.value2)
                };
                ev(&mut t, format!("container:entry:node0={}:node4={}:node8=0", w1, w0));
                stash = true;
                ev(&mut t, "stash:set".into());
            }
            0x44454f43 => {
                if stash {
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
            }
            0x4f4c5053 => ev(&mut t, format!("spell:add:{}", c.value)),
            0x4d544945 => {
                out.fields.insert(0x074, c.value);
            }
            0x544d4145 => {
                out.fields.insert(0x078, c.value & 0xffff);
            }
            0x54444941 => {
                let (a, m, cf) = ai_remap(inp.version, c.aggr, c.mood, c.conf);
                out.fields.insert(0x90, (a << 16) | (m << 8) | cf);
                ev(&mut t, format!("ai:set:{}:{}:{}", a, m, cf));
            }
            0x44494b50 => ev(&mut t, format!("ai:package:{}", c.value)),
            0x4d414e53 => {
                // The bounds pair's swap helper exchanges only the first
                // word when the endian flag is set; the second word keeps
                // its raw file value.
                let a = if inp.endian { bswap32(c.value) } else { c.value };
                ev(&mut t, format!("bounds:{}:{}", a, c.value2));
            }
            0x4d414e49 => {
                out.fields.insert(0x04c, c.value);
            }
            0x4b435456 => {
                out.fields.insert(0x050, c.value);
            }
            0x544c5054 => {
                out.fields.insert(0x054, c.value);
            }
            0x53424341 => {
                ev(&mut t, "read:acbs:24".into());
                if inp.endian {
                    ev(&mut t, "endian:acbs".into());
                }
                if inp.version < 8 {
                    out.fields.insert(0x04a, 0);
                }
                out.fields.insert(0x03a, 0);
            }
            0x4d414e52 => {
                out.fields.insert(0x110, c.value);
            }
            0x5a46464b => ev(&mut t, "load:anim2".into()),
            0x54534544 | 0x44545344 => ev(&mut t, "load:destructible".into()),
            0x41544144 => {
                // canon: payload size = GetChunkSize() - header bytes already consumed (seam)
                let payload = c.size.wrapping_sub(inp.header_size);
                if payload == 0 {
                    ev(&mut t, "read:data:0".into());
                } else {
                    if payload != 0x1c && payload * 2 != 0x1c {
                        ev(&mut t, "warn:data-format".into());
                    }
                    ev(&mut t, format!("read:data:{}", payload));
                }
            }
            0x4d414e44 => {
                ev(&mut t, "read:dnam:28".into());
            }
            0x53474746 | 0x41474746 | 0x53544746 => {
                let (row, col) = match c.id {
                    0x53474746 => (0usize, 0usize),
                    0x41474746 => (0, 1),
                    _ => (1, 0),
                };
                let n = (c.size >> 2) as usize;
                let mut vals = Vec::new();
                for _ in 0..n {
                    let v = inp.face_floats.get(face_cursor).copied().unwrap_or(0.0);
                    face_cursor += 1;
                    vals.push(v);
                }
                out.face.push((row, col, vals));
                ev(&mut t, format!("face:{}:{}:{}", row, col, n));
            }
            0x4d414e50 => {
                ev(&mut t, format!("headpart:{}", c.value));
            }
            0x4d414e48 => {
                if c.value2 != 0 {
                    out.fields.insert(0x198, c.value);
                } else {
                    ev(&mut t, format!("warn:hair:{}", c.value));
                }
            }
            0x4d414e4c => {
                let mut v = f32::from_bits(c.value);
                if v < 0.0 {
                    v = 0.0;
                }
                if v > 1.0 {
                    v = 1.0;
                }
                out.fields.insert(0x19c, v.to_bits());
            }
            0x4d414e45 => {
                if c.value2 != 0 {
                    out.fields.insert(0x1a0, c.value);
                } else {
                    ev(&mut t, format!("warn:eyes:{}", c.value));
                }
            }
            0x524c4348 | 0x394d414e => {
                out.fields.insert(0x1b8, c.value);
            }
            0x4d414e43 => {
                out.fields.insert(0x130, c.value);
            }
            0x4d414e5a => ev(&mut t, format!("vcall:combat-style:{}", c.value)),
            0x4d414e46 => {
                if c.size >= 2 {
                    let v = if inp.endian {
                        (c.value & 0xffff).swap_bytes() as u16 as u32
                    } else {
                        c.value & 0xffff
                    };
                    out.fields.insert(0x1b0, v);
                }
            }
            0x304d414e | 0x314d414e | 0x324d414e | 0x334d414e => {
                if !found {
                    ev(&mut t, "warn:face-texture".into());
                    found = true;
                }
            }
            0x344d414e => {
                out.fields.insert(0x1c4, c.value);
            }
            0x364d414e => {
                out.fields.insert(0x1d4, c.value);
            }
            0x374d414e => {
                out.fields.insert(0x1d8, c.value);
            }
            _ => {}
        }
        if !s.advance() {
            break;
        }
    }
    if inp.form_id == 7 && inp.player_present && !inp.player_textures_queued {
        ev(&mut t, "queue:textures".into());
    }
    if inp.speed_byte == 0 {
        ev(&mut t, "warn:speed-zero".into());
    }
    ev(&mut t, format!("stash:out:{}", stash as u8));
    (true, t, out)
}
