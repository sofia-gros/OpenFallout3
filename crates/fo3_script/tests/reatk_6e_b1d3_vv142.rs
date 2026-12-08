use fo3_script::reatk_6e_b1d3::m04::*;
use fo3_script::reatk_6e_b1d3::m11::*;

// 006eb1a0: the creation call receives all five canon arguments (table,
// other global, object, and the two trailing globals), and the rate
// conversion is 1000.0/rate in double, stored as float.
// Binary: 0x6eb5a4 fild (sign-corrected), 0x6eb5b0 fdivr QWORD
// ds:0xdb8c48 (.rdata offset 0x9b7648, LE 0000000000408f40 = 1000.0 f64),
// fstp DWORD ds:0x1090ba4.
#[test]
fn vv142_init_world_five_args_and_double_rate() {
    let mut fx = InitFx { rate_ms: -1.0, ..Default::default() };
    let st = InitState { rate: 30, table_global: 111, other_global: 222, arg_e8: 333, arg_e4: 444, check_4ac0: true, ..Default::default() };
    init_world(5, &st, &mut fx);
    assert!(fx.log.iter().any(|l| l == "make438510:111:222:None:333:444"));
    assert_eq!(fx.rate_ms, (1000.0f64 / 30.0f64) as f32);
}

// 006eb5e0: SetCullMode(true) on the other process runs before the
// b02b90 call in the auxiliary-scene part.
#[test]
fn vv142_render_main_view_cull_mode_before_b02b90() {
    let mut fx = MainViewFx::default();
    let st = MainViewState { split_enabled: false, ..Default::default() };
    render_main_view(Some(1), false, true, &st, &mut fx);
    let pos = |name: &str| fx.log.iter().position(|l| l == name).unwrap();
    assert!(pos("othercullmode:true") < pos("b02b90"));
}
