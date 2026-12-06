//! 006fcb20: idle animation group selection.
//! Trace: resolve obj (arg or own), read flags, derive mode, resolve ref,
//! derive force, derive level, pick id via seam, resolve via obj seam.

pub struct IdleGroupIn {
    pub obj: bool,
    pub fallback_obj: bool,
    pub flags: u32,
    pub has_process: bool,
    pub proc_busy: bool,
    pub proc_state: bool,
    /// Level-table index of the resolved ref (ref.unk08.unk0f4), if a ref exists.
    pub ref_level: Option<i32>,
    pub get_mode: bool,
    pub f7110: bool,
    pub unk0f8: bool,
    pub is_player: bool,
    pub player_field: bool,
}

pub fn idle_group(
    inp: &IdleGroupIn,
    kind: i32,
    target: i32,
    direct: bool,
    level_table: &[i32],
    mut pick: impl FnMut(i32, i32, i32, bool) -> u16,
    resolve: impl Fn(u16, i32) -> u16,
) -> u16 {
    if !inp.obj && !inp.fallback_obj {
        return 0xff;
    }
    let mode = if inp.flags & 0x800 != 0 {
        2
    } else if inp.flags & 0x2000 != 0 {
        3
    } else if inp.flags & 0x400 != 0 {
        1
    } else {
        0
    };
    let ref_present = target != -1 && inp.ref_level.is_some();
    let force = (!inp.get_mode && (inp.f7110 || inp.unk0f8))
        || inp.proc_busy
        || (inp.is_player && inp.player_field)
        || (ref_present && (target != 0 || inp.proc_busy || (inp.f7110 && kind != 0x8b)));
    let mut level = 0;
    if force || direct {
        if ref_present && !direct {
            level = level_table[inp.ref_level.unwrap() as usize];
        } else {
            level = 1;
        }
    }
    let state = if inp.has_process { inp.proc_state } else { false };
    let id = pick(mode, level, kind, state);
    resolve(id, 0)
}
