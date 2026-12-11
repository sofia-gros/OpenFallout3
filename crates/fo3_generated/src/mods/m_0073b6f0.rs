pub fn g0073b6f0_m_Slot_1(env: &mut Env, this_: u32, s: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<u32>(this_ + 0, env.fix::<u32>(s + 0));
    env.set_fix::<bool>(this_ + 4, env.fix::<bool>(s + 4));
    env.set_fix::<u32>(this_ + 8, env.fix::<u32>(s + 8));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g0073b6f0_m_FUN_0073b6f0_0(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return { let __ctor_tmp_2: u32 = env.alloc(12); g0073b6f0_m_Slot_1(env, __ctor_tmp_2, ((this_ + 780) + ((index as u32) * 12))); __ctor_tmp_2 };
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
