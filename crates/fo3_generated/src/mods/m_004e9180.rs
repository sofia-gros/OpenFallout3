pub fn g004e9180_m_FUN_004e9180_0(env: &mut Env, this_: u32) -> bool {
    let mut result: bool = false;
    let mut __pc: u32 = 4;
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
    __pc = if (((env.fix::<u8>(env.fix::<u32>(this_ + 28) + 4) as i32) == (28 as i32)) && (((env.fix::<u32>(this_ + 8) as u32) & (256 as u32)) != 0)) { 2 } else { 1 };
    }
    4 => {
    result = false;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
