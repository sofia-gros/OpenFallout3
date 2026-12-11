pub fn g005aadc0_m_FUN_005aadc0_0(env: &mut Env, this_: u32) -> u32 {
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
    let __t1 = (0 as u8);
    env.set_fix::<u8>(((this_ as u32) + ((5 as u32) * 1)), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (1 as u8);
    env.set_fix::<u8>(((this_ as u32) + ((4 as u32) * 1)), __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 14674568;
    env.set_fix::<i32>((this_ as u32), __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
