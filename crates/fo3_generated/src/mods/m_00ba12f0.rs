pub fn g00ba12f0_m_FUN_00ba12f0_0(env: &mut Env, this_: u32) -> i32 {
    let mut p: u32 = 0;
    let mut result: i32 = 0;
    let mut __pc: u32 = 5;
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
    let __t1 = env.fix::<i32>(p);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    result = 0;
    __pc = 3;
    }
    5 => {
    p = env.fix::<u32>(this_ + 52);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
