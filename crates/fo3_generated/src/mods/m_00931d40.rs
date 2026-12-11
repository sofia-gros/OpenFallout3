pub fn g00931d40_fn_0(env: &mut Env, pts: u32, count: i32, stride: i32, out: u32) -> () {
    let mn: u32 = env.alloc(16);
    let mx: u32 = env.alloc(16);
    let mut i: i32 = 0;
    let v: u32 = env.alloc(16);
    let mut q: u32 = 0;
    let mut __pc: u32 = 33;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>((out + ((1 as u32) * 16)) + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(mx + 8);
    env.set_fix::<f32>((out + ((1 as u32) * 16)) + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(mx + 4);
    env.set_fix::<f32>((out + ((1 as u32) * 16)) + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(mx + 0);
    env.set_fix::<f32>((out + ((1 as u32) * 16)) + 0, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 0.0f32;
    env.set_fix::<f32>((out + ((0 as u32) * 16)) + 12, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(mn + 8);
    env.set_fix::<f32>((out + ((0 as u32) * 16)) + 8, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(mn + 4);
    env.set_fix::<f32>((out + ((0 as u32) * 16)) + 4, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(mn + 0);
    env.set_fix::<f32>((out + ((0 as u32) * 16)) + 0, __t8);
    __pc = 7;
    }
    9 => {
    let __t20 = i;
    i = ((__t20) + 1);
    __pc = 10;
    }
    10 => {
    __pc = if ((i as i32) < (count as i32)) { 23 } else { 8 };
    }
    11 => {
    let __t9 = (if ((env.fix::<f32>(mx + 12) as f64) > (env.fix::<f32>(v + 12) as f64)) { env.fix::<f32>(mx + 12) } else { env.fix::<f32>(v + 12) });
    env.set_fix::<f32>(mx + 12, __t9);
    __pc = 9;
    }
    12 => {
    let __t10 = (if ((env.fix::<f32>(mx + 8) as f64) > (env.fix::<f32>(v + 8) as f64)) { env.fix::<f32>(mx + 8) } else { env.fix::<f32>(v + 8) });
    env.set_fix::<f32>(mx + 8, __t10);
    __pc = 11;
    }
    13 => {
    let __t11 = (if ((env.fix::<f32>(mx + 4) as f64) > (env.fix::<f32>(v + 4) as f64)) { env.fix::<f32>(mx + 4) } else { env.fix::<f32>(v + 4) });
    env.set_fix::<f32>(mx + 4, __t11);
    __pc = 12;
    }
    14 => {
    let __t12 = (if ((env.fix::<f32>(mx + 0) as f64) > (env.fix::<f32>(v + 0) as f64)) { env.fix::<f32>(mx + 0) } else { env.fix::<f32>(v + 0) });
    env.set_fix::<f32>(mx + 0, __t12);
    __pc = 13;
    }
    15 => {
    let __t13 = (if ((env.fix::<f32>(mn + 12) as f64) < (env.fix::<f32>(v + 12) as f64)) { env.fix::<f32>(mn + 12) } else { env.fix::<f32>(v + 12) });
    env.set_fix::<f32>(mn + 12, __t13);
    __pc = 14;
    }
    16 => {
    let __t14 = (if ((env.fix::<f32>(mn + 8) as f64) < (env.fix::<f32>(v + 8) as f64)) { env.fix::<f32>(mn + 8) } else { env.fix::<f32>(v + 8) });
    env.set_fix::<f32>(mn + 8, __t14);
    __pc = 15;
    }
    17 => {
    let __t15 = (if ((env.fix::<f32>(mn + 4) as f64) < (env.fix::<f32>(v + 4) as f64)) { env.fix::<f32>(mn + 4) } else { env.fix::<f32>(v + 4) });
    env.set_fix::<f32>(mn + 4, __t15);
    __pc = 16;
    }
    18 => {
    let __t16 = (if ((env.fix::<f32>(mn + 0) as f64) < (env.fix::<f32>(v + 0) as f64)) { env.fix::<f32>(mn + 0) } else { env.fix::<f32>(v + 0) });
    env.set_fix::<f32>(mn + 0, __t16);
    __pc = 17;
    }
    19 => {
    let __t17 = env.fix::<f32>(q + ((2 as u32) * 4));
    env.set_fix::<f32>(v + 8, __t17);
    __pc = 18;
    }
    20 => {
    let __t18 = env.fix::<f32>(q + ((1 as u32) * 4));
    env.set_fix::<f32>(v + 4, __t18);
    __pc = 19;
    }
    21 => {
    let __t19 = env.fix::<f32>(q + ((0 as u32) * 4));
    env.set_fix::<f32>(v + 0, __t19);
    __pc = 20;
    }
    22 => {
    q = (env.ptr_add((pts as u32), (((i as i32) * (stride as i32)) as i64)) as u32);
    __pc = 21;
    }
    23 => {
    __pc = 22;
    }
    24 => {
    i = 1;
    __pc = 10;
    }
    25 => {
    let __t21 = env.fix::<f32>(mn + 12);
    env.set_fix::<f32>(mx + 12, __t21);
    __pc = 24;
    }
    26 => {
    let __t22 = env.fix::<f32>(mn + 8);
    env.set_fix::<f32>(mx + 8, __t22);
    __pc = 25;
    }
    27 => {
    let __t23 = env.fix::<f32>(mn + 4);
    env.set_fix::<f32>(mx + 4, __t23);
    __pc = 26;
    }
    28 => {
    let __t24 = env.fix::<f32>(mn + 0);
    env.set_fix::<f32>(mx + 0, __t24);
    __pc = 27;
    }
    29 => {
    __pc = 28;
    }
    30 => {
    let __t25 = env.fix::<f32>(pts + ((2 as u32) * 4));
    env.set_fix::<f32>(mn + 8, __t25);
    __pc = 29;
    }
    31 => {
    let __t26 = env.fix::<f32>(pts + ((1 as u32) * 4));
    env.set_fix::<f32>(mn + 4, __t26);
    __pc = 30;
    }
    32 => {
    let __t27 = env.fix::<f32>(pts + ((0 as u32) * 4));
    env.set_fix::<f32>(mn + 0, __t27);
    __pc = 31;
    }
    33 => {
    __pc = 32;
    }
    _ => { break; }
    }
    }
}
