pub fn g0057a6a0_m_FUN_0057a5d0_1(env: &mut Env, this_: u32) -> f32 {
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(79);
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>(this_ + 280) as u32) & ((!8192) as u32));
    env.set_fix::<u32>(this_ + 280, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (if ((value as f64) > (env.g::<f64>(82) as f64)) { env.g::<f32>(83) } else { value });
    env.set_g::<f32>(79, __t2);
    __pc = 2;
    }
    4 => {
    value = (env.x87_add((env.g::<f32>(80) as f64), (env.g::<f32>(78) as f64)) as f32);
    __pc = 3;
    }
    5 => {
    let __t3 = ((env.fix::<u32>(this_ + 280) as u32) & ((!2048) as u32));
    env.set_fix::<u32>(this_ + 280, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = (((env.fix::<u8>(env.fix::<u32>(this_ + 12) + 83) as f64) / (env.g::<f64>(81) as f64)) as f32);
    env.set_g::<f32>(78, __t4);
    __pc = 5;
    }
    7 => {
    __pc = if ((((env.fix::<u32>(this_ + 280) as u32) & (2048 as u32)) != 0) && (env.fix::<u32>(this_ + 12) != PTR_NULL)) { 6 } else { 4 };
    }
    8 => {
    __pc = if (((env.fix::<u32>(this_ + 280) as u32) & (8192 as u32)) != 0) { 7 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0057a6a0_m_FUN_00595fc0_2(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(108);
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>(this_ + 280) as u32) & ((!1024) as u32));
    env.set_fix::<u32>(this_ + 280, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (((env.fix::<u8>(env.fix::<u32>(this_ + 12) + 82) as f64) / (6.0f64 as f64)) as f32);
    env.set_g::<f32>(108, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if ((((env.fix::<u32>(this_ + 280) as u32) & (1024 as u32)) != 0) && (env.fix::<u32>(this_ + 12) != PTR_NULL)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0057a6a0_m_FUN_00595f50_3(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(117);
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>(this_ + 280) as u32) & ((!512) as u32));
    env.set_fix::<u32>(this_ + 280, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (((env.fix::<u8>(env.fix::<u32>(this_ + 12) + 81) as f64) / (6.0f64 as f64)) as f32);
    env.set_g::<f32>(117, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if ((((env.fix::<u32>(this_ + 280) as u32) & (512 as u32)) != 0) && (env.fix::<u32>(this_ + 12) != PTR_NULL)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0057a6a0_m_FUN_0057a550_4(env: &mut Env, this_: u32) -> f32 {
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(85);
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>(this_ + 280) as u32) & ((!4096 as u32) as u32));
    env.set_fix::<u32>(this_ + 280, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (if ((value as f64) < (env.g::<f64>(72) as f64)) { (0 as f32) } else { value });
    env.set_g::<f32>(85, __t2);
    __pc = 2;
    }
    4 => {
    value = (env.x87_sub((env.g::<f32>(84) as f64), (env.g::<f32>(80) as f64)) as f32);
    __pc = 3;
    }
    5 => {
    let __t3 = ((env.fix::<u32>(this_ + 280) as u32) & ((!256 as u32) as u32));
    env.set_fix::<u32>(this_ + 280, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = (((env.fix::<u8>(env.fix::<u32>(this_ + 12) + 80) as f64) / (env.g::<f64>(81) as f64)) as f32);
    env.set_g::<f32>(84, __t4);
    __pc = 5;
    }
    7 => {
    __pc = if ((((env.fix::<u32>(this_ + 280) as u32) & (256 as u32)) != 0) && (env.fix::<u32>(this_ + 12) != PTR_NULL)) { 6 } else { 4 };
    }
    8 => {
    __pc = if (((env.fix::<u32>(this_ + 280) as u32) & (4096 as u32)) != 0) { 7 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0057a6a0_m_FUN_0057a6a0_0(env: &mut Env, this_: u32, pData: u32, m_pWeatherObject: u32, fPct: f32, pPhase: u32, pNextPhase: u32) -> () {
    let mut data: u32 = 0;
    let mut _fSunset: f32 = 0.0;
    let mut fDayX: f32 = 0.0;
    let mut fSunrise4: f32 = 0.0;
    let mut fNight3: f32 = 0.0;
    let mut midSunriseDay8: f32 = 0.0;
    let mut halfSunriseDay2: f32 = 0.0;
    let mut midSunsetNight4: f32 = 0.0;
    let mut halfSunsetNight5: f32 = 0.0;
    let mut __pc: u32 = 51;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul(env.x87_sub((1.0f32 as f64), (env.fix::<f32>(this_ + 244) as f64)), (env.fix::<f32>(data + 28) as f64)) as f32);
    env.set_fix::<f32>(data + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul(env.x87_sub((1.0f32 as f64), (env.fix::<f32>(this_ + 244) as f64)), (env.fix::<f32>(data + 24) as f64)) as f32);
    env.set_fix::<f32>(data + 24, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(data + 20) as f64), (env.fix::<f32>(this_ + 244) as f64)) as f32);
    env.set_fix::<f32>(data + 20, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((env.fix::<f32>(this_ + 244) as f64), (env.fix::<f32>(data + 16) as f64)) as f32);
    env.set_fix::<f32>(data + 16, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(data + 20);
    env.set_fix::<f32>(data + 28, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(data + 16);
    env.set_fix::<f32>(data + 24, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (env.x87_sub((1.0f32 as f64), (env.fix::<f32>(data + 16) as f64)) as f32);
    env.set_fix::<f32>(data + 20, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = 3;
    env.set_fix::<i32>(pNextPhase, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (env.x87_sub((1.0f32 as f64), env.x87_div(env.x87_sub((midSunriseDay8 as f64), (env.fix::<f32>(this_ + 236) as f64)), (halfSunriseDay2 as f64))) as f32);
    env.set_fix::<f32>(data + 16, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = 1;
    env.set_fix::<i32>(pNextPhase, __t10);
    __pc = 7;
    }
    11 => {
    let __t11 = (env.x87_sub((1.0f32 as f64), env.x87_div(env.x87_sub((env.fix::<f32>(this_ + 236) as f64), (midSunriseDay8 as f64)), (halfSunriseDay2 as f64))) as f32);
    env.set_fix::<f32>(data + 16, __t11);
    __pc = 10;
    }
    12 => {
    __pc = if ((env.fix::<f32>(this_ + 236) as f64) < (midSunriseDay8 as f64)) { 9 } else { 11 };
    }
    13 => {
    let __t12 = (env.x87_add((fSunrise4 as f64), (halfSunriseDay2 as f64)) as f32);
    midSunriseDay8 = __t12;
    __pc = 12;
    }
    14 => {
    let __t13 = (((env.x87_sub((fDayX as f64), (fSunrise4 as f64)) as f64) * (0.5f64 as f64)) as f32);
    halfSunriseDay2 = __t13;
    __pc = 13;
    }
    15 => {
    let __t14 = 0;
    env.set_fix::<i32>(pPhase, __t14);
    __pc = 14;
    }
    16 => {
    let __t15 = 1.0f32;
    env.set_fix::<f32>(data + 16, __t15);
    __pc = 7;
    }
    17 => {
    let __t16 = 1;
    env.set_fix::<i32>(pPhase, __t16);
    __pc = 16;
    }
    18 => {
    let __t17 = 1;
    env.set_fix::<i32>(pNextPhase, __t17);
    __pc = 17;
    }
    19 => {
    let __t18 = 1;
    env.set_fix::<i32>(pNextPhase, __t18);
    __pc = 7;
    }
    20 => {
    let __t19 = (env.x87_sub((1.0f32 as f64), env.x87_div(env.x87_sub((midSunsetNight4 as f64), (env.fix::<f32>(this_ + 236) as f64)), (halfSunsetNight5 as f64))) as f32);
    env.set_fix::<f32>(data + 16, __t19);
    __pc = 19;
    }
    21 => {
    let __t20 = 3;
    env.set_fix::<i32>(pNextPhase, __t20);
    __pc = 7;
    }
    22 => {
    let __t21 = (env.x87_sub((1.0f32 as f64), env.x87_div(env.x87_sub((env.fix::<f32>(this_ + 236) as f64), (midSunsetNight4 as f64)), (halfSunsetNight5 as f64))) as f32);
    env.set_fix::<f32>(data + 16, __t21);
    __pc = 21;
    }
    23 => {
    __pc = if ((env.fix::<f32>(this_ + 236) as f64) < (midSunsetNight4 as f64)) { 20 } else { 22 };
    }
    24 => {
    let __t22 = (env.x87_add((_fSunset as f64), (halfSunsetNight5 as f64)) as f32);
    midSunsetNight4 = __t22;
    __pc = 23;
    }
    25 => {
    let __t23 = (((env.x87_sub((fNight3 as f64), (_fSunset as f64)) as f64) * (0.5f64 as f64)) as f32);
    halfSunsetNight5 = __t23;
    __pc = 24;
    }
    26 => {
    let __t24 = 2;
    env.set_fix::<i32>(pPhase, __t24);
    __pc = 25;
    }
    27 => {
    let __t25 = 1.0f32;
    env.set_fix::<f32>(data + 16, __t25);
    __pc = 7;
    }
    28 => {
    let __t26 = 3;
    env.set_fix::<i32>(pPhase, __t26);
    __pc = 27;
    }
    29 => {
    let __t27 = 3;
    env.set_fix::<i32>(pNextPhase, __t27);
    __pc = 28;
    }
    30 => {
    let __t28 = 1.0f32;
    env.set_fix::<f32>(data + 16, __t28);
    __pc = 7;
    }
    31 => {
    let __t29 = 1;
    env.set_fix::<i32>(pPhase, __t29);
    __pc = 30;
    }
    32 => {
    let __t30 = 1;
    env.set_fix::<i32>(pNextPhase, __t30);
    __pc = 31;
    }
    33 => {
    __pc = if (((env.fix::<f32>(this_ + 236) as f64) >= (fNight3 as f64)) || ((env.fix::<f32>(this_ + 236) as f64) <= (fSunrise4 as f64))) { 29 } else { 32 };
    }
    34 => {
    __pc = if (((env.fix::<f32>(this_ + 236) as f64) > (_fSunset as f64)) && ((env.fix::<f32>(this_ + 236) as f64) < (fNight3 as f64))) { 26 } else { 33 };
    }
    35 => {
    __pc = if (((env.fix::<f32>(this_ + 236) as f64) >= (fDayX as f64)) && ((env.fix::<f32>(this_ + 236) as f64) <= (_fSunset as f64))) { 18 } else { 34 };
    }
    36 => {
    __pc = if (((fSunrise4 as f64) < (env.fix::<f32>(this_ + 236) as f64)) && ((env.fix::<f32>(this_ + 236) as f64) < (fDayX as f64))) { 15 } else { 35 };
    }
    37 => {
    let __t31 = g0057a6a0_m_FUN_0057a5d0_1(env, this_);
    fNight3 = __t31;
    __pc = 36;
    }
    38 => {
    let __t32 = g0057a6a0_m_FUN_00595fc0_2(env, this_);
    _fSunset = __t32;
    __pc = 37;
    }
    39 => {
    let __t33 = g0057a6a0_m_FUN_00595f50_3(env, this_);
    fDayX = __t33;
    __pc = 38;
    }
    40 => {
    let __t34 = g0057a6a0_m_FUN_0057a550_4(env, this_);
    fSunrise4 = __t34;
    __pc = 39;
    }
    41 => {
    __pc = 40;
    }
    42 => {
    __pc = 41;
    }
    43 => {
    __pc = 42;
    }
    44 => {
    __pc = 43;
    }
    45 => {
    __pc = 44;
    }
    46 => {
    __pc = 45;
    }
    47 => {
    __pc = 46;
    }
    48 => {
    __pc = 47;
    }
    49 => {
    data = pData;
    __pc = 48;
    }
    50 => {
    return;
    __pc = 49;
    }
    51 => {
    __pc = if (!(m_pWeatherObject != PTR_NULL)) { 50 } else { 49 };
    }
    _ => { break; }
    }
    }
}
