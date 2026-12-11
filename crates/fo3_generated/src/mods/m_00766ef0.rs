pub fn g00766ef0_m_FUN_00766ef0_0(env: &mut Env, this_: u32) -> i8 {
    let mut r: u32 = 0;
    let mut __pc: u32 = 5;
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
    return (1 as i8);
    __pc = 1;
    }
    3 => {
    __pc = if ((r != PTR_NULL) && ((env.fix::<u8>(r + 32) as i32) == (28 as i32))) { 2 } else { 1 };
    }
    4 => {
    r = g00766ef0_vdisp_1(env, env.fix::<u32>(this_ + 96));
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 96) != PTR_NULL) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00766ef0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
