pub fn g00ba1230_m_FUN_00ba1230_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 8;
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
    env.set_fix::<i32>(this_ + 24, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 20, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 16, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 12, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 8, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = 0;
    env.set_fix::<i32>(this_ + 4, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = 0;
    env.set_fix::<i32>(this_ + 0, __t7);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
