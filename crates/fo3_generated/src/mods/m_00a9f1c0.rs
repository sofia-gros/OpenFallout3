pub fn g00a9f1c0_m_FUN_00a9f1c0_0(env: &mut Env, this_: u32, a: i32) -> i8 {
    let mut t: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    return g00a9f1c0_vdisp_1(env, t, a);
    __pc = 1;
    }
    3 => {
    __pc = if (t != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    t = env.fix::<u32>(this_ + 12);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00a9f1c0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i8 {
    let __v = env.fix::<u32>(obj);

    0
}
