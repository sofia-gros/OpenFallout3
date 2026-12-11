pub fn g00753c10_m_FUN_00753c10_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(this_ + 8);
    __pc = 0;
    }
    2 => {
    return g00753c10_vdisp_1(env, this_);
    __pc = 1;
    }
    3 => {
    __pc = if (g00753c10_vdisp_2(env, this_) != 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00753c10_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00753c10_vdisp_2(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
