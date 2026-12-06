use crate::reatk_b1_5a0000a::mod_g_005a6a10::*;

#[test]
fn a6a10_save_no_subsaves() {
    // MAPPING recompute: start 100, tag on -> size_addr 104, end 123, size 19
    let input = SavePackageInput {
        stream_active: true, first_present: false, second_present: false,
        debug_enabled: false, debug_record: None, cursor_start: 100, sub_save_bytes: 0,
    };
    let mut ev = Vec::new();
    let rep = save_package(&input, &mut ev);
    assert!(rep.is_empty());
    assert!(ev.contains(&"write_size_at:104:19".to_string()));
    assert!(ev.contains(&"write_flags:0:1".to_string()));
}

#[test]
fn a6a10_save_both_and_debug() {
    let input = SavePackageInput {
        stream_active: false, first_present: true, second_present: true,
        debug_enabled: true, debug_record: Some((0xAA, 4)), cursor_start: 0, sub_save_bytes: 0,
    };
    let mut ev = Vec::new();
    let rep = save_package(&input, &mut ev);
    assert!(ev.contains(&"write_flags:3:1".to_string()));
    // cursor: 12 + 1 + 4 = 17; debug size = 17 - 0 = 17
    assert_eq!(rep, vec!["debug:17:000000AA:4:7503".to_string()]);
}

#[test]
fn a6a10_overflow() {
    let input = SavePackageInput {
        stream_active: true, first_present: false, second_present: false,
        debug_enabled: false, debug_record: None, cursor_start: 0, sub_save_bytes: 0x1_0000,
    };
    let mut ev = Vec::new();
    let rep = save_package(&input, &mut ev);
    assert!(rep.contains(&"overflow:7503".to_string()));
}
