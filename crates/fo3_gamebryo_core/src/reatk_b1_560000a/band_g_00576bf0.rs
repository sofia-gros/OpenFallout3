// 0x00576bf0: celestial phase integration.
pub struct CelestialState {
    pub last: f32,
    pub phase: f32,
    pub state: i32,
}
pub fn integrate_phase(
    st: &mut CelestialState,
    now: f32,
    speed: f32,
    manager_time: Option<f64>,
) {
    if (st.last as f64) == 3.4028234663852886e38 {
        st.last = 0.0;
        st.phase = 90.0;
    }
    if let Some(gt) = manager_time {
        st.last = (-((gt - 1.0) * 24.0)) as f32;
        st.phase = 90.0;
    }
    let mut delta = now - st.last;
    if delta < 0.0 {
        delta += 24.0;
    }
    st.phase = st.phase + delta * (speed * 60.0);
    while st.phase < 0.0 {
        st.phase += 360.0;
    }
    while st.phase >= 360.0 {
        st.phase -= 360.0;
    }
    st.last = now;
}
pub fn clamp_limit(b: f32, limit: f32) -> f32 {
    if !(b < limit) {
        limit
    } else {
        b
    }
}
