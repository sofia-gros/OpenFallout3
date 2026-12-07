//! Tests for the 0x00bd4200 dispatcher (all three parts).

#[cfg(test)]
mod tests {
    use crate::reatk_b1_bc0000::common::Vec3;
    use crate::reatk_b1_bc0000::msg_dispatch::{dispatch, Manager, Message, ObjRef, Sound};

    fn mgr_with(s: Sound) -> Manager {
        let mut m = Manager::default();
        m.set_at(s.id, s);
        m
    }
    fn ready_sound(id: u32) -> Sound {
        Sound { id, state: 0x900, in_range: true, ..Default::default() }
    }
    fn msg(ty: u32, id: u32) -> Message {
        Message { ty, id, ..Default::default() }
    }

    // Precondition: type 0 and type 66 are outside the switch -> only
    // the memory-context entry is logged, result false.
    #[test]
    fn unknown_types_noop() {
        let mut m = mgr_with(ready_sound(1));
        assert!(!dispatch(&mut m, &mut msg(0, 1)));
        assert!(!dispatch(&mut m, &mut msg(66, 1)));
        assert_eq!(m.log.0.len(), 2);
    }

    // Precondition: type 1 on a ready sound with no optional flags ->
    // refresh, resume, set2000, register; result false.
    #[test]
    fn type1_ready_plain() {
        let mut m = mgr_with(ready_sound(1));
        assert!(!dispatch(&mut m, &mut msg(1, 1)));
        assert!(m.log.0.iter().any(|e| e == "v30:1:false"));
        assert!(m.get_ref(1).unwrap().state & 0x2000 != 0);
    }

    // Precondition: type 1 on a non-ready sound -> queued, not played.
    #[test]
    fn type1_not_ready_queues() {
        let mut m = mgr_with(Sound { id: 1, ..Default::default() });
        dispatch(&mut m, &mut msg(1, 1));
        assert_eq!(m.get_ref(1).unwrap().messages.len(), 1);
        assert_eq!(m.log.count("v30:"), 0);
    }

    // Boundary: type 5 with arg1 == now is due; arg1 == now+1 is not
    // and reposts type 5.
    #[test]
    fn type5_due_boundary() {
        let mut m = mgr_with(ready_sound(1));
        m.now = 100;
        let mut due = msg(5, 1);
        due.arg1 = 100;
        dispatch(&mut m, &mut due);
        assert_eq!(m.log.count("v30:"), 1);
        let mut m2 = mgr_with(ready_sound(1));
        m2.now = 100;
        let mut not_due = msg(5, 1);
        not_due.arg1 = 101;
        dispatch(&mut m2, &mut not_due);
        assert_eq!(m2.reposted.len(), 1);
        assert_eq!(m2.reposted[0].ty, 5);
    }

    // Precondition: type 5 due but not ready -> repost uses type 1
    // (canon behaviour, distinct from the not-due repost).
    #[test]
    fn type5_not_ready_reposts_type1() {
        let mut m = mgr_with(Sound { id: 1, ..Default::default() });
        m.now = 100;
        let mut due = msg(5, 1);
        due.arg1 = 50;
        dispatch(&mut m, &mut due);
        assert_eq!(m.reposted[0].ty, 1);
    }

    // Fade type 9 ready, arg1 == 0: start becomes now (1000), end
    // becomes arg2+now (2000+1000=3000); now < end -> set200 true,
    // fraction = 1 - (3000-1000)/(3000-1000) = 0 -> atten1c value
    // (0 * 3500) = 0... wait: ratio = (end-now)/(end-start) = 1.0,
    // 1-1 = 0 -> value 0. Repost type 9 with the updated args.
    #[test]
    fn type9_fade_start() {
        let mut m = mgr_with(ready_sound(1));
        m.now = 1000;
        let mut f = msg(9, 1);
        f.arg1 = 0;
        f.arg2 = 2000;
        dispatch(&mut m, &mut f);
        assert!(m.log.0.iter().any(|e| e == "atten1c:1:0"));
        assert_eq!(m.reposted.len(), 1);
        assert_eq!(m.reposted[0].arg1, 1000);
        assert_eq!(m.reposted[0].arg2, 3000);
    }

