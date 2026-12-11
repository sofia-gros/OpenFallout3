pub fn g00ec1570_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = false;
    env.set_fix::<bool>(p + 36, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(p + 32, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0.0f32;
    env.set_fix::<f32>(p + 28, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(p + 24, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 1.0f32;
    env.set_fix::<f32>(p + 20, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = 0;
    env.set_fix::<i32>(p + 16, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0;
    env.set_fix::<i32>(p + 12, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = 0;
    env.set_fix::<i32>(p + 8, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = 0;
    env.set_fix::<i32>(p + 4, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = 0;
    env.set_fix::<i32>(p + 0, __t10);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
