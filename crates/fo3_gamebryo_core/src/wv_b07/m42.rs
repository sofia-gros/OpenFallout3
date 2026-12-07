//! m42: narrow slot fetch, object record load, sound record load.
use crate::common::*;

// ---- 0055f430: entry slot fetch ----

/// Column bound is 2 here; flat index row * 3 + column.
pub fn fetch_entry_index(row: u32, column: u32) -> Option<usize> {
    if column <= 2 {
        return Some((row * 3 + column) as usize);
    }
    None
}

// ---- 0054d590: object record load ----

pub enum ObjChunk {
    EditorId,
    Description,
    Data(u32),
    Bounds,
    Attr,
    Icon,
    FullName,
    Other(u32),
}

/// Type byte must be 7. Base load, then chunks: EDID editor id; DESC
/// description; DATA in three size shapes (full typed read at
/// base+0x1C; a plain 0x1C read for other non-24 sizes; the 24-byte
/// legacy shape — typed at base+0x18 else plain — scattered into the
/// data fields in 10, 14, 19, 18, 00, 04, 08 order), each followed by
/// the endian fix when the file flag is set; OBND bounds; ATTR reads 7
/// bytes into the attribute setter; ICON texture; FULL name. After
/// the loop, a data byte 18 above 0xD is zeroed with a log.
pub fn load_object_record(
    type_ok: bool,
    chunks: &[ObjChunk],
    base_size: u32,
    endian_fix: bool,
    data_byte18: u8,
    trace: &mut Trace,
) -> bool {
    if !type_ok {
        return false;
    }
    ev(trace, "base-load".into());
    for chunk in chunks {
        match chunk {
            ObjChunk::EditorId => ev(trace, "set-editor-id".into()),
            ObjChunk::Description => ev(trace, "load-description".into()),
            ObjChunk::Data(size) => {
                if *size == base_size + 0x1c {
                    ev(trace, "read-data-typed:0x1c".into());
                    if endian_fix {
                        ev(trace, "endian-fix-data".into());
                    }
                } else if *size != 0x18 && *size != base_size + 0x18 {
                    ev(trace, "read-data-plain:0x1c".into());
                    if endian_fix {
                        ev(trace, "endian-fix-data".into());
                    }
                } else {
                    if *size == base_size + 0x18 {
                        ev(trace, "read-data24-typed:0x18".into());
                    } else {
                        ev(trace, "read-data24-plain:0x18".into());
                    }
                    if endian_fix {
                        ev(trace, "endian-fix-data".into());
                    }
                    ev(trace, "scatter-data24".into());
                }
            }
            ObjChunk::Bounds => ev(trace, "read-bounds".into()),
            ObjChunk::Attr => ev(trace, "read-attr:7".into()),
            ObjChunk::Icon => ev(trace, "load-icon".into()),
            ObjChunk::FullName => ev(trace, "load-full-name".into()),
            ObjChunk::Other(_) => {}
        }
    }
    if data_byte18 > 0xd {
        ev(trace, "zero-data-byte18".into());
        ev(trace, "log:data-byte18-range".into());
    }
    true
}

// ---- 005416f0: sound record load ----

pub enum SoundChunk {
    EditorId,
    Bounds,
    FileName,
    Data,
    DataOld,
    Curve([u16; 5]),
    Field18,
    Reverb,
    Other(u32),
}

/// Type must be 13. Base load, then chunks: EDID; OBND; FNAM sets the
/// sound file path; SNDD reads the 0x24 data with endian fix; SNDX
/// reads the legacy 12-byte block and maps its fields (min, max,
/// pitch to frequency adjustment, flags, frequency to static
/// attenuation, attenuation to stop time); ANAM reads the five curve
/// words (endian-swapped individually) and rewrites the exact default
/// curve 100/75/50/25/0 to 100/50/20/5/0; HNAM reads field 18; GNAM
/// reads the reverb word.
pub fn load_sound_record(
    type_ok: bool,
    chunks: &[SoundChunk],
    curve_out: &mut [u16; 5],
    trace: &mut Trace,
) -> bool {
    if !type_ok {
        return false;
    }
    ev(trace, "base-load".into());
    for chunk in chunks {
        match chunk {
            SoundChunk::EditorId => ev(trace, "set-editor-id".into()),
            SoundChunk::Bounds => ev(trace, "read-bounds".into()),
            SoundChunk::FileName => ev(trace, "set-sound-file".into()),
            SoundChunk::Data => ev(trace, "read-data:0x24".into()),
            SoundChunk::DataOld => ev(trace, "map-old-data".into()),
            SoundChunk::Curve(values) => {
                *curve_out = *values;
                if *curve_out == [100, 75, 50, 25, 0] {
                    *curve_out = [100, 50, 20, 5, 0];
                    ev(trace, "rewrite-default-curve".into());
                }
            }
            SoundChunk::Field18 => ev(trace, "read-field18:4".into()),
            SoundChunk::Reverb => ev(trace, "read-reverb:2".into()),
            SoundChunk::Other(_) => {}
        }
    }
    true
}
