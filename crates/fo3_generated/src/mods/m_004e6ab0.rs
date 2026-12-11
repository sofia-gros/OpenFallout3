pub fn g004e6ab0_m_FUN_004e6ab0_0(env: &mut Env, this_: u32) -> bool {
    let mut result: bool = false;
    let mut node: u32 = 0;
    let mut bit: u8 = 0;
    let mut __pc: u32 = 7;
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
    let __t1 = true;
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (((bit as i32) & (1 as i32)) != 0) { 2 } else { 1 };
    }
    4 => {
    bit = (((env.fix::<u32>(node + 8) as u32) >> ((15) as u32)) as u8);
    __pc = 3;
    }
    5 => {
    __pc = if (node != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    node = env.fix::<u32>(this_ + 28);
    __pc = 5;
    }
    7 => {
    result = false;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return false;
}
