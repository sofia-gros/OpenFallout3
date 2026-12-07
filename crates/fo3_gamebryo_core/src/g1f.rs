//! g1f: 0055a790 (NPC template copy), 00550950 (creature template copy).
use crate::common::*;

#[derive(Clone, Copy)]
pub struct CopySource {
    pub type_ok: bool,
    pub has_data: bool,
    pub flag_ok: bool,
}

/// Change-flag queries in canon order.
pub const QUERY_ORDER: [u32; 10] = [9, 8, 7, 6, 0, 1, 2, 3, 4, 5];

#[derive(Default)]
pub struct NpcCopyIn {
    pub self_has_data: bool,
    /// flag-query seam result for the self template (canon FUN_0044f5d0
    /// evaluated on whichever template is selected)
    pub self_flag_ok: bool,
    pub source: Option<CopySource>,
    /// result of the self template seam when the flag-query seam fails
    pub self_template: bool,
    pub own_flags: u32,
    pub source_flags: u32,
    pub change: [bool; 10],
    pub npc_v144: bool,
    pub leveled_present: bool,
}

/// Which fallback canon constructs when no template is selected.
#[derive(Clone, Copy, PartialEq)]
enum FallbackKind {
    /// 0055a790: fallback NPC with default race/class + SetFlag(0x400).
    Npc,
    /// 00550950: a default creature whose only preset is its combat style.
    Creature,
}

fn select_template(
    t: &mut Trace,
    self_has_data: bool,
    self_flag_ok: bool,
    source: &Option<CopySource>,
    self_template: bool,
    type_ok_expected: bool,
    fallback: FallbackKind,
) -> Option<bool> {
    // returns Some(is_fallback)
    // Canon selection: the self-template seam result is taken first, then
    // overwritten by the source when the source is present and its type
    // matches. The reset branch is evaluated on the SELECTED template.
    enum Selected<'a> {
        Source(&'a CopySource),
        SelfTemplate,
        Fallback,
    }
    let selected = match source {
        Some(s) if s.type_ok == type_ok_expected && s.type_ok => Selected::Source(s),
        _ if self_template => Selected::SelfTemplate,
        _ => Selected::Fallback,
    };
    match selected {
        Selected::Fallback => {
            ev(t, "template:fallback".into());
            match fallback {
                FallbackKind::Npc => {
                    ev(t, "fallback:race-class".into());
                    ev(t, "setflag:1024".into());
                }
                FallbackKind::Creature => {
                    ev(t, "fallback:default-creature".into());
                    ev(t, "preset:combat-style".into());
                }
            }
            Some(true)
        }
        Selected::Source(s) => {
            if s.has_data && !s.flag_ok {
                ev(t, "template:reset:0".into());
            }
            Some(false)
        }
        Selected::SelfTemplate => {
            if self_has_data && !self_flag_ok {
                ev(t, "template:reset:0".into());
            }
            Some(false)
        }
    }
}

pub fn npc_copy(inp: &NpcCopyIn) -> (Trace, Option<u32>) {
    let mut t = Vec::new();
    let mut merged = None;
    if !inp.self_has_data && inp.source.is_none() {
        return (t, merged);
    }
    let _ = select_template(&mut t, inp.self_has_data, inp.self_flag_ok, &inp.source, inp.self_template, true, FallbackKind::Npc);
    for &n in &QUERY_ORDER {
        if !inp.change[n as usize] {
            continue;
        }
        match n {
            9 => ev(&mut t, "copy:script".into()),
            8 => ev(&mut t, "copy:container".into()),
            7 => {
                ev(&mut t, "copy:fullname".into());
                let own = inp.own_flags & 0xef9f_5df5;
                let src = inp.source_flags & 0x1060_a20a;
                merged = Some(own | src);
                ev(&mut t, format!("flags:{}", own | src));
            }
            6 => {
                ev(&mut t, "copy:comp94".into());
                ev(&mut t, "npc:apply-template".into());
                ev(&mut t, "copy:level".into());
                ev(&mut t, "npc:post-level".into());
                ev(&mut t, "copy:compd4".into());
            }
            0 => {
                ev(&mut t, "copy:base-fields".into());
                ev(&mut t, "copy:skills-flag".into());
            }
            1 => {
                ev(&mut t, "copy:stats".into());
                ev(&mut t, "copybytes:skills:14".into());
                ev(&mut t, "copybytes:offsets:14".into());
            }
            2 => ev(&mut t, "copy:comp2".into()),
            3 => ev(&mut t, "copy:comp3".into()),
            4 => ev(&mut t, "copy:ai-a".into()),
            5 => ev(&mut t, "copy:ai-b".into()),
            _ => {}
        }
    }
    if inp.npc_v144 {
        ev(&mut t, "recalc-stats".into());
    }
    if inp.leveled_present {
        ev(&mut t, "leveled:set".into());
    }
    ev(&mut t, "finalise:1".into());
    (t, merged)
}

// ---------------- 00550950 ----------------

#[derive(Default)]
pub struct CreatureCopyIn {
    pub self_has_data: bool,
    /// flag-query seam result for the self template (see NpcCopyIn).
    pub self_flag_ok: bool,
    pub source: Option<CopySource>,
    pub self_template: bool,
    pub own_flags: u32,
    pub source_flags: u32,
    pub change: [bool; 10],
    pub own_sound_null: bool,
    pub source_has_sounds: bool,
    pub source_sound: bool,
    pub leveled_present: bool,
}

fn sound_resolution(t: &mut Trace, inp: &CreatureCopyIn) {
    if inp.source_has_sounds && inp.source_sound {
        ev(t, "sound:copy".into());
    } else {
        ev(t, "sound:set-creature".into());
    }
}

pub fn creature_copy(inp: &CreatureCopyIn) -> Trace {
    let mut t = Vec::new();
    if !inp.self_has_data && inp.source.is_none() {
        return t;
    }
    let _ = select_template(&mut t, inp.self_has_data, inp.self_flag_ok, &inp.source, inp.self_template, true, FallbackKind::Creature);
    for &n in &QUERY_ORDER {
        if !inp.change[n as usize] {
            continue;
        }
        match n {
            9 => ev(&mut t, "copy:script".into()),
            8 => ev(&mut t, "copy:inventory".into()),
            7 => {
                ev(&mut t, "copy:fullname".into());
                let own = inp.own_flags & !0x1070_220a;
                let src = inp.source_flags & 0x1070_220a;
                ev(&mut t, format!("flags:{}", own | src));
            }
            6 => {
                ev(&mut t, "copy:model".into());
                let own = inp.own_flags & !0x038f_8071;
                let src = inp.source_flags & 0x038f_8071;
                ev(&mut t, format!("flags:{}", own | src));
                sound_resolution(&mut t, inp);
                ev(&mut t, "copy:sound-level".into());
            }
            0 => ev(&mut t, "copy:base-fields".into()),
            1 => ev(&mut t, "copy:stats".into()),
            2 => ev(&mut t, "copy:comp2".into()),
            3 => ev(&mut t, "copy:spells".into()),
            4 => ev(&mut t, "copy:ai-a".into()),
            5 => ev(&mut t, "copy:ai-b".into()),
            _ => {}
        }
    }
    if inp.own_sound_null {
        sound_resolution(&mut t, inp);
    }
    if inp.leveled_present {
        ev(&mut t, "leveled:set".into());
    }
    ev(&mut t, "finalise:1".into());
    t
}
