pub fn g00749c90_m_FUN_00749c90_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 20, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 7;
    env.set_fix::<i32>(this_ + 16, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (-1);
    env.set_fix::<i32>(this_ + 24, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 as i8);
    env.set_fix::<i8>(this_ + 9, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (0 as i8);
    env.set_fix::<i8>(this_ + 8, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (0 as u32);
    env.set_fix::<u32>(this_ + 0, __t8);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
