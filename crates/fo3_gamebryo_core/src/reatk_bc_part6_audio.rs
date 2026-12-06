//! Audio cache lookup (ledger S023:465). The cache is a list of
//! cached sounds; positions are indices into the list order. The
//! critical-section, sound factory, random source and element
//! deletion are named seams.

/// One cached sound.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct CachedSound {
    pub flags: u32,
    pub sound_hash: u32,
    pub directory_hash: u32,
}

/// Seams for the lookup.
#[derive(Clone, Copy)]
pub struct AudioHooks {
    pub enter_lock: fn(),
    pub leave_lock: fn(),
    /// The C library random entry; only its value mod 3 / mod 2 is
    /// observed, in the original's call order.
    pub rand_value: fn() -> i32,
    /// Factory create: returns a fresh sound value.
    pub new_sound: fn() -> CachedSound,
    /// Copy-from seam: (destination, source, full=1).
    pub copy_from: fn(&mut CachedSound, &CachedSound, i32),
    /// Delete an element removed from the cache for good.
    pub delete_sound: fn(CachedSound),
}

/// The cache: sound storage plus the list order (head first).
#[derive(Default)]
pub struct AudioCache {
    pub sounds: Vec<CachedSound>,
    /// List of indices into `sounds`, head first.
    pub list: Vec<usize>,
}

impl AudioCache {
    fn remove_at(&mut self, pos: usize) -> CachedSound {
        let idx = self.list.remove(pos);
        self.sounds[idx]
    }
    fn add_head(&mut self, sound: CachedSound) {
        // The original re-adds the same element object; in this
        // model the value is appended to storage and linked at head.
        self.sounds.push(sound);
        self.list.insert(0, self.sounds.len() - 1);
    }
}

