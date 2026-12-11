pub fn g004706e0_m_FUN_004706e0_0(env: &mut Env, this_: u32) -> i32 {
    let mut block: u32 = 0;
    let mut __pc: u32 = 5;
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
    return env.fix::<i32>(env.fix::<u32>(block + 0) + 8);
    __pc = 1;
    }
    3 => {
    __pc = if ((block != PTR_NULL) && (env.fix::<u32>(block + 0) != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    block = (env.fix::<u32>(this_ + 8) + 16);
    __pc = 3;
    }
    5 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<u32>(this_ + 8) != PTR_NULL)) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
