pub fn g008bd570_fn_0(env: &mut Env, pThis: u32) -> u32 {
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return pThis;
    __pc = 0;
    }
    2 => {
    let __t1 = env.g::<i32>(1);
    env.set_fix::<i32>(pThis + 64, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.g::<f32>(0);
    env.set_fix::<f32>(pThis + 60, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.g::<i32>(8);
    env.set_fix::<i32>(pThis + 56, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.g::<i32>(7);
    env.set_fix::<i32>(pThis + 52, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.g::<i32>(6);
    env.set_fix::<i32>(pThis + 48, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = env.g::<i32>(5);
    env.set_fix::<i32>(pThis + 44, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = env.g::<i32>(4);
    env.set_fix::<i32>(pThis + 40, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = env.g::<i32>(3);
    env.set_fix::<i32>(pThis + 36, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = env.g::<i32>(2);
    env.set_fix::<i32>(pThis + 32, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = env.g::<f32>(0);
    env.set_fix::<f32>(pThis + 28, __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = env.g::<i32>(8);
    env.set_fix::<i32>(pThis + 24, __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = env.g::<i32>(7);
    env.set_fix::<i32>(pThis + 20, __t12);
    __pc = 12;
    }
    14 => {
    let __t13 = env.g::<i32>(6);
    env.set_fix::<i32>(pThis + 16, __t13);
    __pc = 13;
    }
    15 => {
    let __t14 = env.g::<i32>(5);
    env.set_fix::<i32>(pThis + 12, __t14);
    __pc = 14;
    }
    16 => {
    let __t15 = env.g::<i32>(4);
    env.set_fix::<i32>(pThis + 8, __t15);
    __pc = 15;
    }
    17 => {
    let __t16 = env.g::<i32>(3);
    env.set_fix::<i32>(pThis + 4, __t16);
    __pc = 16;
    }
    18 => {
    let __t17 = env.g::<i32>(2);
    env.set_fix::<i32>(pThis + 0, __t17);
    __pc = 17;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
