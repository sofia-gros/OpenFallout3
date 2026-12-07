use crate::wv_b35::m6::*;

#[test]
fn header_paths() {
    let mut events = Vec::new();
    let (offset, result, stored) = header_load(true, 64, false, 0x40, (0x57e0e057, 0x10c0c010), &mut events);
    assert_eq!((offset, result, stored), (64, 0, true));
    assert_eq!(events.len(), 3);
    let mut events2 = Vec::new();
    let (_, result2, stored2) = header_load(false, 64, true, 0x40, (1, 2), &mut events2);
    assert_eq!((result2, stored2), (1, false));
}

#[test]
fn section_data_paths() {
    let mut array = vec![9usize];
    let mut events = Vec::new();
    assert_eq!(section_data_load(false, 3, 144, 2, &mut array, &mut events), 0);
    assert_eq!(array.len(), 3);
    assert_eq!(array[1], 0);
    let mut events2 = Vec::new();
    assert_eq!(section_data_load(true, 3, 100, 2, &mut array, &mut events2), 1);
}

#[test]
fn dispatch_and_visit() {
    let entries = vec![None, Some(0xAA), None, Some(0xBB)];
    let mut fired = Vec::new();
    let mut removed = Vec::new();
    callback_dispatch(7, &|_| 1, 1, &entries, &mut fired, &mut removed);
    assert_eq!(fired, vec![(7, 0xBB)]);
    assert_eq!(removed, vec![1]);
    let words = [5, 1, 2, -1, 0, 0];
    let sections = vec![Some((0x1000usize, &words[..], 0, 24))];
    let mut collected = Vec::new();
    let mut flag = false;
    let result = visit_fixups(false, &sections, None, &|s, o| (s * 100 + o) as usize, &|obj, _| Some(obj + 1), &mut collected, &mut flag);
    assert_eq!(result, 0);
    assert!(flag);
    assert_eq!(collected.len(), 1);
}

#[test]
fn pair_processing() {
    let mut pairs = vec![VisitPair { key: 42, second: 1 }];
    let mut list = vec![
        VisitPair { key: 42, second: 5 },
        VisitPair { key: 77, second: 6 },
        VisitPair { key: 0, second: 7 },
    ];
    let mut forwarded = Vec::new();
    let mut events = Vec::new();
    pair_process(&mut pairs, &mut list, &|_, own| own + 100, &mut forwarded, &mut events);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].key, 77);
    assert_eq!(forwarded, vec![106]);
}

#[test]
fn registry_paths() {
    let mut classes = Vec::new();
    let mut key_calls = Vec::new();
    let mut events = Vec::new();
    assert!(registry_build(&mut classes, &[10, 20], 0, &mut key_calls, &mut events));
    assert_eq!(classes, vec![10, 20]);
    let registers = events.iter().filter(|e| e.0 == "register_class").count();
    assert_eq!(registers, 2 + 4);
    let mut empty: Vec<usize> = Vec::new();
    let mut key_calls2 = Vec::new();
    let mut events2 = Vec::new();
    assert!(!registry_build(&mut empty, &[], 1, &mut key_calls2, &mut events2));
}

#[test]
fn section_loading() {
    let mut events = Vec::new();
    let (result, offset) = section_load(
        false, 200, 200,
        &[(-1, 5), (16, 32)],
        &[(1, 0x100)], &[(2, 0x200)],
        true, 8, 2, 44,
        &mut events,
    );
    assert_eq!(result, 0);
    assert_eq!(offset, Some(44));
    let mut events2 = Vec::new();
    let (result2, _) = section_load(true, 200, 100, &[], &[], &[], false, 0, 5, 0, &mut events2);
    assert_eq!(result2, 1);
}
