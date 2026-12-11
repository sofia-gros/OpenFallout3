pub fn g00db04a0_fn_2(env: &mut Env, a: u32, b: u32, mut out: u32, end: u32, mut skipped: u32) -> u32 {
    let mut __pc: u32 = 6;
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
    out = env.ptr_add(out, 8);
    __pc = 1;
    }
    3 => {
    let __t1 = env.fix::<u32>(b + 12);
    env.set_fix::<u32>(out + 4, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = env.fix::<u32>(a + 12);
    env.set_fix::<u32>(out + 0, __t2);
    __pc = 3;
    }
    5 => {
    skipped = env.ptr_add(skipped, 4);
    __pc = 1;
    }
    6 => {
    __pc = if (env.ptr_key(out) < env.ptr_key(end)) { 4 } else { 5 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00db04a0_fn_3(env: &mut Env, a: u32, b: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((((((env.fix::<u32>(a + 20) as u32) - (env.fix::<u32>(b + 4) as u32)) as u32) | (((env.fix::<u32>(a + 24) as u32) - (env.fix::<u32>(b + 8) as u32)) as u32)) as u32) | (((env.fix::<u32>(b + 20) as u32) - (env.fix::<u32>(a + 4) as u32)) as u32)) as u32) | (((env.fix::<u32>(b + 24) as u32) - (env.fix::<u32>(a + 8) as u32)) as u32)) as u32) & (2147483648 as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00db04a0_fn_1(env: &mut Env, bounds: u32, mut scan: u32, mut out: u32, end: u32, skipped: u32) -> u32 {
    let mut maxX: u32 = 0;
    let mut d0: u32 = 0;
    let mut d1: u32 = 0;
    let mut d2: u32 = 0;
    let mut d3: u32 = 0;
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
    __pc = if ((env.fix::<u32>(scan + 0) as u32) < (maxX as u32)) { 16 } else { 1 };
    }
    3 => {
    let __t1 = env.ptr_add(scan, (((4 as i64)) * 32));
    scan = __t1;
    __pc = 2;
    }
    4 => {
    let __t2: u32 = env.alloc(4);
    env.set_fix::<i32>(__t2, (skipped as i32));
    let __t3 = g00db04a0_fn_2(env, bounds, (scan + ((3 as u32) * 32)), out, end, __t2);
    out = __t3;
    __pc = 3;
    }
    5 => {
    __pc = if ((!(d3 != 0)) && ((env.fix::<u32>((scan + ((3 as u32) * 32)) + 0) as u32) <= (maxX as u32))) { 4 } else { 3 };
    }
    6 => {
    let __t4: u32 = env.alloc(4);
    env.set_fix::<i32>(__t4, (skipped as i32));
    let __t5 = g00db04a0_fn_2(env, bounds, (scan + ((2 as u32) * 32)), out, end, __t4);
    out = __t5;
    __pc = 5;
    }
    7 => {
    __pc = if ((!(d2 != 0)) && ((env.fix::<u32>((scan + ((2 as u32) * 32)) + 0) as u32) <= (maxX as u32))) { 6 } else { 5 };
    }
    8 => {
    let __t6: u32 = env.alloc(4);
    env.set_fix::<i32>(__t6, (skipped as i32));
    let __t7 = g00db04a0_fn_2(env, bounds, (scan + ((1 as u32) * 32)), out, end, __t6);
    out = __t7;
    __pc = 7;
    }
    9 => {
    __pc = if ((!(d1 != 0)) && ((env.fix::<u32>((scan + ((1 as u32) * 32)) + 0) as u32) <= (maxX as u32))) { 8 } else { 7 };
    }
    10 => {
    let __t8: u32 = env.alloc(4);
    env.set_fix::<i32>(__t8, (skipped as i32));
    let __t9 = g00db04a0_fn_2(env, bounds, (scan + ((0 as u32) * 32)), out, end, __t8);
    out = __t9;
    __pc = 9;
    }
    11 => {
    __pc = if (!(d0 != 0)) { 10 } else { 9 };
    }
    12 => {
    __pc = if (!(((((((d0 as u32) & (d1 as u32)) as u32) & (d2 as u32)) as u32) & (d3 as u32)) != 0)) { 11 } else { 3 };
    }
    13 => {
    d3 = g00db04a0_fn_3(env, bounds, (scan + ((3 as u32) * 32)));
    __pc = 12;
    }
    14 => {
    d2 = g00db04a0_fn_3(env, bounds, (scan + ((2 as u32) * 32)));
    __pc = 13;
    }
    15 => {
    d1 = g00db04a0_fn_3(env, bounds, (scan + ((1 as u32) * 32)));
    __pc = 14;
    }
    16 => {
    d0 = g00db04a0_fn_3(env, bounds, (scan + ((0 as u32) * 32)));
    __pc = 15;
    }
    17 => {
    maxX = env.fix::<u32>(bounds + 16);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00db04a0_fn_0(env: &mut Env, mut bounds: u32, mut count: i32, pairs: u32, capacity: i32, mut skipped: u32) -> i32 {
    let mut end: u32 = 0;
    let mut out: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((env.ptr_key(out) - env.ptr_key(pairs)) / 8) as i32);
    __pc = 0;
    }
    2 => {
    count = ((count) - 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((count as i32) > (0 as i32)) { 5 } else { 1 };
    }
    4 => {
    bounds = env.ptr_add(bounds, 32);
    __pc = 2;
    }
    5 => {
    let __t1: u32 = env.alloc(4);
    env.set_fix::<i32>(__t1, (skipped as i32));
    let __t2 = g00db04a0_fn_1(env, bounds, env.ptr_add(bounds, (((1 as i64)) * 32)), out, end, __t1);
    out = __t2;
    __pc = 4;
    }
    6 => {
    count = ((count) - 1);
    __pc = 3;
    }
    7 => {
    let __t3 = 0;
    skipped = __t3;
    __pc = 6;
    }
    8 => {
    out = pairs;
    __pc = 7;
    }
    9 => {
    end = env.ptr_add(pairs, (((capacity as i64)) * 8));
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0;
}
