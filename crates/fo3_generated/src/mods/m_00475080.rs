pub fn g00475080_m_FUN_00475080_0(env: &mut Env, this_: u32, other: u32) -> u32 {
    let mut __pc: u32 = 3;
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
    let __t1 = env.fix::<i16>(other + 2);
    env.set_fix::<i16>(this_ + 2, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i16>(other + 0);
    env.set_fix::<i16>(this_ + 0, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
