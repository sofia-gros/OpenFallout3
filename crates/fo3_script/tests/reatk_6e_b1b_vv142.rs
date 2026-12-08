use fo3_script::reatk_6e_b1b::m01::{self, Ev as Ev1};
use fo3_script::reatk_6e_b1b::m02::{self, Ev as Ev2};
use fo3_script::reatk_6e_b1b::m03::{self, Ev as Ev3};
use fo3_script::reatk_6e_b1b::m04::{self, Ev as Ev4};

// 006e0b40: the record is produced by the creation seam (006e0960), not a
// constant, and that exact record reaches the process step and deletion.
#[test]
fn vv142_process_actor_record_uses_created_record() {
    let mut ev = Vec::new();
    m01::process_actor_record(11, 22, &mut || true, &mut || true, &mut || true, true,
        &mut |actor| { assert_eq!(actor, 11); 77 }, &mut ev);
    assert_eq!(ev, vec![Ev1::ProcessRecord(77), Ev1::DeleteRecord]);
}

// 006e0f50: the queued record is created from the (possibly replaced) form,
// isPlayer reaches the anim getter, and q reaches both attach calls.
#[test]
fn vv142_load_queued_creates_and_passes_q() {
    let mut ev = Vec::new();
    m01::load_queued(100, 100, 200, true, true,
        &mut |f, is_player| { assert_eq!((f, is_player), (200, true)); Some(9) },
        &mut |f| { assert_eq!(f, 200); Some(55) }, &mut ev);
    assert_eq!(ev, vec![Ev1::AttachAnim(9, 55), Ev1::DeleteRecord]);
    let mut ev2 = Vec::new();
    m01::load_queued(300, 100, 200, true, false,
        &mut |_, _| None,
        &mut |_| Some(56), &mut ev2);
    assert_eq!(ev2, vec![Ev1::AttachQueued(300, 56), Ev1::DeleteRecord]);
}

// 006e33e0: capacity growth is a real grow call with count+grow_by, and
// capacity/grow_by are full-width (u32) values.
#[test]
fn vv142_retire_object_grows_pending_for_real() {
    let mut ev = Vec::new();
    let n = m02::retire_object(7, &[1, 2, 3], 3, 3, 0x1_0005, None, [None, None], true, false, &mut ev);
    assert_eq!(n, 4);
    assert!(ev.contains(&Ev2::PendingGrow(3 + 0x1_0005)));
    assert!(ev.contains(&Ev2::PendingAppend(7)));
    assert!(!ev.contains(&Ev2::PendingAppend(u32::MAX)));
}

// 006e39c0: order is map0 -> list1 scan -> list1 clear -> list2 scan ->
// list2 clear -> map1 -> registered -> registered clear, with the enabled
// flag really cleared and restored.
#[test]
fn vv142_cleanup_all_order_and_enabled_flag() {
    let mut ev = Vec::new();
    let mut enabled = true;
    m02::cleanup_all(&[Some(10)], &[Some(20)], &[Some(30)], &[1], false, &mut enabled, &mut ev);
    assert!(enabled);
    let pos = |e: &Ev2| ev.iter().position(|x| x == e).unwrap();
    assert!(pos(&Ev2::MapClear(0)) < pos(&Ev2::ReleaseItem(0, 10)));
    assert!(pos(&Ev2::ReleaseItem(0, 10)) < pos(&Ev2::ListClear(0)));
    assert!(pos(&Ev2::ListClear(0)) < pos(&Ev2::ReleaseItem(1, 20)));
    assert!(pos(&Ev2::ReleaseItem(1, 20)) < pos(&Ev2::ListClear(1)));
    assert!(pos(&Ev2::ListClear(1)) < pos(&Ev2::MapClear(1)));
    assert!(pos(&Ev2::RemoveRegistered(30)) < pos(&Ev2::ListClear(2)));
}

// 006e46e0: node check receives the full position, the handle comes from
// get_handle(1), the resource lookup receives (pos.y, pos.z, handle), and
// the loader receives (&pos, 1).
#[test]
fn vv142_end_update_passes_full_position_and_handle() {
    let mut ev = Vec::new();
    m03::end_update(false, false, &mut || false, false, 0, &mut || 0, 0, 0,
        [10, 20, 30], Some((1, false, false)),
        &mut |arg| { assert_eq!(arg, 1); 42 },
        &mut |y, z, h| { assert_eq!((y, z, h), (20, 30, 42)); Some(5) },
        true, false, &mut ev);
    assert!(ev.contains(&Ev3::NodeCheck([10, 20, 30])));
    assert!(ev.contains(&Ev3::LoaderTouch([10, 20, 30, 1])));
}

// 006e6190: visibility is saved from the node's real flags, cleared for the
// passes, and restored afterwards; the camera release/clear step runs only
// when the camera reference is nonzero.
#[test]
fn vv142_render_update_restores_visibility() {
    let mut ev = Vec::new();
    let mut flags = 1u32;
    m03::render_update(false, &mut flags, 5, 5, 0, &mut ev);
    assert_eq!(flags & 1, 1);
    assert!(ev.contains(&Ev3::RenderPass(7)));
    let mut flags2 = 0u32;
    let mut ev2 = Vec::new();
    m03::render_update(false, &mut flags2, 5, 0, 0, &mut ev2);
    assert_eq!(flags2 & 1, 0);
    assert!(!ev2.contains(&Ev3::RenderPass(7)));
    assert!(!ev2.contains(&Ev3::RenderPass(5)));
}

// 006e5130: (1) 0x84 cursor visibility needs both the OS object and the
// renderer; (2) 0x47 reads p[2]/p[3] of the pointed struct; (3) 0x281 uses
// the default proc with lParam replaced by 0.
#[test]
fn vv142_window_proc_cases() {
    let base = |renderer: bool| {
        let mut ev = Vec::new();
        m04::window_proc(0x84, 0, 0, false, false, false, false, None,
            true, renderer, None, false, false, 0, false, false, 0, false, false, false, false, false, false, 3, &mut ev);
        ev
    };
    assert!(base(true).contains(&Ev4::CursorShow(true)));
    let without_renderer = base(false);
    assert!(!without_renderer.contains(&Ev4::CursorShow(true)) && !without_renderer.contains(&Ev4::CursorShow(false)));

    let mut ev = Vec::new();
    m04::window_proc(0x47, 0, 0, false, false, false, false, None,
        false, false, Some([1, 2, 33, 44]), false, false, 0, false, false, 0, false, true, false, false, false, false, 0, &mut ev);
    assert!(ev.contains(&Ev4::SizeNotify(33, 44)));

    let mut ev = Vec::new();
    let r = m04::window_proc(0x281, 0, 12345, false, false, false, false, None,
        false, false, None, false, false, 0, false, false, 0, false, false, false, false, false, false, 8, &mut ev);
    assert_eq!(r, 8);
    assert!(ev.contains(&Ev4::DefaultProcZeroLparam));
}
