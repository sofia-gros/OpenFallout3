pub fn g00bae300_m_FUN_00bae300_0(env: &mut Env, this_: u32, a: f32, b: f32, c: f32) -> f32 {
    let mut i: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<f32>(this_ + 0);
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(((this_ + 48) as u32), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(((this_ + 52) as u32), __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_sub(env.x87_add(env.x87_mul((y as f64), (env.g::<f32>(78) as f64)), (c as f64)), env.x87_mul((i as f64), (env.g::<f32>(78) as f64))) as f32);
    env.set_fix::<f32>((this_ + 0), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (((((8.0f64 as f64) * (b as f64)) as f64) * (env.fix::<f32>(this_ + 28) as f64)) as f32);
    y = __t4;
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    let __t5 = (((((a as f64) * (env.g::<f64>(77) as f64)) as f64) * (env.fix::<f32>(this_ + 24) as f64)) as f32);
    env.set_fix::<f32>(this_ + 36, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = i;
    env.set_fix::<f32>(this_ + 32, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = (((((a as f64) * (8.0f64 as f64)) as f64) * (env.fix::<f32>(this_ + 28) as f64)) as f32);
    i = __t7;
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    let __t8 = a;
    env.set_fix::<f32>(this_ + 4, __t8);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
