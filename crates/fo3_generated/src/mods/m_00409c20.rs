pub fn g00409c20_m_FUN_00409c20_0(env: &mut Env, this_: u32) -> u32 {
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
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>(this_ + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (-1);
    env.set_fix::<i32>(this_ + 0, __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
