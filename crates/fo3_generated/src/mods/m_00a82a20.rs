pub fn g00a82a20_m_FUN_00a82a20_0(env: &mut Env, this_: u32, value: i32) -> i32 {
    let mut r: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i32>(this_ + 12);
    env.set_fix::<i32>(this_ + 16, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (!(r != 0)) { 2 } else { 1 };
    }
    4 => {
    r = g00a82a20_vdisp_1(env, env.fix::<u32>(this_ + 8), value);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00a82a20_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
