// 0x0057a6a0: sky phase and interpolation weights.
pub struct PhaseWeights {
    pub phase: i32,
    pub next_phase: i32,
    pub weights: [f32; 4],
}
pub fn sky_phase_weights(
    x: f32,
    sunrise: f32,
    day: f32,
    sunset: f32,
    night: f32,
    weather_blend: f32,
) -> PhaseWeights {
    let (phase, next, w1);
    if sunrise < x && x < day {
        let half = (day - sunrise) * 0.5;
        let mid = sunrise + half;
        if x < mid {
            w1 = 1.0 - (mid - x) / half;
            phase = 0;
            next = 3;
        } else {
            w1 = 1.0 - (x - mid) / half;
            phase = 0;
            next = 1;
        }
    } else if x >= day && x <= sunset {
        phase = 1;
        next = 1;
        w1 = 1.0;
    } else if x > sunset && x < night {
        let half = (night - sunset) * 0.5;
        let mid = sunset + half;
        if x < mid {
            w1 = 1.0 - (mid - x) / half;
            next = 1;
        } else {
            w1 = 1.0 - (x - mid) / half;
            next = 3;
        }
        phase = 2;
    } else if x >= night || x <= sunrise {
        phase = 3;
        next = 3;
        w1 = 1.0;
    } else {
        phase = 1;
        next = 1;
        w1 = 1.0;
    }
    let w2 = 1.0 - w1;
    let w3 = w1;
    let w4 = w2;
    PhaseWeights {
        phase,
        next_phase: next,
        weights: [
            weather_blend * w1,
            w2 * weather_blend,
            (1.0 - weather_blend) * w3,
            (1.0 - weather_blend) * w4,
        ],
    }
}
