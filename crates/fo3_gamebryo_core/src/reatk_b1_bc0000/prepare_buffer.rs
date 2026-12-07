//! Port of the canon function at 0x00bdabf0: prepare a sound buffer
//! from already-loaded data, splitting loop segments when flagged.
//! Seam inputs: device/buffer presence, create/lock results, the
//! effect-object lookup results, and the unidentified float constants.
//! Seam outputs: allocation/free, buffer creation, lock copies, volume
//! and 3D calls, effect parameter sets, and the finish helper.

use crate::reatk_b1_bc0000::common::SeamLog;

/// Loop segment block (canon extra struct), byte sizes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extra {
    pub state: i32,
    pub position: u32,
    pub head_size: u32,
    pub body_size: u32,
    pub tail_size: u32,
    pub tail_position: u32,
    pub has_head: bool,
    pub has_body: bool,
    pub has_tail: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WinSound {
    pub has_device: bool,
    pub has_data: bool,
    pub flags: u32,
    pub flag10: u32,
    pub band1e: u16,
    pub duration: i32,
    pub volume24: f32,
    pub distance150: f32,
    pub loop_start: i32,
    pub loop_end: i32,
    pub data_bytes: u32,
    pub desc_flags: u32,
    pub desc_bytes: u32,
    pub extra: Option<Extra>,
    pub log: SeamLog,
}

/// Scripted seam answers and unidentified constants for one call.
#[derive(Clone, Debug)]
pub struct Io {
    pub gate_a: bool,
    pub gate_b: bool,
    pub bits_per_sample: u32,
    pub channels: u16,
    pub avg_bytes_per_sec: u32,
    pub create_hr: i32,
    pub has_buffer3d_query: bool,
    pub lock_hr: i32,
    pub fx_first_ok: bool,
    pub fx_second_ok: bool,
    pub min_distance: f32,
    pub position_const: f32,
    pub distance_const: f32,
}

impl Default for Io {
    fn default() -> Self {
        Io { gate_a: false, gate_b: false, bits_per_sample: 16, channels: 1, avg_bytes_per_sec: 0, create_hr: 0, has_buffer3d_query: true, lock_hr: 0, fx_first_ok: false, fx_second_ok: false, min_distance: 0.0, position_const: 0.0, distance_const: 0.0 }
    }
}

fn finish(s: &mut WinSound, v: bool) -> bool {
    s.log.push(format!("finish:{v}"));
    v
}

