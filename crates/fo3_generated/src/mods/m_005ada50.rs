pub fn g005ada50_m_FUN_005ada50_0(env: &mut Env, this_: u32) -> i32 {
    let mut result: i32 = 0;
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
    let __t1 = 13;
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<u8>(this_ + 0) as i32) <= (1 as i32)) || ((env.fix::<u8>(this_ + 0) as i32) == (2 as i32))) { 2 } else { 1 };
    }
    4 => {
    result = 9;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
