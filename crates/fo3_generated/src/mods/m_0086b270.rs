pub fn g0086b270_m_GetPivotValue_1(env: &mut Env, this_: u32, left: i32, right: i32) -> f32 {
    let mut mid: i32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((mid as u32) * 4));
    __pc = 0;
    }
    2 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((right as u32) * 4));
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((mid as u32) * 4)) as f64) < (env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((right as u32) * 4)) as f64)) { 2 } else { 1 };
    }
    4 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((left as u32) * 4));
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((left as u32) * 4)) as f64) < (env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((right as u32) * 4)) as f64)) { 4 } else { 3 };
    }
    6 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((left as u32) * 4));
    __pc = 5;
    }
    7 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((right as u32) * 4));
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((left as u32) * 4)) as f64) < (env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((right as u32) * 4)) as f64)) { 7 } else { 6 };
    }
    9 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((mid as u32) * 4));
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((mid as u32) * 4)) as f64) < (env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((right as u32) * 4)) as f64)) { 9 } else { 8 };
    }
    11 => {
    __pc = if ((env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((left as u32) * 4)) as f64) < (env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((mid as u32) * 4)) as f64)) { 10 } else { 5 };
    }
    12 => {
    mid = ((((left as i32) + (right as i32)) as i32) >> ((1) as u32));
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0086b270_m_QuickSort_0(env: &mut Env, this_: u32, left: i32, right: i32) -> () {
    let mut iLeft: i32 = 0;
    let mut i: i32 = 0;
    let mut pivot: f32 = 0.0;
    let mut item: u32 = 0;
    let mut fTempDepth: f32 = 0.0;
    let mut __pc: u32 = 22;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 0;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if ((i as i32) == (right as i32)) { 1 } else { 3 };
    }
    5 => {
    __pc = 6;
    }
    6 => {
    __pc = if true { 18 } else { 4 };
    }
    7 => {
    let __t1 = fTempDepth;
    env.set_fix::<f32>((env.fix::<u32>(this_ + 40) + ((i as u32) * 4)), __t1);
    __pc = 5;
    }
    8 => {
    let __t2 = env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((i as u32) * 4));
    env.set_fix::<f32>((env.fix::<u32>(this_ + 40) + ((iLeft as u32) * 4)), __t2);
    __pc = 7;
    }
    9 => {
    fTempDepth = env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((iLeft as u32) * 4));
    __pc = 8;
    }
    10 => {
    let __t3 = item;
    env.set_fix::<u32>((env.fix::<u32>(this_ + 36) + ((i as u32) * 4)), __t3);
    __pc = 9;
    }
    11 => {
    let __t4 = env.fix::<u32>(env.fix::<u32>(this_ + 36) + ((i as u32) * 4));
    env.set_fix::<u32>((env.fix::<u32>(this_ + 36) + ((iLeft as u32) * 4)), __t4);
    __pc = 10;
    }
    12 => {
    item = env.fix::<u32>(env.fix::<u32>(this_ + 36) + ((iLeft as u32) * 4));
    __pc = 11;
    }
    13 => {
    __pc = 4;
    }
    14 => {
    __pc = if ((iLeft as i32) >= (i as i32)) { 13 } else { 12 };
    }
    15 => {
    __pc = if ((env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((iLeft as u32) * 4)) as f64) < (pivot as f64)) { 16 } else { 14 };
    }
    16 => {
    iLeft = ((iLeft) + 1);
    __pc = 15;
    }
    17 => {
    __pc = if ((env.fix::<f32>(env.fix::<u32>(this_ + 40) + ((i as u32) * 4)) as f64) > (pivot as f64)) { 18 } else { 16 };
    }
    18 => {
    i = ((i) - 1);
    __pc = 17;
    }
    19 => {
    pivot = g0086b270_m_GetPivotValue_1(env, this_, left, right);
    __pc = 6;
    }
    20 => {
    i = ((right as i32) + (1 as i32));
    __pc = 19;
    }
    21 => {
    iLeft = ((left as i32) - (1 as i32));
    __pc = 20;
    }
    22 => {
    __pc = if ((right as i32) > (left as i32)) { 21 } else { 0 };
    }
    _ => { break; }
    }
    }
}
