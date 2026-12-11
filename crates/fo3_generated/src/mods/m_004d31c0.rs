pub fn g004d31c0_m_FUN_004d31c0_0(env: &mut Env, this_: u32, argument: u32) -> () {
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
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<i32>(argument + 8) != 0) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g004d31c0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g004d31c0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
