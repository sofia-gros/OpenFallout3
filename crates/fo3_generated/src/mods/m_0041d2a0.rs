pub fn g0041d2a0_m_FUN_0040a130_1(env: &mut Env, this_: u32, other: u32) -> u8 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u8>(this_ + 4) as u8) != (env.fix::<u8>(other + 4) as u8))) as u8);
    __pc = 0;
    }
    2 => {
    return (1 as u8);
    __pc = 1;
    }
    3 => {
    __pc = if (other == 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0041d2a0_m_FUN_0041d2a0_0(env: &mut Env, this_: u32, source: u32) -> u8 {
    let mut other: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u16>(this_ + 22) as u16) != (env.fix::<u16>(other + 22) as u16))) as u8);
    __pc = 0;
    }
    2 => {
    return ((true) as u8);
    __pc = 1;
    }
    3 => {
    __pc = if (g0041d2a0_m_FUN_0040a130_1(env, this_, (source as u32)) != 0) { 2 } else { 1 };
    }
    4 => {
    return ((true) as u8);
    __pc = 3;
    }
    5 => {
    __pc = if (!(other != PTR_NULL)) { 4 } else { 3 };
    }
    6 => {
    other = (source as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
