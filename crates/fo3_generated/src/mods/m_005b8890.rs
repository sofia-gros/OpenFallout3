pub fn g005b8890_m_Blocked_1(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u32>(this_ + 8) as u32) >> ((4) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g005b8890_m_FUN_005b8890_0(env: &mut Env, this_: u32, output: u32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u32>(this_ + 84) != 0);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(this_ + 84);
    env.set_fix::<u32>(output, __t1);
    __pc = 1;
    }
    3 => {
    return false;
    __pc = 2;
    }
    4 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(output, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if g005b8890_m_Blocked_1(env, this_) { 4 } else { 2 };
    }
    _ => { break; }
    }
    }
    return false;
}