    // Fade type 9 ready, now >= end: atten1c 10000, set200 false,
    // followup from pos.x (7.0) reposts type 7.
    #[test]
    fn type9_fade_complete_followup() {
        let mut m = mgr_with(ready_sound(1));
        m.now = 5000;
        let mut f = msg(9, 1);
        f.arg1 = 1000;
        f.arg2 = 3000;
        f.pos = Vec3::new(7.0, 0.0, 0.0);
        dispatch(&mut m, &mut f);
        assert!(m.log.0.iter().any(|e| e == "atten1c:1:10000"));
        assert_eq!(m.reposted[0].ty, 7);
    }

    // Fade type 11 mid-fade: start 1000, end 3000, now 2000 ->
    // ratio = 1000/2000 = 0.5 -> value trunc(0.5*3500) = 1750.
    #[test]
    fn type11_mid_fade() {
        let mut m = mgr_with(ready_sound(1));
        m.now = 2000;
        let mut f = msg(11, 1);
        f.arg1 = 1000;
        f.arg2 = 3000;
        dispatch(&mut m, &mut f);
        assert!(m.log.0.iter().any(|e| e == "atten1c:1:1750"));
    }

    // Type 13 focus: duration = trunc(1.5 * 1000) = 1500; eligible
    // sound (no excluded flags) gets a type-10 repost.
    #[test]
    fn type13_focus() {
        let mut m = mgr_with(ready_sound(1));
        m.now = 100;
        m.setting_focus = 1.5;
        m.setting_atten = 0.5;
        let mut f = msg(13, 1);
        dispatch(&mut m, &mut f);
        assert!(m.focus);
        assert_eq!(m.reposted.len(), 1);
        assert_eq!(m.reposted[0].ty, 10);
        assert_eq!(m.reposted[0].arg2, 1600);
    }

    // Type 24 boundary: threshold (message id) 5000 -> no fade repost
    // even with duration; 5001 -> repost type 9.
    #[test]
    fn type24_threshold_boundary() {
        let mut s = ready_sound(1);
        s.flags = 0x4;
        let mut m = mgr_with(s);
        m.now = 0;
        let mut f = msg(24, 5000);
        f.arg1 = 0x4;
        f.arg2 = 100;
        dispatch(&mut m, &mut f);
        assert_eq!(m.reposted.len(), 0);
        assert_eq!(m.flags170 & 0x4, 0x4);
        let mut s2 = ready_sound(1);
        s2.flags = 0x4;
        let mut m2 = mgr_with(s2);
        let mut f2 = msg(24, 5001);
        f2.arg1 = 0x4;
        f2.arg2 = 100;
        dispatch(&mut m2, &mut f2);
        assert_eq!(m2.reposted.len(), 1);
        assert_eq!(m2.reposted[0].ty, 9);
    }

    // Type 41 quirk: flags != 0 alone (no 0x2000000/0x4000000 bits)
    // still sets flag 0x100 on the matched sound.
    #[test]
    fn type41_quirk() {
        let mut s = ready_sound(1);
        s.flags = 0x2;
        let mut m = mgr_with(s);
        m.objects.push((1, ObjRef { obj: 42, refcount: 2 }));
        let mut f = msg(41, 0);
        f.object = Some(42);
        f.arg2 = 0;
        dispatch(&mut m, &mut f);
        assert_eq!(m.get_ref(1).unwrap().flags & 0x100, 0x100);
    }

    // Type 53 on the manager thread with multithreading on -> returns
    // true (was-playing) and clears the multithreaded flag.
    #[test]
    fn type53_thread_path() {
        let mut m = mgr_with(ready_sound(1));
        m.multithreaded = true;
        m.has_thread = true;
        m.thread_id = 7;
        m.current_thread = 7;
        assert!(dispatch(&mut m, &mut msg(53, 1)));
        assert!(!m.multithreaded);
    }

    // Type 53 from a foreign thread -> debug break seam, result false.
    #[test]
    fn type53_foreign_thread() {
        let mut m = mgr_with(ready_sound(1));
        m.thread_id = 7;
        m.current_thread = 9;
        assert!(!dispatch(&mut m, &mut msg(53, 1)));
        assert!(m.log.0.iter().any(|e| e == "debug_break"));
    }

