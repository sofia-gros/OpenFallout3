//! 物理タイムステップ制御（VA 008d3c10）と世界ステップ駆動の一部（VA 008d95f0）。

/// VA 008d3c10 のグローバル状態（トレースの g_* に対応）。
#[derive(Clone, Copy, Debug, Default)]
pub struct StepGlobals {
    pub dt_raw: f32,
    pub force: bool,
    pub acc: f32,
    pub clamped: f32,
    pub count: u32,
    pub out: f32,
    pub mode: i32,
    pub smooth: f32,
    pub smooth_rate: f32,
    pub scale: f32,
    pub step: f32,
}

/// VA 008d3c10: dt を蓄積し、フレーム予算を 166.66667f でクランプして
/// モード別に (count, out) を生む。time_correction は剰余時刻の補正を行う外部関数の seam。
pub fn f_008d3c10(g: &mut StepGlobals, dt: f32, a: bool, b: bool, time_correction: impl Fn(f32) -> f32) {
    g.dt_raw = dt;
    let force = b || g.force;
    g.clamped = g.acc + dt;
    if g.clamped > 166.66667 {
        g.clamped = 166.66667;
    } else if g.clamped <= 0.0 {
        g.count = 0;
        g.out = 0.0;
        return;
    }
    let maxc: u32 = if a { 1 } else { 3 };
    match g.mode {
        10 => {
            g.smooth = g.smooth + (g.clamped - g.smooth) * g.smooth_rate;
            g.out = g.smooth;
            g.count = 1;
            g.acc = 0.0;
            return;
        }
        0 => {
            g.out = g.scale * g.step;
            let mut n = (g.clamped / g.out) as u32;
            g.count = n;
            if n > maxc {
                n = if a { 1 } else { 3 };
                g.count = n;
            }
            if n != 0 {
                g.acc = g.clamped - g.out * n as f32;
                g.clamped = g.clamped - g.acc;
                g.acc = time_correction(g.acc);
                return;
            }
            if !force && g.out * 0.5 > g.clamped {
                g.acc = g.clamped;
                g.clamped = 0.0;
                g.out = 0.0;
                return;
            }
            g.out = g.clamped;
            g.count = 1;
            g.acc = 0.0;
            return;
        }
        2 => {
            g.count = 1;
            g.out = dt;
            return;
        }
        _ => {}
    }
    // 既定経路（モード 1, 3..=9 およびその他）
    if !force && g.clamped < 0.008333334 {
        g.count = 0;
        g.acc = g.clamped;
        g.clamped = 0.0;
        g.out = 0.0;
        return;
    }
    g.acc = 0.0;
    let mut n = (g.clamped / g.step) as u32;
    g.count = n;
    if n > maxc {
        n = if a { 1 } else { 3 };
        g.count = n;
    }
    if n != 0 {
        g.out = g.clamped / n as f32;
        return;
    }
    g.count = 1;
    g.out = g.clamped;
}

/// VA 008d95f0 のモード != 2 のステップ数計算部:
/// scaled = 4.0 * (elapsed / limit)、n = (int)max(2.0, scaled)。
pub fn step_count_mode_a(elapsed: f64, limit: f64) -> i32 {
    let base_step = elapsed / limit;
    let scaled = (4.0 * base_step) as f32;
    let clamped = if 2.0 > scaled { 2.0f32 } else { scaled };
    clamped as i32
}

/// VA 008d95f0 のモード == 2 の係数計算部:
/// factor = ceil(span / step)、factor < floor なら factor=floor, step=span/floor。
pub fn step_factor_mode_b(span: f64, step_in: f64, floor: f64) -> (f64, f64) {
    let mut factor = (span / step_in).ceil();
    let mut step = step_in;
    if factor < floor {
        factor = floor;
        step = span / floor;
    }
    (factor, step)
}

/// VA 008d95f0 のモード == 2 の時刻前進量: old + (span/(step*factor) - 1.0)。
pub fn step_time_advance(old: f32, span: f64, step: f64, factor: f64) -> f32 {
    old + ((span / (step * factor)) - 1.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> StepGlobals {
        StepGlobals { step: 0.016666668, scale: 1.0, ..Default::default() }
    }
    #[test]
    fn mode2_variable() {
        let mut g = base();
        g.mode = 2;
        f_008d3c10(&mut g, 0.033, false, false, |x| x);
        assert_eq!(g.count, 1);
        assert_eq!(g.out, 0.033);
    }
    #[test]
    fn nonpositive_clears() {
        let mut g = base();
        g.mode = 2;
        f_008d3c10(&mut g, -1.0, false, false, |x| x);
        assert_eq!(g.count, 0);
        assert_eq!(g.out, 0.0);
    }
    #[test]
    fn default_min_step() {
        let mut g = base();
        g.mode = 1;
        f_008d3c10(&mut g, 0.004, false, false, |x| x);
        assert_eq!(g.count, 0);
        assert_eq!(g.out, 0.0);
        assert!((g.acc - 0.004).abs() < 1e-9);
    }
    #[test]
    fn default_divides() {
        let mut g = base();
        g.mode = 1;
        f_008d3c10(&mut g, 0.05, false, false, |x| x);
        // f32 では 0.05 / 0.016666668 = 3.0 となり n=3、out = 0.05/3
        assert_eq!(g.count, 3);
        assert!((g.out - 0.05 / 3.0).abs() < 1e-6);
    }
    #[test]
    fn mode0_remainder() {
        let mut g = base();
        g.mode = 0;
        f_008d3c10(&mut g, 0.05, false, false, |x| x);
        assert_eq!(g.count, 3);
        assert!((g.acc - (0.05 - 0.016666668 * 3.0)).abs() < 1e-6);
    }
    #[test]
    fn mode10_smooth() {
        let mut g = base();
        g.mode = 10;
        g.smooth_rate = 0.5;
        f_008d3c10(&mut g, 0.04, false, false, |x| x);
        assert_eq!(g.count, 1);
        assert!((g.out - 0.02).abs() < 1e-9);
        assert_eq!(g.acc, 0.0);
    }
    #[test]
    fn step_counts() {
        assert_eq!(step_count_mode_a(1.0, 1.0), 4);
        assert_eq!(step_count_mode_a(0.1, 1.0), 2);
        let (f, s) = step_factor_mode_b(10.0, 3.0, 5.0);
        assert_eq!(f, 5.0);
        assert_eq!(s, 2.0);
        let (f2, s2) = step_factor_mode_b(10.0, 1.0, 5.0);
        assert_eq!(f2, 10.0);
        assert_eq!(s2, 1.0);
    }
}
