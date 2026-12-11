pub fn g0095b0c0_m_FUN_0095b0c0_0(env: &mut Env, this_: u32, arg: u32) -> u32 {
    let mut obj: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return arg;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    obj = (env.fix::<i32>(this_ + 12) as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0095b0c0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
