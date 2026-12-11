pub fn g00501c30_m_HasFlag_3(env: &mut Env, this_: u32, type_: u32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return ((((env.fix::<u8>(this_ + 78) as u8) & ((((1 as u32) << ((type_) as u32)) as u8) as u8)) as i32) != (0 as i32));
    __pc = 1;
    }
    3 => {
    __pc = if ((type_ as u32) <= (5 as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00501c30_m_GetParent_2(env: &mut Env, this_: u32, type_: u32) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return p;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    p = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((p != PTR_NULL) && (!g00501c30_m_HasFlag_3(env, this_, type_))) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>(this_ + 112);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00501c30_m_FUN_00501c30_1(env: &mut Env, this_: u32) -> u32 {
    let mut r: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    return g00501c30_m_FUN_00501c30_1(env, (env.fix::<u32>(this_ + 112) as u32));
    __pc = 1;
    }
    3 => {
    return g00501c30_m_FUN_00501c30_1(env, (0 as u32));
    __pc = 2;
    }
    4 => {
    __pc = if (!(((env.fix::<u16>(((this_ + 78) as u32)) as i32) & (32 as i32)) != 0)) { 3 } else { 2 };
    }
    5 => {
    __pc = if ((g00501c30_m_GetParent_2(env, this_, (5 as u32)) != PTR_NULL) && (env.fix::<u32>(this_ + 112) != PTR_NULL)) { 4 } else { 1 };
    }
    6 => {
    __pc = if (!(r != PTR_NULL)) { 5 } else { 1 };
    }
    7 => {
    r = env.fix::<u32>(this_ + 68);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00501c30_m_FUN_00501c30_0(env: &mut Env, this_: u32) -> u32 {
    let mut r: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    return g00501c30_m_FUN_00501c30_1(env, (env.fix::<u32>(this_ + 112) as u32));
    __pc = 1;
    }
    3 => {
    return g00501c30_m_FUN_00501c30_1(env, (0 as u32));
    __pc = 2;
    }
    4 => {
    __pc = if (!(((env.fix::<u16>(((this_ + 78) as u32)) as i32) & (32 as i32)) != 0)) { 3 } else { 2 };
    }
    5 => {
    __pc = if ((g00501c30_m_GetParent_2(env, this_, (5 as u32)) != PTR_NULL) && (env.fix::<u32>(this_ + 112) != PTR_NULL)) { 4 } else { 1 };
    }
    6 => {
    __pc = if (!(r != PTR_NULL)) { 5 } else { 1 };
    }
    7 => {
    r = env.fix::<u32>(this_ + 68);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
