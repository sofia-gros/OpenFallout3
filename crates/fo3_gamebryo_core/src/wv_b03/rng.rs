//! The multiplicative congruential generator and its shuffled-output
//! wrapper. The generator state is one integer-valued double; the
//! output scale constant is supplied by the caller because its value
//! lives in read-only data outside the function bodies.

pub struct RandomState {
    pub seed: f64,
    pub table: [f32; 128],
}

impl RandomState {
    pub fn new() -> Self {
        RandomState {
            seed: 0.0,
            table: [0.0; 128],
        }
    }
}

/// One generator step: seed = seed * 16807 - (seed / 127773) * 2147483647,
/// adjusted by +2147483647 when non-positive, then scaled to a float.
pub fn random_next(state: &mut RandomState, scale: f64) -> f32 {
    let seed = state.seed as i32;
    let mut value = seed
        .wrapping_mul(16807)
        .wrapping_sub((seed / 127773).wrapping_mul(2147483647));
    if value <= 0 {
        value = value.wrapping_add(2147483647);
    }
    state.seed = value as f64;
    ((state.seed as f32) as f64 * scale) as f32
}

/// Shuffled output: draws an index from the generator, returns the table
/// entry there and refills that entry with a fresh generator value.
pub fn random_shuffled(state: &mut RandomState, scale: f64) -> f32 {
    if state.seed == 0.0 {
        panic!("Random number generator not initialised");
    }
    let i = (random_next(state, scale) * 128.0) as i32;
    let sample = state.table[i as usize];
    state.table[i as usize] = random_next(state, scale);
    sample
}

/// The alternate raw step used by the long-seed initialiser:
/// hi = seed / 127773, lo = seed - hi * 127773,
/// seed = 16807 * lo - 2836 * hi, adjusted by +2147483647 when
/// non-positive; the result is the seed scaled by 4.656612873077393e-10.
pub fn random_next_factored(state: &mut RandomState) -> f32 {
    let iseed = state.seed as i64;
    let hi = iseed / 127773;
    let lo = iseed - hi * 127773;
    let mut iseed = 16807 * lo - 2836 * hi;
    if iseed <= 0 {
        iseed += 2147483647;
    }
    state.seed = iseed as f64;
    (state.seed as f32 as f64 * 4.656612873077393e-10) as f32
}

/// Long seeding: the state takes the seed directly and the shuffle
/// table is filled with the factored raw step.
pub fn random_seed_from_long(state: &mut RandomState, seed: i64) {
    state.seed = seed as f64;
    for i in 0..128 {
        state.table[i] = random_next_factored(state);
    }
}

/// Generator (re)seeding entry: a seed of -1 derives a double seed
/// from a generated float (only when the initialised flag is set;
/// the starting candidate is 12345) and the current time — the
/// smaller over the larger — and goes through the range-checked
/// seeding; any other seed clamps to at least 1 and goes through the
/// long seeding. The initialised flag is set at the end.
pub fn reseed_generator(
    state: &mut RandomState,
    scale: f64,
    seed: i64,
    initialised: &mut bool,
    generate_float: &mut dyn FnMut(f32, f32) -> f32,
    time_now: &mut dyn FnMut() -> i64,
) {
    if seed == -1 {
        let mut candidate: i64 = 12345;
        if *initialised {
            candidate = generate_float(0.0, 2147483648.0) as i64;
        }
        let current_time = time_now();
        if candidate > current_time {
            random_seed(state, scale, current_time as f64 / candidate as f64);
        } else {
            random_seed(state, scale, candidate as f64 / current_time as f64);
        }
    } else {
        let mut seed = seed;
        if seed <= 1 {
            seed = 1;
        }
        random_seed_from_long(state, seed);
    }
    *initialised = true;
}

/// Seeding: validates the range, converts the seed, and fills the whole
/// 128-entry shuffle table from the generator.
pub fn random_seed(state: &mut RandomState, scale: f64, seed: f64) {
    if seed >= 1.0 || seed <= 0.0 {
        panic!("Newran: seed out of range");
    }
    state.seed = (seed * 2147483648.0) as i64 as f64;
    for i in 0..128 {
        state.table[i] = random_next(state, scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Scale chosen as 1/2147483647 in double precision for the tests.
    const SCALE: f64 = 1.0 / 2147483647.0;

    #[test]
    fn generator_first_step_from_seed_one() {
        let mut s = RandomState::new();
        s.seed = 1.0;
        let v = random_next(&mut s, SCALE);
        assert_eq!(s.seed, 16807.0);
        assert_eq!(v, ((16807.0f32) as f64 * SCALE) as f32);
    }

    #[test]
    fn generator_wraps_nonpositive() {
        let mut s = RandomState::new();
        s.seed = 2147483646.0;
        // 2147483646 * 16807 overflows i32 in the original arithmetic too;
        // use a seed whose raw value goes <= 0 through the quotient term:
        s.seed = 127773.0;
        let _ = random_next(&mut s, SCALE);
        // Raw value is 127773*16807 - 1*2147483647 = -2836, which is
        // non-positive, so 2147483647 is added back.
        assert_eq!(s.seed, 2147480811.0);
    }

    #[test]
    #[should_panic(expected = "Random number generator not initialised")]
    fn shuffled_requires_seed() {
        let mut s = RandomState::new();
        random_shuffled(&mut s, SCALE);
    }

    #[test]
    #[should_panic(expected = "Newran: seed out of range")]
    fn seed_range_checked() {
        let mut s = RandomState::new();
        random_seed(&mut s, SCALE, 1.0);
    }

    #[test]
    fn seed_fills_table_and_sets_state() {
        let mut s = RandomState::new();
        random_seed(&mut s, SCALE, 0.5);
        assert!(s.table.iter().all(|&x| x > 0.0 && x < 1.0));
        assert_ne!(s.seed, 0.0);
    }
}
