pub fn g005011a0_m_HasParentFlag_1(env: &mut Env, this_: u32, type_: u32) -> bool {
    let mut bit: u8 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return ((((env.fix::<u8>(this_ + 78) as u8) & (bit as u8)) as i32) != (0 as i32));
    __pc = 1;
    }
    3 => {
    bit = (((1 as u32) << ((type_) as u32)) as u8);
    __pc = 2;
    }
    4 => {
    __pc = if ((type_ as u32) <= (5 as u32)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g005011a0_m_FUN_005011a0_0(env: &mut Env, this_: u32, type_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g005011a0_m_HasParentFlag_1(env, this_, type_);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
