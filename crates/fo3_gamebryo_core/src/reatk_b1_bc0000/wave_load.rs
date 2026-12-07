//! Port of the canon function at 0x00bdba40: load a wave file through
//! the multimedia IO seam, with three missing-file fallbacks, padding
//! computation, a byte-by-byte read loop, and an optional sampler
//! (loop envelope) chunk. Seam inputs: device/caps presence, open
//! attempt results, chunk results, format fields, allocation result,
//! sampler values, and the read-advance failure point. Seam outputs:
//! log lines for every OS/allocator call and the finish helper.

use crate::reatk_b1_bc0000::common::SeamLog;

pub const RADIO_PATH: &str = "Data\\Sound\\FX\\UI\\RADIO\\TEMP_radioassetmissing.wav";
pub const VOICE_PATH: &str = "Data\\Sound\\FX\\TEMP_Missing_Voice_Asset.wav";
pub const SILENT_PATH: &str = "Data\\Sound\\FX\\silent_lp.wav";

#[derive(Clone, Debug)]
pub struct WaveSound {
    pub flags: u32,
    pub state_flags: u32,
    pub file_name: String,
    pub data_bytes: u32,
    pub unk14c: u32,
    pub desc_flags: u32,
    pub desc_bytes: u32,
    pub frequency: u32,
    pub duration: i32,
    pub loop_start: u32,
    pub loop_end: u32,
    pub allocated: u32,
    pub log: SeamLog,
}

impl Default for WaveSound {
    fn default() -> Self {
        WaveSound { flags: 0, state_flags: 0, file_name: String::new(), data_bytes: 0, unk14c: 0, desc_flags: 0, desc_bytes: 0, frequency: 0, duration: 0, loop_start: 0, loop_end: 0, allocated: 0, log: SeamLog::default() }
    }
}

#[derive(Clone, Debug)]
pub struct Io {
    /// Result of the pre-load attempt seam (only consulted when one of
    /// the gate flag bits is set).
    pub cached_ok: bool,
    pub device_present: bool,
    /// Open results: initial attempt, then one per fallback taken.
    pub open_results: Vec<bool>,
    pub riff_ok: bool,
    pub fmt_ok: bool,
    pub fmt_size_ok: bool,
    pub format_tag_pcm: bool,
    pub data_chunk_size: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
    pub samples_per_sec: u32,
    pub caps_free_hw: bool,
    pub special_category: bool,
    pub alloc_ok: bool,
    /// Iteration index at which the buffered read advance fails.
    pub advance_fail_at: Option<u32>,
    pub smpl_found: bool,
    pub sampler_loop_start: u32,
    pub sampler_loop_end: u32,
}

impl Default for Io {
    fn default() -> Self {
        Io { cached_ok: false, device_present: true, open_results: vec![true], riff_ok: true, fmt_ok: true, fmt_size_ok: true, format_tag_pcm: true, data_chunk_size: 0, channels: 1, bits_per_sample: 16, samples_per_sec: 44100, caps_free_hw: false, special_category: false, alloc_ok: true, advance_fail_at: None, smpl_found: false, sampler_loop_start: 0, sampler_loop_end: 0 }
    }
}

fn finish(s: &mut WaveSound, v: bool) -> bool {
    s.log.push(format!("finish:{v}"));
    v
}

fn open_attempt(s: &mut WaveSound, io: &Io, idx: usize) -> bool {
    let name = s.file_name.clone();
    s.log.push(format!("open:{name}"));
    io.open_results.get(idx).copied().unwrap_or(false)
}

