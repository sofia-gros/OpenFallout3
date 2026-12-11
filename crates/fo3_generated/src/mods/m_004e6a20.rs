pub fn g004e6a20_m_FUN_004e6a20_0(env: &mut Env, this_: u32) -> u8 {
    let mut result: u8 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = (((result as i32) & (1 as i32)) as u8);
    result = __t1;
    __pc = 1;
    }
    3 => {
    result = (((env.fix::<u32>(this_ + 8) as u32) >> ((20) as u32)) as u8);
    __pc = 2;
    }
    4 => {
    return (0 as u8);
    __pc = 3;
    }
    5 => {
    __pc = if (g004e6a20_vdisp_1(env, this_) != 0) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004e6a20_vdisp_1(env: &mut Env, obj: u32) -> u8 {
    let __v = env.fix::<u32>(obj);

    0
}
