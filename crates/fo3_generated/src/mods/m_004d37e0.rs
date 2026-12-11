pub fn g004d37e0_m_FUN_004d37e0_0(env: &mut Env, this_: u32, value: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u32>(env.fix::<u32>(this_ + 68) + 40, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((((env.fix::<u32>(this_ + 36) as u32) & (1 as u32)) != 0) && (env.fix::<u32>(this_ + 68) != PTR_NULL)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
