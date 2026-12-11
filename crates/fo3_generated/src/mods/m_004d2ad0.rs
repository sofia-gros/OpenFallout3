pub fn g004d2ad0_m_FUN_004d2ad0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (30 as i8);
    env.set_fix::<i8>(this_ + 31, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (30 as i8);
    env.set_fix::<i8>(this_ + 30, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (30 as i8);
    env.set_fix::<i8>(this_ + 29, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (2 as i8);
    env.set_fix::<i8>(this_ + 28, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 24, __t5);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
