pub fn g00616350_m_FUN_00616350_0(env: &mut Env, this_: u32, out: u32) -> u32 {
    let mut v: f32 = 0.0;
    let mut w: f32 = 0.0;
    let mut __pc: u32 = 27;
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
    let __t1 = w;
    env.set_fix::<f32>(out + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = v;
    env.set_fix::<f32>(out + 0, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 0.0f32;
    v = __t3;
    __pc = 3;
    }
    5 => {
    let __t4 = 0.0f32;
    w = __t4;
    __pc = 4;
    }
    6 => {
    return out;
    __pc = 5;
    }
    7 => {
    let __t5 = w;
    env.set_fix::<f32>(out + 4, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = v;
    env.set_fix::<f32>(out + 0, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = 0.5f32;
    w = __t7;
    __pc = 8;
    }
    10 => {
    let __t8 = 0.0f32;
    v = __t8;
    __pc = 9;
    }
    11 => {
    return out;
    __pc = 10;
    }
    12 => {
    let __t9 = w;
    env.set_fix::<f32>(out + 4, __t9);
    __pc = 11;
    }
    13 => {
    let __t10 = v;
    env.set_fix::<f32>(out + 0, __t10);
    __pc = 12;
    }
    14 => {
    let __t11 = 0.0f32;
    w = __t11;
    __pc = 13;
    }
    15 => {
    let __t12 = 0.0f32;
    v = __t12;
    __pc = 14;
    }
    16 => {
    return out;
    __pc = 15;
    }
    17 => {
    let __t13 = w;
    env.set_fix::<f32>(out + 4, __t13);
    __pc = 16;
    }
    18 => {
    let __t14 = v;
    env.set_fix::<f32>(out + 0, __t14);
    __pc = 17;
    }
    19 => {
    let __t15 = 0.5f32;
    w = __t15;
    __pc = 18;
    }
    20 => {
    let __t16 = 0.5f32;
    v = __t16;
    __pc = 19;
    }
    21 => {
    return out;
    __pc = 20;
    }
    22 => {
    let __t17 = w;
    env.set_fix::<f32>(out + 4, __t17);
    __pc = 21;
    }
    23 => {
    let __t18 = v;
    env.set_fix::<f32>(out + 0, __t18);
    __pc = 22;
    }
    24 => {
    let __t19 = 0.0f32;
    w = __t19;
    __pc = 23;
    }
    25 => {
    let __t20 = 0.5f32;
    v = __t20;
    __pc = 24;
    }
    26 => {
    let __sw: i64 = ((env.fix::<u32>(this_ + 88) as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 25 } else if __sw == ((3 as i64) as i64) { 20 } else if __sw == ((2 as i64) as i64) { 15 } else if __sw == ((4 as i64) as i64) { 10 } else { 5 };
    }
    27 => {
    __pc = 26;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
