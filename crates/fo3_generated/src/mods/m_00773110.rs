pub fn g00773110_m_FUN_00773110_0(env: &mut Env, this_: u32) -> i32 {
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
    let __t1 = env.fix::<i32>(env.fix::<u32>(env.fix::<u32>(this_ + 1424) + 0) + 8);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u32>(this_ + 1424) != PTR_NULL) && (env.fix::<u32>(env.fix::<u32>(this_ + 1424) + 0) != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    result = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
