pub fn g0097a020_m_FUN_0097a020_0(env: &mut Env, this_: u32, v: u8) -> u32 {
    let mut __pc: u32 = 10;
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
    env.set_fix::<i32>(this_ + 40, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 36, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 32, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (0 as u8);
    env.set_fix::<u8>(this_ + 29, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = v;
    env.set_fix::<u8>(this_ + 28, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = 0;
    env.set_fix::<i32>(this_ + 16, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = 0;
    env.set_fix::<i32>(this_ + 8, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = (env.obj_base(9, 1) as u32);
    env.set_fix::<u32>(this_ + 0, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = (1 as u16);
    env.set_fix::<u16>(this_ + 6, __t9);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
