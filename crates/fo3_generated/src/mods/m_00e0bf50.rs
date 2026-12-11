pub fn g00e0bf50_fn_0(env: &mut Env, dst: u32, src: u32) -> () {
    let mut t: f32 = 0.0;
    let mut u: u16 = 0;
    let mut __pc: u32 = 32;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u16>(dst + 46) as u16) + (u as u16));
    env.set_fix::<u16>(dst + 46, __t1);
    __pc = 0;
    }
    2 => {
    u = env.fix::<u16>(src + 46);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_add((env.fix::<f32>(dst + 28) as f64), (t as f64)) as f32);
    env.set_fix::<f32>(dst + 28, __t2);
    __pc = 2;
    }
    4 => {
    t = env.fix::<f32>(src + 28);
    __pc = 3;
    }
    5 => {
    let __t3 = ((env.fix::<u16>(dst + 44) as u16) + (u as u16));
    env.set_fix::<u16>(dst + 44, __t3);
    __pc = 4;
    }
    6 => {
    u = env.fix::<u16>(src + 44);
    __pc = 5;
    }
    7 => {
    let __t4 = (env.x87_add((env.fix::<f32>(dst + 24) as f64), (t as f64)) as f32);
    env.set_fix::<f32>(dst + 24, __t4);
    __pc = 6;
    }
    8 => {
    t = env.fix::<f32>(src + 24);
    __pc = 7;
    }
    9 => {
    let __t5 = ((env.fix::<u16>(dst + 42) as u16) + (u as u16));
    env.set_fix::<u16>(dst + 42, __t5);
    __pc = 8;
    }
    10 => {
    u = env.fix::<u16>(src + 42);
    __pc = 9;
    }
    11 => {
    let __t6 = (env.x87_add((env.fix::<f32>(dst + 20) as f64), (t as f64)) as f32);
    env.set_fix::<f32>(dst + 20, __t6);
    __pc = 10;
    }
    12 => {
    t = env.fix::<f32>(src + 20);
    __pc = 11;
    }
    13 => {
    let __t7 = ((env.fix::<u16>(dst + 40) as u16) + (u as u16));
    env.set_fix::<u16>(dst + 40, __t7);
    __pc = 12;
    }
    14 => {
    u = env.fix::<u16>(src + 40);
    __pc = 13;
    }
    15 => {
    let __t8 = (env.x87_add((env.fix::<f32>(dst + 16) as f64), (t as f64)) as f32);
    env.set_fix::<f32>(dst + 16, __t8);
    __pc = 14;
    }
    16 => {
    t = env.fix::<f32>(src + 16);
    __pc = 15;
    }
    17 => {
    let __t9 = ((env.fix::<u16>(dst + 38) as u16) + (u as u16));
    env.set_fix::<u16>(dst + 38, __t9);
    __pc = 16;
    }
    18 => {
    u = env.fix::<u16>(src + 38);
    __pc = 17;
    }
    19 => {
    let __t10 = (env.x87_add((env.fix::<f32>(dst + 12) as f64), (t as f64)) as f32);
    env.set_fix::<f32>(dst + 12, __t10);
    __pc = 18;
    }
    20 => {
    t = env.fix::<f32>(src + 12);
    __pc = 19;
    }
    21 => {
    let __t11 = ((env.fix::<u16>(dst + 36) as u16) + (u as u16));
    env.set_fix::<u16>(dst + 36, __t11);
    __pc = 20;
    }
    22 => {
    u = env.fix::<u16>(src + 36);
    __pc = 21;
    }
    23 => {
    let __t12 = (env.x87_add((env.fix::<f32>(dst + 8) as f64), (t as f64)) as f32);
    env.set_fix::<f32>(dst + 8, __t12);
    __pc = 22;
    }
    24 => {
    t = env.fix::<f32>(src + 8);
    __pc = 23;
    }
    25 => {
    let __t13 = ((env.fix::<u16>(dst + 34) as u16) + (u as u16));
    env.set_fix::<u16>(dst + 34, __t13);
    __pc = 24;
    }
    26 => {
    u = env.fix::<u16>(src + 34);
    __pc = 25;
    }
    27 => {
    let __t14 = (env.x87_add((env.fix::<f32>(dst + 4) as f64), (t as f64)) as f32);
    env.set_fix::<f32>(dst + 4, __t14);
    __pc = 26;
    }
    28 => {
    t = env.fix::<f32>(src + 4);
    __pc = 27;
    }
    29 => {
    let __t15 = ((env.fix::<u16>(dst + 32) as u16) + (u as u16));
    env.set_fix::<u16>(dst + 32, __t15);
    __pc = 28;
    }
    30 => {
    u = env.fix::<u16>(src + 32);
    __pc = 29;
    }
    31 => {
    let __t16 = (env.x87_add((env.fix::<f32>(dst + 0) as f64), (t as f64)) as f32);
    env.set_fix::<f32>(dst + 0, __t16);
    __pc = 30;
    }
    32 => {
    t = env.fix::<f32>(src + 0);
    __pc = 31;
    }
    _ => { break; }
    }
    }
}
