pub fn g00ab6250_m_FUN_00ab6250_0(env: &mut Env, this_: u32, fTime: f32, pkData: u32) -> () {
    let mut usNumParticlesTmp: u16 = 0;
    let mut pkColors8: u32 = 0;
    let mut fRangeVal: f32 = 0.0;
    let mut fRange4: f32 = 0.0;
    let mut us4: u16 = 0;
    let mut fNormAge3: f32 = 0.0;
    let mut pkInfo3: u32 = 0;
    let mut kFLerp1: f32 = 0.0;
    let mut fLerp4: f32 = 0.0;
    let mut fFadeOutLerpA: f32 = 0.0;
    let mut fFadeInLerp3: f32 = 0.0;
    let mut pkParticleInfo3: u32 = 0;
    let mut __pc: u32 = 52;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t26 = us4;
    us4 = ((__t26) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((us4 as u16) < (usNumParticlesTmp as u16)) { 33 } else { 0 };
    }
    3 => {
    let __t1 = (env.x87_add((env.fix::<f32>((this_ + 40) + 12) as f64), env.x87_mul(env.x87_sub((env.fix::<f32>((this_ + 56) + 12) as f64), (env.fix::<f32>((this_ + 40) + 12) as f64)), (fFadeOutLerpA as f64))) as f32);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 12, __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = (env.x87_div(env.x87_sub((fNormAge3 as f64), (env.fix::<f32>(this_ + 76) as f64)), env.x87_sub((1.0f32 as f64), (env.fix::<f32>(this_ + 76) as f64))) as f32);
    fFadeOutLerpA = __t2;
    __pc = 3;
    }
    5 => {
    let __t3 = (env.x87_add((env.fix::<f32>((this_ + 24) + 12) as f64), env.x87_mul(env.x87_sub((env.fix::<f32>((this_ + 40) + 12) as f64), (env.fix::<f32>((this_ + 24) + 12) as f64)), (fFadeInLerp3 as f64))) as f32);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 12, __t3);
    __pc = 1;
    }
    6 => {
    let __t4 = (env.x87_div((fNormAge3 as f64), (env.fix::<f32>(this_ + 72) as f64)) as f32);
    fFadeInLerp3 = __t4;
    __pc = 5;
    }
    7 => {
    let __t5 = env.fix::<f32>((this_ + 40) + 12);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 12, __t5);
    __pc = 1;
    }
    8 => {
    __pc = if (((env.fix::<f32>(this_ + 72) as f64) != (0.0f64 as f64)) && ((fNormAge3 as f64) < (env.fix::<f32>(this_ + 72) as f64))) { 6 } else { 7 };
    }
    9 => {
    __pc = if (((env.fix::<f32>(this_ + 76) as f64) != (0.0f64 as f64)) && ((fNormAge3 as f64) > (env.fix::<f32>(this_ + 76) as f64))) { 4 } else { 8 };
    }
    10 => {
    let __t6 = env.fix::<f32>((this_ + 24) + 8);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 8, __t6);
    __pc = 9;
    }
    11 => {
    let __t7 = env.fix::<f32>((this_ + 24) + 4);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 4, __t7);
    __pc = 10;
    }
    12 => {
    let __t8 = env.fix::<f32>((this_ + 24) + 0);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 0, __t8);
    __pc = 11;
    }
    13 => {
    let __t9 = (env.x87_add((env.fix::<f32>((this_ + 24) + 8) as f64), env.x87_mul(env.x87_sub((env.fix::<f32>((this_ + 40) + 8) as f64), (env.fix::<f32>((this_ + 24) + 8) as f64)), (kFLerp1 as f64))) as f32);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 8, __t9);
    __pc = 9;
    }
    14 => {
    let __t10 = (env.x87_add((env.fix::<f32>((this_ + 24) + 4) as f64), env.x87_mul(env.x87_sub((env.fix::<f32>((this_ + 40) + 4) as f64), (env.fix::<f32>((this_ + 24) + 4) as f64)), (kFLerp1 as f64))) as f32);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 4, __t10);
    __pc = 13;
    }
    15 => {
    let __t11 = (env.x87_add((env.fix::<f32>((this_ + 24) + 0) as f64), env.x87_mul(env.x87_sub((env.fix::<f32>((this_ + 40) + 0) as f64), (env.fix::<f32>((this_ + 24) + 0) as f64)), (kFLerp1 as f64))) as f32);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 0, __t11);
    __pc = 14;
    }
    16 => {
    let __t12 = (env.x87_div(env.x87_sub((fNormAge3 as f64), (env.fix::<f32>(this_ + 80) as f64)), (fRange4 as f64)) as f32);
    kFLerp1 = __t12;
    __pc = 15;
    }
    17 => {
    __pc = if ((fNormAge3 as f64) < (env.fix::<f32>(this_ + 80) as f64)) { 12 } else { 16 };
    }
    18 => {
    let __t13 = env.fix::<f32>((this_ + 56) + 8);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 8, __t13);
    __pc = 9;
    }
    19 => {
    let __t14 = env.fix::<f32>((this_ + 56) + 4);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 4, __t14);
    __pc = 18;
    }
    20 => {
    let __t15 = env.fix::<f32>((this_ + 56) + 0);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 0, __t15);
    __pc = 19;
    }
    21 => {
    let __t16 = (env.x87_add((env.fix::<f32>((this_ + 40) + 8) as f64), env.x87_mul(env.x87_sub((env.fix::<f32>((this_ + 56) + 8) as f64), (env.fix::<f32>((this_ + 40) + 8) as f64)), (fLerp4 as f64))) as f32);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 8, __t16);
    __pc = 9;
    }
    22 => {
    let __t17 = (env.x87_add((env.fix::<f32>((this_ + 40) + 4) as f64), env.x87_mul(env.x87_sub((env.fix::<f32>((this_ + 56) + 4) as f64), (env.fix::<f32>((this_ + 40) + 4) as f64)), (fLerp4 as f64))) as f32);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 4, __t17);
    __pc = 21;
    }
    23 => {
    let __t18 = (env.x87_add((env.fix::<f32>((this_ + 40) + 0) as f64), env.x87_mul(env.x87_sub((env.fix::<f32>((this_ + 56) + 0) as f64), (env.fix::<f32>((this_ + 40) + 0) as f64)), (fLerp4 as f64))) as f32);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 0, __t18);
    __pc = 22;
    }
    24 => {
    let __t19 = (env.x87_div(env.x87_sub((fNormAge3 as f64), (env.fix::<f32>(this_ + 88) as f64)), (fRangeVal as f64)) as f32);
    fLerp4 = __t19;
    __pc = 23;
    }
    25 => {
    __pc = if ((fNormAge3 as f64) > (env.fix::<f32>(this_ + 92) as f64)) { 20 } else { 24 };
    }
    26 => {
    let __t20 = env.fix::<f32>((this_ + 40) + 8);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 8, __t20);
    __pc = 9;
    }
    27 => {
    let __t21 = env.fix::<f32>((this_ + 40) + 4);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 4, __t21);
    __pc = 26;
    }
    28 => {
    let __t22 = env.fix::<f32>((this_ + 40) + 0);
    env.set_fix::<f32>((pkColors8 + ((us4 as u32) * 16)) + 0, __t22);
    __pc = 27;
    }
    29 => {
    __pc = if (((fRangeVal as f64) != (0.0f64 as f64)) && ((fNormAge3 as f64) > (env.fix::<f32>(this_ + 88) as f64))) { 25 } else { 28 };
    }
    30 => {
    __pc = if (((fRange4 as f64) != (0.0f64 as f64)) && ((fNormAge3 as f64) < (env.fix::<f32>(this_ + 84) as f64))) { 17 } else { 29 };
    }
    31 => {
    let __t23 = (env.x87_div((env.fix::<f32>(pkInfo3 + 12) as f64), (env.fix::<f32>(pkInfo3 + 16) as f64)) as f32);
    fNormAge3 = __t23;
    __pc = 30;
    }
    32 => {
    let __t24 = (pkParticleInfo3 + ((us4 as u32) * 28));
    pkInfo3 = __t24;
    __pc = 31;
    }
    33 => {
    let __t25 = env.fix::<u32>(pkData + 112);
    pkParticleInfo3 = __t25;
    __pc = 32;
    }
    34 => {
    let __t27 = (0 as u16);
    us4 = __t27;
    __pc = 2;
    }
    35 => {
    let __t28 = env.fix::<u16>(pkData + 80);
    usNumParticlesTmp = __t28;
    __pc = 34;
    }
    36 => {
    let __t29 = (env.x87_sub((env.fix::<f32>(this_ + 92) as f64), (env.fix::<f32>(this_ + 88) as f64)) as f32);
    fRangeVal = __t29;
    __pc = 35;
    }
    37 => {
    let __t30 = (env.x87_sub((env.fix::<f32>(this_ + 84) as f64), (env.fix::<f32>(this_ + 80) as f64)) as f32);
    fRange4 = __t30;
    __pc = 36;
    }
    38 => {
    return;
    __pc = 37;
    }
    39 => {
    __pc = if (!(pkColors8 != PTR_NULL)) { 38 } else { 37 };
    }
    40 => {
    let __t31 = env.fix::<u32>(pkData + 40);
    pkColors8 = __t31;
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
    __pc = 48;
    }
    50 => {
    __pc = 49;
    }
    51 => {
    __pc = 50;
    }
    52 => {
    __pc = 51;
    }
    _ => { break; }
    }
    }
}
