pub fn g005ab260_m_FUN_005ab260_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (6 as u16);
    env.set_fix::<u16>(this_ + 22, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as u16);
    env.set_fix::<u16>(this_ + 20, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (1 as u16);
    env.set_fix::<u16>(this_ + 18, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 != 0);
    env.set_fix::<bool>(this_ + 17, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 != 0);
    env.set_fix::<bool>(this_ + 16, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (1 != 0);
    env.set_fix::<bool>(this_ + 15, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (1 != 0);
    env.set_fix::<bool>(this_ + 14, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (0 != 0);
    env.set_fix::<bool>(this_ + 13, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (0 != 0);
    env.set_fix::<bool>(this_ + 12, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = 0;
    env.set_fix::<i32>(this_ + 32, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = 0;
    env.set_fix::<i32>(this_ + 8, __t11);
    __pc = 10;
    }
    12 => {
    env.set_fix::<f32>(this_ + 24, 1.0f32);
    env.set_fix::<f32>(this_ + 28, 2.0f32);
    let __t12 = 0;
    env.set_fix::<i32>(this_ + 4, __t12);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
