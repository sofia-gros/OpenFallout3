pub fn g00a287c0_m_ValidateBounds_0(env: &mut Env, this_: u32, pbValid: u32) -> u32 {
    let pair: u32 = env.alloc(8);
    let mut axis: i32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 3;
    }
    2 => {
    return pbValid;
    __pc = 0;
    }
    3 => {
    let __t1 = (0 as i8);
    env.set_fix::<i8>(pbValid, __t1);
    __pc = 2;
    }
    4 => {
    return pbValid;
    __pc = 1;
    }
    5 => {
    let __t2 = (1 as i8);
    env.set_fix::<i8>(pbValid, __t2);
    __pc = 4;
    }
    6 => {
    axis = ((axis) + 1);
    __pc = 7;
    }
    7 => {
    __pc = if ((axis as i32) < (3 as i32)) { 13 } else { 5 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if (((((env.fix::<u32>(((pair + 4) as u32)) as u32) & (2139095040 as u32)) as u32) == (2139095040 as u32)) || ((env.fix::<f32>((this_ + 0) + ((axis as u32) * 4)) as f64) > (env.fix::<f32>((this_ + 16) + ((axis as u32) * 4)) as f64))) { 8 } else { 6 };
    }
    10 => {
    let __t3 = env.fix::<f32>((this_ + 16) + ((axis as u32) * 4));
    env.set_fix::<f32>(pair + 4, __t3);
    __pc = 9;
    }
    11 => {
    __pc = 1;
    }
    12 => {
    __pc = if ((((env.fix::<u32>(((pair + 0) as u32)) as u32) & (2139095040 as u32)) as u32) == (2139095040 as u32)) { 11 } else { 10 };
    }
    13 => {
    let __t4 = env.fix::<f32>((this_ + 0) + ((axis as u32) * 4));
    env.set_fix::<f32>(pair + 0, __t4);
    __pc = 12;
    }
    14 => {
    axis = 0;
    __pc = 7;
    }
    15 => {
    __pc = 14;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