pub fn prepare_buffer(s: &mut WinSound, io: &Io) -> bool {
    if !s.has_device {
        return finish(s, false);
    }
    let bps = io.bits_per_sample >> 3;
    if io.gate_a || io.gate_b {
        s.band1e = 10000;
    }
    if s.has_data {
        if s.flags & 0x600_0000 != 0 {
            let mut ex = Extra { has_head: true, has_body: true, has_tail: true, ..Default::default() };
            ex.head_size = (s.loop_start as u32).wrapping_mul(bps);
            ex.tail_size = s.data_bytes.wrapping_sub((s.loop_end as u32).wrapping_mul(bps));
            ex.body_size = s.data_bytes.wrapping_sub(ex.tail_size).wrapping_sub(ex.head_size);
            s.data_bytes = io.avg_bytes_per_sec >> 1;
            s.desc_bytes = s.data_bytes;
            ex.tail_position = 0;
            ex.state = 0;
            ex.position = 0;
            s.log.push(format!("alloc:{}", ex.head_size));
            s.log.push(format!("alloc:{}", ex.body_size));
            s.log.push(format!("alloc:{}", ex.tail_size + 0x400));
            s.log.push(format!("copy_head:{}", ex.head_size));
            s.log.push(format!("copy_body:{}", ex.body_size));
            s.log.push(format!("copy_tail:{}", ex.tail_size));
            s.log.push("zero_tail:1024".to_string());
            ex.tail_size += 0x400;
            s.extra = Some(ex);
        }
        if s.duration < 150 && (s.flags & 0x10 != 0 || s.flags & 0x600_0000 != 0) {
            s.desc_flags &= !0x200;
        }
        s.log.push("create_buffer".to_string());
        if io.create_hr < 0 {
            if s.flags & 2 != 0 && io.channels > 1 {
                s.log.push(format!("msg_channels:{}", io.channels));
            } else if io.create_hr as u32 == 0x8878_00b4 {
                s.log.push("msg_device".to_string());
            }
            if s.has_data {
                s.log.push("free_data".to_string());
                s.has_data = false;
            }
            return finish(s, false);
        }
        if io.has_buffer3d_query && s.flags & 2 != 0 {
            s.log.push(format!("set_min_distance:{}", io.min_distance));
            s.log.push(format!("set_position:{0},{0},{0}", io.position_const));
            s.distance150 = io.distance_const;
            s.log.push("buffer_set_volume:-10000".to_string());
        }
        s.log.push(format!("lock:{}", s.data_bytes));
        if io.lock_hr < 0 {
            return finish(s, false);
        }
        let mut filled = false;
        if s.flags & 0x600_0000 != 0 {
            if let Some(ex) = s.extra.as_mut() {
                if ex.has_head {
                    if ex.head_size > s.data_bytes {
                        s.log.push(format!("fill_head:{}", s.data_bytes));
                        ex.position = s.data_bytes;
                        ex.state = 1;
                    } else {
                        s.log.push(format!("fill_head:{}", ex.head_size));
                        ex.position = 0;
                        ex.tail_position = ex.head_size;
                        ex.state = 2;
                    }
                    filled = true;
                }
            }
        }
        if !filled {
            s.log.push(format!("fill_data:{}", s.data_bytes));
        }
        s.log.push("unlock".to_string());
        if s.has_data {
            s.log.push("free_data".to_string());
            s.has_data = false;
        }
        s.log.push(format!("set_volume:{}", s.volume24));
    }
    if s.duration >= 150 {
        s.log.push("prepare_long".to_string());
    }
    if s.flags & 0x80000 != 0 {
        s.log.push("set_fx:2".to_string());
        if io.fx_first_ok {
            s.log.push("fx_params_first".to_string());
        }
        if io.fx_second_ok {
            s.log.push("fx_params_second".to_string());
        }
    }
    s.flag10 |= 0x800;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> WinSound {
        WinSound { has_device: true, has_data: true, data_bytes: 8000, ..Default::default() }
    }

    // Precondition: no device -> finish(false) only.
    #[test]
    fn no_device() {
        let mut s = WinSound::default();
        assert!(!prepare_buffer(&mut s, &Io::default()));
        assert_eq!(s.log.0, vec!["finish:false".to_string()]);
    }

    // Precondition: plain data, duration 200 (>= 150): create, lock,
    // fill from data, free, prepare_long; final return is plain true
    // (no finish entry) and flag10 gains 0x800.
    #[test]
    fn plain_long() {
        let mut s = base();
        s.duration = 200;
        assert!(prepare_buffer(&mut s, &Io::default()));
        assert_eq!(s.log.count("finish:"), 0);
        assert_eq!(s.flag10 & 0x800, 0x800);
        assert!(s.log.0.iter().any(|e| e == "prepare_long"));
        assert!(!s.has_data);
    }

    // Precondition: loop-flagged split: start 100, end 700, total 8000,
    // bps 2 -> head 200, tail 8000-1400=6600, body 8000-6600-200=1200;
    // data_bytes becomes avg>>1 = 22050>>1 = 11025; tail grows by 1024.
    // Fill: head 200 <= 11025 -> state 2, tail_position 200.
    #[test]
    fn loop_split() {
        let mut s = base();
        s.flags = 0x200_0000;
        s.loop_start = 100;
        s.loop_end = 700;
        let io = Io { avg_bytes_per_sec: 22050, ..Default::default() };
        assert!(prepare_buffer(&mut s, &io));
        let ex = s.extra.unwrap();
        assert_eq!(ex.head_size, 200);
        assert_eq!(ex.tail_size, 6600 + 1024);
        assert_eq!(ex.body_size, 1200);
        assert_eq!(ex.state, 2);
        assert_eq!(ex.tail_position, 200);
        assert_eq!(s.data_bytes, 11025);
    }

    // Boundary: head_size exactly equals the new data_bytes -> else arm
    // (state 2). avg = 400 -> data_bytes 200 = head 200.
    #[test]
    fn loop_split_head_equal() {
        let mut s = base();
        s.flags = 0x400_0000;
        s.loop_start = 100;
        s.loop_end = 700;
        let io = Io { avg_bytes_per_sec: 400, ..Default::default() };
        assert!(prepare_buffer(&mut s, &io));
        assert_eq!(s.extra.unwrap().state, 2);
    }

    // Boundary: head_size one above data_bytes -> state 1.
    // avg = 398 -> data_bytes 199 < head 200.
    #[test]
    fn loop_split_head_above() {
        let mut s = base();
        s.flags = 0x400_0000;
        s.loop_start = 100;
        s.loop_end = 700;
        let io = Io { avg_bytes_per_sec: 398, ..Default::default() };
        assert!(prepare_buffer(&mut s, &io));
        let ex = s.extra.unwrap();
        assert_eq!(ex.state, 1);
        assert_eq!(ex.position, 199);
    }

    // Precondition: create fails with the device error and flags bit 2
    // clear -> device message, data freed, finish(false).
    #[test]
    fn create_fail_device_msg() {
        let mut s = base();
        let io = Io { create_hr: 0x8878_00b4u32 as i32, ..Default::default() };
        assert!(!prepare_buffer(&mut s, &io));
        assert!(s.log.0.iter().any(|e| e == "msg_device"));
        assert!(!s.has_data);
    }

    // Precondition: create fails, flags&2 set and 2 channels -> the
    // channel message takes precedence over the device message.
    #[test]
    fn create_fail_channel_msg() {
        let mut s = base();
        s.flags = 2;
        let io = Io { create_hr: -1, channels: 2, ..Default::default() };
        assert!(!prepare_buffer(&mut s, &io));
        assert!(s.log.0.iter().any(|e| e == "msg_channels:2"));
    }

    // Boundary: duration 149 with flag 0x10 -> desc_flags loses 0x200;
    // duration 150 -> unchanged and prepare_long runs.
    #[test]
    fn duration_boundary() {
        let mut s = base();
        s.flags = 0x10;
        s.duration = 149;
        s.desc_flags = 0x200;
        assert!(prepare_buffer(&mut s, &Io::default()));
        assert_eq!(s.desc_flags & 0x200, 0);
        let mut s2 = base();
        s2.flags = 0x10;
        s2.duration = 150;
        s2.desc_flags = 0x200;
        assert!(prepare_buffer(&mut s2, &Io::default()));
        assert_eq!(s2.desc_flags & 0x200, 0x200);
    }

    // Precondition: no data but effects flag set -> effects still run.
    #[test]
    fn effects_without_data() {
        let mut s = WinSound { has_device: true, flags: 0x80000, ..Default::default() };
        let io = Io { fx_first_ok: true, fx_second_ok: false, ..Default::default() };
        assert!(prepare_buffer(&mut s, &io));
        assert!(s.log.0.iter().any(|e| e == "set_fx:2"));
        assert!(s.log.0.iter().any(|e| e == "fx_params_first"));
        assert_eq!(s.log.count("fx_params_second"), 0);
    }
}
