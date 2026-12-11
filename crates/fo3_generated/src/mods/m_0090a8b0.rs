pub fn g0090a8b0_m_SetPreset_1(env: &mut Env, this_: u32, preset: i32) -> () {
    let mut __pc: u32 = 37;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = env.g::<f32>(147);
    env.set_fix::<f32>(this_ + 120, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.g::<f32>(145);
    env.set_fix::<f32>(this_ + 116, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 8;
    env.set_fix::<i32>(this_ + 124, __t3);
    __pc = 3;
    }
    5 => {
    __pc = 0;
    }
    6 => {
    let __t4 = 1.0f32;
    env.set_fix::<f32>(this_ + 120, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = 8;
    env.set_fix::<i32>(this_ + 124, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = env.g::<f32>(146);
    env.set_fix::<f32>(this_ + 116, __t6);
    __pc = 7;
    }
    9 => {
    __pc = 0;
    }
    10 => {
    let __t7 = env.g::<f32>(145);
    env.set_fix::<f32>(this_ + 120, __t7);
    __pc = 9;
    }
    11 => {
    let __t8 = 8;
    env.set_fix::<i32>(this_ + 124, __t8);
    __pc = 10;
    }
    12 => {
    let __t9 = env.g::<f32>(144);
    env.set_fix::<f32>(this_ + 116, __t9);
    __pc = 11;
    }
    13 => {
    __pc = 0;
    }
    14 => {
    let __t10 = env.g::<f32>(147);
    env.set_fix::<f32>(this_ + 120, __t10);
    __pc = 13;
    }
    15 => {
    let __t11 = env.g::<f32>(145);
    env.set_fix::<f32>(this_ + 116, __t11);
    __pc = 14;
    }
    16 => {
    let __t12 = 4;
    env.set_fix::<i32>(this_ + 124, __t12);
    __pc = 15;
    }
    17 => {
    __pc = 0;
    }
    18 => {
    let __t13 = 1.0f32;
    env.set_fix::<f32>(this_ + 120, __t13);
    __pc = 17;
    }
    19 => {
    let __t14 = 4;
    env.set_fix::<i32>(this_ + 124, __t14);
    __pc = 18;
    }
    20 => {
    let __t15 = env.g::<f32>(146);
    env.set_fix::<f32>(this_ + 116, __t15);
    __pc = 19;
    }
    21 => {
    __pc = 0;
    }
    22 => {
    let __t16 = env.g::<f32>(145);
    env.set_fix::<f32>(this_ + 120, __t16);
    __pc = 21;
    }
    23 => {
    let __t17 = 4;
    env.set_fix::<i32>(this_ + 124, __t17);
    __pc = 22;
    }
    24 => {
    let __t18 = env.g::<f32>(144);
    env.set_fix::<f32>(this_ + 116, __t18);
    __pc = 23;
    }
    25 => {
    __pc = 0;
    }
    26 => {
    let __t19 = env.g::<f32>(147);
    env.set_fix::<f32>(this_ + 120, __t19);
    __pc = 25;
    }
    27 => {
    let __t20 = env.g::<f32>(145);
    env.set_fix::<f32>(this_ + 116, __t20);
    __pc = 26;
    }
    28 => {
    let __t21 = 2;
    env.set_fix::<i32>(this_ + 124, __t21);
    __pc = 27;
    }
    29 => {
    __pc = 0;
    }
    30 => {
    let __t22 = 1.0f32;
    env.set_fix::<f32>(this_ + 120, __t22);
    __pc = 29;
    }
    31 => {
    let __t23 = 2;
    env.set_fix::<i32>(this_ + 124, __t23);
    __pc = 30;
    }
    32 => {
    let __t24 = env.g::<f32>(146);
    env.set_fix::<f32>(this_ + 116, __t24);
    __pc = 31;
    }
    33 => {
    __pc = 0;
    }
    34 => {
    let __t25 = env.g::<f32>(145);
    env.set_fix::<f32>(this_ + 120, __t25);
    __pc = 33;
    }
    35 => {
    let __t26 = 2;
    env.set_fix::<i32>(this_ + 124, __t26);
    __pc = 34;
    }
    36 => {
    let __t27 = env.g::<f32>(144);
    env.set_fix::<f32>(this_ + 116, __t27);
    __pc = 35;
    }
    37 => {
    let __sw: i64 = ((preset as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 36 } else if __sw == ((2 as i64) as i64) { 32 } else if __sw == ((3 as i64) as i64) { 28 } else if __sw == ((4 as i64) as i64) { 24 } else if __sw == ((5 as i64) as i64) { 20 } else if __sw == ((6 as i64) as i64) { 16 } else if __sw == ((7 as i64) as i64) { 12 } else if __sw == ((8 as i64) as i64) { 8 } else if __sw == ((9 as i64) as i64) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g0090a8b0_m_SetPreset_0(env: &mut Env, this_: u32, preset: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
