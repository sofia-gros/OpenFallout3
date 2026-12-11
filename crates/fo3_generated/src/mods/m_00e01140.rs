pub fn g00e01140_m_ByteFlag_1(env: &mut Env, this_: u32, acValue: i8) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<i8>(this_ + 0, acValue);
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g00e01140_m_FUN_00e01140_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return { let __ctor_tmp_2: u32 = env.alloc(1); g00e01140_m_ByteFlag_1(env, __ctor_tmp_2, env.fix::<i8>(this_ + 108)); __ctor_tmp_2 };
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
