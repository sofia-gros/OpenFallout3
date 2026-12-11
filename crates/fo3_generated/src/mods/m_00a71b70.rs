pub fn g00a71b70_m_FUN_00a71b70_0(env: &mut Env, this_: u32, v: u8) -> u32 {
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
    let __t1 = v;
    env.set_fix::<u8>(this_ + 24, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
