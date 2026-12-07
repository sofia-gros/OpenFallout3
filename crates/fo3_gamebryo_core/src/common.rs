//! Shared helpers for the B1-24 draft models (canon f3blk_00540000_o2.cpp).

pub type Trace = Vec<String>;

pub fn ev(trace: &mut Trace, s: String) {
    trace.push(s);
}

/// Canon float-to-int helper conversion: truncation toward zero.
/// Callers guarantee the value is in i32 range after canon clamps
/// (see MAPPING.md 00554dc0 note).
pub fn float_to_int(v: f32) -> i32 {
    v as i32
}

/// Floor computed exactly as canon 00554dc0 does it: truncate, then
/// subtract 1.0 when the fractional remainder is negative.
pub fn floor_via_trunc(v: f32) -> f32 {
    let t = float_to_int(v) as f32;
    if v - t >= 0.0 {
        t
    } else {
        t - 1.0
    }
}

pub fn bswap32(v: u32) -> u32 {
    v.swap_bytes()
}

/// Shared AIDT aggression/mood/confidence remap used by 0054ecd0 and
/// 0055bc40, in canon order: version<4 increment, version<6 table,
/// version<7 confidence inversion. All arithmetic is u32 (wrapping).
pub fn ai_remap(version: u32, aggression: u32, mood: u32, confidence: u32) -> (u32, u32, u32) {
    let mut a = aggression;
    let mut m = mood;
    if version < 4 && a > 1 {
        a += 1;
    }
    if version < 6 {
        match a {
            0 => m = 0,
            1 => {
                a = 0;
                m = 1;
            }
            2 => {
                a = 1;
                m = 1;
            }
            3 => {
                a = 1;
                m = 2;
            }
            4 => {
                a = 2;
                m = 2;
            }
            5 => {
                a = 3;
                m = 0;
            }
            _ => {}
        }
    }
    let c = if version < 7 {
        4u32.wrapping_sub(confidence)
    } else {
        confidence
    };
    (a, m, c)
}

/// Block over/underrun verdict shared by 0054b3a0 / 0055cfa0:
/// expected end = base + (u16)size. Returns Some((is_overrun, diff)).
pub fn blok_verdict(now: u32, base: u32, size: u16) -> Option<(bool, u32)> {
    let expected = base + size as u32;
    if now > expected {
        Some((true, now - expected))
    } else if now < expected {
        Some((false, expected - now))
    } else {
        None
    }
}

/// A scripted chunk in a canon chunk-stream loader.
#[derive(Clone, Default)]
pub struct Chunk {
    pub id: u32,
    pub size: u32,
    /// value read by the u32 read seam for this chunk
    pub value: u32,
    pub value2: u32,
    /// third payload word (12-byte container-extra payloads)
    pub value3: u32,
    /// AIDT payload fields (0054ecd0 / 0055bc40)
    pub aggr: u32,
    pub mood: u32,
    pub conf: u32,
    /// float payload (LNAM in 0055bc40, f32 bits in `value`)
    /// whether the advance-to-next-chunk call succeeds after this chunk
    pub next_ok: bool,
    /// script-data seam result (0054ecd0 script chunks)
    pub script_ok: bool,
}

pub struct ChunkStream {
    pub chunks: Vec<Chunk>,
    pub pos: usize,
}

impl ChunkStream {
    pub fn new(chunks: Vec<Chunk>) -> Self {
        ChunkStream { chunks, pos: 0 }
    }
    pub fn cur(&self) -> Option<&Chunk> {
        self.chunks.get(self.pos)
    }
    pub fn cur_id(&self) -> u32 {
        self.cur().map(|c| c.id).unwrap_or(0)
    }
    /// Canon advance call: returns its success, and moves on regardless
    /// only when it succeeded is not modelled — canon breaks on failure,
    /// so callers break when this returns false.
    pub fn advance(&mut self) -> bool {
        match self.cur() {
            Some(c) => {
                let ok = c.next_ok;
                if ok {
                    self.pos += 1;
                }
                ok
            }
            None => false,
        }
    }
    /// Consume without the advance call (canon `continue` paths where a
    /// sub-load consumed the chunk).
    pub fn consume(&mut self) {
        self.pos += 1;
    }
}
