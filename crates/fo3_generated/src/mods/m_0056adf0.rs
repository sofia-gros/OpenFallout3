pub fn g0056adf0_m_FUN_0056adf0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 4;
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
    let __t1 = env.obj_base(33, 4);
    env.set_fix::<u32>(this_ + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.obj_base(53, 4);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.obj_base(34, 4);
    env.set_fix::<u32>(this_ + 4, __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