    // Type 39: previous object with refcount 1 is released; the
    // incoming object replaces it; message object is consumed.
    #[test]
    fn type39_replace_object() {
        let mut m = mgr_with(ready_sound(1));
        m.objects.push((1, ObjRef { obj: 10, refcount: 1 }));
        let mut f = msg(39, 1);
        f.object = Some(20);
        dispatch(&mut m, &mut f);
        assert!(m.log.0.iter().any(|e| e == "release_object:10"));
        assert_eq!(m.objects[0].1.obj, 20);
        assert!(f.object.is_none());
    }

    // Type 62: value28 = trunc-to-f32 of 100 * 0.09375 = 9.375;
    // value2c from (u16)200 * 0.09375 = 18.75.
    #[test]
    fn type62_scales() {
        let mut m = mgr_with(ready_sound(1));
        let mut f = msg(62, 1);
        f.arg1 = 100;
        f.arg2 = 200;
        dispatch(&mut m, &mut f);
        assert_eq!(m.get_ref(1).unwrap().value28, 9.375);
        assert_eq!(m.get_ref(1).unwrap().value2c, 18.75);
    }

    // Type 37 without IO manager: repost 37 with the message fields.
    #[test]
    fn type37_no_io_repost() {
        let mut m = mgr_with(ready_sound(1));
        let mut f = msg(37, 5);
        f.arg1 = 1;
        f.arg2 = 2;
        dispatch(&mut m, &mut f);
        assert_eq!(m.reposted[0].ty, 37);
    }

    // VV-84 (00bd4200): the type-37 repost is decided by the thread
    // object, not by the argument sound. Thread present + no sound ->
    // no repost and no processing at all. (The previous shape reposted
    // here, because it keyed on the sound being absent.)
    #[test]
    fn type37_thread_present_no_sound_no_repost() {
        let mut m = mgr_with(ready_sound(1));
        m.has_thread = true;
        let mut f = msg(37, 5);
        f.arg1 = 1;
        f.arg2 = 2;
        dispatch(&mut m, &mut f);
        assert_eq!(m.reposted.len(), 0);
        assert_eq!(m.log.count("io_task"), 0);
    }

    // VV-84 (00bd4200): no thread object + sound present -> repost,
    // and the sound is not consumed or registered. (The previous shape
    // processed the sound instead of reposting.)
    #[test]
    fn type37_no_thread_with_sound_reposts() {
        let mut m = mgr_with(ready_sound(1));
        m.has_thread = false;
        m.arg_sound = Some(Sound { id: 9, ..Default::default() });
        let mut f = msg(37, 5);
        f.arg1 = 1;
        f.arg2 = 2;
        dispatch(&mut m, &mut f);
        assert_eq!(m.reposted.len(), 1);
        assert_eq!(m.reposted[0].ty, 37);
        assert_eq!(m.log.count("io_task"), 0);
        assert!(m.arg_sound.is_some());
    }

    // VV-84 (00bd4200): type 24 with duration 0 takes the else path,
    // which applies the flag (one volume refresh inside the apply) and
    // then refreshes the volume once more: two refresh calls in total.
    #[test]
    fn type24_else_double_refresh() {
        let mut s = ready_sound(1);
        s.flags = 0x4;
        let mut m = mgr_with(s);
        let mut f = msg(24, 5000);
        f.arg1 = 0x4;
        f.arg2 = 0;
        dispatch(&mut m, &mut f);
        assert_eq!(m.log.count("flag_apply:"), 1);
        assert_eq!(m.log.count("v3c:"), 2);
    }

    // VV-84 (00bd4200): same double-refresh on the type 25 else path.
    #[test]
    fn type25_else_double_refresh() {
        let mut s = ready_sound(1);
        s.flags = 0x4;
        let mut m = mgr_with(s);
        let mut f = msg(25, 5000);
        f.arg1 = 0x4;
        f.arg2 = 0;
        dispatch(&mut m, &mut f);
        assert_eq!(m.log.count("flag_apply:"), 1);
        assert_eq!(m.log.count("v3c:"), 2);
    }
}
