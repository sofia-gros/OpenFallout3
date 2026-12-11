pub fn g0073b580_m_FUN_0073b580_0(env: &mut Env, this_: u32) -> u32 {
    let mut s: u8 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u8>(this_ + 317) as u32);
    __pc = 0;
    }
    2 => {
    return (((s as i32) + (1 as i32)) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (((s as i32) == (4 as i32)) || ((s as i32) == (9 as i32))) { 2 } else { 1 };
    }
    4 => {
    s = env.fix::<u8>(this_ + 317);
    __pc = 3;
    }
    5 => {
    __pc = if (((g0073b580_vdisp_1(env, this_) as u32) & (8 as u32)) != 0) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0073b580_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
