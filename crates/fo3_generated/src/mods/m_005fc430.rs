pub fn g005fc430_m_FUN_005fc430_0(env: &mut Env, this_: u32, other: u32) -> u32 {
    let mut __pc: u32 = 12;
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
    let __t1 = env.fix::<i8>(other + 38);
    env.set_fix::<i8>(this_ + 38, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i16>(other + 36);
    env.set_fix::<i16>(this_ + 36, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<i32>(other + 32);
    env.set_fix::<i32>(this_ + 32, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<i32>(other + 28);
    env.set_fix::<i32>(this_ + 28, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<i32>(other + 24);
    env.set_fix::<i32>(this_ + 24, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = env.fix::<i32>(other + 20);
    env.set_fix::<i32>(this_ + 20, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = env.fix::<i32>(other + 16);
    env.set_fix::<i32>(this_ + 16, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = env.fix::<i32>(other + 12);
    env.set_fix::<i32>(this_ + 12, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = env.fix::<i32>(other + 8);
    env.set_fix::<i32>(this_ + 8, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = env.fix::<i32>(other + 4);
    env.set_fix::<i32>(this_ + 4, __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = (env.obj_base(1, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t11);
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
