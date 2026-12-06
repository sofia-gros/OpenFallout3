//! b034_water_setting のテスト（トレース由来の独立リテラルで検証する）。

#![cfg(test)]

use crate::b034_water_setting::*;
use std::cell::RefCell;



fn seams<'a>(
    freq: &'a mut dyn FnMut() -> i64,
    counter: &'a mut dyn FnMut() -> i64,
    gen: &'a mut dyn FnMut() -> String,
    locked: &'a mut dyn FnMut() -> bool,
    regen: &'a mut dyn FnMut(),
    lod: &'a mut dyn FnMut(),
) -> AutoWaterSeams<'a> {
    AutoWaterSeams {
        perf_frequency: freq,
        perf_counter: counter,
        generate_placeable: gen,
        is_water_locked: locked,
        regenerate: regen,
        toggle_lod: lod,
        has_water_manager: true,
    }
}

#[test]
fn reflectamt_node_and_global_paths() {
    let msgs = RefCell::new(Vec::new());
    let mut globals = WaterGlobalSettings::default();
    let mut node_out = None;
    let mut f = || 1_000_000i64;
    let mut c = || 0i64;
    let mut g = || "cell".to_string();
    let mut l = || true;
    let mut r = || {};
    let mut t = || {};
    let mut s = seams(&mut f, &mut c, &mut g, &mut l, &mut r, &mut t);
    let ok = modify_water_setting(
        |k, v| {
            *k = "ReflectAmt".to_string();
            *v = 0.5;
            true
        },
        true,
        || Some(WaterNodeSettings::default()),
        &mut node_out,
        &mut globals,
        &mut s,
        |m| msgs.borrow_mut().push(m.to_string()),
    );
    assert!(ok);
    assert_eq!(node_out.unwrap().reflect_amt, 0.5);
    assert_eq!(globals.dirty, 0);
    // ノード無しでは大域側へ入り dirty が立つ。
    let mut node_out2 = None;
    let ok2 = modify_water_setting(
        |k, v| {
            *k = "opacity".to_string();
            *v = 25.0;
            true
        },
        true,
        || None,
        &mut node_out2,
        &mut globals,
        &mut s,
        |m| msgs.borrow_mut().push(m.to_string()),
    );
    assert!(ok2);
    assert_eq!(globals.opacity, 0.25);
    assert_eq!(globals.dirty, 1);
    assert!(msgs.borrow().iter().any(|m| m == "set water opacity to 25"));
}

#[test]
fn extract_failure_lists_keywords() {
    let mut globals = WaterGlobalSettings::default();
    let mut node_out = None;
    let mut f = || 1i64;
    let mut c = || 0i64;
    let mut g = || String::new();
    let mut l = || true;
    let mut r = || {};
    let mut t = || {};
    let mut s = seams(&mut f, &mut c, &mut g, &mut l, &mut r, &mut t);
    let ok = modify_water_setting(
        |_, _| false,
        false,
        || None,
        &mut node_out,
        &mut globals,
        &mut s,
        |m| assert!(m.starts_with("reflectamt, fresnel")),
    );
    assert!(!ok);
}
