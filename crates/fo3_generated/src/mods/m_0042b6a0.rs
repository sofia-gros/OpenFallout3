pub fn g0042b6a0_m_FUN_0042b6a0_0(env: &mut Env, this_: u32) -> u8 {
    let mut result: u8 = 0;
    let mut node: u32 = 0;
    let mut value: u8 = 0;
    let mut __pc: u32 = 9;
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
    __pc = if (node != PTR_NULL) { 5 } else { 1 };
    }
    3 => {
    let __t1 = ((result as u8) & (value as u8));
    result = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = env.fix::<u32>(node + 4);
    node = __t2;
    __pc = 3;
    }
    5 => {
    value = g0042b6a0_vdisp_1(env, this_, env.fix::<i32>(node + 0));
    __pc = 4;
    }
    6 => {
    __pc = if (node != PTR_NULL) { 5 } else { 1 };
    }
    7 => {
    node = (this_ + 268);
    __pc = 6;
    }
    8 => {
    __pc = if (result != 0) { 7 } else { 1 };
    }
    9 => {
    result = ((((env.fix::<i32>(this_ + 264) as i32) != (0 as i32))) as u8);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0042b6a0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> u8 {
    let __v = env.fix::<u32>(obj);

    0
}
