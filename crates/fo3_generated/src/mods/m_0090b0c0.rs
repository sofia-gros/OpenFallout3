pub fn g0090b0c0_m_FUN_0090b0c0_State_1(env: &mut Env, this_: u32, v: u8) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<u8>(this_ + 0, v);
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g0090b0c0_fn_0(env: &mut Env, owner: u32) -> u32 {
    let mut island: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return { let __ctor_tmp_2: u32 = env.alloc(1); g0090b0c0_m_FUN_0090b0c0_State_1(env, __ctor_tmp_2, (((((env.fix::<u8>(island + 38) as i32) >> ((2) as u32)) as i32) & (3 as i32)) as u8)); __ctor_tmp_2 };
    __pc = 0;
    }
    2 => {
    return { let __ctor_tmp_3: u32 = env.alloc(1); g0090b0c0_m_FUN_0090b0c0_State_1(env, __ctor_tmp_3, (0 as u8)); __ctor_tmp_3 };
    __pc = 1;
    }
    3 => {
    __pc = if (!(island != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    island = env.fix::<u32>(owner + 184);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
