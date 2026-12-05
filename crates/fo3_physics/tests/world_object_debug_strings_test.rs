//! Pins the full debug-string sequence of
//! `collect_world_object_debug_strings`, the world-object debug string collector: base info
//! first, header line second, body debug helper output third
//! (unconditional), then the guarded shape line
//! `Shape = <name>: 0x<addr>` — canon composes the buffer built with
//! "%s: 0x%8X" under the "Shape" label via MakeDebugLine
//! ("%s = %s"), it does not append the buffer alone.

use fo3_physics::refr_runtime::collect_world_object_debug_strings;

fn run(shape: Option<(&str, usize)>) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    collect_world_object_debug_strings(
        &mut strings,
        |s| s.push("base-info".to_string()),
        "--- header ---".to_string(),
        0x2a,
        |s, v| s.push(format!("body-debug:{v}")),
        shape,
    );
    strings
}

#[test]
fn debug_strings_full_sequence_with_shape() {
    let strings = run(Some(("bhkBoxShape", 0x1a2b)));
    assert_eq!(
        strings,
        vec![
            "base-info".to_string(),
            "--- header ---".to_string(),
            "body-debug:42".to_string(),
            // 0x1a2b under %8X: width 8, space padded, uppercase hex.
            "Shape = bhkBoxShape: 0x    1A2B".to_string(),
        ]
    );
}

#[test]
fn debug_strings_without_shape_has_no_shape_line() {
    let strings = run(None);
    assert_eq!(
        strings,
        vec![
            "base-info".to_string(),
            "--- header ---".to_string(),
            "body-debug:42".to_string(),
        ]
    );
}
