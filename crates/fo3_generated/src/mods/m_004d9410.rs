pub fn g004d9410_m_FUN_004d9410_0(env: &mut Env, this_: u32) -> i32 {
    let mut current: u32 = 0;
    let mut middle: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(env.fix::<u32>(middle + 160) + 16);
    __pc = 1;
    }
    3 => {
    __pc = if (middle != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    middle = env.fix::<u32>(current + 0);
    __pc = 3;
    }
    5 => {
    __pc = if (current != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    current = env.fix::<u32>(this_ + 196);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
