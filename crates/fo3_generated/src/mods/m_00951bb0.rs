pub fn g00951bb0_m_FUN_00951bb0_0(env: &mut Env, this_: u32) -> () {
    let mut z: f32 = 0.0;
    let mut one: f32 = 0.0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = z;
    env.set_fix::<f32>(this_ + 76, __t1);
    let __t2 = __t1;
    env.set_fix::<f32>(this_ + 72, __t2);
    let __t3 = __t2;
    env.set_fix::<f32>(this_ + 68, __t3);
    let __t4 = __t3;
    env.set_fix::<f32>(this_ + 64, __t4);
    __pc = 0;
    }
    2 => {
    let __t5 = one;
    env.set_fix::<f32>(this_ + 16, __t5);
    let __t6 = __t5;
    env.set_fix::<f32>(this_ + 36, __t6);
    let __t7 = __t6;
    env.set_fix::<f32>(this_ + 56, __t7);
    __pc = 1;
    }
    3 => {
    one = 1.0f32;
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    let __t8 = z;
    env.set_fix::<f32>(this_ + 16, __t8);
    let __t9 = __t8;
    env.set_fix::<f32>(this_ + 20, __t9);
    let __t10 = __t9;
    env.set_fix::<f32>(this_ + 24, __t10);
    let __t11 = __t10;
    env.set_fix::<f32>(this_ + 28, __t11);
    let __t12 = __t11;
    env.set_fix::<f32>(this_ + 32, __t12);
    let __t13 = __t12;
    env.set_fix::<f32>(this_ + 36, __t13);
    let __t14 = __t13;
    env.set_fix::<f32>(this_ + 40, __t14);
    let __t15 = __t14;
    env.set_fix::<f32>(this_ + 44, __t15);
    let __t16 = __t15;
    env.set_fix::<f32>(this_ + 48, __t16);
    let __t17 = __t16;
    env.set_fix::<f32>(this_ + 52, __t17);
    let __t18 = __t17;
    env.set_fix::<f32>(this_ + 56, __t18);
    let __t19 = __t18;
    env.set_fix::<f32>(this_ + 60, __t19);
    __pc = 4;
    }
    6 => {
    z = 0.0f32;
    __pc = 5;
    }
    7 => {
    let __t20 = 0;
    env.set_fix::<i32>(this_ + 8, __t20);
    __pc = 6;
    }
    8 => {
    let __t21 = env.g::<f32>(6);
    env.set_fix::<f32>(this_ + 4, __t21);
    __pc = 7;
    }
    9 => {
    let __t22 = 0;
    env.set_fix::<i32>(this_ + 0, __t22);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
