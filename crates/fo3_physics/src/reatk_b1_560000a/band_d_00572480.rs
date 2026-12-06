// 0x00572480: buoyancy step for a submerged body.
pub struct BuoyancyInputs {
    pub present: bool,
    pub lo_z: f32,
    pub hi_z: f32,
    pub kind: i32,
    pub world_present: bool,
    pub mass: f32,
    pub vel_z: f32,
    pub strength_base: f32,
    pub tier_thresholds: [f32; 4], // amount thresholds: outer, then three descending checks
    pub tier_strengths: [f32; 3],
    pub damp_vel_threshold: f32,
    pub flags: u32,
    pub alt: bool,
}
pub struct BuoyancyOutcome {
    pub result: i32,
    pub flags: u32,
    pub force_strength: Option<f32>,
    pub damp: bool,
    pub splash_arg: Option<f32>,
}
pub fn buoyancy_step(inp: &BuoyancyInputs, height: f32, step: f32, events: &mut Vec<String>) -> BuoyancyOutcome {
    let _ = step;
    let mut out = BuoyancyOutcome { result: 0, flags: inp.flags, force_strength: None, damp: true, splash_arg: None };
    let mask: u32 = if inp.alt { 128 } else { 8 };
    if inp.lo_z <= height {
        let kind_ok = inp.kind < 6 || inp.kind == 8;
        if kind_ok && inp.world_present {
            let extent = inp.hi_z - inp.lo_z;
            let lower = extent * 0.25 + inp.lo_z;
            let upper = extent * 0.8500000238418579 + inp.lo_z;
            let amount = (height - lower) / (upper - lower);
            if amount <= 0.0 {
                return out;
            }
            let mut strength = inp.strength_base;
            let mut damp = true;
            if amount < inp.tier_thresholds[0] && strength > 0.0 {
                if amount > inp.tier_thresholds[1] {
                    strength = inp.tier_strengths[0];
                } else if amount > inp.tier_thresholds[2] {
                    strength = inp.tier_strengths[1];
                } else if amount > inp.tier_thresholds[3] {
                    strength = inp.tier_strengths[2];
                }
                if inp.vel_z.abs() < inp.damp_vel_threshold {
                    damp = false;
                }
            }
            out.damp = damp;
            out.force_strength = Some(-strength);
            events.push("apply_force".into());
            events.push("apply_counter".into());
            events.push("apply_linear".into());
            events.push("apply_angular".into());
        }
        if inp.flags & mask == 0 {
            out.flags |= mask;
            out.splash_arg = Some((height as f64 * 6.999040126800537) as f32);
            out.result = 1;
        }
        events.push("register".into());
    } else {
        if inp.flags & mask != 0 {
            out.splash_arg = Some((height as f64 * 6.999040126800537) as f32);
            out.result = 2;
        }
        out.flags &= !mask;
    }
    out
}
