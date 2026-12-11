pub fn g005ad5f0_m_FUN_005ad5f0_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u32>(this_ + 4) as u32) != (env.fix::<u32>(other + 4) as u32)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(this_ + 3) as u8) != (env.fix::<u8>(other + 3) as u8)) { 4 } else { 3 };
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<u8>(this_ + 2) as u8) != (env.fix::<u8>(other + 2) as u8)) { 6 } else { 5 };
    }
    8 => {
    return true;
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<u8>(this_ + 0) as u8) != (env.fix::<u8>(other + 0) as u8)) { 8 } else { 7 };
    }
    10 => {
    return true;
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<u8>(this_ + 1) as u8) != (env.fix::<u8>(other + 1) as u8)) { 10 } else { 9 };
    }
    12 => {
    return true;
    __pc = 11;
    }
    13 => {
    __pc = if (!(other != PTR_NULL)) { 12 } else { 11 };
    }
    _ => { break; }
    }
    }
    return false;
}
