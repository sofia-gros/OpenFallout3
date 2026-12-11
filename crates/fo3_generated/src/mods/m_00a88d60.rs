pub fn g00a88d60_m_RemoveExpiredEntries_0(env: &mut Env, this_: u32, threshold: f32) -> () {
    let mut limit: f32 = 0.0;
    let mut iCount: i32 = 0;
    let mut index: i32 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 50;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 11;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if ((index as i32) >= (0 as i32)) { 2 } else { 0 };
    }
    4 => {
    index = ((index) - 1);
    __pc = 3;
    }
    5 => {
    env.set_fix::<i32>(this_ + 0, ((env.fix::<i32>(this_ + 0)) - 1));
    __pc = 4;
    }
    6 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 8) + ((index as u32) * 4)), __t1);
    __pc = 5;
    }
    7 => {
    let __t2 = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((index as u32) * 4));
    env.set_fix::<u32>(this_ + 12, __t2);
    __pc = 6;
    }
    8 => {
    return;
    __pc = 7;
    }
    9 => {
    __pc = if (!((env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((index as u32) * 4)) + 12) as f64) < (limit as f64))) { 8 } else { 7 };
    }
    10 => {
    return;
    __pc = 9;
    }
    11 => {
    __pc = if (!(env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((index as u32) * 4)) != PTR_NULL)) { 10 } else { 9 };
    }
    12 => {
    __pc = if ((index as i32) >= (0 as i32)) { 1 } else { 0 };
    }
    13 => {
    __pc = if ((index as i32) >= (3 as i32)) { 46 } else { 12 };
    }
    14 => {
    let __t3 = ((index as i32) - (4 as i32));
    index = __t3;
    __pc = 13;
    }
    15 => {
    env.set_fix::<i32>(this_ + 0, ((env.fix::<i32>(this_ + 0)) - 1));
    __pc = 14;
    }
    16 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 8) + ((((index as i32) - (3 as i32)) as u32) * 4)), __t4);
    __pc = 15;
    }
    17 => {
    let __t5 = entry;
    env.set_fix::<u32>(this_ + 12, __t5);
    __pc = 16;
    }
    18 => {
    return;
    __pc = 17;
    }
    19 => {
    __pc = if (!((env.fix::<f32>(entry + 12) as f64) < (limit as f64))) { 18 } else { 17 };
    }
    20 => {
    let __t6 = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((((index as i32) - (3 as i32)) as u32) * 4));
    entry = __t6;
    __pc = 19;
    }
    21 => {
    return;
    __pc = 20;
    }
    22 => {
    __pc = if (!(env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((((index as i32) - (3 as i32)) as u32) * 4)) != PTR_NULL)) { 21 } else { 20 };
    }
    23 => {
    env.set_fix::<i32>(this_ + 0, ((env.fix::<i32>(this_ + 0)) - 1));
    __pc = 22;
    }
    24 => {
    let __t7 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 8) + ((((index as i32) - (2 as i32)) as u32) * 4)), __t7);
    __pc = 23;
    }
    25 => {
    let __t8 = entry;
    env.set_fix::<u32>(this_ + 12, __t8);
    __pc = 24;
    }
    26 => {
    return;
    __pc = 25;
    }
    27 => {
    __pc = if (!((env.fix::<f32>(entry + 12) as f64) < (limit as f64))) { 26 } else { 25 };
    }
    28 => {
    let __t9 = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((((index as i32) - (2 as i32)) as u32) * 4));
    entry = __t9;
    __pc = 27;
    }
    29 => {
    return;
    __pc = 28;
    }
    30 => {
    __pc = if (!(env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((((index as i32) - (2 as i32)) as u32) * 4)) != PTR_NULL)) { 29 } else { 28 };
    }
    31 => {
    env.set_fix::<i32>(this_ + 0, ((env.fix::<i32>(this_ + 0)) - 1));
    __pc = 30;
    }
    32 => {
    let __t10 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 8) + ((((index as i32) - (1 as i32)) as u32) * 4)), __t10);
    __pc = 31;
    }
    33 => {
    let __t11 = entry;
    env.set_fix::<u32>(this_ + 12, __t11);
    __pc = 32;
    }
    34 => {
    return;
    __pc = 33;
    }
    35 => {
    __pc = if (!((env.fix::<f32>(entry + 12) as f64) < (limit as f64))) { 34 } else { 33 };
    }
    36 => {
    let __t12 = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((((index as i32) - (1 as i32)) as u32) * 4));
    entry = __t12;
    __pc = 35;
    }
    37 => {
    return;
    __pc = 36;
    }
    38 => {
    __pc = if (!(env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((((index as i32) - (1 as i32)) as u32) * 4)) != PTR_NULL)) { 37 } else { 36 };
    }
    39 => {
    env.set_fix::<i32>(this_ + 0, ((env.fix::<i32>(this_ + 0)) - 1));
    __pc = 38;
    }
    40 => {
    let __t13 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 8) + ((index as u32) * 4)), __t13);
    __pc = 39;
    }
    41 => {
    let __t14 = entry;
    env.set_fix::<u32>(this_ + 12, __t14);
    __pc = 40;
    }
    42 => {
    return;
    __pc = 41;
    }
    43 => {
    __pc = if (!((env.fix::<f32>(entry + 12) as f64) < (limit as f64))) { 42 } else { 41 };
    }
    44 => {
    entry = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((index as u32) * 4));
    __pc = 43;
    }
    45 => {
    return;
    __pc = 44;
    }
    46 => {
    __pc = if (!(env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((index as u32) * 4)) != PTR_NULL)) { 45 } else { 44 };
    }
    47 => {
    __pc = if (((((index as i32) + (1 as i32)) as i32) >= (4 as i32)) && ((((iCount as i32) - (1 as i32)) as i32) == (index as i32))) { 46 } else { 12 };
    }
    48 => {
    index = ((iCount as i32) - (1 as i32));
    __pc = 47;
    }
    49 => {
    iCount = env.fix::<i32>(this_ + 0);
    __pc = 48;
    }
    50 => {
    limit = threshold;
    __pc = 49;
    }
    _ => { break; }
    }
    }
}