pub fn wave_load(s: &mut WaveSound, io: &Io) -> bool {
    s.log.push("set1000:true".to_string());
    if !io.device_present {
        return finish(s, false);
    }
    if s.flags & 4 != 0 || s.flags & 0x40_0000 != 0 || s.flags & 0x10_0000 != 0 {
        if io.cached_ok {
            return finish(s, true);
        }
    }
    // Extension rewrite: first ".mp3", else first ".ogg"; bytes 1..4
    // become 'w','a','v'.
    let mut name = s.file_name.clone();
    if let Some(pos) = name.find(".mp3").or_else(|| name.find(".ogg")) {
        let bytes = unsafe { name.as_bytes_mut() };
        bytes[pos + 1] = b'w';
        bytes[pos + 2] = b'a';
        bytes[pos + 3] = b'v';
        s.file_name = name;
    }
    s.log.push("original_buffer:clear".to_string());
    let mut attempt = 0usize;
    if !open_attempt(s, io, attempt) {
        s.log.push(format!("msg_could_not_open:{}", s.file_name));
        let file_flags = s.flags;
        let fallback = if file_flags & 0x40_0000 != 0 || file_flags & 0x10_0000 != 0 {
            Some(RADIO_PATH)
        } else if file_flags & 4 != 0 {
            Some(VOICE_PATH)
        } else if io.special_category {
            s.flags = file_flags & !0x200_0000;
            s.flags &= !0x400_0000;
            Some(SILENT_PATH)
        } else {
            None
        };
        match fallback {
            None => return finish(s, false),
            Some(path) => {
                s.file_name = path.to_string();
                s.log.push("rename_seam:true".to_string());
                attempt += 1;
                if !open_attempt(s, io, attempt) {
                    return finish(s, false);
                }
            }
        }
    }
    if !io.riff_ok {
        s.log.push("close".to_string());
        return finish(s, false);
    }
    if !io.fmt_ok {
        s.log.push("close".to_string());
        return false;
    }
    if !io.fmt_size_ok {
        s.log.push("close".to_string());
        return false;
    }
    s.log.push("read_format".to_string());
    if !io.format_tag_pcm {
        s.log.push("close".to_string());
        return false;
    }
    s.log.push("ascend".to_string());
    let cksize = io.data_chunk_size;
    s.data_bytes = cksize;
    s.unk14c = cksize;
    if io.channels > 1 && (s.flags & 1 == 0 || s.flags & 2 != 0) {
        s.flags |= 1;
        s.flags &= !2;
        if s.flags & 0x800_0000 == 0 {
            s.log.push("msg_multichannel".to_string());
        }
    }
    if s.flags & 1 != 0 {
        s.desc_flags = 0x40;
        s.log.push("guid:A".to_string());
    } else {
        s.desc_flags = 0x30010;
        if io.caps_free_hw {
            s.log.push("guid:B".to_string());
        } else {
            s.log.push("guid:A".to_string());
        }
    }
    s.desc_flags |= 0x2a0;
    s.desc_bytes = s.data_bytes;
    s.frequency = io.samples_per_sec;
    let samples_per_ms = s.frequency / 1000;
    let bytes_per_sample = io.bits_per_sample as u32 / 8;
    let duration = s.data_bytes / bytes_per_sample / samples_per_ms;
    s.duration = duration as i32;
    let mut padding: u32 = 0;
    if duration <= 150 && !io.special_category {
        s.desc_flags &= !0x200;
        padding = ((250i32 - duration as i32) as u32)
            .wrapping_mul(bytes_per_sample)
            .wrapping_mul(samples_per_ms);
    }
    if !io.special_category {
        let scaled = s.data_bytes as f32 * 0.2f32;
        let low = (bytes_per_sample * 500 * samples_per_ms) as f32;
        let high = (bytes_per_sample * 1000 * samples_per_ms) as f32;
        padding = padding.wrapping_add(scaled.max(low).min(high) as u32);
    }
    let allocation = cksize.wrapping_add(padding);
    if !io.alloc_ok {
        s.log.push("close".to_string());
        return finish(s, false);
    }
    s.allocated = allocation;
    s.log.push(format!("alloc_zero:{allocation}"));
    let mut copied = 0u32;
    for i in 0..cksize {
        if io.advance_fail_at == Some(i) {
            s.log.push("close".to_string());
            return finish(s, false);
        }
        copied += 1;
    }
    s.log.push(format!("bytes_copied:{copied}"));
    s.data_bytes = s.data_bytes.wrapping_add(padding);
    s.desc_bytes = s.data_bytes;
    s.unk14c = s.desc_bytes;
    s.duration = (s.data_bytes / bytes_per_sample / samples_per_ms) as i32;
    if s.flags & 0x600_0000 != 0 {
        s.log.push("ascend".to_string());
        if !io.smpl_found {
            s.log.push("close".to_string());
            s.log.push("msg_missing_smpl".to_string());
            return finish(s, false);
        }
        s.loop_start = io.sampler_loop_start;
        s.loop_end = io.sampler_loop_end;
    }
    s.log.push("close".to_string());
    finish(s, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(name: &str) -> WaveSound {
        let mut s = WaveSound::default();
        s.file_name = name.to_string();
        s
    }

    // Precondition: ".mp3" name rewrites to ".wav" before opening.
    // data 1000 bytes, bps 2, spm 44 -> duration 11, padding 65032
    // (MAPPING self-check), final data_bytes 66032, duration
    // 66032/2/44 = 750.
    #[test]
    fn mp3_rewrite_and_padding() {
        let mut s = sound("music.mp3");
        let io = Io { data_chunk_size: 1000, ..Default::default() };
        assert!(wave_load(&mut s, &io));
        assert_eq!(s.file_name, "music.wav");
        assert_eq!(s.allocated, 66032);
        assert_eq!(s.data_bytes, 66032);
        assert_eq!(s.duration, 750);
    }

    // Precondition: no extension match -> name unchanged.
    #[test]
    fn no_extension_match() {
        let mut s = sound("music.wav");
        let io = Io { data_chunk_size: 0, samples_per_sec: 44100, ..Default::default() };
        // duration division: data 0 -> duration 0; padding base
        // (250)*2*44 = 22000, extra min(max(0, 44000), 88000) = 44000.
        assert!(wave_load(&mut s, &io));
        assert_eq!(s.file_name, "music.wav");
        assert_eq!(s.allocated, 66000);
    }

    // Precondition: open fails, flag 4 set -> voice fallback path,
    // second open succeeds.
    #[test]
    fn voice_fallback() {
        let mut s = sound("a.ogg");
        s.flags = 4;
        let io = Io { open_results: vec![false, true], cached_ok: false, data_chunk_size: 0, ..Default::default() };
        assert!(wave_load(&mut s, &io));
        assert_eq!(s.file_name, VOICE_PATH);
    }

    // Precondition: open fails with no fallback condition -> finish
    // false after exactly one open attempt.
    #[test]
    fn open_fail_no_fallback() {
        let mut s = sound("a.wav");
        let io = Io { open_results: vec![false], ..Default::default() };
        assert!(!wave_load(&mut s, &io));
        assert_eq!(s.log.count("open:"), 1);
        assert_eq!(s.log.count("finish:false"), 1);
    }

    // Precondition: open fails, special category -> flag bits
    // 0x2000000/0x4000000 cleared from the flags field, silent path.
    #[test]
    fn silent_fallback_clears_flags() {
        let mut s = sound("a.wav");
        s.flags = 0x600_0000;
        let io = Io { open_results: vec![false, true], special_category: true, data_chunk_size: 0, ..Default::default() };
        assert!(wave_load(&mut s, &io));
        assert_eq!(s.flags & 0x600_0000, 0);
        assert_eq!(s.file_name, SILENT_PATH);
    }

    // Precondition: gate flag set and cached load succeeds -> finish
    // true before any open.
    #[test]
    fn cached_shortcut() {
        let mut s = sound("a.mp3");
        s.flags = 0x10_0000;
        let io = Io { cached_ok: true, ..Default::default() };
        assert!(wave_load(&mut s, &io));
        assert_eq!(s.log.count("open:"), 0);
    }

    // Boundary: fmt chunk missing -> plain false (no finish entry).
    #[test]
    fn fmt_missing_plain_false() {
        let mut s = sound("a.wav");
        let io = Io { fmt_ok: false, ..Default::default() };
        assert!(!wave_load(&mut s, &io));
        assert_eq!(s.log.count("finish:"), 0);
    }

    // Precondition: multichannel with neither flag bit -> flags gain
    // bit 1, lose bit 2; desc flags become 0x40 | 0x2a0 = 0x2e0, then
    // duration 11 <= 150 clears 0x200 -> 0xe0.
    #[test]
    fn multichannel_forces_2d() {
        let mut s = sound("a.wav");
        let io = Io { data_chunk_size: 1000, channels: 2, ..Default::default() };
        assert!(wave_load(&mut s, &io));
        assert_eq!(s.flags & 1, 1);
        assert_eq!(s.desc_flags, 0xe0);
        assert!(s.log.0.iter().any(|e| e == "guid:A"));
    }

    // Precondition: loop flags set, smpl chunk missing -> close, log
    // message, finish false.
    #[test]
    fn missing_smpl() {
        let mut s = sound("a.wav");
        s.flags = 0x200_0000;
        let io = Io { data_chunk_size: 100, smpl_found: false, ..Default::default() };
        assert!(!wave_load(&mut s, &io));
        assert!(s.log.0.iter().any(|e| e == "msg_missing_smpl"));
    }

    // Precondition: smpl present -> loop start/end recorded from the
    // sampler seam inputs (offsets 44/52 in the chunk, see MAPPING).
    #[test]
    fn smpl_present() {
        let mut s = sound("a.wav");
        s.flags = 0x400_0000;
        let io = Io { data_chunk_size: 100, smpl_found: true, sampler_loop_start: 111, sampler_loop_end: 222, ..Default::default() };
        assert!(wave_load(&mut s, &io));
        assert_eq!(s.loop_start, 111);
        assert_eq!(s.loop_end, 222);
    }

    // Precondition: read advance fails at byte 5 of 100 -> finish
    // false, no bytes_copied entry.
    #[test]
    fn advance_failure() {
        let mut s = sound("a.wav");
        let io = Io { data_chunk_size: 100, advance_fail_at: Some(5), ..Default::default() };
        assert!(!wave_load(&mut s, &io));
        assert_eq!(s.log.count("bytes_copied"), 0);
    }
}
