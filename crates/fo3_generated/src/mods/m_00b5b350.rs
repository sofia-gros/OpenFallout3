pub fn g00b5b350_m_FUN_00b5b350_0(env: &mut Env, this_: u32) -> u32 {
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
    let __t1: u32 = env.alloc(4);
    let __t2 = __t1;
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
