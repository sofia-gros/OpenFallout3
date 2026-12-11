pub fn g00424020_m_FUN_00424020_0(env: &mut Env, this_: u32, d: u32, b: u32) -> u32 {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return d;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(b + ((5 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 28) as f64)), env.x87_mul((env.fix::<f32>(this_ + 24) as f64), (env.fix::<f32>(b + ((2 as u32) * 4)) as f64))), env.x87_mul((env.fix::<f32>(b + ((8 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 32) as f64))) as f32);
    env.set_fix::<f32>((d + ((8 as u32) * 4)), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(b + ((2 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 12) as f64)), env.x87_mul((env.fix::<f32>(b + ((5 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 16) as f64))), env.x87_mul((env.fix::<f32>(b + ((8 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 20) as f64))) as f32);
    env.set_fix::<f32>((d + ((5 as u32) * 4)), __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(b + ((2 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(b + ((5 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(b + ((8 as u32) * 4)) as f64))) as f32);
    env.set_fix::<f32>((d + ((2 as u32) * 4)), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(b + ((1 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 24) as f64)), env.x87_mul((env.fix::<f32>(this_ + 28) as f64), (env.fix::<f32>(b + ((4 as u32) * 4)) as f64))), env.x87_mul((env.fix::<f32>(b + ((7 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 32) as f64))) as f32);
    env.set_fix::<f32>((d + ((7 as u32) * 4)), __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(b + ((1 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 12) as f64)), env.x87_mul((env.fix::<f32>(b + ((4 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 16) as f64))), env.x87_mul((env.fix::<f32>(b + ((7 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 20) as f64))) as f32);
    env.set_fix::<f32>((d + ((4 as u32) * 4)), __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(b + ((1 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(b + ((4 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(b + ((7 as u32) * 4)) as f64))) as f32);
    env.set_fix::<f32>((d + ((1 as u32) * 4)), __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 24) as f64), (env.fix::<f32>(b + ((0 as u32) * 4)) as f64)), env.x87_mul((env.fix::<f32>(this_ + 28) as f64), (env.fix::<f32>(b + ((3 as u32) * 4)) as f64))), env.x87_mul((env.fix::<f32>(b + ((6 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 32) as f64))) as f32);
    env.set_fix::<f32>((d + ((6 as u32) * 4)), __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 12) as f64), (env.fix::<f32>(b + ((0 as u32) * 4)) as f64)), env.x87_mul((env.fix::<f32>(this_ + 16) as f64), (env.fix::<f32>(b + ((3 as u32) * 4)) as f64))), env.x87_mul((env.fix::<f32>(b + ((6 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 20) as f64))) as f32);
    env.set_fix::<f32>((d + ((3 as u32) * 4)), __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(b + ((0 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(b + ((3 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(b + ((6 as u32) * 4)) as f64), (env.fix::<f32>(this_ + 8) as f64))) as f32);
    env.set_fix::<f32>((d + ((0 as u32) * 4)), __t9);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
