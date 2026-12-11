pub fn g00c74fb0_m_FUN_00c74fb0_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut diff: bool = false;
    let mut i: u32 = 0;
    let mut __pc: u32 = 48;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 4;
    }
    2 => {
    __pc = 3;
    }
    3 => {
    return diff;
    __pc = 0;
    }
    4 => {
    let __t1 = true;
    diff = __t1;
    __pc = 2;
    }
    5 => {
    __pc = 2;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if ((env.fix::<f32>(this_ + 52) as f64) != (env.fix::<f32>(other + 52) as f64)) { 6 } else { 5 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if ((env.fix::<i32>(this_ + 60) as i32) != (env.fix::<i32>(other + 60) as i32)) { 8 } else { 7 };
    }
    10 => {
    __pc = 1;
    }
    11 => {
    __pc = if ((env.fix::<i32>(this_ + 56) as i32) != (env.fix::<i32>(other + 56) as i32)) { 10 } else { 9 };
    }
    12 => {
    __pc = 1;
    }
    13 => {
    __pc = if ((env.fix::<f32>(this_ + 48) as f64) != (env.fix::<f32>(other + 48) as f64)) { 12 } else { 11 };
    }
    14 => {
    __pc = 1;
    }
    15 => {
    __pc = if ((env.fix::<f32>(this_ + 44) as f64) != (env.fix::<f32>(other + 44) as f64)) { 14 } else { 13 };
    }
    16 => {
    __pc = 1;
    }
    17 => {
    __pc = if ((env.fix::<f32>(this_ + 40) as f64) != (env.fix::<f32>(other + 40) as f64)) { 16 } else { 15 };
    }
    18 => {
    __pc = 1;
    }
    19 => {
    __pc = if ((env.fix::<f32>(this_ + 36) as f64) != (env.fix::<f32>(other + 36) as f64)) { 18 } else { 17 };
    }
    20 => {
    __pc = 1;
    }
    21 => {
    __pc = if ((env.fix::<f32>(this_ + 32) as f64) != (env.fix::<f32>(other + 32) as f64)) { 20 } else { 19 };
    }
    22 => {
    __pc = 1;
    }
    23 => {
    __pc = if ((env.fix::<f32>(this_ + 28) as f64) != (env.fix::<f32>(other + 28) as f64)) { 22 } else { 21 };
    }
    24 => {
    __pc = 1;
    }
    25 => {
    __pc = if ((env.fix::<f32>(this_ + 24) as f64) != (env.fix::<f32>(other + 24) as f64)) { 24 } else { 23 };
    }
    26 => {
    __pc = 1;
    }
    27 => {
    __pc = if ((env.fix::<f32>(this_ + 20) as f64) != (env.fix::<f32>(other + 20) as f64)) { 26 } else { 25 };
    }
    28 => {
    __pc = 1;
    }
    29 => {
    __pc = if ((env.fix::<f32>(this_ + 16) as f64) != (env.fix::<f32>(other + 16) as f64)) { 28 } else { 27 };
    }
    30 => {
    __pc = 1;
    }
    31 => {
    __pc = if ((env.fix::<f32>(this_ + 12) as f64) != (env.fix::<f32>(other + 12) as f64)) { 30 } else { 29 };
    }
    32 => {
    __pc = 1;
    }
    33 => {
    __pc = if ((env.fix::<f32>(this_ + 8) as f64) != (env.fix::<f32>(other + 8) as f64)) { 32 } else { 31 };
    }
    34 => {
    __pc = 1;
    }
    35 => {
    __pc = if ((env.fix::<f32>(this_ + 4) as f64) != (env.fix::<f32>(other + 4) as f64)) { 34 } else { 33 };
    }
    36 => {
    __pc = 1;
    }
    37 => {
    __pc = if ((env.fix::<u8>(this_ + 0) as u8) != (env.fix::<u8>(other + 0) as u8)) { 36 } else { 35 };
    }
    38 => {
    __pc = 1;
    }
    39 => {
    __pc = if diff { 38 } else { 37 };
    }
    40 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 72) as u32)) { 44 } else { 39 };
    }
    41 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 40;
    }
    42 => {
    let __t3 = ((env.fix::<u16>(env.fix::<u32>(this_ + 68) + ((i as u32) * 2)) as u16) != (env.fix::<u16>(env.fix::<u32>(other + 68) + ((i as u32) * 2)) as u16));
    diff = __t3;
    __pc = 41;
    }
    43 => {
    __pc = 1;
    }
    44 => {
    __pc = if diff { 43 } else { 42 };
    }
    45 => {
    i = (0 as u32);
    __pc = 40;
    }
    46 => {
    __pc = 1;
    }
    47 => {
    __pc = if ((env.fix::<u32>(this_ + 72) as u32) != (env.fix::<u32>(other + 72) as u32)) { 46 } else { 45 };
    }
    48 => {
    diff = false;
    __pc = 47;
    }
    _ => { break; }
    }
    }
    return false;
}
