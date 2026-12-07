use crate::wv_b35::m8::*;

fn section(base: usize, words: &[i32]) -> Option<FixupSection<'_>> {
    Some(FixupSection { base, words, global_offset: 0, virtual_offset: 12, exports_offset: 24 })
}

#[test]
fn tracked_paths() {
    let words = [4, 1, 2, 8, 3, 4];
    let sections = vec![section(0x1000, &words)];
    let mut tracked = false;
    let mut events = Vec::new();
    tracked_build(&mut tracked, 2, &sections, &|s, o| (s * 1000 + o) as usize, &mut events);
    let refs = events.iter().filter(|e| e.0 == "add_reference").count();
    let objs = events.iter().filter(|e| e.0 == "add_object").count();
    assert_eq!((refs, objs), (1, 1));
    let mut events2 = Vec::new();
    tracked_build(&mut tracked, 2, &sections, &|s, o| (s * 1000 + o) as usize, &mut events2);
    assert!(events2.is_empty());
}

#[test]
fn full_load_conversion() {
    let words = [4, 1, 2, -1, 0, 0, 0, 0, 0, 0, 0, 0];
    let sections = vec![section(0x1000, &words)];
    let mut init_state = 0u32;
    let mut events = Vec::new();
    let mut writes = Vec::new();
    let result = full_load(
        3, &sections,
        &|_, _| 42usize,
        &[42], 0x9000, 128, &[0x777],
        &mut init_state, &mut events, &mut writes,
    );
    assert_eq!(result, 0);
    assert_eq!(writes[0], (0x1004, 42));
    assert!(events.iter().any(|e| e.0 == "rewrite_fixup"));
    assert_eq!(init_state, 3);
    let mut events2 = Vec::new();
    let mut writes2 = Vec::new();
    full_load(7, &sections, &|_, _| 1usize, &[], 0, 0, &[], &mut init_state, &mut events2, &mut writes2);
    assert!(events2.is_empty());
}
