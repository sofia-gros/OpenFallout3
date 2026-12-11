pub fn g00a62670_m_FUN_00a62670_0(env: &mut Env, this_: u32) -> i32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (result as i32);
    __pc = 0;
    }
    2 => {
    let __t1 = ((result as u32) * ((env.fix::<i32>(env.fix::<u32>(this_ + 36) + 12) as u32) as u32));
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = ((result as u32) * ((env.fix::<i32>(env.fix::<u32>(this_ + 36) + 16) as u32) as u32));
    result = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = ((result as u32) >> ((3) as u32));
    result = __t3;
    __pc = 3;
    }
    5 => {
    let __t4 = ((env.fix::<i8>(env.fix::<u32>(this_ + 36) + 21) as u8) as u32);
    result = __t4;
    __pc = 4;
    }
    6 => {
    __pc = if (env.fix::<u32>(this_ + 36) != 0) { 5 } else { 1 };
    }
    7 => {
    result = (0 as u32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
