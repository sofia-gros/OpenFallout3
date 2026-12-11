pub fn g0041ce40_m_FUN_0041ce40_0(env: &mut Env, this_: u32, supplied: u32) -> u32 {
    let mut __pc: u32 = 5;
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
    let __t1 = supplied;
    env.set_fix::<u32>(this_ + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.obj_base(70, 4);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (42 as u8);
    env.set_fix::<u8>(this_ + 4, __t4);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
