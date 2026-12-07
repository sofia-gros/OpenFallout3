//! Port of the canon function at 0x00bd9e60: clone a sound buffer from
//! a source buffer, recreating the device buffer, copying the locked
//! data, and deep-copying the loop segment block when present.
//! Seam inputs: source state, create/lock results, caps, and the
//! notify argument. Seam outputs: release/prepare calls on the source,
//! error message selection, locks, copies, and the finish helper.

use crate::reatk_b1_bc0000::common::SeamLog;

/// Format fields read from the source buffer (element sizes: channels
/// and bits are u16, sample rate is u32).
#[derive(Clone, Copy, Debug, Default)]
pub struct Format {
    pub channels: u16,
    pub bits_per_sample: u16,
    pub samples_per_sec: u32,
}

/// Loop segment block: three byte-size fields (0x08/0x0c/0x10) and
/// three state fields (0x00/0x04/0x14).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extra {
    pub f00: i32,
    pub f04: i32,
    pub size08: u32,
    pub size0c: u32,
    pub size10: u32,
    pub f14: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Source {
    pub has_data: bool,
    pub unk148: u32,
    pub data_bytes: u32,
    pub sample_rate: u16,
    pub has_primary: bool,
    pub has_device: bool,
    pub desc_bytes: u32,
    pub format: Format,
    pub loop_flags: u32,
    pub extra: Option<Extra>,
}

#[derive(Clone, Debug, Default)]
pub struct Clone {
    pub flags: u32,
    pub duration: i32,
    pub sample_rate: u16,
    pub data_bytes: u32,
    pub unk14c: u32,
    pub unk148: u32,
    pub desc_flags: u32,
    pub desc_bytes: u32,
    pub has_device: bool,
    pub has_buffer: bool,
    pub has_buffer3d: bool,
    pub extra: Option<Extra>,
    pub log: SeamLog,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Io {
    pub create_hr: i32,
    pub lock_dst_hr: i32,
    pub lock_src_hr: i32,
    pub caps_free_hw: bool,
    pub qi_ok: bool,
    pub notify: bool,
}

/// Error message identifiers in canon switch order.
pub fn error_message_id(hr: i32) -> &'static str {
    match hr as u32 {
        0x8878_000a => "S1",
        0x8878_0064 => "S2",
        0x8878_00b4 => "S3",
        0x8878_001e => "S4",
        0x8878_00be => "S5",
        0x8878_0032 => "S6",
        0x8007_0057 => "S7",
        0x8004_0110 => "S8",
        0x8007_000e => "S9",
        0x8878_00aa => "S10",
        0x8000_4001 => "S11",
        _ => "S12",
    }
}

