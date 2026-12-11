pub fn g0099d830_m_FUN_0099d830_0(env: &mut Env, this_: u32, s: f32, v: u32) -> () {
    let t: u32 = env.alloc(16);
    let mut x: f32 = 0.0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 220) as f64), env.x87_mul((x as f64), (env.fix::<f32>(t + 12) as f64))) as f32);
    env.set_fix::<f32>(this_ + 220, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(this_ + 216) as f64), env.x87_mul((x as f64), (env.fix::<f32>(t + 8) as f64))) as f32);
    env.set_fix::<f32>(this_ + 216, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(this_ + 212) as f64), env.x87_mul((x as f64), (env.fix::<f32>(t + 4) as f64))) as f32);
    env.set_fix::<f32>(this_ + 212, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>(this_ + 208) as f64), env.x87_mul((x as f64), (env.fix::<f32>(t + 0) as f64))) as f32);
    env.set_fix::<f32>(this_ + 208, __t4);
    __pc = 3;
    }
    5 => {
    x = env.fix::<f32>(this_ + 204);
    __pc = 4;
    }
    6 => {
    let __t5 = (env.x87_mul((s as f64), (env.fix::<f32>(v + ((3 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(t + 12, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = (env.x87_mul((s as f64), (env.fix::<f32>(v + ((2 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(t + 8, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = (env.x87_mul((s as f64), (env.fix::<f32>(v + ((1 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(t + 4, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = (env.x87_mul((s as f64), (env.fix::<f32>(v + ((0 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(t + 0, __t8);
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
