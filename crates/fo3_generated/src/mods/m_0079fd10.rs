pub fn g0079fd10_m_FUN_0079fd10_0(env: &mut Env, this_: u32) -> f32 {
    let mut sum: f32 = 0.0;
    let mut n: u32 = 0;
    let mut i: u32 = 0;
    let mut o: u32 = 0;
    let mut total: f64 = 0.0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_div((sum as f64), env.r24((n) as f64)) as f32);
    __pc = 0;
    }
    2 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (n as u32)) { 6 } else { 1 };
    }
    4 => {
    let __t1 = (((sum as f64) + (((total as f64) / (g0079fd10_vdisp_1(env, (o + 156), 16) as f64)) as f64)) as f32);
    sum = __t1;
    __pc = 2;
    }
    5 => {
    total = g0079fd10_vdisp_2(env, (o + 156), 16);
    __pc = 4;
    }
    6 => {
    o = env.fix::<u32>((env.fix::<u32>(this_ + 28) + ((i as u32) * 20)) + 0);
    __pc = 5;
    }
    7 => {
    i = (0 as u32);
    __pc = 3;
    }
    8 => {
    n = env.fix::<u32>(this_ + 32);
    __pc = 7;
    }
    9 => {
    sum = 0.0f32;
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0079fd10_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g0079fd10_vdisp_2(env: &mut Env, obj: u32, a0: i32) -> f64 {
    let __v = env.fix::<u32>(obj);

    0.0
}