pub fn clone_buffer(c: &mut Clone, src: &Source, io: &Io) {
    if src.has_data {
        c.log.push("src_release".to_string());
    }
    c.log.push("src_prepare:true".to_string());
    c.unk148 = src.unk148;
    c.data_bytes = src.data_bytes;
    c.unk14c = c.data_bytes;
    c.sample_rate = src.sample_rate;
    c.has_buffer = false;
    c.has_buffer3d = false;
    c.has_device = src.has_device;
    if !src.has_primary {
        return;
    }
    if c.flags & 1 == 0 && c.flags & 2 == 0 {
        c.flags |= 1;
    }
    c.log.push("desc_size:36".to_string());
    c.desc_bytes = src.desc_bytes;
    let format = src.format;
    c.log.push("get_format:18".to_string());
    if c.flags & 1 != 0 || format.channels > 1 {
        c.desc_flags = 0x40;
    } else if c.flags & 2 != 0 {
        c.desc_flags = 0x30010;
    }
    c.desc_flags |= 0x2a0;
    let bps = format.bits_per_sample as i32 / 8;
    let rate = c.sample_rate as i32 / 1000;
    let mut slot: i32 = 0;
    if c.duration <= 150 {
        c.desc_flags &= !0x200;
        if !(c.flags & 0x10 != 0 || c.flags & 0x400_0000 != 0 || c.flags & 0x200_0000 != 0) {
            slot = (250 - c.duration) * rate * bps;
        }
    }
    c.data_bytes = c.data_bytes.wrapping_add(slot as u32);
    c.desc_bytes = c.data_bytes;
    c.unk14c = c.desc_bytes;
    c.duration = (c.data_bytes / bps as u32 / rate as u32) as i32;
    if c.flags & 1 != 0 {
        c.log.push("guid:A".to_string());
    } else if io.caps_free_hw {
        c.log.push("guid:B".to_string());
    } else {
        c.log.push("guid:A".to_string());
    }
    c.sample_rate = format.samples_per_sec as u16;
    c.duration = (c.data_bytes / bps as u32 / ((c.sample_rate as i32 / 1000) as u32)) as i32;
    c.log.push("create_buffer".to_string());
    if io.create_hr < 0 {
        c.log.push(format!("error_msg:{}", error_message_id(io.create_hr)));
        return;
    }
    c.has_buffer = true;
    if io.lock_dst_hr < 0 {
        c.log.push("lock_dst_fail".to_string());
        return;
    }
    if io.lock_src_hr >= 0 {
        c.log.push(format!("copy:{}", c.desc_bytes));
        c.log.push("src_unlock".to_string());
    }
    c.log.push("dst_unlock".to_string());
    c.has_buffer = io.qi_ok;
    if c.has_buffer && c.flags & 2 != 0 {
        c.has_buffer3d = true;
        c.log.push("set_max_distance:1000000000,1".to_string());
    }
    if (src.loop_flags & 0x400_0000 != 0 || src.loop_flags & 0x200_0000 != 0) && src.extra.is_some() {
        let se = src.extra.unwrap();
        c.log.push("alloc:36".to_string());
        let mut ex = Extra { size08: se.size08, size0c: se.size0c, size10: se.size10, ..Default::default() };
        ex.f14 = 0;
        ex.f00 = 0;
        ex.f04 = 0;
        c.log.push(format!("alloc:{}", ex.size08));
        c.log.push(format!("alloc:{}", ex.size0c));
        c.log.push(format!("alloc:{}", ex.size10));
        c.log.push(format!("copy_seg:{}", ex.size08));
        c.log.push(format!("copy_seg:{}", ex.size0c));
        c.log.push(format!("copy_seg:{}", ex.size10));
        c.extra = Some(ex);
    }
    c.log.push("unk10:0".to_string());
    c.log.push("finish:true".to_string());
    if io.notify {
        c.log.push("self_release".to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src() -> Source {
        Source { has_primary: true, has_device: true, data_bytes: 8000, desc_bytes: 8000, sample_rate: 44100, format: Format { channels: 1, bits_per_sample: 16, samples_per_sec: 44100 }, ..Default::default() }
    }

    // Precondition: source has no primary buffer -> early return after
    // the field copies; no create call.
    #[test]
    fn no_primary_early_return() {
        let mut s = src();
        s.has_primary = false;
        let mut c = Clone::default();
        clone_buffer(&mut c, &s, &Io::default());
        assert_eq!(c.log.count("create_buffer"), 0);
        assert_eq!(c.data_bytes, 8000);
    }

    // Precondition: duration 200 (> 150) -> no padding slot; duration
    // recomputed: 8000 / 2 / 44 = 90.
    #[test]
    fn plain_clone() {
        let mut c = Clone { duration: 200, ..Default::default() };
        clone_buffer(&mut c, &src(), &Io { qi_ok: true, ..Default::default() });
        assert_eq!(c.data_bytes, 8000);
        assert_eq!(c.duration, 90);
        assert_eq!(c.desc_flags, 0x40 | 0x2a0);
        assert_eq!(c.log.count("finish:true"), 1);
    }

    // Precondition: duration 100 (<= 150), no suppress flags ->
    // slot = (250-100) * 44 * 2 = 13200; data = 21200; duration
    // recomputed with copied rate: 21200/2/44 = 240.
    #[test]
    fn padding_slot() {
        let mut c = Clone { duration: 100, ..Default::default() };
        clone_buffer(&mut c, &src(), &Io::default());
        assert_eq!(c.data_bytes, 21200);
        assert_eq!(c.duration, 240);
    }

    // Boundary: duration exactly 150 -> slot still applies:
    // (250-150)*44*2 = 8800.
    #[test]
    fn padding_boundary_150() {
        let mut c = Clone { duration: 150, ..Default::default() };
        clone_buffer(&mut c, &src(), &Io::default());
        assert_eq!(c.data_bytes, 16800);
    }

    // Boundary: duration 151 -> no slot.
    #[test]
    fn padding_boundary_151() {
        let mut c = Clone { duration: 151, ..Default::default() };
        clone_buffer(&mut c, &src(), &Io::default());
        assert_eq!(c.data_bytes, 8000);
    }

    // Precondition: flag 0x10 suppresses the slot but not the desc
    // flag clear.
    #[test]
    fn padding_suppressed() {
        let mut c = Clone { duration: 100, flags: 0x10, desc_flags: 0x200, ..Default::default() };
        clone_buffer(&mut c, &src(), &Io::default());
        assert_eq!(c.data_bytes, 8000);
        assert_eq!(c.desc_flags & 0x200, 0);
    }

    // Precondition: create fails with 0x887800b4 -> message S3 and
    // return before any lock.
    #[test]
    fn create_error_message() {
        let mut c = Clone::default();
        let io = Io { create_hr: 0x8878_00b4u32 as i32, ..Default::default() };
        clone_buffer(&mut c, &src(), &io);
        assert!(c.log.0.iter().any(|e| e == "error_msg:S3"));
        assert_eq!(c.log.count("dst_unlock"), 0);
    }

    // All eleven specific codes plus the default (MAPPING table).
    #[test]
    fn error_message_table() {
        let cases: [(u32, &str); 12] = [
            (0x8878_000a, "S1"), (0x8878_0064, "S2"), (0x8878_00b4, "S3"),
            (0x8878_001e, "S4"), (0x8878_00be, "S5"), (0x8878_0032, "S6"),
            (0x8007_0057, "S7"), (0x8004_0110, "S8"), (0x8007_000e, "S9"),
            (0x8878_00aa, "S10"), (0x8000_4001, "S11"), (0x8878_9999, "S12"),
        ];
        for (hr, id) in cases {
            assert_eq!(error_message_id(hr as i32), id, "hr {hr:#x}");
        }
    }

    // Precondition: source lock fails -> no copy, but the destination
    // unlock still happens.
    #[test]
    fn src_lock_fail_still_unlocks() {
        let mut c = Clone::default();
        let io = Io { lock_src_hr: -1, ..Default::default() };
        clone_buffer(&mut c, &src(), &io);
        assert_eq!(c.log.count("copy:"), 0);
        assert_eq!(c.log.count("dst_unlock"), 1);
    }

    // Precondition: loop extra present -> deep copy with zeroed state
    // fields and three segment copies in field order.
    #[test]
    fn extra_deep_copy() {
        let mut s = src();
        s.loop_flags = 0x200_0000;
        s.extra = Some(Extra { f00: 9, f04: 9, size08: 10, size0c: 20, size10: 30, f14: 9 });
        let mut c = Clone::default();
        clone_buffer(&mut c, &s, &Io::default());
        let ex = c.extra.unwrap();
        assert_eq!(ex, Extra { f00: 0, f04: 0, size08: 10, size0c: 20, size10: 30, f14: 0 });
        assert_eq!(c.log.count("copy_seg:"), 3);
    }

    // Precondition: sample rate truncation: format rate 70000 ->
    // (u16)70000 = 4464; duration uses 4464/1000 = 4:
    // 8000/2/4 = 1000.
    #[test]
    fn sample_rate_truncation() {
        let mut s = src();
        s.format.samples_per_sec = 70000;
        let mut c = Clone { duration: 200, ..Default::default() };
        clone_buffer(&mut c, &s, &Io::default());
        assert_eq!(c.sample_rate, 4464);
        assert_eq!(c.duration, 1000);
    }
}
