pub fn g005b0020_m_FUN_005b0020_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t1);
    let __t2 = __t1;
    env.set_fix::<f32>(this_ + 8, __t2);
    let __t3 = __t2;
    env.set_fix::<f32>(this_ + 4, __t3);
    let __t4 = __t3;
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
