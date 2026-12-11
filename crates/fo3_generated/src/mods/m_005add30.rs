pub fn g005add30_fn_0(env: &mut Env, aiCondition: i32, afVal1: f32, afVal2: f32) -> bool {
    let mut __pc: u32 = 20;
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
    __pc = 1;
    }
    3 => {
    return false;
    __pc = 2;
    }
    4 => {
    __pc = if ((afVal1 as f64) > (afVal2 as f64)) { 3 } else { 2 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if ((afVal1 as f64) >= (afVal2 as f64)) { 6 } else { 5 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    return false;
    __pc = 8;
    }
    10 => {
    __pc = if ((afVal1 as f64) < (afVal2 as f64)) { 9 } else { 8 };
    }
    11 => {
    __pc = 1;
    }
    12 => {
    return false;
    __pc = 11;
    }
    13 => {
    __pc = if ((afVal1 as f64) <= (afVal2 as f64)) { 12 } else { 11 };
    }
    14 => {
    __pc = 1;
    }
    15 => {
    return false;
    __pc = 14;
    }
    16 => {
    __pc = if ((afVal1 as f64) == (afVal2 as f64)) { 15 } else { 14 };
    }
    17 => {
    __pc = 1;
    }
    18 => {
    return false;
    __pc = 17;
    }
    19 => {
    __pc = if ((afVal1 as f64) != (afVal2 as f64)) { 18 } else { 17 };
    }
    20 => {
    let __sw: i64 = ((aiCondition as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 19 } else if __sw == ((1 as i64) as i64) { 16 } else if __sw == ((2 as i64) as i64) { 13 } else if __sw == ((3 as i64) as i64) { 10 } else if __sw == ((4 as i64) as i64) { 7 } else if __sw == ((5 as i64) as i64) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
