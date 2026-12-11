pub fn g00bea370_m_FUN_00bea370_0(env: &mut Env, this_: u32, channel: i32, output: u32, delta: u32) -> () {
    let mut state3: u32 = 0;
    let mut config: u32 = 0;
    let mut value: u16 = 0;
    let mut half: f32 = 0.0;
    let mut phase: f32 = 0.0;
    let mut __pc: u32 = 52;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as i16);
    env.set_fix::<i16>((output + ((1 as u32) * 2)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as i16);
    env.set_fix::<i16>((output + ((0 as u32) * 2)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(state3 + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(state3 + 0, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (this_ + 12);
    state3 = __t5;
    __pc = 4;
    }
    6 => {
    let __t6 = (0 as u32);
    env.set_fix::<u32>(state3 + 12, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (0 as u32);
    env.set_fix::<u32>(state3 + 0, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (this_ + 32);
    state3 = __t8;
    __pc = 7;
    }
    9 => {
    let __t9 = (value as i16);
    env.set_fix::<i16>((output + ((0 as u32) * 2)), __t9);
    __pc = 0;
    }
    10 => {
    let __t10 = (value as i16);
    env.set_fix::<i16>((output + ((1 as u32) * 2)), __t10);
    __pc = 0;
    }
    11 => {
    __pc = if ((channel as i32) == (0 as i32)) { 9 } else { 10 };
    }
    12 => {
    __pc = 11;
    }
    13 => {
    let __t11 = ((env.fix::<u32>(config + 0) as i16) as u16);
    value = __t11;
    __pc = 12;
    }
    14 => {
    let __t12 = ((env.fix::<u32>(config + 0) as i16) as u16);
    value = __t12;
    __pc = 12;
    }
    15 => {
    __pc = if ((channel as i32) == (0 as i32)) { 13 } else { 14 };
    }
    16 => {
    __pc = 11;
    }
    17 => {
    let __t13 = ((env.fix::<u32>(config + 0) as i16) as u16);
    value = __t13;
    __pc = 16;
    }
    18 => {
    let __t14 = (0 as u16);
    value = __t14;
    __pc = 16;
    }
    19 => {
    __pc = if ((phase as f64) > (half as f64)) { 17 } else { 18 };
    }
    20 => {
    let __t15 = (0 as u16);
    value = __t15;
    __pc = 16;
    }
    21 => {
    let __t16 = ((env.fix::<u32>(config + 0) as i16) as u16);
    value = __t16;
    __pc = 16;
    }
    22 => {
    __pc = if ((phase as f64) > (half as f64)) { 20 } else { 21 };
    }
    23 => {
    __pc = if (((channel as i32) == (0 as i32)) || (!(env.fix::<u8>(config + 16) != 0))) { 19 } else { 22 };
    }
    24 => {
    let __t17 = (env.x87_to_i64(env.x87_mul(env.r24((env.fix::<u32>(config + 0)) as f64), env.x87_div((phase as f64), (half as f64)))) as u16);
    value = __t17;
    __pc = 23;
    }
    25 => {
    let __t18 = (env.x87_to_i64(env.x87_mul(env.r24((env.fix::<u32>(config + 0)) as f64), env.x87_sub(env.r24((1) as f64), env.x87_div(env.x87_sub((phase as f64), (half as f64)), (half as f64))))) as u16);
    value = __t18;
    __pc = 23;
    }
    26 => {
    __pc = if (env.r24((env.fix::<u32>(state3 + 12)) as f64) < (half as f64)) { 24 } else { 25 };
    }
    27 => {
    let __t19 = (env.x87_to_i64(env.x87_mul(env.r24((env.fix::<u32>(config + 0)) as f64), env.x87_sub(env.r24((1) as f64), env.x87_div((phase as f64), (half as f64))))) as u16);
    value = __t19;
    __pc = 23;
    }
    28 => {
    let __t20 = (env.x87_to_i64(env.x87_mul(env.r24((env.fix::<u32>(config + 0)) as f64), env.x87_sub((phase as f64), env.x87_div((half as f64), (half as f64))))) as u16);
    value = __t20;
    __pc = 23;
    }
    29 => {
    __pc = if (env.r24((env.fix::<u32>(state3 + 12)) as f64) < (half as f64)) { 27 } else { 28 };
    }
    30 => {
    __pc = if (((channel as i32) == (0 as i32)) || (!(env.fix::<u8>(config + 16) != 0))) { 26 } else { 29 };
    }
    31 => {
    __pc = 11;
    }
    32 => {
    let __t21 = (env.x87_to_i64(env.x87_mul(env.r24((env.fix::<u32>(config + 0)) as f64), env.x87_div((phase as f64), (half as f64)))) as u16);
    value = __t21;
    __pc = 31;
    }
    33 => {
    let __t22 = (env.x87_to_i64(env.x87_mul(env.r24((env.fix::<u32>(config + 0)) as f64), env.x87_div(env.x87_sub((phase as f64), (half as f64)), (half as f64)))) as u16);
    value = __t22;
    __pc = 31;
    }
    34 => {
    __pc = if ((phase as f64) < (half as f64)) { 32 } else { 33 };
    }
    35 => {
    let __t23 = (env.x87_to_i64(env.x87_mul(env.r24((env.fix::<u32>(config + 0)) as f64), env.x87_sub(env.r24((1) as f64), env.x87_div((phase as f64), (half as f64))))) as u16);
    value = __t23;
    __pc = 31;
    }
    36 => {
    let __t24 = (env.x87_to_i64(env.x87_mul(env.r24((env.fix::<u32>(config + 0)) as f64), env.x87_sub(env.r24((1) as f64), env.x87_div(env.x87_sub((phase as f64), (half as f64)), (half as f64))))) as u16);
    value = __t24;
    __pc = 31;
    }
    37 => {
    __pc = if ((phase as f64) < (half as f64)) { 35 } else { 36 };
    }
    38 => {
    __pc = if (((channel as i32) == (0 as i32)) || (!(env.fix::<u8>(config + 16) != 0))) { 34 } else { 37 };
    }
    39 => {
    let __sw: i64 = ((env.fix::<i32>(config + 4) as i64) as i64);
    __pc = if __sw == ((3 as i64) as i64) { 38 } else if __sw == ((2 as i64) as i64) { 30 } else if __sw == ((1 as i64) as i64) { 23 } else { 15 };
    }
    40 => {
    phase = (((env.fix::<u32>(state3 + 12) as u32) % (env.fix::<u32>(config + 12) as u32)) as f32);
    __pc = 39;
    }
    41 => {
    half = ((((env.fix::<u32>(config + 12) as f32) as f64) / (2.0f64 as f64)) as f32);
    __pc = 40;
    }
    42 => {
    __pc = if ((env.fix::<u32>(state3 + 12) as u32) >= (env.fix::<u32>(state3 + 0) as u32)) { 8 } else { 41 };
    }
    43 => {
    let __t25 = ((env.fix::<u32>(state3 + 12) as u32) + (delta as u32));
    env.set_fix::<u32>(state3 + 12, __t25);
    __pc = 42;
    }
    44 => {
    __pc = if (env.fix::<u32>(state3 + 0) != 0) { 43 } else { 0 };
    }
    45 => {
    let __t26 = env.fix::<u32>(this_ + 4);
    config = __t26;
    __pc = 44;
    }
    46 => {
    let __t27 = (this_ + 12);
    state3 = __t27;
    __pc = 45;
    }
    47 => {
    let __t28 = env.fix::<u32>(this_ + 8);
    config = __t28;
    __pc = 44;
    }
    48 => {
    let __t29 = (this_ + 32);
    state3 = __t29;
    __pc = 47;
    }
    49 => {
    __pc = if ((channel as i32) == (0 as i32)) { 46 } else { 48 };
    }
    50 => {
    value = (0 as u16);
    __pc = 49;
    }
    51 => {
    config = (0 as u32);
    __pc = 50;
    }
    52 => {
    state3 = (0 as u32);
    __pc = 51;
    }
    _ => { break; }
    }
    }
}
