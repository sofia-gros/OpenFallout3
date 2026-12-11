pub fn g00a84c90_m_ResetFields_0(env: &mut Env, this_: u32) -> u32 {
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
    let __t1 = (0 as i16);
    env.set_fix::<i16>(this_ + 72, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 68, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
