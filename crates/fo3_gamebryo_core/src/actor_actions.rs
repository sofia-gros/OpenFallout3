// Group 5: serialize / action rows (3 rows).

use crate::process_model::{Obj, Seam, seam_call};

/// 0x00728a70 - record load.
/// seam 0x00709a40(stream) first.
/// if stream.version < 9: read (&old.byte,1) then (&old.value,4) [seam 0x006e0750]
/// read (&field_1a8, 1); read (&field_1a9, 1)
/// if stream.version < 9: read (&old.byte,1), (&old.value,4), (&old.value,4)
/// Reads are modelled as seam calls with (stream, field_offset, size);
/// offsets 0x1a8/0x1a9 are the canon field offsets; the scratch `old`
/// reads use offset -1 marker (stack local, no object field).
pub fn f_00728a70(seam: Seam, obj: &mut Obj, stream: i64, version: u32) {
    seam_call(seam, 0x00709a40, obj, &[stream]);
    if version < 9 {
        seam_call(seam, 0x006e0750, obj, &[stream, -1, 1]);
        seam_call(seam, 0x006e0750, obj, &[stream, -1, 4]);
    }
    seam_call(seam, 0x006e0750, obj, &[stream, 0x1a8, 1]);
    seam_call(seam, 0x006e0750, obj, &[stream, 0x1a9, 1]);
    if version < 9 {
        seam_call(seam, 0x006e0750, obj, &[stream, -1, 1]);
        seam_call(seam, 0x006e0750, obj, &[stream, -1, 4]);
        seam_call(seam, 0x006e0750, obj, &[stream, -1, 4]);
    }
}

/// 0x00728300 - actor action start. Premises encode the canon guard
/// chain, evaluated in canon order with short-circuiting:
/// if seam 0x00766020() result non-null && its type == 0x16 -> return
/// if interrupted flag at +0xf8 -> return
/// if seam 0x00766ef0() && current_form == global player -> return
/// if mode != 0 && mode != 4 && mode != 9 -> return
/// if seam 0x006f73e0(2) -> return
/// partner = field +0x60; if !partner || disallowed(partner.first) ||
///   disallowed(partner.second) -> return
/// partner.prepare(); partner.set_ready(true);
/// if partner.partner_mode == 4 || field(+0x19c) == 9 { reset seam }
/// action = new (seam marker); partner.refresh();
/// if seam 0x00766020() { action seam 0x005a7510(that) }
/// if partner && partner.current_activity && activity seam 0x005a6400()
///   { seam 0x00704050(false) }
/// partner.notify(this); dispatch(action, false, true) seam
#[allow(clippy::too_many_arguments)]
pub fn f_00728300(seam: Seam, obj: &mut Obj, ctx_nonnull: bool, ctx_type: i32,
    interrupted: bool, form_check: bool, is_player_form: bool, mode: i32,
    blocked_seam: bool, partner: i64, disallowed_first: bool, disallowed_second: bool,
    partner_mode: i32, activity: bool, activity_check: bool) -> bool {
    if ctx_nonnull && ctx_type == 0x16 { return false; }
    if interrupted { return false; }
    if form_check && is_player_form { return false; }
    if mode != 0 && mode != 4 && mode != 9 { return false; }
    if blocked_seam { return false; }
    if partner == 0 || disallowed_first || disallowed_second { return false; }
    seam_call(seam, 0x00728300, obj, &[partner]);
    if partner_mode == 4 || obj.word(0x19c) == 9 { seam_call(seam, 0x00728300, obj, &[]); }
    if ctx_nonnull { seam_call(seam, 0x005a7510, obj, &[]); }
    if activity && activity_check { seam_call(seam, 0x00704050, obj, &[0]); }
    seam_call(seam, 0x00728300, obj, &[partner, 0, 1]);
    true
}

/// 0x00728520 - actor transition start; returns success.
/// Guard (all must hold, canon order): !blocked(+0xf8) && !is22c(false)
/// && !seam 0x006f6ff0() && !seam 0x006f7060(false) && !is438()
/// && (!reference || reference.count(+0x98) <= 1)
/// && (type214 == 0 || 4 || 9) && reference
/// Body: process.reset210; process.enable63c(true);
/// if ctx && ctx seam 0x005a6400() { seam 0x00704050(false) }
/// process.reset28; process.set_actor704(this);
/// set_reference2f4(reference, 0, 0); ++reference.count(+0x98) (modelled
/// on the reference Obj); process.set280(false); return true
#[allow(clippy::too_many_arguments)]
pub fn f_00728520(seam: Seam, obj: &mut Obj, reference: &mut Obj, blocked: bool,
    is22c: bool, seam_ff0: bool, seam_060: bool, is438: bool,
    reference_nonnull: bool, type214: i32, ctx_nonnull: bool, ctx_check: bool) -> bool {
    let count = reference.word(0x98);
    if !blocked && !is22c && !seam_ff0 && !seam_060 && !is438
        && (!reference_nonnull || count <= 1)
        && (type214 == 0 || type214 == 4 || type214 == 9) && reference_nonnull {
        seam_call(seam, 0x00728520, obj, &[1]);
        if ctx_nonnull && ctx_check { seam_call(seam, 0x00704050, obj, &[0]); }
        seam_call(seam, 0x00728520, obj, &[0]);
        reference.set_word(0x98, count + 1);
        seam_call(seam, 0x00728520, obj, &[0]);
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_boundary_728a70() {
        let mut o = Obj::new(None);
        let n = std::cell::Cell::new(0);
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { n.set(n.get() + 1); 0 };
        f_00728a70(&mut seam, &mut o, 0, 8);
        assert_eq!(n.get(), 1 + 2 + 2 + 3);
        n.set(0);
        f_00728a70(&mut seam, &mut o, 0, 9);
        assert_eq!(n.get(), 1 + 2);
        n.set(0);
        f_00728a70(&mut seam, &mut o, 0, 10);
        assert_eq!(n.get(), 3);
    }
    #[test]
    fn transition_728520() {
        let mut o = Obj::new(None);
        let mut r = Obj::new(None);
        r.set_word(0x98, 1);
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| 0i64;
        assert!(f_00728520(&mut seam, &mut o, &mut r, false, false, false, false, false, true, 4, false, false));
        assert_eq!(r.word(0x98), 2);
        // boundary: count 2 blocks; type 1 blocks; reference null blocks
        assert!(!f_00728520(&mut seam, &mut o, &mut r, false, false, false, false, false, true, 4, false, false));
        r.set_word(0x98, 0);
        assert!(!f_00728520(&mut seam, &mut o, &mut r, false, false, false, false, false, true, 1, false, false));
        assert!(!f_00728520(&mut seam, &mut o, &mut r, false, false, false, false, false, false, 0, false, false));
        assert!(f_00728520(&mut seam, &mut o, &mut r, false, false, false, false, false, true, 9, false, false));
        assert!(f_00728520(&mut seam, &mut o, &mut r, false, false, false, false, false, true, 0, false, false));
    }
}
