use crate::reatk_b1_560000a::band_a_0056e2d0::*;
use crate::reatk_b1_560000a::band_a_0056e770::*;
use crate::reatk_b1_560000a::band_a_00576280::*;
use crate::reatk_b1_560000a::band_a_0057a970::*;
use crate::reatk_b1_560000a::band_a_0057b1b0::*;

#[test]
fn table_entries_offset() {
    let t1: Vec<i32> = (0..200).collect();
    let t2: Vec<i32> = (1000..1200).collect();
    let mut r = [0; 4];
    fetch_table_entries(&mut r, Some(&t1), Some(&t2), 2, 3, 5);
    assert_eq!(r, [67, 69, 1067, 1069]);
}

#[test]
fn table_entries_null_second() {
    let t1: Vec<i32> = (0..200).collect();
    let mut r = [9; 4];
    fetch_table_entries(&mut r, Some(&t1), None, 0, 0, 1);
    assert_eq!(r, [56, 57, 0, 0]);
}

#[test]
fn table_entries_null_first_writes_nothing() {
    let mut r = [9; 4];
    fetch_table_entries(&mut r, None, None, 0, 0, 0);
    assert_eq!(r, [9; 4]);
}

#[test]
fn blend_uniform() {
    let input = BlendInput { samples: [0x00646464; 4], weights: [0.25; 4] };
    let mut norm_calls = 0;
    let out = blend_color(&input, 0.0, 0.5, Some([200, 200, 200]), &mut |_| norm_calls += 1);
    // amount 0 -> normalize path, early return
    assert_eq!(norm_calls, 1);
    assert_eq!(out, [50.0, 50.0, 50.0]);
}

#[test]
fn blend_amount_and_clamp() {
    let input = BlendInput { samples: [0x00646464; 4], weights: [0.25; 4] };
    let out = blend_color(&input, 0.5, 0.5, Some([100, 100, 100]), &mut |_| {});
    // base 50 + 0.5 = 50.5, clamp max = 100*0.5 = 50
    assert_eq!(out, [50.0, 50.0, 50.0]);
}

#[test]
fn walls_group_counter_wrap() {
    let bx = WallBox { low: [0.0, 0.0, 0.0], high: [10.0, 10.0, 10.0] };
    let mut counter = 0xffffu32;
    let walls = build_walls(0, 1.0, 2.0, 3.0, &bx, &mut counter);
    assert_eq!(walls[0].filter, 10 << 16);
    assert_eq!(walls[1].filter, 11 << 16);
    assert_eq!(walls[0].low, [0.0, -2.0, -2.0, -2.0]);
    assert_eq!(walls[0].high, [0.0, -1.0, 12.0, 12.0]);
}

#[test]
fn filter_contained_skipped() {
    let body = FilterBody {
        active: true,
        location: [0.0; 4],
        body_type: 1,
        form_offset: 0,
        form_present: true,
        form_id: 42,
        form_type_byte: 1,
    };
    // bounds fully inside query -> contained && overlapped -> skip
    let handled = collect_uncontained_forms(
        [0.0; 4],
        [10.0; 4],
        &[vec![body]],
        &|_| ([1.0, 1.0, 1.0, 1.0], [2.0, 2.0, 2.0, 2.0]),
        &|id| vec![id],
    );
    assert!(handled.is_empty());
}

#[test]
fn filter_partial_overlap_kept() {
    let body = FilterBody {
        active: true,
        location: [0.0; 4],
        body_type: 1,
        form_offset: 0,
        form_present: true,
        form_id: 42,
        form_type_byte: 1,
    };
    let handled = collect_uncontained_forms(
        [0.0; 4],
        [10.0; 4],
        &[vec![body]],
        &|_| ([5.0, 5.0, 5.0, 5.0], [20.0, 20.0, 20.0, 20.0]),
        &|id| vec![id, id + 1],
    );
    assert_eq!(handled, vec![42, 43]);
}

#[test]
fn sky_opacity_default_and_wrap() {
    let w = WeatherView { count: 0, opacities: [10, 20, 30, 40] };
    assert_eq!(w.opacity(2), 0x33);
    let w2 = WeatherView { count: 2, opacities: [10, 20, 30, 40] };
    assert_eq!(w2.opacity(5), 10);
    assert_eq!(w2.opacity(1), 20);
}

#[test]
fn sky_accum_basic() {
    let cur = WeatherView { count: 4, opacities: [255, 255, 255, 255] };
    let mut accum = [0.0f32; 4];
    let ok = sky_accumulate(1, &[true], 2.0, Some(&cur), None, 3, 1.0, 0.0, 0.5, &mut accum);
    assert!(ok);
    // 255 * const = 1.00000000029.. ~ 1.0 (f32), * 2.0 * scale 1 * delta 0.5 = 1.0
    assert!((accum[0] - 1.0).abs() < 1e-6);
}
