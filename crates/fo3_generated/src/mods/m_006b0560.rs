pub fn g006b0560_m_FUN_006b0560_0(env: &mut Env, this_: u32) -> u32 {
    let mut result: u32 = 0;
    let mut flags: u32 = 0;
    let mut shifted: u32 = 0;
    let mut mask: u8 = 0;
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
    let __t1 = (0 as u32);
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u32);
    result = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (((mask as u32) & (shifted as u32)) != 0) { 3 } else { 1 };
    }
    5 => {
    mask = (1 as u8);
    __pc = 4;
    }
    6 => {
    shifted = (((env.fix::<i32>(flags) as u32) as u32) >> ((5) as u32));
    __pc = 5;
    }
    7 => {
    flags = (this_ + 8);
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<i32>(this_ + 172) as u32) == (result as u32)) { 2 } else { 7 };
    }
    9 => {
    result = (1 as u32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0;
}
