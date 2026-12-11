pub fn g0072ec80_m_FUN_0072ec80_0(env: &mut Env, this_: u32, a: u32, b: u32) -> bool {
    let mut target: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((target != PTR_NULL) && g0072ec80_vdisp_1(env, target, b, a, 0, ((-(1.0f32 as f64)) as f32), 0)) { 2 } else { 1 };
    }
    4 => {
    target = g0072ec80_vdisp_2(env, this_);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0072ec80_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: i32, a3: f32, a4: i32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g0072ec80_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
