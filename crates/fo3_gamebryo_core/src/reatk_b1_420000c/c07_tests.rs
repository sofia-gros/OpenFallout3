use super::*;
use std::cell::RefCell;

fn icon_form() -> FormRec {
    FormRec { type_: 0x10, editor_id: "Ed1".into(), a8_bit: false,
              icon: Some(PathInfo { len: 0, default_path: "icons/".into(), path: "a.dds".into() }),
              texture: None, biped_path: None, biped_default: String::new() }
}

#[test]
fn validate_icon_missing_len0() {
    let events = RefCell::new(Vec::new());
    validate_forms(true, &[icon_form()], false, true, false,
        &mut |_| true,
        &mut |t| format!("T{t}"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["FORMS: Icon missing for T16 'Ed1'."]);
}

#[test]
fn validate_icon_file_missing() {
    let events = RefCell::new(Vec::new());
    let mut f = icon_form();
    f.icon.as_mut().unwrap().len = 5;
    validate_forms(true, &[f], false, true, false,
        &mut |_| false,
        &mut |t| format!("T{t}"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["FORMS: Icon 'a.dds' missing for T16 'Ed1'."]);
}

#[test]
fn validate_icon_type1e_without_a8_skips() {
    let events = RefCell::new(Vec::new());
    let mut f = icon_form();
    f.type_ = 0x1e;
    validate_forms(true, &[f], false, true, false,
        &mut |_| false, &mut |t| format!("T{t}"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn validate_texture_landscape_path() {
    let events = RefCell::new(Vec::new());
    let checked = RefCell::new(Vec::new());
    let f = FormRec { type_: 0x12, editor_id: "Tx".into(), a8_bit: false, icon: None,
        texture: Some(PathInfo { len: 3, default_path: "tex/".into(), path: "g.dds".into() }),
        biped_path: None, biped_default: String::new() };
    validate_forms(true, &[f], false, false, true,
        &mut |p| { checked.borrow_mut().push(p.to_string()); false },
        &mut |t| format!("T{t}"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*checked.borrow(), vec!["tex/\\Landscape\\g.dds"]);
    assert_eq!(*events.borrow(), vec!["TEXTURES: Texture 'g.dds' missing for T18 'Tx'."]);
}

#[test]
fn validate_texture_len0_type7_skips() {
    let events = RefCell::new(Vec::new());
    let f = FormRec { type_: 7, editor_id: "Tx".into(), a8_bit: false, icon: None,
        texture: Some(PathInfo { len: 0, default_path: "tex/".into(), path: "".into() }),
        biped_path: None, biped_default: String::new() };
    validate_forms(true, &[f], false, false, true,
        &mut |_| false, &mut |t| format!("T{t}"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn validate_biped_menus_message() {
    let events = RefCell::new(Vec::new());
    let f = FormRec { type_: 0x20, editor_id: "Bp".into(), a8_bit: false, icon: None,
        texture: None, biped_path: Some("m.dds".into()), biped_default: "icons/".into() };
    validate_forms(true, &[f], false, true, false,
        &mut |_| false, &mut |t| format!("T{t}"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["MENUS: Icon 'm.dds' missing for T32 'Bp'."]);
}

#[test]
fn validate_skip_all_and_no_map() {
    let events = RefCell::new(Vec::new());
    validate_forms(true, &[icon_form()], true, true, true,
        &mut |_| false, &mut |t| format!("T{t}"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    validate_forms(false, &[icon_form()], false, true, true,
        &mut |_| false, &mut |t| format!("T{t}"),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn remove_entry_middle_and_last() {
    let mut entries = vec![10u32, 20, 30];
    let (mut count, mut used) = (3u16, 3u16);
    remove_table_entry(Some(0), &mut entries, &mut count, &mut used);
    assert_eq!((entries[0], count, used), (0, 3, 2));
    remove_table_entry(Some(2), &mut entries, &mut count, &mut used);
    assert_eq!((entries[2], count, used), (0, 2, 1));
    remove_table_entry(Some(5), &mut entries, &mut count, &mut used);
    assert_eq!((count, used), (2, 1));
    remove_table_entry(None, &mut entries, &mut count, &mut used);
    assert_eq!((count, used), (2, 1));
}

#[test]
fn remove_entry_empty_slot_keeps_used() {
    let mut entries = vec![0u32, 20];
    let (mut count, mut used) = (2u16, 1u16);
    remove_table_entry(Some(0), &mut entries, &mut count, &mut used);
    assert_eq!((count, used), (2, 1));
}

#[test]
fn process_model_full() {
    let events = RefCell::new(Vec::new());
    process_model(Some(Creature { selector: 12, data: 34 }), "a\\b\\c.nif", 2, 9, true,
        &mut || Some(100), &mut || Some(200),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "dispatch:12:34:2:9:a\\b\\",
        "apply_result:100:2:9", "dispose_result", "free_result",
        "apply_result:200:2:9", "dispose_result", "free_result"]);
}

#[test]
fn process_model_no_creature_no_context() {
    let events = RefCell::new(Vec::new());
    process_model(None, "x.nif", 2, 9, true,
        &mut || Some(1), &mut || Some(2),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
    process_model(Some(Creature { selector: 1, data: 2 }), "x.nif", 2, 9, false,
        &mut || Some(1), &mut || Some(2),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["dispatch:1:2:2:9:x.nif"]);
}

#[test]
fn load_kf_paths() {
    let mut ctx = 0i32;
    let events = RefCell::new(Vec::new());
    let r = load_kf("m.kf", Some(5), false, false, &mut ctx,
        &mut |_| 9, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, Some(5));
    assert_eq!(*events.borrow(), vec!["flags_or_1"]);
    let r = load_kf("m.kf", None, true, true, &mut ctx,
        &mut |n| { events.borrow_mut().push(format!("make:{n}")); 9 },
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, Some(9));
    let r = load_kf("m.kf", None, false, false, &mut ctx,
        &mut |_| 9, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, None);
    let r = load_kf("m.kf", None, true, false, &mut ctx,
        &mut |_| 9, &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(r, None);
    assert_eq!(events.borrow()[2], "MODEL ERROR: Could not find file 'm.kf'.");
    assert_eq!(events.borrow()[3], "MODEL ERROR: Could not load file 'm.kf'.");
    assert_eq!(ctx, 0);
}
