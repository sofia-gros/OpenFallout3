pub fn g00a36250_m_SetControllerActive_1(env: &mut Env, this_: u32, b: bool) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((((env.fix::<u16>(this_ + 8) as i32) & ((!128) as i32)) as i32) | (((b as i32) << ((7) as u32)) as i32)) as u16);
    env.set_fix::<u16>(this_ + 8, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a36250_m_GetForceUpdate_2(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u16>(this_ + 8) as i32) >> ((7) as u32)) as i32) & (1 as i32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a36250_m_GetComputeScaledTime_4(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u16>(this_ + 8) as i32) >> ((6) as u32)) as i32) & (1 as i32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a36250_m_GetActive_5(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u16>(this_ + 8) as i32) >> ((3) as u32)) as i32) & (1 as i32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a36250_m_FUN_00a36250_0(env: &mut Env, this_: u32, fTime: f32) -> bool {
    let mut fScaledTime: f32 = 0.0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t1 = fScaledTime;
    env.set_fix::<f32>(this_ + 40, __t1);
    __pc = 3;
    }
    5 => {
    return true;
    __pc = 4;
    }
    6 => {
    __pc = if (((env.fix::<f32>(this_ + 40) as f64) == (fScaledTime as f64)) && (!g00a36250_m_GetForceUpdate_2(env, this_))) { 5 } else { 4 };
    }
    7 => {
    fScaledTime = g00a36250_vdisp_3(env, this_, fTime);
    __pc = 6;
    }
    8 => {
    __pc = if g00a36250_m_GetComputeScaledTime_4(env, this_) { 7 } else { 3 };
    }
    9 => {
    __pc = if (((env.fix::<f32>(this_ + 32) as f64) != (fTime as f64)) || g00a36250_m_GetForceUpdate_2(env, this_)) { 8 } else { 1 };
    }
    10 => {
    __pc = if g00a36250_m_GetActive_5(env, this_) { 9 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a36250_vdisp_3(env: &mut Env, obj: u32, a0: f32) -> f32 {
    let __v = env.fix::<u32>(obj);

    0.0
}
