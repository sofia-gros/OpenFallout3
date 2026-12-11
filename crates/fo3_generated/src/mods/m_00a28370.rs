pub fn g00a28370_m_FUN_00a28370_0(env: &mut Env, this_: u32) -> u32 {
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
    let __t1 = (131072 as u32);
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (15226724 as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (1 as u16);
    env.set_fix::<u16>(this_ + 6, __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
