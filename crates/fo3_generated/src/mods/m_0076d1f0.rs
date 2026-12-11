pub fn g0076d1f0_m_FUN_0076d1f0_0(env: &mut Env, this_: u32, out: u32) -> i8 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i8>(this_ + 2468);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i8>(this_ + 2469);
    env.set_fix::<i8>(out, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (out != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
