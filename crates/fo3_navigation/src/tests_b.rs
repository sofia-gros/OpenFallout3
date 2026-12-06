//! measured_b のテスト (期待値は MAPPING 導出表からのみ)。
use fo3_navigation::measured_b::*;
#[test]
fn total_cases() {
    let mut o = CountOwner { count: 3, item_field04: vec![0, 5, 0], enter_log: vec![], leave_count: 0 };
    let mut calls = 0u32;
    let total = total_00607370(&mut o, &mut |i| { calls += 1; [4, 99, 8][i] });
    assert_eq!(total, 12); assert_eq!(calls, 2); assert_eq!(o.enter_log, vec![0]); assert_eq!(o.leave_count, 1);
}
#[test]
fn bucket_cases() {
    let mut o = BucketOwner::new();
    let (code, out) = bucket_lookup_0060f290(&mut o, 5000, 10.0);
    assert_eq!(code, 0); let idx = out.unwrap();
    assert_eq!(o.arena[idx].key, 5000); assert_eq!(o.arena[idx].time, 10.0);
    assert_eq!(o.buckets[922], Some(idx));
    let (code2, out2) = bucket_lookup_0060f290(&mut o, 5000, 5.0);
    assert_eq!(code2, 1); assert_eq!(out2, Some(idx)); assert_eq!(o.arena[idx].time, 5.0); assert_eq!(o.removed, vec![idx]);
    let (code3, _) = bucket_lookup_0060f290(&mut o, 5000, 9.0);
    assert_eq!(code3, 2);
}
#[test]
fn debug_print_cases() {
    let base = DebugRequest { actor_radius: 1.0, goal_z_delta: 2.0, target_radius: 3.0, allow_incomplete: false, center: [0.0; 3], center_radius: 0.0, face_target: false, goal_angle: 9.0, has_heading: false, initial_heading: 8.0, allow_direct: true, curved: false, ignore_locks: true, retry_count: 4 };
    let lines = debug_print_00600b80(&base, "O", "D");
    assert_eq!(lines.len(), 11);
    assert_eq!(lines[0], "Origin: O");
    assert_eq!(lines[10], "Pathsmoothing retry count: 4");
    let mut full = base; full.center_radius = 2.5; full.face_target = true; full.has_heading = true;
    assert_eq!(debug_print_00600b80(&full, "O", "D").len(), 14);
}
#[test]
fn path_length_cases() {
    let p = PathKeys { count: 4 };
    let mut calls: Vec<(u32, f32, f32, u32)> = vec![];
    let v = path_length_006055d0(&p, 2.5, &mut |i, a, b, s| { calls.push((i, a, b, s)); if b == 1.0 { 10.0 } else { 5.0 } }, &mut || 999.0);
    assert_eq!(v, 25.0);
    assert_eq!(calls, vec![(0, 0.0, 1.0, 2), (1, 0.0, 1.0, 2), (2, 0.0, 0.5, 2)]);
    let p0 = PathKeys { count: 0 };
    assert_eq!(path_length_006055d0(&p0, 1.0, &mut |_, _, _, _| 1.0, &mut || 2.0), 0.0);
    assert_eq!(path_length_006055d0(&p, 3.0, &mut |_, _, _, _| 1.0, &mut || 77.0), 77.0);
}
#[test]
fn total_length_cases() {
    let p = TotalPath { unk08: 1, nodes: vec![], start: Point3 { x: 0.0, y: 0.0, z: 0.0 }, end: Point3 { x: 3.0, y: 4.0, z: 0.0 } };
    assert_eq!(total_length_0060fc40(&p, 42.0, &[]), 5.0);
    let nodes = vec![
        PathNode { position: Point3 { x: 0.0, y: 0.0, z: 0.0 }, stored_pos: Point3 { x: 0.0, y: 0.0, z: 0.0 } },
        PathNode { position: Point3 { x: 3.0, y: 0.0, z: 0.0 }, stored_pos: Point3 { x: 3.0, y: 0.0, z: 0.0 } },
    ];
    let positions = [nodes[0].position, nodes[1].position];
    let p2 = TotalPath { unk08: 1, nodes, start: Point3 { x: 0.0, y: 0.0, z: 0.0 }, end: Point3 { x: 3.0, y: 4.0, z: 0.0 } };
    assert_eq!(total_length_0060fc40(&p2, 42.0, &positions), 7.0);
    let p3 = TotalPath { unk08: 0, nodes: vec![], start: p.start, end: p.end };
    assert_eq!(total_length_0060fc40(&p3, 42.0, &[]), 42.0);
}
#[test]
fn resize_and_stream_cases() {
    let mut a = PointArray::default(); array_resize_00603400(&mut a, 3);
    assert_eq!((a.capacity, a.size), (3, 3)); assert_eq!(a.log, vec!["allocate:3".to_string()]);
    let mut b = PointArray { present: true, size: 10, capacity: 10, log: vec![] }; array_resize_00603400(&mut b, 2);
    assert_eq!((b.capacity, b.size), (2, 2));
    let mut c = PointArray { present: true, size: 10, capacity: 10, log: vec![] }; array_resize_00603400(&mut c, 5);
    assert_eq!((c.capacity, c.size), (10, 5)); assert!(c.log.is_empty());
    let mut ops = vec![]; stream_read_00603400(2, &mut ops);
    assert_eq!(ops, vec!["base", "count", "allocate:2", "read12", "read12", "read4", "read12", "read4"]);
}
#[test]
fn clear_and_index_cases() {
    let mut a = Storage { present: true, size: 3, visited: vec![], released: false };
    let mut b = Storage { present: true, size: 2, visited: vec![], released: false };
    let mut c = Storage { present: true, size: 5, visited: vec![], released: false };
    clear_all_00605ed0(&mut a, &mut b, &mut c);
    assert_eq!(a.visited, vec![0, 48, 96]); assert_eq!(b.visited, vec![0, 60]);
    assert!(c.visited.is_empty() && a.released && b.released && c.released);
    assert_eq!(resource_index_006022a0(Some((2, 3)), 1), 131085);
    assert_eq!(resource_index_006022a0(None, 1), 0);
    let mut ev = vec![]; assert!(show_terminal_0061c970(Some(true), true, &mut ev));
    assert_eq!(ev, vec!["resolve", "notify0", "create", "init", "show"]);
    let mut ev2 = vec![]; assert!(show_terminal_0061c970(Some(true), false, &mut ev2)); assert_eq!(ev2, vec!["resolve"]);
    let mut ev3 = vec![]; assert!(!show_terminal_0061c970(Some(false), true, &mut ev3)); assert!(ev3.is_empty());
}
