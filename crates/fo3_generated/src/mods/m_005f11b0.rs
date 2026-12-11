pub fn g005f11b0_fn_0(env: &mut Env, first: u32, second: u32) -> i32 {
    let mut firstInRange: bool = false;
    let mut rightInRange: bool = false;
    let mut other: u32 = 0;
    let mut a: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 0;
    }
    3 => {
    return (-1);
    __pc = 0;
    }
    4 => {
    return 1;
    __pc = 0;
    }
    5 => {
    return 0;
    __pc = 0;
    }
    6 => {
    __pc = if ((env.fix::<f32>(a + 24) as f64) > (env.fix::<f32>(other + 24) as f64)) { 4 } else { 5 };
    }
    7 => {
    __pc = if ((env.fix::<f32>(a + 24) as f64) < (env.fix::<f32>(other + 24) as f64)) { 3 } else { 6 };
    }
    8 => {
    __pc = if ((!firstInRange) && rightInRange) { 2 } else { 7 };
    }
    9 => {
    __pc = if (firstInRange && (!rightInRange)) { 1 } else { 8 };
    }
    10 => {
    let __t1 = (((env.fix::<f32>(other + 28) as f64) > ((-64.0f64) as f64)) && ((env.fix::<f32>(other + 28) as f64) < (180.0f64 as f64)));
    rightInRange = __t1;
    __pc = 9;
    }
    11 => {
    let __t2 = (((env.fix::<f32>(a + 28) as f64) > ((-64.0f64) as f64)) && ((env.fix::<f32>(a + 28) as f64) < (180.0f64 as f64)));
    firstInRange = __t2;
    __pc = 10;
    }
    12 => {
    let __t3 = second;
    other = __t3;
    __pc = 11;
    }
    13 => {
    let __t4 = first;
    a = __t4;
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    17 => {
    __pc = 16;
    }
    _ => { break; }
    }
    }
    return 0;
}
