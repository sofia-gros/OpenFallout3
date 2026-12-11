pub fn g006bb690_m_Get_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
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
    return env.fix::<u32>(env.fix::<u32>(this_ + 76) + 24);
    __pc = 1;
    }
    3 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<u32>(this_ + 76) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g006bb690_m_FUN_006bb690_0(env: &mut Env, this_: u32) -> u32 {
    let mut data: u32 = 0;
    let mut __pc: u32 = 5;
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
    return env.fix::<u32>(data + 12);
    __pc = 1;
    }
    3 => {
    __pc = if (data != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    data = g006bb690_m_Get_1(env, this_);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
