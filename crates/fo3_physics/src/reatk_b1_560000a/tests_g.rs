use crate::reatk_b1_560000a::band_g_00568eb0::*;
use crate::reatk_b1_560000a::band_g_005693d0::*;

#[test]
fn grid_arrangement() {
    let mut ev = Vec::new();
    assert!(!arrange_grid(true, 4, false, [100.0, 200.0, 0.0], &mut ev));
    assert!(ev.contains(&"place:0:-1948:200".to_string()));
    assert!(ev.contains(&"place:3:100:2248".to_string()));
    assert_eq!(ev.iter().filter(|e| e.starts_with("add_to_world")).count(), 4);
    let mut ev2 = Vec::new();
    assert!(!arrange_grid(true, 4, true, [0.0; 3], &mut ev2));
    assert_eq!(ev2.iter().filter(|e| e.starts_with("add_to_world")).count(), 0);
    assert!(!arrange_grid(false, 4, false, [0.0; 3], &mut Vec::new()));
}

#[test]
fn overlap_paths() {
    assert!(overlap_check(true, Some([0.0; 3]), [3.0, 4.0, 0.0], 6.0, false, 0.0, 0.0, &|_, _| false));
    assert!(!overlap_check(true, Some([0.0; 3]), [3.0, 4.0, 0.0], 5.0, false, 0.0, 0.0, &|_, _| true));
    let seen = std::cell::Cell::new([0.0f32; 3]);
    let r = overlap_check(false, None, [1.0, 0.0, 10.0], 0.0, true, 1.0, 1.0, &|p, _| { seen.set(p); true });
    assert!(r);
    // scaled z = 10*k = 1.4287.. > src 1.0 -> subtract 1*k -> 9*k = 1.2859..
    assert!((seen.get()[2] - 1.2858906).abs() < 1e-5);
}
