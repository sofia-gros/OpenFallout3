pub fn g0086b170_m_GetPivotValue_0(env: &mut Env, this_: u32, left: i32, right: i32) -> f32 {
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
