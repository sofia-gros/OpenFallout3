pub fn g00a30be0_m_FUN_00a30be0_0(env: &mut Env, this_: u32, param_1: u32, param_2: u32) -> () {
    let mut f: f32 = 0.0;
    let mut __pc: u32 = 22;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(this_ + 316);
    env.set_fix::<f32>((param_2 + ((7 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(this_ + 312);
    env.set_fix::<f32>((param_2 + ((6 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(this_ + 308);
    env.set_fix::<f32>((param_2 + ((5 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(this_ + 304);
    env.set_fix::<f32>((param_2 + ((4 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    let __t5 = (env.x87_add(env.x87_mul((f as f64), (env.fix::<f32>(param_2 + ((3 as u32) * 4)) as f64)), (env.fix::<f32>(this_ + 172) as f64)) as f32);
    env.set_fix::<f32>((param_2 + ((7 as u32) * 4)), __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = (env.x87_add(env.x87_mul((env.fix::<f32>(param_2 + ((2 as u32) * 4)) as f64), (f as f64)), (env.fix::<f32>(this_ + 168) as f64)) as f32);
    env.set_fix::<f32>((param_2 + ((6 as u32) * 4)), __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = (env.x87_add(env.x87_mul((env.fix::<f32>(param_2 + ((1 as u32) * 4)) as f64), (f as f64)), (env.fix::<f32>(this_ + 164) as f64)) as f32);
    env.set_fix::<f32>((param_2 + ((5 as u32) * 4)), __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = (env.x87_add((env.fix::<f32>(this_ + 160) as f64), env.x87_mul((f as f64), (env.fix::<f32>(param_2 + ((0 as u32) * 4)) as f64))) as f32);
    env.set_fix::<f32>((param_2 + ((4 as u32) * 4)), __t8);
    __pc = 8;
    }
    10 => {
    f = env.fix::<f32>(((param_1 + ((3 as u32) * 4)) as u32));
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<i32>(this_ + 4) as i32) == (1 as i32)) { 10 } else { 4 };
    }
    12 => {
    return;
    __pc = 11;
    }
    13 => {
    let __t9 = env.fix::<f32>(this_ + 44);
    env.set_fix::<f32>((param_2 + ((7 as u32) * 4)), __t9);
    __pc = 12;
    }
    14 => {
    let __t10 = env.fix::<f32>(this_ + 40);
    env.set_fix::<f32>((param_2 + ((6 as u32) * 4)), __t10);
    __pc = 13;
    }
    15 => {
    let __t11 = env.fix::<f32>(this_ + 36);
    env.set_fix::<f32>((param_2 + ((5 as u32) * 4)), __t11);
    __pc = 14;
    }
    16 => {
    let __t12 = env.fix::<f32>(this_ + 32);
    env.set_fix::<f32>((param_2 + ((4 as u32) * 4)), __t12);
    __pc = 15;
    }
    17 => {
    __pc = if ((env.fix::<i32>(this_ + 0) as i32) == (1 as i32)) { 16 } else { 11 };
    }
    18 => {
    let __t13 = env.fix::<f32>(((param_1 + ((3 as u32) * 4)) as u32));
    env.set_fix::<f32>((param_2 + ((3 as u32) * 4)), __t13);
    __pc = 17;
    }
    19 => {
    let __t14 = env.fix::<f32>(((param_1 + ((2 as u32) * 4)) as u32));
    env.set_fix::<f32>((param_2 + ((2 as u32) * 4)), __t14);
    __pc = 18;
    }
    20 => {
    let __t15 = env.fix::<f32>(((param_1 + ((1 as u32) * 4)) as u32));
    env.set_fix::<f32>((param_2 + ((1 as u32) * 4)), __t15);
    __pc = 19;
    }
    21 => {
    let __t16 = env.fix::<f32>(((param_1 + ((0 as u32) * 4)) as u32));
    env.set_fix::<f32>((param_2 + ((0 as u32) * 4)), __t16);
    __pc = 20;
    }
    22 => {
    let __t17 = env.fix::<f32>(((param_1 + ((3 as u32) * 4)) as u32));
    env.set_fix::<f32>((param_2 + ((8 as u32) * 4)), __t17);
    __pc = 21;
    }
    _ => { break; }
    }
    }
}
