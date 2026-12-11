pub fn g00deef90_m_S_00deef90_hkBool_1(env: &mut Env, this_: u32, b: bool) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((b) as i8);
    env.set_fix::<i8>(this_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00deef90_m_FUN_00deef90_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return { let __ctor_tmp_2: u32 = env.alloc(1); g00deef90_m_S_00deef90_hkBool_1(env, __ctor_tmp_2, (((env.fix::<f32>(this_ + 112) as f64) > (0.0f32 as f64)) && ((env.fix::<f32>(this_ + 116) as f64) > (0.0f32 as f64)))); __ctor_tmp_2 };
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
