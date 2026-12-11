pub fn g006191f0_m_FUN_0061e240_1(env: &mut Env, this_: u32, idx: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>((this_ + 276) + ((idx as u32) * 4));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g006191f0_fn_0(env: &mut Env) -> u32 {
    let mut state: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (g006191f0_m_FUN_0061e240_1(env, (state as u32), 0) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((state != PTR_NULL) && (env.fix::<u8>(state + 0) != 0)) { 2 } else { 1 };
    }
    4 => {
    state = env.gptr(1);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
