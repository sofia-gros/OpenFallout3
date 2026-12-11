pub fn g00ec2b20_m_ComputeAdjustedValue_0(env: &mut Env, this_: u32, afScale: f32, auiValue: u32, abDirect: bool) -> f32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((g00ec2b20_vdisp_1(env, this_) as f64) as f64) + ((((((g00ec2b20_vdisp_2(env, this_) as f64) as f64) - ((((auiValue as f64) as f64) * (afScale as f64)) as f64)) as f64) / (2.0f64 as f64)) as f64)) as f32);
    __pc = 0;
    }
    2 => {
    return (g00ec2b20_vdisp_1(env, this_) as f32);
    __pc = 1;
    }
    3 => {
    __pc = if abDirect { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00ec2b20_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00ec2b20_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
