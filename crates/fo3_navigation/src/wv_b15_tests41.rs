use crate::wv_b15_m41::*;

fn req() -> RouteRequest {
    RouteRequest { max_attempts: 3, target_radius: 10.0, allow_partial: true, unk94: false, unk99: false, unk_a2: false, unk_a3: false }
}

#[test]
fn route() {
    // global gate
    let mut pts = vec![];
    let mut ev = vec![];
    assert_eq!(route_search(true, &req(), 0, 0, &|| true, &|| 0, &|_| None, &|| vec![], &|| panic!("rb"), &|| panic!("s"), &|| panic!("g"), &mut pts, &mut ev), 0);
    // search succeeds first try
    let mut pts = vec![];
    let mut ev = vec![];
    assert_eq!(route_search(false, &req(), 0, 0, &|| panic!("pc"), &|| 1, &|_| Some(7), &|| vec![], &|| RouteOutcome { ok: true, records: vec![], indices: vec![1] }, &|| true, &|| panic!("g"), &mut pts, &mut ev), 0);
    // route fails with no records on attempt 0 -> continue; attempt 1 -> 2
    let mut pts = vec![];
    let mut ev = vec![];
    assert_eq!(route_search(false, &req(), 0, 0, &|| panic!("pc"), &|| 0, &|_| None, &|| vec![], &|| RouteOutcome { ok: false, records: vec![], indices: vec![] }, &|| panic!("s"), &|| panic!("g"), &mut pts, &mut ev), 2);
    // route fails, last record at the goal, partial allowed -> goal set, search ok -> 1
    let mut pts = vec![];
    let mut ev = vec![];
    let rec = RouteRecord { point: [1.0, 0.0, 0.0], mesh: 7, triangle: 0 };
    assert_eq!(route_search(false, &req(), 0, 0, &|| panic!("pc"), &|| 0, &|_| None, &|| vec![], &|| RouteOutcome { ok: false, records: vec![rec], indices: vec![1] }, &|| true, &|| ([0.0; 3], 0), &mut pts, &mut ev), 1);
    assert!(ev.contains(&"goal_set_from_last"));
    // route fails at goal but partial not allowed -> 2
    let mut r = req();
    r.allow_partial = false;
    let mut pts = vec![];
    let mut ev = vec![];
    assert_eq!(route_search(false, &r, 0, 0, &|| panic!("pc"), &|| 0, &|_| None, &|| vec![], &|| RouteOutcome { ok: false, records: vec![rec], indices: vec![1] }, &|| panic!("s"), &|| ([0.0; 3], 0), &mut pts, &mut ev), 2);
    // search fails on the last attempt with a point present and partial allowed -> 1
    let mut r = req();
    r.max_attempts = 1;
    let mut pts = vec![[9.0, 9.0, 9.0]];
    let mut ev = vec![];
    assert_eq!(route_search(false, &r, 5, 0, &|| panic!("pc"), &|| 0, &|_| None, &|| vec![], &|| RouteOutcome { ok: true, records: vec![], indices: vec![] }, &|| false, &|| panic!("g"), &mut pts, &mut ev), 1);
    // unk_a3 last-attempt failure adds the records as points
    let mut r = req();
    r.max_attempts = 1;
    r.unk_a3 = true;
    let mut pts = vec![];
    let mut ev = vec![];
    assert_eq!(route_search(false, &r, 5, 0, &|| panic!("pc"), &|| 0, &|_| None, &|| vec![], &|| RouteOutcome { ok: true, records: vec![rec], indices: vec![1] }, &|| false, &|| panic!("g"), &mut pts, &mut ev), 1);
    assert_eq!(pts.len(), 1);
}

