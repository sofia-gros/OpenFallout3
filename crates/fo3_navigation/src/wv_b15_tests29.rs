use crate::wv_b15_m29::*;

#[test]
fn sweep() {
    let items = vec![
        PendingItem { token: 1, key: 10, process: None },
        PendingItem { token: 2, key: 20, process: Some(200) },
        PendingItem { token: 3, key: 30, process: Some(300) },
        PendingItem { token: 4, key: 40, process: None },
    ];
    let mut ev = vec![];
    sweep_pending(&items, &|k| k == 10, &|p| p == 200, &mut ev);
    assert_eq!(
        ev,
        vec![
            ("process_entry", 1),
            ("process_create", 2),
            ("list_remove", 1),
            ("list_remove", 2),
            ("destroy_remove_list", 0),
        ]
    );
}
