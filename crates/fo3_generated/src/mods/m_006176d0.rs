pub fn g006176d0_m_FUN_006176d0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(this_ + 41, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as u8);
    env.set_fix::<u8>(this_ + 40, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 36, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 28, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 32, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.g::<i32>(76);
    env.set_fix::<i32>(this_ + 24, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.g::<i32>(75);
    env.set_fix::<i32>(this_ + 20, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.g::<i32>(74);
    env.set_fix::<i32>(this_ + 16, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = 0;
    env.set_fix::<i32>(this_ + 12, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = 0;
    env.set_fix::<i32>(this_ + 8, __t10);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
