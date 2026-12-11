pub fn g005b3b10_m_FUN_005b3b10_0(env: &mut Env, this_: u32, obj: u32) -> f32 {
    let mut best: f32 = 0.0;
    let mut n: u32 = 0;
    let mut d: f32 = 0.0;
    let mut child: u32 = 0;
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    let mut sub: u32 = 0;
    let mut v: f32 = 0.0;
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return best;
    __pc = 0;
    }
    2 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (count as i32)) { 8 } else { 1 };
    }
    4 => {
    let __t1 = v;
    best = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if (!((best as f64) > (v as f64))) { 4 } else { 2 };
    }
    6 => {
    v = g005b3b10_m_FUN_005b3b10_0(env, this_, sub);
    __pc = 5;
    }
    7 => {
    __pc = if (sub != PTR_NULL) { 6 } else { 2 };
    }
    8 => {
    sub = env.fix::<u32>(env.fix::<u32>(child + 160) + ((i as u32) * 4));
    __pc = 7;
    }
    9 => {
    i = 0;
    __pc = 3;
    }
    10 => {
    count = (env.fix::<u16>(child + 168) as i32);
    __pc = 9;
    }
    11 => {
    __pc = if (child != PTR_NULL) { 10 } else { 1 };
    }
    12 => {
    child = g005b3b10_vdisp_1(env, obj);
    __pc = 11;
    }
    13 => {
    let __t4 = env.fix::<u32>(n + 48);
    n = __t4;
    __pc = 14;
    }
    14 => {
    __pc = if (n != 0) { 17 } else { 12 };
    }
    15 => {
    let __t3 = d;
    best = __t3;
    __pc = 13;
    }
    16 => {
    __pc = if (!((best as f64) > (d as f64))) { 15 } else { 13 };
    }
    17 => {
    d = (env.x87_sub((env.fix::<f32>(n + 24) as f64), (env.fix::<f32>(n + 20) as f64)) as f32);
    __pc = 16;
    }
    18 => {
    n = env.fix::<u32>(obj + 12);
    __pc = 14;
    }
    19 => {
    best = ((-(1.0f32 as f64)) as f32);
    __pc = 18;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g005b3b10_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
