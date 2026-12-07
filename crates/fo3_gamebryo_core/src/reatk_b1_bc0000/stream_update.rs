//! Port of the canon function at 0x00bdb390: streaming-buffer update
//! state machine (states 1, 2, 4, 5) plus a playback-sync branch.
//! Seam inputs: buffer status, the playing predicate (virtual), play
//! cursor, format average byte rate, and the audio-manager flag word.
//! Seam outputs: segment copies, buffer stop/play/set-position, and
//! the virtual tail calls.

use crate::reatk_b1_bc0000::common::SeamLog;

/// Stream segment identifiers standing in for the canon data pointers.
pub const SEG_A: u8 = 1;
pub const SEG_B: u8 = 2;
pub const SEG_C: u8 = 3;

#[derive(Clone, Debug, Default)]
pub struct Stream {
    pub state: i32,
    pub elapsed: u32,
    pub end: u32,
    pub wrap: u32,
    pub length: u32,
    pub last_pos: u32,
}

#[derive(Clone, Debug, Default)]
pub struct StreamSound {
    pub has_buffer: bool,
    pub has_source: bool,
    pub playing_status: u32,
    pub flags08: u32,
    pub flags10: u32,
    pub state2: u32,
    pub size: i32,
    pub volume: i32,
    pub buffer_size: u32,
    pub stream: Option<Stream>,
    pub log: SeamLog,
}

/// Scripted seam answers for one call.
#[derive(Clone, Copy, Debug, Default)]
pub struct Io {
    pub playing_pred: bool,
    pub play_cursor: u32,
    pub avg_bytes_per_sec: u32,
    pub manager_flags: u32,
    pub fade_start: u32,
    /// Unidentified f64 global used in the sync overflow comparison.
    pub gate: f64,
}

fn copy_seg(log: &mut SeamLog, from: u32, at: u32, bytes: u32, seg: u8) {
    log.push(format!("copy:{from},{at},{bytes},seg{seg}"));
}

