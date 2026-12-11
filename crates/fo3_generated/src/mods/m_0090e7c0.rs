pub fn g0090e7c0_m_FUN_0090e7c0_0(env: &mut Env, this_: u32, dir: u32) -> f32 {
    let t: u32 = env.alloc(64);
    let aabb: u32 = env.alloc(32);
    let h: u32 = env.alloc(16);
    let c: u32 = env.alloc(16);
    let mut __pc: u32 = 43;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(dir + 0) as f64), (env.fix::<f32>(h + 0) as f64)), env.x87_mul((env.fix::<f32>(dir + 4) as f64), (env.fix::<f32>(h + 4) as f64))), env.x87_mul((env.fix::<f32>(dir + 8) as f64), (env.fix::<f32>(h + 8) as f64))) as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_add((env.fix::<f32>(c + 8) as f64), (env.fix::<f32>(h + 8) as f64)) as f32);
    env.set_fix::<f32>(h + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_add((env.fix::<f32>(c + 4) as f64), (env.fix::<f32>(h + 4) as f64)) as f32);
    env.set_fix::<f32>(h + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_add((env.fix::<f32>(c + 0) as f64), (env.fix::<f32>(h + 0) as f64)) as f32);
    env.set_fix::<f32>(h + 0, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (((env.fix::<u32>(((h + 8) as u32)) as i64) ^ (((env.fix::<u32>(((dir + 8) as u32)) as i64) & (2147483648 as i64)) as i64)) as u32);
    env.set_fix::<u32>(((h + 8) as u32), __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (((env.fix::<u32>(((h + 4) as u32)) as i64) ^ (((env.fix::<u32>(((dir + 4) as u32)) as i64) & (2147483648 as i64)) as i64)) as u32);
    env.set_fix::<u32>(((h + 4) as u32), __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = (((env.fix::<u32>(((h + 0) as u32)) as i64) ^ (((env.fix::<u32>(((dir + 0) as u32)) as i64) & (2147483648 as i64)) as i64)) as u32);
    env.set_fix::<u32>(((h + 0) as u32), __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = (((env.fix::<f32>(c + 8) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(c + 8, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = (((env.fix::<f32>(c + 4) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(c + 4, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = (((env.fix::<f32>(c + 0) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(c + 0, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = (env.x87_add((env.fix::<f32>((aabb + 16) + 8) as f64), (env.fix::<f32>((aabb + 0) + 8) as f64)) as f32);
    env.set_fix::<f32>(c + 8, __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = (env.x87_add((env.fix::<f32>((aabb + 16) + 4) as f64), (env.fix::<f32>((aabb + 0) + 4) as f64)) as f32);
    env.set_fix::<f32>(c + 4, __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = (env.x87_add((env.fix::<f32>((aabb + 16) + 0) as f64), (env.fix::<f32>((aabb + 0) + 0) as f64)) as f32);
    env.set_fix::<f32>(c + 0, __t12);
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    let __t13 = (((env.fix::<f32>(h + 8) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(h + 8, __t13);
    __pc = 14;
    }
    16 => {
    let __t14 = (((env.fix::<f32>(h + 4) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(h + 4, __t14);
    __pc = 15;
    }
    17 => {
    let __t15 = (((env.fix::<f32>(h + 0) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(h + 0, __t15);
    __pc = 16;
    }
    18 => {
    let __t16 = (env.x87_sub((env.fix::<f32>((aabb + 16) + 8) as f64), (env.fix::<f32>((aabb + 0) + 8) as f64)) as f32);
    env.set_fix::<f32>(h + 8, __t16);
    __pc = 17;
    }
    19 => {
    let __t17 = (env.x87_sub((env.fix::<f32>((aabb + 16) + 4) as f64), (env.fix::<f32>((aabb + 0) + 4) as f64)) as f32);
    env.set_fix::<f32>(h + 4, __t17);
    __pc = 18;
    }
    20 => {
    let __t18 = (env.x87_sub((env.fix::<f32>((aabb + 16) + 0) as f64), (env.fix::<f32>((aabb + 0) + 0) as f64)) as f32);
    env.set_fix::<f32>(h + 0, __t18);
    __pc = 19;
    }
    21 => {
    __pc = 20;
    }
    22 => {
    __pc = 21;
    }
    23 => {
    __pc = 22;
    }
    24 => {
    let __t19 = 0.0f32;
    env.set_fix::<f32>((t + 48) + 0, __t19);
    __pc = 23;
    }
    25 => {
    let __t20 = 0.0f32;
    env.set_fix::<f32>((t + 48) + 4, __t20);
    __pc = 24;
    }
    26 => {
    let __t21 = 0.0f32;
    env.set_fix::<f32>((t + 48) + 8, __t21);
    __pc = 25;
    }
    27 => {
    let __t22 = 0.0f32;
    env.set_fix::<f32>((t + 48) + 12, __t22);
    __pc = 26;
    }
    28 => {
    let __t23 = 1.0f32;
    env.set_fix::<f32>((t + 32) + 8, __t23);
    __pc = 27;
    }
    29 => {
    let __t24 = 1.0f32;
    env.set_fix::<f32>((t + 16) + 4, __t24);
    __pc = 28;
    }
    30 => {
    let __t25 = 1.0f32;
    env.set_fix::<f32>((t + 0) + 0, __t25);
    __pc = 29;
    }
    31 => {
    let __t26 = 0.0f32;
    env.set_fix::<f32>((t + 32) + 12, __t26);
    __pc = 30;
    }
    32 => {
    let __t27 = 0.0f32;
    env.set_fix::<f32>((t + 32) + 8, __t27);
    __pc = 31;
    }
    33 => {
    let __t28 = 0.0f32;
    env.set_fix::<f32>((t + 32) + 4, __t28);
    __pc = 32;
    }
    34 => {
    let __t29 = 0.0f32;
    env.set_fix::<f32>((t + 32) + 0, __t29);
    __pc = 33;
    }
    35 => {
    let __t30 = 0.0f32;
    env.set_fix::<f32>((t + 16) + 12, __t30);
    __pc = 34;
    }
    36 => {
    let __t31 = 0.0f32;
    env.set_fix::<f32>((t + 16) + 8, __t31);
    __pc = 35;
    }
    37 => {
    let __t32 = 0.0f32;
    env.set_fix::<f32>((t + 16) + 4, __t32);
    __pc = 36;
    }
    38 => {
    let __t33 = 0.0f32;
    env.set_fix::<f32>((t + 16) + 0, __t33);
    __pc = 37;
    }
    39 => {
    let __t34 = 0.0f32;
    env.set_fix::<f32>((t + 0) + 12, __t34);
    __pc = 38;
    }
    40 => {
    let __t35 = 0.0f32;
    env.set_fix::<f32>((t + 0) + 8, __t35);
    __pc = 39;
    }
    41 => {
    let __t36 = 0.0f32;
    env.set_fix::<f32>((t + 0) + 4, __t36);
    __pc = 40;
    }
    42 => {
    let __t37 = 0.0f32;
    env.set_fix::<f32>((t + 0) + 0, __t37);
    __pc = 41;
    }
    43 => {
    __pc = 42;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0090e7c0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: f32, a2: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
