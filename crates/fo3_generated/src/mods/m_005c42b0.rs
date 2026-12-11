pub fn g005c42b0_m_Quadrant_1(env: &mut Env, this_: u32) -> i32 {
    let mut result: i32 = 0;
    let mut __pc: u32 = 6;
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
    let __t1 = ((result as i32) ^ (1 as i32));
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(this_ + 0) as f64) < (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = 3;
    result = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<f32>(this_ + 4) as f64) < (0.0f32 as f64)) { 4 } else { 3 };
    }
    6 => {
    result = 0;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005c42b0_m_FUN_005c42b0_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut own: i32 = 0;
    let mut theirs: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<f32>(this_ + 4) as f64) >= (env.fix::<f32>(other + 4) as f64));
    __pc = 0;
    }
    2 => {
    return ((env.fix::<f32>(this_ + 4) as f64) <= (env.fix::<f32>(other + 4) as f64));
    __pc = 1;
    }
    3 => {
    __pc = if (((own as i32) == (0 as i32)) || ((own as i32) == (3 as i32))) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if ((own as i32) > (theirs as i32)) { 4 } else { 3 };
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if ((own as i32) < (theirs as i32)) { 6 } else { 5 };
    }
    8 => {
    theirs = g005c42b0_m_Quadrant_1(env, other);
    __pc = 7;
    }
    9 => {
    own = g005c42b0_m_Quadrant_1(env, this_);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return false;
}
