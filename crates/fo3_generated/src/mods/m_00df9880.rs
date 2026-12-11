pub fn g00df9880_fn_0(env: &mut Env, uiUnused: u32, param_2: u32, param_3: u32, param_4: u32) -> u32 {
    let mut src: u32 = 0;
    let mut dst: u32 = 0;
    let mut i: i32 = 0;
    let mut p3: u32 = 0;
    let mut __pc: u32 = 26;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    return (1 as u32);
    __pc = 2;
    }
    4 => {
    let __t1 = 0;
    env.set_fix::<i32>(p3 + 48, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = ((env.fix::<i32>(p3 + 36) as i32) + (((env.fix::<i32>(p3 + 32) as i32) * (64 as i32)) as i32));
    env.set_fix::<i32>(p3 + 36, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = ((env.fix::<i32>(p3 + 40) as i32) - (env.fix::<i32>(p3 + 32) as i32));
    env.set_fix::<i32>(p3 + 40, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = env.fix::<i32>(p3 + 32);
    env.set_fix::<i32>((param_4 + ((((40 as i32) / (4 as i32)) as u32) * 4)), __t4);
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<i32>(p3 + 40) as i32) > (env.fix::<i32>(p3 + 32) as i32)) { 7 } else { 2 };
    }
    9 => {
    return (0 as u32);
    __pc = 8;
    }
    10 => {
    return (1 as u32);
    __pc = 9;
    }
    11 => {
    let __t5 = ((env.fix::<i32>(p3 + 36) as i32) + (((env.fix::<i32>(p3 + 32) as i32) * (80 as i32)) as i32));
    env.set_fix::<i32>(p3 + 36, __t5);
    __pc = 10;
    }
    12 => {
    let __t6 = ((env.fix::<i32>(p3 + 40) as i32) - (env.fix::<i32>(p3 + 32) as i32));
    env.set_fix::<i32>(p3 + 40, __t6);
    __pc = 11;
    }
    13 => {
    let __t7 = env.fix::<i32>(p3 + 32);
    env.set_fix::<i32>((param_4 + ((((40 as i32) / (4 as i32)) as u32) * 4)), __t7);
    __pc = 12;
    }
    14 => {
    __pc = if ((env.fix::<i32>(p3 + 40) as i32) > (env.fix::<i32>(p3 + 32) as i32)) { 13 } else { 9 };
    }
    15 => {
    let __sw: i64 = ((env.fix::<u8>(p3 + 0) as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 14 } else if __sw == ((1 as i64) as i64) { 8 } else { 1 };
    }
    16 => {
    p3 = (param_3 as u32);
    __pc = 15;
    }
    17 => {
    i = ((i) - 1);
    __pc = if ((((i) - 1) as i32) > (0 as i32)) { 23 } else { 16 };
    }
    18 => {
    let __t8 = env.ptr_add(dst, (((4 as i64)) * 4));
    dst = __t8;
    __pc = 17;
    }
    19 => {
    let __t9 = env.ptr_add(src, (((4 as i64)) * 4));
    src = __t9;
    __pc = 18;
    }
    20 => {
    let __t10 = env.fix::<i32>(src + ((3 as u32) * 4));
    env.set_fix::<i32>((dst + ((3 as u32) * 4)), __t10);
    __pc = 19;
    }
    21 => {
    let __t11 = env.fix::<i32>(src + ((2 as u32) * 4));
    env.set_fix::<i32>((dst + ((2 as u32) * 4)), __t11);
    __pc = 20;
    }
    22 => {
    let __t12 = env.fix::<i32>(src + ((1 as u32) * 4));
    env.set_fix::<i32>((dst + ((1 as u32) * 4)), __t12);
    __pc = 21;
    }
    23 => {
    let __t13 = env.fix::<i32>(src + ((0 as u32) * 4));
    env.set_fix::<i32>((dst + ((0 as u32) * 4)), __t13);
    __pc = 22;
    }
    24 => {
    i = 8;
    __pc = 23;
    }
    25 => {
    dst = param_4;
    __pc = 24;
    }
    26 => {
    src = (param_3 as u32);
    __pc = 25;
    }
    _ => { break; }
    }
    }
    return 0;
}
