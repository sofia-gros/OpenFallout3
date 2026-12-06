use crate::reatk_b1_560000a::band_f_0057de00::*;

#[test]
fn weather_transition_and_blend() {
    let mut st = WeatherState { flags: 0, queued: Some(1), region: None, previous: None, override_w: None, hour: 5.0, last_update: 5.0, blend: 0.0, field110: 0.0 };
    let inp = WeatherInputs { has_climate: true, volatility: 255, climate_pick: Some(2), fallback_pick: 9, has_regions: false, loading: false, cell_weather: None, mode: 0, duration: 2.0, blend_adjust: 0.0 };
    update_weather(&mut st, &inp, &mut Vec::new());
    assert_eq!(st.region, Some(1));
    assert_eq!(st.blend, 1.0); // no previous
    assert_eq!(st.flags & 1, 1);
}
