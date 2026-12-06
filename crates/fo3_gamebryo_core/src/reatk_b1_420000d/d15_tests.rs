// Tests for d15 (0x0043cda0), written from the trace before implementation.
// Under allocation context tag 0x30, the switch constructs the type named by
// each case; case 89 passes (-1, 0) to its constructor. Any other type logs
// the type name (from the table when the type is below 0x67, else the
// fallback string) and returns nothing.
use super::*;

fn run(ty: u8) -> (Option<CreatedForm>, Vec<String>) {
    let mut ev = Vec::new();
    let r = create_form_by_type(
        ty,
        &mut ev,
        &mut |t| format!("typename{t}"),
        "fallback-name",
    );
    (r, ev)
}

#[test]
fn known_types_construct() {
    for ty in [21u8, 22, 96, 50, 46, 72, 92, 5, 85, 97, 93, 54, 83, 65, 57, 91, 71, 51, 4, 67, 90, 98, 99, 101, 102] {
        let (r, ev) = run(ty);
        assert_eq!(r.map(|c| c.ty), Some(ty), "type {ty}");
        assert_eq!(ev, vec!["ctx:0x30".to_string()]);
    }
}

#[test]
fn case89_passes_args() {
    let (r, _ev) = run(89);
    let c = r.expect("created");
    assert_eq!(c.args, Some((-1, 0)));
}

#[test]
fn unknown_types_log_and_return_none() {
    let (r, ev) = run(3);
    assert!(r.is_none());
    assert_eq!(ev, vec!["ctx:0x30".to_string(), "log:typename3".to_string()]);
    let (r, ev) = run(200);
    assert!(r.is_none());
    assert_eq!(
        ev,
        vec!["ctx:0x30".to_string(), "log:fallback-name".to_string()]
    );
    // 100 and 103 are not cases even though they sit among known values.
    assert!(run(100).0.is_none());
    assert!(run(103).0.is_none());
    assert!(run(0).0.is_none());
}
