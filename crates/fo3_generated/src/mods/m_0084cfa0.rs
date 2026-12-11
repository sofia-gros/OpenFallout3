pub fn g0084cfa0_fn_0(env: &mut Env, pA: u32, pB: u32) -> i32 {
    let mut a: f32 = 0.0;
    let mut b: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((a as f64) < (b as f64)) { 2 } else { 1 };
    }
    4 => {
    return (-1);
    __pc = 3;
    }
    5 => {
    __pc = if ((a as f64) > (b as f64)) { 4 } else { 3 };
    }
    6 => {
    b = env.fix::<f32>(pB + 4);
    __pc = 5;
    }
    7 => {
    a = env.fix::<f32>(pA + 4);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
