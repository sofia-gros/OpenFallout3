pub fn g00424eb0_m_GetFallback_1(env: &mut Env, this_: u32) -> u32 {
    let mut child: u32 = 0;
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
    return env.fix::<u32>(child + 20);
    __pc = 1;
    }
    3 => {
    __pc = if (child != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    child = env.fix::<u32>(this_ + 92);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00424eb0_m_FUN_00424eb0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00424eb0_m_GetFallback_1(env, this_);
    __pc = 0;
    }
    2 => {
    return env.gptr(124);
    __pc = 1;
    }
    3 => {
    __pc = if (this_ == env.gptr(123)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
