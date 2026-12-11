pub fn g006a1080_m_FUN_006a1080_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(this_ + 68);
    env.set_fix::<i32>(out + 68, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(this_ + 24);
    env.set_fix::<i32>(out + 24, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<i32>(this_ + 60);
    env.set_fix::<i32>(out + 60, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>(this_ + 44);
    env.set_fix::<i32>(out + 44, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<i32>(this_ + 40);
    env.set_fix::<i32>(out + 40, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<i32>(this_ + 36);
    env.set_fix::<i32>(out + 36, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(this_ + 32);
    env.set_fix::<f32>(out + 32, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(this_ + 28);
    env.set_fix::<f32>(out + 28, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<u8>(this_ + 20);
    env.set_fix::<u8>(out + 20, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<u8>(this_ + 19);
    env.set_fix::<u8>(out + 19, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<u8>(this_ + 18);
    env.set_fix::<u8>(out + 18, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<u8>(this_ + 17);
    env.set_fix::<u8>(out + 17, __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = env.fix::<u8>(this_ + 16);
    env.set_fix::<u8>(out + 16, __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = env.fix::<i32>(this_ + 12);
    env.set_fix::<i32>(out + 12, __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = env.fix::<i32>(this_ + 8);
    env.set_fix::<i32>(out + 8, __t15);
    __pc = 14;
    }
    16 => {
    let __t16 = env.fix::<f32>(this_ + 4);
    env.set_fix::<f32>(out + 4, __t16);
    __pc = 15;
    }
    _ => { break; }
    }
    }
}
