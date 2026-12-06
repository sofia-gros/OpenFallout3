use crate::reatk_b1_560000b::band_c::*;
#[test]
fn fog_phases() {
    assert_eq!(fog_phase_0057d5c0(15.0, 10.0, 30.0, 50.0, 70.0), (0, 3, 0.5, true));
    assert_eq!(fog_phase_0057d5c0(25.0, 10.0, 30.0, 50.0, 70.0), (0, 1, 0.5, true));
    assert_eq!(fog_phase_0057d5c0(40.0, 10.0, 30.0, 50.0, 70.0), (1, 0, 1.0, false));
    assert_eq!(fog_phase_0057d5c0(55.0, 10.0, 30.0, 50.0, 70.0), (2, 1, 0.5, true));
    assert_eq!(fog_phase_0057d5c0(65.0, 10.0, 30.0, 50.0, 70.0), (2, 3, 0.5, true));
    assert_eq!(fog_phase_0057d5c0(80.0, 10.0, 30.0, 50.0, 70.0).0, 3);
    assert_eq!(fog_phase_0057d5c0(5.0, 10.0, 30.0, 50.0, 70.0).0, 3);
}
#[test]
fn quad_indices() {
    let (v, uv, idx) = quad_geometry(2.0);
    assert_eq!(v[0], [-2.0, 2.0, 0.0]);
    assert_eq!(uv[3], [1.0, 1.0]);
    assert_eq!(idx, [0, 1, 2, 2, 1, 3]);
}
#[test]
fn rain_alpha_and_particles() {
    assert!((rain_alpha_current(0.8, 0.5) - 0.6).abs() < 1e-6);
    assert_eq!(rain_alpha_previous(0.25, 0.5), 0.5);
    assert_eq!(rain_particles(10, 0.6, 100), (6, 60));
}
#[test]
fn sky_refresh_clears_flag() {
    let mut flags = 0x40; let (mut m, mut s) = (false, false);
    let mut log = Vec::new();
    refresh_sky_0057c6b0(&mut flags, 3, true, false, 0b1000_0000, &mut m, &mut s, [None, None], false, false, &mut log);
    assert_eq!(flags & 0x40, 0);
    assert!(m && !s);
}
