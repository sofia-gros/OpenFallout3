pub fn g00a57da0_m_FUN_00a57da0_0(env: &mut Env, this_: u32, a1: i32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((g00a57da0_vdisp_1(env, this_, a1) as i32) * (g00a57da0_vdisp_2(env, this_, a1) as i32)) as i32) * (4 as i32));
    __pc = 0;
    }
    2 => {
    return ((((g00a57da0_vdisp_1(env, this_, a1) as i32) * (g00a57da0_vdisp_2(env, this_, a1) as i32)) as i32) * (2 as i32));
    __pc = 1;
    }
    3 => {
    __pc = if g00a57da0_vdisp_3(env, this_) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00a57da0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00a57da0_vdisp_2(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00a57da0_vdisp_3(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
