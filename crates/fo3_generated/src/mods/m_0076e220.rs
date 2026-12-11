pub fn g0076e220_m_Flag1_2(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u32>(this_ + 580) as u32) >> ((1) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0076e220_m_FUN_0076e220_0(env: &mut Env, this_: u32, f: f32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((f as f64) > (0.0f32 as f64)) { 1 } else { 0 };
    }
    3 => {
    __pc = if ((!(env.g::<u8>(15) != 0)) && (!g0076e220_m_Flag1_2(env, (env.gptr(13) as u32)))) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g0076e220_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: f32, a2: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
