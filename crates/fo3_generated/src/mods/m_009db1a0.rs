pub fn g009db1a0_m_FUN_009db1a0_0(env: &mut Env, this_: u32, angle: f32) -> () {
    let mut sn: f32 = 0.0;
    let c: u32 = env.alloc(16);
    let mut cs: f32 = 0.0;
    let v: u32 = env.alloc(16);
    let mut ry: f32 = 0.0;
    let mut rz: f32 = 0.0;
    let mut __pc: u32 = 25;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>((this_ + 288) + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = rz;
    env.set_fix::<f32>((this_ + 288) + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ry;
    env.set_fix::<f32>((this_ + 288) + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_sub(env.x87_mul((env.fix::<f32>(v + 4) as f64), (env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 8) as f64)), env.x87_mul((env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 4) as f64), (env.fix::<f32>(v + 8) as f64))) as f32);
    env.set_fix::<f32>((this_ + 288) + 0, __t4);
    __pc = 3;
    }
    5 => {
    rz = (env.x87_sub(env.x87_mul((env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 4) as f64), (env.fix::<f32>(v + 0) as f64)), env.x87_mul((env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 0) as f64), (env.fix::<f32>(v + 4) as f64))) as f32);
    __pc = 4;
    }
    6 => {
    ry = (env.x87_sub(env.x87_mul((env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 0) as f64), (env.fix::<f32>(v + 8) as f64)), env.x87_mul((env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 8) as f64), (env.fix::<f32>(v + 0) as f64))) as f32);
    __pc = 5;
    }
    7 => {
    let __t5 = env.fix::<f32>(v + 12);
    env.set_fix::<f32>((this_ + 256) + 12, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = env.fix::<f32>(v + 8);
    env.set_fix::<f32>((this_ + 256) + 8, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = env.fix::<f32>(v + 4);
    env.set_fix::<f32>((this_ + 256) + 4, __t7);
    __pc = 8;
    }
    10 => {
    let __t8 = env.fix::<f32>(v + 0);
    env.set_fix::<f32>((this_ + 256) + 0, __t8);
    __pc = 9;
    }
    11 => {
    let __t9 = (((env.fix::<f32>(v + 12) as f64) + (((sn as f64) * (env.g::<f64>(4) as f64)) as f64)) as f32);
    env.set_fix::<f32>(v + 12, __t9);
    __pc = 10;
    }
    12 => {
    let __t10 = (env.x87_add((env.fix::<f32>(v + 8) as f64), env.x87_mul((env.fix::<f32>(c + 8) as f64), (sn as f64))) as f32);
    env.set_fix::<f32>(v + 8, __t10);
    __pc = 11;
    }
    13 => {
    let __t11 = (env.x87_add((env.fix::<f32>(v + 4) as f64), env.x87_mul((env.fix::<f32>(c + 4) as f64), (sn as f64))) as f32);
    env.set_fix::<f32>(v + 4, __t11);
    __pc = 12;
    }
    14 => {
    let __t12 = (env.x87_add((env.fix::<f32>(v + 0) as f64), env.x87_mul((env.fix::<f32>(c + 0) as f64), (sn as f64))) as f32);
    env.set_fix::<f32>(v + 0, __t12);
    __pc = 13;
    }
    15 => {
    let __t13 = (env.x87_mul((env.fix::<f32>(((this_ + 320) + ((0 as u32) * 16)) + 12) as f64), (cs as f64)) as f32);
    env.set_fix::<f32>(v + 12, __t13);
    __pc = 14;
    }
    16 => {
    let __t14 = (env.x87_mul((env.fix::<f32>((((this_ + 320) + ((0 as u32) * 16)) + 8)) as f64), (cs as f64)) as f32);
    env.set_fix::<f32>(v + 8, __t14);
    __pc = 15;
    }
    17 => {
    let __t15 = (env.x87_mul((env.fix::<f32>(((this_ + 320) + ((0 as u32) * 16)) + 4) as f64), (cs as f64)) as f32);
    env.set_fix::<f32>(v + 4, __t15);
    __pc = 16;
    }
    18 => {
    let __t16 = (env.x87_mul((env.fix::<f32>((((this_ + 320) + ((0 as u32) * 16)) + 0)) as f64), (cs as f64)) as f32);
    env.set_fix::<f32>(v + 0, __t16);
    __pc = 17;
    }
    19 => {
    __pc = 18;
    }
    20 => {
    cs = ((env.x87_sub((1.0f32 as f64), env.x87_mul((sn as f64), (sn as f64))) as f32)).sqrt();
    __pc = 19;
    }
    21 => {
    let __t17 = (env.x87_sub(env.x87_mul((env.fix::<f32>((((this_ + 320) + ((0 as u32) * 16)) + 4)) as f64), (env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 0) as f64)), env.x87_mul((env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 4) as f64), (env.fix::<f32>(((this_ + 320) + ((0 as u32) * 16)) + 0) as f64))) as f32);
    env.set_fix::<f32>(c + 8, __t17);
    __pc = 20;
    }
    22 => {
    let __t18 = (env.x87_sub(env.x87_mul((env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 8) as f64), (env.fix::<f32>(((this_ + 320) + ((0 as u32) * 16)) + 0) as f64)), env.x87_mul((env.fix::<f32>((((this_ + 320) + ((0 as u32) * 16)) + 8)) as f64), (env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 0) as f64))) as f32);
    env.set_fix::<f32>(c + 4, __t18);
    __pc = 21;
    }
    23 => {
    let __t19 = (env.x87_sub(env.x87_mul((env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 4) as f64), (env.fix::<f32>(((this_ + 320) + ((0 as u32) * 16)) + 8) as f64)), env.x87_mul((env.fix::<f32>(((this_ + 320) + ((1 as u32) * 16)) + 8) as f64), (env.fix::<f32>(((this_ + 320) + ((0 as u32) * 16)) + 4) as f64))) as f32);
    env.set_fix::<f32>(c + 0, __t19);
    __pc = 22;
    }
    24 => {
    __pc = 23;
    }
    25 => {
    sn = (angle).sin();
    __pc = 24;
    }
    _ => { break; }
    }
    }
}
