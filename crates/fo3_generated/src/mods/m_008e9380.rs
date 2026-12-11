pub fn g008e9380_m_FUN_008e9380_0(env: &mut Env, this_: u32) -> () {
    let mut delta: f32 = 0.0;
    let q: u32 = env.alloc(16);
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 924) as f64), (env.fix::<f32>(q + 12) as f64)) as f32);
    env.set_fix::<f32>(this_ + 924, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(q + 8) as f64), (env.fix::<f32>(this_ + 920) as f64)) as f32);
    env.set_fix::<f32>(this_ + 920, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(this_ + 916) as f64), (env.fix::<f32>(q + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 916, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>(this_ + 912) as f64), (env.fix::<f32>(q + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 912, __t4);
    __pc = 3;
    }
    5 => {
    __pc = if ((((env.fix::<i32>(this_ + 660) as i32) & (6144 as i32)) as i32) == (0 as i32)) { 4 } else { 0 };
    }
    6 => {
    let __t5 = (env.x87_mul((delta as f64), (env.fix::<f32>(this_ + 940) as f64)) as f32);
    env.set_fix::<f32>(q + 12, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = (env.x87_mul((env.fix::<f32>(this_ + 936) as f64), (delta as f64)) as f32);
    env.set_fix::<f32>(q + 8, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = (env.x87_mul((env.fix::<f32>(this_ + 932) as f64), (delta as f64)) as f32);
    env.set_fix::<f32>(q + 4, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = (env.x87_mul((env.fix::<f32>(this_ + 928) as f64), (delta as f64)) as f32);
    env.set_fix::<f32>(q + 0, __t8);
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    delta = env.fix::<f32>(this_ + 944);
    __pc = 10;
    }
    12 => {
    let __t9 = env.g::<f32>(90);
    env.set_fix::<f32>(this_ + 940, __t9);
    __pc = 0;
    }
    13 => {
    let __t10 = env.g::<f32>(89);
    env.set_fix::<f32>(this_ + 936, __t10);
    __pc = 12;
    }
    14 => {
    let __t11 = env.g::<f32>(88);
    env.set_fix::<f32>(this_ + 932, __t11);
    __pc = 13;
    }
    15 => {
    let __t12 = (env.obj_base(72, 16) as f32);
    env.set_fix::<f32>(this_ + 928, __t12);
    __pc = 14;
    }
    16 => {
    __pc = if ((env.fix::<f32>(this_ + 944) as f64) > (0.0f32 as f64)) { 11 } else { 15 };
    }
    _ => { break; }
    }
    }
}
