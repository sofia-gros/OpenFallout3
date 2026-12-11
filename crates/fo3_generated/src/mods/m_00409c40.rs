pub fn g00409c40_m_FUN_00409c40_0(env: &mut Env, this_: u32, s: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = true;
    env.set_fix::<bool>(this_ + 229, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = true;
    env.set_fix::<bool>(this_ + 228, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<i32>(s + 8);
    env.set_fix::<i32>(this_ + 16, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>(s + 4);
    env.set_fix::<i32>(this_ + 12, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<i32>(s + 0);
    env.set_fix::<i32>(this_ + 8, __t5);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
