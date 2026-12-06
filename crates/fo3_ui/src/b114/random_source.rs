//! Random source helpers: a 48-bit generator built from 15-bit draws and a
//! gaussian transform over a uniform source. External draws and the seeding
//! calls are named seams.

/// Seams for the platform random primitives used by the 48-bit generator.
pub struct RandomSeams<'a> {
    /// Returns the seed value handed to the seed seam on first use.
    pub seed_value: &'a mut dyn FnMut() -> i64,
    /// Seeds the underlying generator.
    pub seed: &'a mut dyn FnMut(i64),
    /// Returns the next 15-bit draw.
    pub next15: &'a mut dyn FnMut() -> f64,
}

/// 48-bit uniform value in [0, 1): seeds once, then folds four 15-bit draws.
pub fn random48(seeded: &mut bool, seams: &mut RandomSeams) -> f64 {
    if !*seeded {
        let seed = (seams.seed_value)();
        (seams.seed)(seed);
        *seeded = true;
    }
    let mut value = 0.0f64;
    for _ in 0..4 {
        value = value * 32768.0 + (seams.next15)();
    }
    value * 8.673617379884035e-19
}

/// Gaussian sample by rejection: draws pairs until the squared radius is in
/// (0, 1], then scales the second component.
pub fn gaussian(uniform: &mut dyn FnMut() -> f64) -> f64 {
    let mut x;
    let mut y;
    loop {
        x = uniform() * 2.0 - 1.0;
        y = uniform() * 2.0 - 1.0;
        x = x * x + y * y;
        if !(x > 1.0 || x == 0.0) {
            break;
        }
    }
    y * (-2.0 * x.ln() / x).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random48_seeds_once_and_folds_four_draws() {
        let mut seeds = Vec::new();
        let mut draws = vec![1.0f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0].into_iter();
        let mut seeded = false;
        let first;
        let second;
        {
            let mut seams = RandomSeams {
                seed_value: &mut || 4242,
                seed: &mut |v| seeds.push(v),
                next15: &mut || draws.next().unwrap(),
            };
            first = random48(&mut seeded, &mut seams);
            second = random48(&mut seeded, &mut seams);
        }
        assert_eq!(seeds, vec![4242]);
        let fold = |a: f64, b: f64, c: f64, d: f64| {
            (((0.0 * 32768.0 + a) * 32768.0 + b) * 32768.0 + c) * 32768.0 + d
        };
        assert_eq!(first, fold(1.0, 2.0, 3.0, 4.0) * 8.673617379884035e-19);
        assert_eq!(second, fold(5.0, 6.0, 7.0, 8.0) * 8.673617379884035e-19);
    }

    #[test]
    fn gaussian_rejects_out_of_range_pairs() {
        // First pair (1,1) -> radius 2 > 1 rejected; second pair (0.5, -0.5)
        // -> radius 0.5 accepted.
        let mut seq = vec![1.0f64, 1.0, 0.75, 0.25].into_iter();
        let got = gaussian(&mut || seq.next().unwrap());
        let expected = -0.5 * (-2.0f64 * 0.5f64.ln() / 0.5).sqrt();
        assert_eq!(got, expected);
    }
}