/// The ported body. The integer argument is unused in canon.
pub fn stream_update(s: &mut StreamSound, io: Io) -> bool {
    if s.has_buffer && s.has_source {
        let playing = s.playing_status & 1 != 0;
        if playing {
            s.flags10 |= 0x20;
        } else {
            s.flags10 &= !0x20;
        }
        let loop_flags = s.flags08 & 0x400_0000 != 0 || s.flags08 & 0x200_0000 != 0;
        if io.playing_pred && loop_flags && s.stream.is_some() {
            let play = io.play_cursor;
            let mut reset = false;
            let mut bytes: u32;
            let last = s.stream.as_ref().unwrap().last_pos;
            if last > play {
                reset = true;
                bytes = s.buffer_size - last;
            } else if last < play {
                bytes = play - last;
            } else {
                return false;
            }
            let st = s.stream.as_mut().unwrap();
            match st.state {
                1 => {
                    if bytes < st.end - st.elapsed {
                        copy_seg(&mut s.log, st.elapsed, st.last_pos, bytes, SEG_A);
                        st.elapsed += bytes;
                    } else {
                        bytes = st.end - st.elapsed;
                        copy_seg(&mut s.log, st.elapsed, st.last_pos, bytes, SEG_A);
                        st.elapsed = 0;
                        st.state = 2;
                    }
                }
                2 => {
                    let mut looped = false;
                    let mut spill = 0;
                    if bytes > st.wrap - st.elapsed {
                        spill = bytes - (st.wrap - st.elapsed);
                        bytes = st.wrap - st.elapsed;
                        looped = true;
                    }
                    copy_seg(&mut s.log, st.elapsed, st.last_pos, bytes, SEG_B);
                    st.elapsed = (st.elapsed + bytes) % st.wrap;
                    if looped {
                        st.last_pos += bytes;
                        copy_seg(&mut s.log, st.elapsed, st.last_pos, spill, SEG_B);
                        st.elapsed = spill;
                    }
                }
                4 => {
                    if s.flags08 & 0x200_0000 != 0 {
                        st.elapsed = 0;
                        reset = true;
                        if s.buffer_size > st.length {
                            s.log.push("buf_stop".into());
                            s.log.push("buf_setpos:0".into());
                            bytes = st.length;
                            copy_seg(&mut s.log, 0, 0, bytes, SEG_C);
                            let rest = s.buffer_size - bytes;
                            s.log.push(format!("copy_null:0,{bytes},{rest}"));
                            st.state = 6;
                            s.log.push("buf_play:0,0,0".into());
                        } else {
                            s.log.push("buf_stop".into());
                            s.log.push("buf_setpos:0".into());
                            bytes = s.buffer_size;
                            copy_seg(&mut s.log, 0, 0, bytes, SEG_C);
                            s.log.push("buf_play:0,0,1".into());
                            st.state = 5;
                            st.elapsed += bytes;
                        }
                        st.last_pos = 0;
                        return false;
                    } else if s.flags08 & 0x400_0000 != 0 {
                        st.state = 3;
                        s.log.push("buf_stop".into());
                        s.log.push("buf_play:0,0,0".into());
                    }
                }
                5 => {
                    if bytes < st.length - st.elapsed {
                        copy_seg(&mut s.log, st.elapsed, st.last_pos, bytes, SEG_C);
                        st.elapsed += bytes;
                    } else {
                        s.log.push("buf_stop".into());
                        bytes = st.length - st.elapsed;
                        copy_seg(&mut s.log, st.elapsed, st.last_pos, bytes, SEG_C);
                        s.log.push("buf_play:0,0,0".into());
                        st.state = 6;
                        s.flags10 &= !0x20;
                        s.flags10 &= !0x40;
                    }
                }
                _ => {}
            }
            let st = s.stream.as_mut().unwrap();
            if reset {
                st.last_pos = 0;
            } else {
                st.last_pos = play;
            }
        } else if io.playing_pred && s.flags08 & 0x100_0000 != 0 {
            if s.flags10 & 0x100_000 == 0 && io.manager_flags & 1 != 0 {
                s.flags10 |= 0x100_000;
                s.log.push("v34".into());
            } else if s.flags10 & 0x100_000 != 0 && io.manager_flags & 1 == 0 {
                s.flags10 &= !0x100_000;
                s.log.push("v30:0".into());
            }
            if s.flags10 & 0x100_000 == 0 {
                let pos = io.play_cursor;
                let rate = ((io.avg_bytes_per_sec as f32) as f64 / 1000.0) as i32;
                let played_ms = ((pos as f32) as f64 / ((io.avg_bytes_per_sec as f32) as f64 / 1000.0)) as u32;
                let elapsed_value = io.fade_start.wrapping_sub(s.state2);
                let mut error: i32 = 0;
                if played_ms > elapsed_value {
                    error = -((played_ms - elapsed_value) as i32);
                } else if played_ms < elapsed_value {
                    error = (elapsed_value - played_ms) as i32;
                }
                if error > 50 || error < -50 {
                    let mut new_pos = error * rate + pos as i32;
                    let mut released = false;
                    if (new_pos as f64) > (s.size * rate) as f64 * io.gate {
                        s.volume = 100;
                        s.state2 = 0;
                        s.flags08 &= !0x100_0000;
                        s.log.push("v38".into());
                        released = true;
                    } else if new_pos > s.size * rate {
                        new_pos = s.size * rate;
                    } else if new_pos < 0 {
                        new_pos = 0;
                    }
                    if !released {
                        s.log.push(format!("buf_setpos:{new_pos}"));
                    }
                }
            }
        }
    }
    s.log.push("v40".into());
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(state: i32) -> StreamSound {
        let mut s = StreamSound { has_buffer: true, has_source: true, flags08: 0x200_0000, buffer_size: 1000, ..Default::default() };
        s.stream = Some(Stream { state, elapsed: 0, end: 500, wrap: 400, length: 300, last_pos: 0 });
        s
    }
    fn io(play: u32) -> Io {
        Io { playing_pred: true, play_cursor: play, gate: 1.5, ..Default::default() }
    }

    // Precondition: cursors equal -> immediate false, no v40, no copy.
    #[test]
    fn equal_cursor_early_false() {
        let mut s = sound(1);
        assert!(!stream_update(&mut s, io(0)));
        assert!(s.log.0.is_empty());
    }

    // Precondition: state 1, bytes=100 < remaining 500 -> one copy,
    // elapsed advances, last_pos becomes the play cursor, returns true.
    #[test]
    fn state1_partial() {
        let mut s = sound(1);
        assert!(stream_update(&mut s, io(100)));
        let st = s.stream.as_ref().unwrap();
        assert_eq!(st.elapsed, 100);
        assert_eq!(st.last_pos, 100);
        assert_eq!(s.log.0[0], "copy:0,0,100,seg1");
        assert_eq!(s.log.0[1], "v40");
    }

    // Boundary: state 1, bytes exactly equals remaining (500) -> the
    // else arm: copy 500, elapsed resets, state becomes 2.
    #[test]
    fn state1_exact_end() {
        let mut s = sound(1);
        assert!(stream_update(&mut s, io(500)));
        let st = s.stream.as_ref().unwrap();
        assert_eq!(st.elapsed, 0);
        assert_eq!(st.state, 2);
    }

    // Precondition: state 2, elapsed 350, wrap 400, bytes 100 > 50
    // remaining -> spill 50: copy 50, elapsed wraps to 0, last advances
    // by 50, second copy of 50, elapsed = 50.
    #[test]
    fn state2_spill() {
        let mut s = sound(2);
        s.stream.as_mut().unwrap().elapsed = 350;
        assert!(stream_update(&mut s, io(100)));
        let st = s.stream.as_ref().unwrap();
        assert_eq!(st.elapsed, 50);
        assert_eq!(st.last_pos, 100);
        assert_eq!(s.log.count("copy:"), 2);
    }

    // Precondition: state 4 with the restart flag, buffer 1000 >
    // length 300 -> copies 300 + null-fill 700, state 6, returns false
    // (no v40).
    #[test]
    fn state4_restart_long() {
        let mut s = sound(4);
        assert!(!stream_update(&mut s, io(10)));
        let st = s.stream.as_ref().unwrap();
        assert_eq!(st.state, 6);
        assert_eq!(st.last_pos, 0);
        assert_eq!(s.log.count("v40"), 0);
        assert!(s.log.0.iter().any(|e| e == "copy_null:0,300,700"));
    }

    // Boundary: state 4, buffer_size == length -> the else arm:
    // play with looping flag 1, state 5, elapsed += buffer_size.
    #[test]
    fn state4_restart_equal() {
        let mut s = sound(4);
        s.buffer_size = 300;
        assert!(!stream_update(&mut s, io(10)));
        let st = s.stream.as_ref().unwrap();
        assert_eq!(st.state, 5);
        assert_eq!(st.elapsed, 300);
        assert!(s.log.0.iter().any(|e| e == "buf_play:0,0,1"));
    }

    // Precondition: state 5 finishing: elapsed 250, length 300,
    // bytes 100 >= remaining 50 -> stop, copy 50, play, state 6,
    // flags10 bits 0x20/0x40 cleared (0x20 was set by playing status 1).
    #[test]
    fn state5_finish() {
        let mut s = sound(5);
        s.playing_status = 1;
        s.flags10 = 0x40;
        s.stream.as_mut().unwrap().elapsed = 250;
        assert!(stream_update(&mut s, io(100)));
        let st = s.stream.as_ref().unwrap();
        assert_eq!(st.state, 6);
        assert_eq!(s.flags10 & 0x60, 0);
    }

    // Sync branch precondition: flags08 has only the sync bit; manager
    // flag bit0 set -> flags10 gains 0x100000 and v34 is called; the
    // sync computation is then skipped for this call.
    #[test]
    fn sync_pause_on() {
        let mut s = StreamSound { has_buffer: true, has_source: true, flags08: 0x100_0000, ..Default::default() };
        let io = Io { playing_pred: true, manager_flags: 1, gate: 1.5, ..Default::default() };
        assert!(stream_update(&mut s, io));
        assert_eq!(s.flags10 & 0x100_000, 0x100_000);
        assert_eq!(s.log.0[0], "v34");
    }

    // Sync math: avg 44100 -> rate = 44 (trunc of 44.1); pos 10000 ->
    // played_ms = trunc(10000/44.1) = 226; fade_start-state2 = 100 ->
    // error = -(226-100) = -126; |error| > 50 -> new_pos =
    // -126*44 + 10000 = 4456; size*rate = 200*44 = 8800; 4456 <= 8800
    // and <= 8800*1.5 -> reposition to 4456.
    #[test]
    fn sync_reposition() {
        let mut s = StreamSound { has_buffer: true, has_source: true, flags08: 0x100_0000, size: 200, state2: 0, ..Default::default() };
        let io = Io { playing_pred: true, play_cursor: 10000, avg_bytes_per_sec: 44100, fade_start: 100, gate: 1.5, ..Default::default() };
        assert!(stream_update(&mut s, io));
        assert!(s.log.0.iter().any(|e| e == "buf_setpos:4456"));
    }

    // Boundary: error exactly 50 -> no action. played 150 vs elapsed
    // value 100 -> error -50, not < -50.
    #[test]
    fn sync_error_boundary_50() {
        let mut s = StreamSound { has_buffer: true, has_source: true, flags08: 0x100_0000, size: 200, state2: 0, ..Default::default() };
        // avg 1000 -> rate 1, played = pos/1.0 = 150.
        let io = Io { playing_pred: true, play_cursor: 150, avg_bytes_per_sec: 1000, fade_start: 100, gate: 1.5, ..Default::default() };
        assert!(stream_update(&mut s, io));
        assert_eq!(s.log.count("buf_setpos"), 0);
    }

    // Sync overflow: new_pos beyond size*rate*gate -> release path:
    // volume 100, state2 0, sync flag cleared, v38 called, no setpos.
    #[test]
    fn sync_release() {
        let mut s = StreamSound { has_buffer: true, has_source: true, flags08: 0x100_0000, size: 10, state2: 0, volume: 7, ..Default::default() };
        // avg 1000 -> rate 1; played = 100000; elapsed value 0 ->
        // error = -100000; new_pos = -100000 + 100000 = 0... choose
        // fade_start large instead: played 100, elapsed value 100000
        // -> error = 99900; new_pos = 99900 + 100 = 100000 >
        // 10*1*1.5 = 15 -> release.
        let io = Io { playing_pred: true, play_cursor: 100, avg_bytes_per_sec: 1000, fade_start: 100000, gate: 1.5, ..Default::default() };
        assert!(stream_update(&mut s, io));
        assert_eq!(s.volume, 100);
        assert_eq!(s.flags08 & 0x100_0000, 0);
        assert_eq!(s.log.count("buf_setpos"), 0);
    }

    // f32 representability boundary: avg = 2^24+1 rounds to 16777216.0
    // in f32, so rate = 16777 (trunc of 16777.216) — derived in MAPPING.
    #[test]
    fn sync_rate_f32_rounding() {
        let mut s = StreamSound { has_buffer: true, has_source: true, flags08: 0x100_0000, size: 100000, state2: 0, ..Default::default() };
        // played = trunc(16777216.0 / 16777.216) = 1000 (the f64
        // quotient is exactly 1000.0, verified by re-computation).
        // error = -1000; new_pos = -1000*16777 + 16777216 = 216.
        let io = Io { playing_pred: true, play_cursor: 16777216, avg_bytes_per_sec: 16777217, fade_start: 0, gate: 1.5, ..Default::default() };
        assert!(stream_update(&mut s, io));
        assert!(s.log.0.iter().any(|e| e == "buf_setpos:216"), "log: {:?}", s.log.0);
    }
}
