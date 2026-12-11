pub fn g0047cb00_fn_1(env: &mut Env, value: u8) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((value as i32) >= (3 as i32)) && ((value as i32) <= (12 as i32)));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0047cb00_fn_2(env: &mut Env, mut value: u8) -> bool {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((value as i32) <= (6 as i32));
    __pc = 0;
    }
    2 => {
    let __t1 = (((value as i32) - (3 as i32)) as u8);
    value = __t1;
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0047cb00_m_FUN_0047cb00_0(env: &mut Env, this_: u32) -> i32 {
    let mut value: u8 = 0;
    let mut __pc: u32 = 4;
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
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if (g0047cb00_fn_1(env, value) && (!g0047cb00_fn_2(env, value))) { 2 } else { 1 };
    }
    4 => {
    value = env.fix::<u8>(this_ + 244);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