/// Lookup trace: randomize is set only when a directory hash is
/// given and the sound hash is zero. The lock is entered; the list
/// is walked from the head. On an exact sound-hash match: a new
/// sound is created, its flags are set to flags_to_apply, it copies
/// from the matched sound (full=1), its flags are set again; the
/// matched node is removed at the current position; when the
/// matched sound's flags lack 0x20000000 it is re-added at the head,
/// otherwise it is deleted; the lock is left and the new sound is
/// returned. On a directory-only match (equal, non-zero directory
/// hashes): if a previous close match exists and randomize is on
/// and rand() % 3 == 0, the previous close match becomes the
/// alternate; then the current sound becomes the close match with
/// its position remembered. After the walk: if randomize is on,
/// an alternate exists, a close match exists and rand() % 2 == 0,
/// the alternate takes over. If a close match exists it is removed
/// at its remembered position, re-added at the head, and a new
/// sound is created and filled from it exactly as in the exact
/// branch. The lock is left and the result (possibly none) returned.
pub fn audio_cache_lookup(
    cache: &mut AudioCache,
    sound_hash: u32,
    directory_hash: u32,
    flags_to_apply: u32,
    hooks: AudioHooks,
) -> Option<CachedSound> {
    let mut randomize = false;
    if directory_hash != 0 && sound_hash == 0 {
        randomize = true;
    }
    (hooks.enter_lock)();
    let mut iter: Option<usize> = if cache.list.is_empty() { None } else { Some(0) };
    let mut last_match: Option<usize> = None;
    let mut alt_match: Option<usize> = None;
    let mut result: Option<CachedSound> = None;
    let mut close_match: Option<CachedSound> = None;
    let mut close_match_alternate: Option<CachedSound> = None;
    while let Some(pos) = iter {
        let sound = cache.sounds[cache.list[pos]];
        if sound_hash == sound.sound_hash {
            let mut fresh = (hooks.new_sound)();
            fresh.flags = flags_to_apply;
            (hooks.copy_from)(&mut fresh, &sound, 1);
            fresh.flags = flags_to_apply;
            result = Some(fresh);
            cache.remove_at(pos);
            if sound.flags & 0x2000_0000 == 0 {
                cache.add_head(sound);
            } else {
                (hooks.delete_sound)(sound);
            }
            (hooks.leave_lock)();
            return result;
        } else if directory_hash == sound.directory_hash && sound.directory_hash != 0 {
            if close_match.is_some() && randomize && (hooks.rand_value)() % 3 == 0 {
                close_match_alternate = close_match;
                alt_match = last_match;
            }
            close_match = Some(sound);
            last_match = Some(pos);
        }
        iter = if pos + 1 < cache.list.len() {
            Some(pos + 1)
        } else {
            None
        };
    }
    if randomize
        && close_match_alternate.is_some()
        && close_match.is_some()
        && (hooks.rand_value)() % 2 == 0
    {
        close_match = close_match_alternate;
        last_match = alt_match;
    }
    if let Some(close) = close_match {
        let pos = last_match.expect("close match always records its position");
        cache.remove_at(pos);
        cache.add_head(close);
        let mut fresh = (hooks.new_sound)();
        fresh.flags = flags_to_apply;
        (hooks.copy_from)(&mut fresh, &close, 1);
        fresh.flags = flags_to_apply;
        result = Some(fresh);
    }
    (hooks.leave_lock)();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static RAND_SCRIPT: Mutex<Vec<i32>> = Mutex::new(Vec::new());
    fn take() -> Vec<String> {
        std::mem::take(&mut *LOG.lock().unwrap())
    }
    fn log(s: String) {
        LOG.lock().unwrap().push(s);
    }
    fn enter() {
        log("enter".into());
    }
    fn leave() {
        log("leave".into());
    }
    fn rand_value() -> i32 {
        let mut s = RAND_SCRIPT.lock().unwrap();
        if s.is_empty() {
            1
        } else {
            s.remove(0)
        }
    }
    fn new_sound() -> CachedSound {
        log("new".into());
        CachedSound { flags: 0xFFFF, sound_hash: 0, directory_hash: 0 }
    }
    fn copy_from(dst: &mut CachedSound, src: &CachedSound, full: i32) {
        log(format!("copy:{}:{}", src.sound_hash, full));
        let flags = dst.flags;
        *dst = *src;
        dst.flags = flags;
    }
    fn delete_sound(s: CachedSound) {
        log(format!("delete:{}", s.sound_hash));
    }
    const HOOKS: AudioHooks = AudioHooks {
        enter_lock: enter,
        leave_lock: leave,
        rand_value,
        new_sound,
        copy_from,
        delete_sound,
    };

    fn cache_of(sounds: Vec<CachedSound>) -> AudioCache {
        let list = (0..sounds.len()).collect();
        AudioCache { sounds, list }
    }
    fn snd(hash: u32, dir: u32, flags: u32) -> CachedSound {
        CachedSound { flags, sound_hash: hash, directory_hash: dir }
    }

    #[test]
    fn exact_match_readds_sound() {
        take();
        *RAND_SCRIPT.lock().unwrap() = vec![];
        let mut c = cache_of(vec![snd(10, 1, 0), snd(20, 2, 0)]);
        let r = audio_cache_lookup(&mut c, 20, 0, 0x77, HOOKS).unwrap();
        assert_eq!(r.flags, 0x77);
        assert_eq!(r.sound_hash, 20);
        assert_eq!(take(), vec!["enter", "new", "copy:20:1", "leave"]);
        // matched sound was removed then re-added at head
        assert_eq!(c.list.len(), 2);
        assert_eq!(c.sounds[c.list[0]].sound_hash, 20);
        assert_eq!(c.sounds[c.list[1]].sound_hash, 10);
    }

    #[test]
    fn exact_match_flagged_sound_is_deleted() {
        take();
        let mut c = cache_of(vec![snd(20, 2, 0x2000_0000)]);
        let r = audio_cache_lookup(&mut c, 20, 0, 0x77, HOOKS).unwrap();
        assert_eq!(r.sound_hash, 20);
        assert_eq!(take(), vec!["enter", "new", "copy:20:1", "delete:20", "leave"]);
        assert!(c.list.is_empty());
    }

    #[test]
    fn directory_match_after_walk() {
        take();
        *RAND_SCRIPT.lock().unwrap() = vec![];
        let mut c = cache_of(vec![snd(10, 5, 0), snd(11, 5, 0)]);
        // sound_hash 99 matches nothing; directory 5 matches both;
        // the close match ends as the LAST directory match (hash 11)
        let r = audio_cache_lookup(&mut c, 99, 5, 0x33, HOOKS).unwrap();
        assert_eq!(r.sound_hash, 11);
        assert_eq!(r.flags, 0x33);
        assert_eq!(take(), vec!["enter", "new", "copy:11:1", "leave"]);
        // close match moved to head
        assert_eq!(c.sounds[c.list[0]].sound_hash, 11);
    }

    #[test]
    fn no_match_returns_none() {
        take();
        let mut c = cache_of(vec![snd(10, 5, 0)]);
        assert_eq!(audio_cache_lookup(&mut c, 99, 7, 0x33, HOOKS), None);
        assert_eq!(take(), vec!["enter", "leave"]);
    }

    #[test]
    fn randomize_alternate_takeover() {
        take();
        // two directory matches: at the second, rand%3==0 makes the
        // first match the alternate; after the walk rand%2==0 makes
        // the alternate take over, so the result copies hash 10.
        *RAND_SCRIPT.lock().unwrap() = vec![0, 0];
        let mut c = cache_of(vec![snd(10, 5, 0), snd(11, 5, 0)]);
        let r = audio_cache_lookup(&mut c, 0, 5, 0x33, HOOKS).unwrap();
        assert_eq!(r.sound_hash, 10);
        assert_eq!(take(), vec!["enter", "new", "copy:10:1", "leave"]);
    }
}
