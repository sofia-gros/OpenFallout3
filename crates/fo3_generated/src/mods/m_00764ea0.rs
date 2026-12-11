pub fn g00764ea0_m_FUN_00764ea0_0(env: &mut Env, this_: u32) -> i32 {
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
    return g00764ea0_vdisp_1(env, (env.fix::<i32>(this_ + 96) as u32));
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

pub fn g00764ea0_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
