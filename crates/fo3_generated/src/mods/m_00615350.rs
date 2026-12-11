pub fn g00615350_m_FUN_006160d0_3(env: &mut Env, this_: u32, point: u32) -> bool {
    let mut radius: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut x: f32 = 0.0;
    let mut __pc: u32 = 8;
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
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((x as f64) > (radius as f64)) { 2 } else { 1 };
    }
    4 => {
    x = ((env.x87_sub((env.fix::<f32>(point + 0) as f64), (env.fix::<f32>((this_ + 52) + 0) as f64)) as f32)).abs();
    __pc = 3;
    }
    5 => {
    return false;
    __pc = 4;
    }
    6 => {
    __pc = if ((y as f64) > (radius as f64)) { 5 } else { 4 };
    }
    7 => {
    y = ((env.x87_sub((env.fix::<f32>(point + 4) as f64), (env.fix::<f32>((this_ + 52) + 4) as f64)) as f32)).abs();
    __pc = 6;
    }
    8 => {
    radius = ((((env.fix::<u32>(this_ + 4) as f32) as f64) * (env.g::<f64>(90) as f64)) as f32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00615350_m_FUN_00616150_2(env: &mut Env, this_: u32, param: i32) -> u32 {
    let mut result: u32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 12;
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
    let __t1 = (env.fix::<u32>(this_ + 16) as u32);
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as i32) < (4 as i32)) { 7 } else { 1 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    __pc = if (result != PTR_NULL) { 5 } else { 3 };
    }
    7 => {
    let __t2 = g00615350_m_FUN_00616150_2(env, env.fix::<u32>((this_ + 32) + ((i as u32) * 4)), param);
    result = __t2;
    __pc = 6;
    }
    8 => {
    i = 0;
    __pc = 4;
    }
    9 => {
    __pc = if (env.fix::<u32>((this_ + 32) + ((0 as u32) * 4)) != PTR_NULL) { 8 } else { 1 };
    }
    10 => {
    __pc = if (((env.fix::<u32>(this_ + 16) != PTR_NULL) && (env.fix::<u8>(env.fix::<u32>(this_ + 16) + 40) != 0)) && (!(env.fix::<u8>(this_ + 93) != 0))) { 2 } else { 9 };
    }
    11 => {
    __pc = if g00615350_m_FUN_006160d0_3(env, this_, (param as u32)) { 10 } else { 1 };
    }
    12 => {
    result = (0 as u32);
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00615350_m_FUN_00616150_1(env: &mut Env, this_: u32, param: i32) -> u32 {
    let mut result: u32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 12;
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
    let __t1 = (env.fix::<u32>(this_ + 16) as u32);
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as i32) < (4 as i32)) { 7 } else { 1 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    __pc = if (result != PTR_NULL) { 5 } else { 3 };
    }
    7 => {
    let __t2 = g00615350_m_FUN_00616150_2(env, env.fix::<u32>((this_ + 32) + ((i as u32) * 4)), param);
    result = __t2;
    __pc = 6;
    }
    8 => {
    i = 0;
    __pc = 4;
    }
    9 => {
    __pc = if (env.fix::<u32>((this_ + 32) + ((0 as u32) * 4)) != PTR_NULL) { 8 } else { 1 };
    }
    10 => {
    __pc = if (((env.fix::<u32>(this_ + 16) != PTR_NULL) && (env.fix::<u8>(env.fix::<u32>(this_ + 16) + 40) != 0)) && (!(env.fix::<u8>(this_ + 93) != 0))) { 2 } else { 9 };
    }
    11 => {
    __pc = if g00615350_m_FUN_006160d0_3(env, this_, (param as u32)) { 10 } else { 1 };
    }
    12 => {
    result = (0 as u32);
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00615350_m_FUN_00615350_0(env: &mut Env, this_: u32, a: i32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (g00615350_m_FUN_00616150_1(env, env.fix::<u32>(this_ + 4), a) as i32);
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 0;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 4) != PTR_NULL) { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
    return 0;
}
