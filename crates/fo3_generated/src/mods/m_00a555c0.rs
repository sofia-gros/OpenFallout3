pub fn g00a555c0_m_FUN_00a555c0_0(env: &mut Env, this_: u32, mut t: f32, p2: u32, out: u32) -> bool {
    let mut tgt: u32 = 0;
    let mut pCachedQuad: u32 = 0;
    let mut __pc: u32 = 29;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i32>(pCachedQuad + 12);
    env.set_fix::<i32>(out + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>(pCachedQuad + 8);
    env.set_fix::<i32>(out + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<i32>(pCachedQuad + 4);
    env.set_fix::<i32>(out + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<i32>(pCachedQuad + 0);
    env.set_fix::<i32>(out + 0, __t4);
    __pc = 4;
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    let __t5 = env.fix::<i32>(out + 12);
    env.set_fix::<i32>(pCachedQuad + 12, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = env.fix::<i32>(out + 8);
    env.set_fix::<i32>(pCachedQuad + 8, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = env.fix::<i32>(out + 4);
    env.set_fix::<i32>(pCachedQuad + 4, __t7);
    __pc = 8;
    }
    10 => {
    let __t8 = env.fix::<i32>((out + 0));
    env.set_fix::<i32>(pCachedQuad + 0, __t8);
    __pc = 9;
    }
    11 => {
    let __t9 = env.g::<i32>(4);
    env.set_fix::<i32>((out + 12), __t9);
    __pc = 10;
    }
    12 => {
    let __t10 = env.g::<i32>(3);
    env.set_fix::<i32>(out + 8, __t10);
    __pc = 11;
    }
    13 => {
    let __t11 = env.g::<i32>(2);
    env.set_fix::<i32>(out + 4, __t11);
    __pc = 12;
    }
    14 => {
    let __t12 = env.g::<i32>(1);
    env.set_fix::<i32>(out + 0, __t12);
    __pc = 13;
    }
    15 => {
    __pc = if ((g00a555c0_vdisp_1(env, tgt, t, p2, pCachedQuad) as bool) == (false as bool)) { 14 } else { 5 };
    }
    16 => {
    pCachedQuad = (this_ + 48);
    __pc = 15;
    }
    17 => {
    tgt = env.fix::<u32>(this_ + 24);
    __pc = 16;
    }
    18 => {
    return false;
    __pc = 17;
    }
    19 => {
    let __t13 = env.fix::<i32>(out + 12);
    env.set_fix::<i32>((this_ + 48) + 12, __t13);
    __pc = 18;
    }
    20 => {
    let __t14 = env.fix::<i32>(out + 8);
    env.set_fix::<i32>((this_ + 48) + 8, __t14);
    __pc = 19;
    }
    21 => {
    let __t15 = env.fix::<i32>(out + 4);
    env.set_fix::<i32>((this_ + 48) + 4, __t15);
    __pc = 20;
    }
    22 => {
    let __t16 = env.fix::<i32>(out + 0);
    env.set_fix::<i32>((this_ + 48) + 0, __t16);
    __pc = 21;
    }
    23 => {
    let __t17 = env.g::<i32>(4);
    env.set_fix::<i32>(out + 12, __t17);
    __pc = 22;
    }
    24 => {
    let __t18 = env.g::<i32>(3);
    env.set_fix::<i32>(out + 8, __t18);
    __pc = 23;
    }
    25 => {
    let __t19 = env.g::<i32>(2);
    env.set_fix::<i32>(out + 4, __t19);
    __pc = 24;
    }
    26 => {
    let __t20 = env.g::<i32>(1);
    env.set_fix::<i32>(out + 0, __t20);
    __pc = 25;
    }
    27 => {
    __pc = if ((t as f64) == (env.g::<f32>(7) as f64)) { 26 } else { 17 };
    }
    28 => {
    let __t21 = env.fix::<f32>(this_ + 32);
    t = __t21;
    __pc = 27;
    }
    29 => {
    __pc = if ((((env.fix::<u8>(this_ + 12) as i32) & (1 as i32)) as i32) != (0 as i32)) { 28 } else { 27 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a555c0_vdisp_1(env: &mut Env, obj: u32, a0: f32, a1: u32, a2: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
