pub fn g00701970_m_Set_1(env: &mut Env, this_: u32, f: u32, on: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 0) as u32) | (f as u32));
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 0) as u32) & ((!f) as u32));
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if on { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}

pub fn g00701970_m_GetF15_2(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (g00701970_vdisp_3(env, (this_ + 156), 21) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00701970_m_IsSet_4(env: &mut Env, this_: u32, f: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u32>(this_ + 0) as u32) & (f as u32)) as u32) == (f as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00701970_m_FUN_00764ea0_5(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return g00701970_vdisp_6(env, (env.fix::<i32>(this_ + 96) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<i32>(this_ + 96) != 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00701970_m_FUN_00701970_0(env: &mut Env, this_: u32) -> () {
    let mut controller: u32 = 0;
    let mut allow: bool = false;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    allow = ((g00701970_m_GetF15_2(env, this_) as f64) == (0.0f32 as f64));
    __pc = 1;
    }
    3 => {
    __pc = if ((controller != PTR_NULL) && (!g00701970_m_IsSet_4(env, (controller + 660), (268435456 as u32)))) { 2 } else { 0 };
    }
    4 => {
    controller = (g00701970_m_FUN_00764ea0_5(env, this_) as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00701970_vdisp_3(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00701970_vdisp_6(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
