pub fn g004cb170_m_FUN_004cb170_0(env: &mut Env, this_: u32, type_: u8, idx: u16) -> u32 {
    let mut result: u32 = 0;
    let mut best: f32 = 0.0;
    let mut bestIdx: i32 = 0;
    let mut i: u32 = 0;
    let mut n: u16 = 0;
    let mut cur: f32 = 0.0;
    let mut q: u32 = 0;
    let mut j: u16 = 0;
    let mut r: u32 = 0;
    let mut __pc: u32 = 25;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = q;
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<u32>((env.fix::<u32>(this_ + 40) + 32) + ((type_ as u32) * 4));
    q = __t2;
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 40) != PTR_NULL) { 3 } else { 2 };
    }
    5 => {
    q = (0 as u32);
    __pc = 4;
    }
    6 => {
    let __t3 = r;
    result = __t3;
    __pc = 1;
    }
    7 => {
    let __t4 = env.fix::<u32>(env.fix::<u32>((env.fix::<u32>(this_ + 40) + 48) + ((type_ as u32) * 4)) + ((j as u32) * 4));
    r = __t4;
    __pc = 6;
    }
    8 => {
    __pc = if ((((j as i32) < (6 as i32)) && (env.fix::<u32>(this_ + 40) != PTR_NULL)) && (env.fix::<u32>((env.fix::<u32>(this_ + 40) + 48) + ((type_ as u32) * 4)) != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    r = (0 as u32);
    __pc = 8;
    }
    10 => {
    j = (((bestIdx as i32) - (1 as i32)) as u16);
    __pc = 9;
    }
    11 => {
    __pc = if ((bestIdx as i32) == (0 as i32)) { 5 } else { 10 };
    }
    12 => {
    let __t8 = i;
    i = ((__t8) + 1);
    __pc = 13;
    }
    13 => {
    __pc = if ((i as u32) < (6 as u32)) { 20 } else { 11 };
    }
    14 => {
    let __t5 = (i as i32);
    bestIdx = __t5;
    __pc = 12;
    }
    15 => {
    let __t6 = cur;
    best = __t6;
    __pc = 14;
    }
    16 => {
    __pc = if ((cur as f64) > (best as f64)) { 15 } else { 12 };
    }
    17 => {
    let __t7 = env.fix::<f32>(env.fix::<u32>(env.fix::<u32>((env.fix::<u32>(this_ + 40) + 64) + ((type_ as u32) * 4)) + ((idx as u32) * 4)) + ((n as u32) * 4));
    cur = __t7;
    __pc = 16;
    }
    18 => {
    __pc = if ((((n as i32) < (6 as i32)) && (env.fix::<u32>(this_ + 40) != PTR_NULL)) && (env.fix::<u32>((env.fix::<u32>(this_ + 40) + 64) + ((type_ as u32) * 4)) != PTR_NULL)) { 17 } else { 16 };
    }
    19 => {
    cur = 0.0f32;
    __pc = 18;
    }
    20 => {
    n = (i as u16);
    __pc = 19;
    }
    21 => {
    i = (0 as u32);
    __pc = 13;
    }
    22 => {
    bestIdx = 0;
    __pc = 21;
    }
    23 => {
    best = env.g::<f32>(208);
    __pc = 22;
    }
    24 => {
    __pc = if (((type_ as i32) < (4 as i32)) && ((idx as i32) < (289 as i32))) { 23 } else { 1 };
    }
    25 => {
    result = (0 as u32);
    __pc = 24;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
