pub fn g00615f80_m_FUN_00615f80_2(env: &mut Env, this_: u32, p: u32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if (((g00615f80_m_FUN_00615fe0_1(env, env.fix::<u32>(this_ + 32), (p as i32)) && g00615f80_m_FUN_00615fe0_1(env, env.fix::<u32>(this_ + 36), (p as i32))) && g00615f80_m_FUN_00615fe0_1(env, env.fix::<u32>(this_ + 40), (p as i32))) && g00615f80_m_FUN_00615fe0_1(env, env.fix::<u32>(this_ + 44), (p as i32))) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(this_ + 4) as i32) == (env.fix::<i32>(env.fix::<u32>(this_ + 0) + 28) as i32)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00615f80_m_FUN_00615fe0_1(env: &mut Env, this_: u32, value: i32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00615f80_m_FUN_00615f80_2(env, this_, (value as u32));
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u32>(this_ + 16) != PTR_NULL) && (env.fix::<i8>(env.fix::<u32>(this_ + 16) + 40) != 0)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u32>(this_ + 16) != PTR_NULL) && (env.fix::<i8>(env.fix::<u32>(this_ + 16) + 41) != 0)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00615f80_m_FUN_00615f80_0(env: &mut Env, this_: u32, p: u32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if (((g00615f80_m_FUN_00615fe0_1(env, env.fix::<u32>(this_ + 32), (p as i32)) && g00615f80_m_FUN_00615fe0_1(env, env.fix::<u32>(this_ + 36), (p as i32))) && g00615f80_m_FUN_00615fe0_1(env, env.fix::<u32>(this_ + 40), (p as i32))) && g00615f80_m_FUN_00615fe0_1(env, env.fix::<u32>(this_ + 44), (p as i32))) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(this_ + 4) as i32) == (env.fix::<i32>(env.fix::<u32>(this_ + 0) + 28) as i32)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}
