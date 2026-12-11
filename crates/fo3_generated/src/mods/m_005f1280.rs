pub fn g005f1280_fn_0(env: &mut Env, minA: u32, maxA: u32, minB: u32, maxB: u32) -> bool {
    let mut __pc: u32 = 13;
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
    __pc = if ((env.fix::<f32>(maxB + 8) as f64) <= (env.fix::<f32>(minA + 8) as f64)) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<f32>(minB + 8) as f64) >= (env.fix::<f32>(maxA + 8) as f64)) { 4 } else { 3 };
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<f32>(maxB + 4) as f64) <= (env.fix::<f32>(minA + 4) as f64)) { 6 } else { 5 };
    }
    8 => {
    return false;
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<f32>(minB + 4) as f64) >= (env.fix::<f32>(maxA + 4) as f64)) { 8 } else { 7 };
    }
    10 => {
    return false;
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<f32>(maxB + 0) as f64) <= (env.fix::<f32>(minA + 0) as f64)) { 10 } else { 9 };
    }
    12 => {
    return false;
    __pc = 11;
    }
    13 => {
    __pc = if ((env.fix::<f32>(minB + 0) as f64) >= (env.fix::<f32>(maxA + 0) as f64)) { 12 } else { 11 };
    }
    _ => { break; }
    }
    }
    return false;
}
