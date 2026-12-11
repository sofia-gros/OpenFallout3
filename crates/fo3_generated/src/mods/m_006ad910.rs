pub fn g006ad910_m_ReadFlags_1(env: &mut Env, this_: u32) -> u32 {
    let mut record: u32 = 0;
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
    return env.fix::<u32>(record + 28);
    __pc = 1;
    }
    3 => {
    __pc = if (record != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    record = (if (env.fix::<u32>(this_ + 8) != PTR_NULL) { (env.fix::<u32>(this_ + 8) + 16) } else { (0 as u32) });
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g006ad910_m_FUN_006ad910_0(env: &mut Env, this_: u32) -> u32 {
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
    return ((g006ad910_m_ReadFlags_1(env, env.fix::<u32>(this_ + 36)) as u32) >> ((16) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 36) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
