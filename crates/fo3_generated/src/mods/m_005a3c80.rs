pub fn g005a3c80_m_FUN_005a3c80_0(env: &mut Env, this_: u32) -> u8 {
    let mut result: u8 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 6;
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
    let __t1 = env.fix::<u8>(entry + 24);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (entry != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    entry = env.fix::<u32>(this_ + 40);
    __pc = 3;
    }
    5 => {
    __pc = if (((env.fix::<u8>(this_ + 32) as i32) == (15 as i32)) || ((env.fix::<u8>(this_ + 32) as i32) == (28 as i32))) { 4 } else { 1 };
    }
    6 => {
    result = (0 as u8);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
