pub fn g004e8ad0_m_NiPoint3_4(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g004e8ad0_m_FUN_004e8ad0_0(env: &mut Env, this_: u32, out: u32) -> u32 {
    let sum: u32 = env.alloc(12);
    let half: u32 = env.alloc(12);
    let temp1: u32 = env.alloc(12);
    let temp2: u32 = env.alloc(12);
    let mut p1: u32 = 0;
    let mut p2: u32 = 0;
    let mut pos: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return out;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_add((env.fix::<f32>(pos + 8) as f64), (env.fix::<f32>(half + 8) as f64)) as f32);
    env.set_fix::<f32>(out + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_add((env.fix::<f32>(pos + 4) as f64), (env.fix::<f32>(half + 4) as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_add((env.fix::<f32>(pos + 0) as f64), (env.fix::<f32>(half + 0) as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t3);
    __pc = 3;
    }
    5 => {
    pos = g004e8ad0_vdisp_1(env, this_);
    __pc = 4;
    }
    6 => {
    let __t4 = (((env.fix::<f32>(sum + 8) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(half + 8, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = (((env.fix::<f32>(sum + 4) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(half + 4, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = (((env.fix::<f32>(sum + 0) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(half + 0, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = (env.x87_add((env.fix::<f32>(p2 + 8) as f64), (env.fix::<f32>(p1 + 8) as f64)) as f32);
    env.set_fix::<f32>(sum + 8, __t7);
    __pc = 8;
    }
    10 => {
    let __t8 = (env.x87_add((env.fix::<f32>(p2 + 4) as f64), (env.fix::<f32>(p1 + 4) as f64)) as f32);
    env.set_fix::<f32>(sum + 4, __t8);
    __pc = 9;
    }
    11 => {
    let __t9 = (env.x87_add((env.fix::<f32>(p2 + 0) as f64), (env.fix::<f32>(p1 + 0) as f64)) as f32);
    env.set_fix::<f32>(sum + 0, __t9);
    __pc = 10;
    }
    12 => {
    p2 = g004e8ad0_vdisp_2(env, this_, temp2);
    __pc = 11;
    }
    13 => {
    p1 = g004e8ad0_vdisp_3(env, this_, temp1);
    __pc = 12;
    }
    14 => {
    g004e8ad0_m_NiPoint3_4(env, temp2);
    __pc = 13;
    }
    15 => {
    g004e8ad0_m_NiPoint3_4(env, temp1);
    __pc = 14;
    }
    16 => {
    g004e8ad0_m_NiPoint3_4(env, half);
    __pc = 15;
    }
    17 => {
    g004e8ad0_m_NiPoint3_4(env, sum);
    __pc = 16;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g004e8ad0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g004e8ad0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g004e8ad0_vdisp_3(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
