pub fn g007abac0_m_FUN_007abac0_0(env: &mut Env, this_: u32) -> u32 {
    let mut best: f32 = 0.0;
    let mut sel: u32 = 0;
    let mut v: f32 = 0.0;
    let mut __pc: u32 = 25;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return sel;
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(this_ + 76) as f64) > (best as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = v;
    best = __t1;
    __pc = 3;
    }
    5 => {
    let __t2 = env.fix::<u32>(this_ + 28);
    sel = __t2;
    __pc = 4;
    }
    6 => {
    __pc = if ((v as f64) > (best as f64)) { 5 } else { 3 };
    }
    7 => {
    let __t3 = env.fix::<f32>(this_ + 72);
    v = __t3;
    __pc = 6;
    }
    8 => {
    let __t4 = v;
    best = __t4;
    __pc = 7;
    }
    9 => {
    let __t5 = env.fix::<u32>(this_ + 24);
    sel = __t5;
    __pc = 8;
    }
    10 => {
    __pc = if ((v as f64) > (best as f64)) { 9 } else { 7 };
    }
    11 => {
    let __t6 = env.fix::<f32>(this_ + 68);
    v = __t6;
    __pc = 10;
    }
    12 => {
    let __t7 = v;
    best = __t7;
    __pc = 11;
    }
    13 => {
    let __t8 = env.fix::<u32>(this_ + 20);
    sel = __t8;
    __pc = 12;
    }
    14 => {
    __pc = if ((v as f64) > (best as f64)) { 13 } else { 11 };
    }
    15 => {
    let __t9 = env.fix::<f32>(this_ + 64);
    v = __t9;
    __pc = 14;
    }
    16 => {
    let __t10 = v;
    best = __t10;
    __pc = 15;
    }
    17 => {
    let __t11 = env.fix::<u32>(this_ + 16);
    sel = __t11;
    __pc = 16;
    }
    18 => {
    __pc = if ((v as f64) > (best as f64)) { 17 } else { 15 };
    }
    19 => {
    let __t12 = env.fix::<f32>(this_ + 60);
    v = __t12;
    __pc = 18;
    }
    20 => {
    let __t13 = v;
    best = __t13;
    __pc = 19;
    }
    21 => {
    let __t14 = env.fix::<u32>(this_ + 12);
    sel = __t14;
    __pc = 20;
    }
    22 => {
    __pc = if (!((v as f64) > (best as f64))) { 19 } else { 21 };
    }
    23 => {
    v = env.fix::<f32>(this_ + 56);
    __pc = 22;
    }
    24 => {
    sel = (0 as u32);
    __pc = 23;
    }
    25 => {
    best = 0.0f32;
    __pc = 24;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