#[test]
fn segment() {
    let door = DoorRec { position: [3.0, 0.0, 0.0], mesh: 1, triangle: 0 };
    // zero classify result
    let mut failed = false;
    let mut ev = vec![];
    assert!(!segment_connect(0, 1, &|| (0, vec![], vec![]), &|| (1, vec![[0.0; 3]], vec![]), &|_| [0.0; 3], &|| panic!("d"), &|_| NodeInfo { is_ref: false, ref_id: 0, cell: 0 }, &|_| 0, &|| 0, &|| panic!("snap"), &|_, _| panic!("rs"), &|| panic!("los"), 0.0, 1.0, &mut failed, &mut ev));
    // direct detailed success with a ref node (doors make the direct
    // length beat the door detour sum)
    let door_a = DoorRec { position: [3.0, 0.0, 0.0], mesh: 1, triangle: 0 };
    let door_b = DoorRec { position: [7.0, 0.0, 0.0], mesh: 1, triangle: 0 };
    let mut failed = false;
    let mut ev = vec![];
    assert!(segment_connect(0, 1, &|| (1, vec![[0.0; 3]], vec![door_a]), &|| (1, vec![[10.0, 0.0, 0.0]], vec![door_b]), &|i| [i as f32 * 10.0, 0.0, 0.0], &|| (1, vec![[5.0, 0.0, 0.0]]), &|_| NodeInfo { is_ref: true, ref_id: 3, cell: 0 }, &|_| 0, &|| 0, &|| panic!("snap"), &|_, _| panic!("rs"), &|| panic!("los"), 0.0, 1.0, &mut failed, &mut ev));
    assert!(ev.contains(&"last_segment_set_ref"));
    // route search path: start classify 2 blocks when start is partial-failed
    let mut failed = false;
    let mut ev = vec![];
    assert!(!segment_connect(0, 1, &|| (2, vec![[0.0; 3]], vec![]), &|| (1, vec![[900.0, 0.0, 0.0]], vec![]), &|i| [i as f32 * 900.0, 0.0, 0.0], &|| (7, vec![]), &|_| NodeInfo { is_ref: false, ref_id: 0, cell: 0 }, &|_| 0, &|| 0, &|| panic!("snap"), &|_, _| panic!("rs"), &|| panic!("los"), 0.0, 1.0, &mut failed, &mut ev));
    // goal classify 2 with a door: snap fails -> failed flag; route returns 0 -> !failed = false
    let mut failed = false;
    let mut ev = vec![];
    assert!(!segment_connect(0, 1, &|| (1, vec![[0.0; 3], [1.0, 0.0, 0.0]], vec![]), &|| (2, vec![[900.0, 0.0, 0.0]], vec![door]), &|i| [i as f32 * 900.0, 0.0, 0.0], &|| (7, vec![]), &|_| NodeInfo { is_ref: false, ref_id: 0, cell: 0 }, &|_| 0, &|| 0, &|| false, &|_, _| 0, &|| panic!("los"), 0.0, 1.0, &mut failed, &mut ev));
    assert!(failed);
    // route result 1 -> failed set, false
    let mut failed = false;
    let mut ev = vec![];
    assert!(!segment_connect(0, 1, &|| (1, vec![[0.0; 3], [1.0, 0.0, 0.0]], vec![]), &|| (1, vec![[900.0, 0.0, 0.0]], vec![]), &|i| [i as f32 * 900.0, 0.0, 0.0], &|| (7, vec![]), &|_| NodeInfo { is_ref: false, ref_id: 0, cell: 0 }, &|_| 0, &|| 0, &|| panic!("snap"), &|_, _| 1, &|| panic!("los"), 0.0, 1.0, &mut failed, &mut ev));
    assert!(failed);
    // route result 2 with the retry gate open and los clear -> detailed retry succeeds
    let mut failed = true;
    let mut ev = vec![];
    let calls = std::cell::Cell::new(0);
    assert!(segment_connect(0, 1, &|| (1, vec![[0.0; 3], [1.0, 0.0, 0.0]], vec![]), &|| (1, vec![[100.0, 0.0, 0.0]], vec![]), &|i| [i as f32 * 100.0, 0.0, 0.0], &|| { calls.set(calls.get() + 1); (1, vec![[5.0, 0.0, 0.0]]) }, &|_| NodeInfo { is_ref: false, ref_id: 0, cell: 0 }, &|_| 0, &|| 0, &|| panic!("snap"), &|_, _| 2, &|| false, 0.5, 1.0, &mut failed, &mut ev));
    assert!(!failed);
}
