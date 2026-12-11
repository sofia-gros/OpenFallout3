pub fn g007218d0_m_FUN_007218d0_0(env: &mut Env, this_: u32) -> f32 {
    let mut first: f32 = 0.0;
    let mut second: f32 = 0.0;
    let mut mn: f32 = 0.0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<f32>(this_ + 400);
    __pc = 0;
    }
    2 => {
    let __t1 = (((1.0f32 as f64) - (((mn as f64) * (env.g::<f64>(89) as f64)) as f64)) as f32);
    env.set_fix::<f32>(this_ + 400, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0.0f32;
    mn = __t2;
    __pc = 2;
    }
    4 => {
    __pc = if ((mn as f64) < (0.0f32 as f64)) { 3 } else { 2 };
    }
    5 => {
    mn = (if ((first as f64) < (second as f64)) { first } else { second });
    __pc = 4;
    }
    6 => {
    second = g007218d0_vdisp_1(env, (this_ + 156), 20);
    __pc = 5;
    }
    7 => {
    let __t3 = env.g::<f32>(87);
    first = __t3;
    __pc = 6;
    }
    8 => {
    let __t4 = env.g::<f32>(88);
    first = __t4;
    __pc = 6;
    }
    9 => {
    __pc = if g007218d0_vdisp_2(env, this_) { 7 } else { 8 };
    }
    10 => {
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<f32>(this_ + 400) as f64) < env.r24((0) as f64)) { 10 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g007218d0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> f32 {
    let __v = env.fix::<u32>(obj);

    0.0
}

pub fn g007218d0_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
