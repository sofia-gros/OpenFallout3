pub fn g004e63b0_m_FUN_004e63b0_0(env: &mut Env, this_: u32) -> i32 {
    let mut a: u8 = 0;
    let mut b: u8 = 0;
    let mut __pc: u32 = 6;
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
    __pc = if (((b as i32) & (1 as i32)) != 0) { 2 } else { 1 };
    }
    4 => {
    b = (!env.fix::<u8>(this_ + 580));
    __pc = 3;
    }
    5 => {
    __pc = if (((a as i32) & (1 as i32)) != 0) { 4 } else { 1 };
    }
    6 => {
    a = (!env.g::<u8>(94));
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
