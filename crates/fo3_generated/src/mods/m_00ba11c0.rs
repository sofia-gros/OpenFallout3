pub fn g00ba11c0_m_FUN_00ba11c0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 16;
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
    env.set_fix::<i32>(this_ + 56, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 52, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 48, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 44, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 40, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = 0;
    env.set_fix::<i32>(this_ + 36, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = 0;
    env.set_fix::<i32>(this_ + 32, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = 0;
    env.set_fix::<i32>(this_ + 28, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = 0;
    env.set_fix::<i32>(this_ + 24, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = 0;
    env.set_fix::<i32>(this_ + 20, __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = 0;
    env.set_fix::<i32>(this_ + 16, __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = (0 as u16);
    env.set_fix::<u16>(this_ + 12, __t12);
    __pc = 12;
    }
    14 => {
    let __t13 = (-1);
    env.set_fix::<i32>(this_ + 8, __t13);
    __pc = 13;
    }
    15 => {
    let __t14 = false;
    env.set_fix::<bool>(this_ + 0, __t14);
    __pc = 14;
    }
    16 => {
    let __t15 = ((-(1.0f32 as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t15);
    __pc = 15;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
