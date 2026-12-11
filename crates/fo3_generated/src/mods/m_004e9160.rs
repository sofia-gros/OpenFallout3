pub fn g004e9160_m_FUN_004e9160_0(env: &mut Env, this_: u32) -> i32 {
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
    let __t1 = ((((env.fix::<i32>(env.fix::<u32>(this_ + 92) + 4) as i32) > (0 as i32))) as i32);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 92) != PTR_NULL) { 2 } else { 1 };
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
