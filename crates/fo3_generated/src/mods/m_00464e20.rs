pub fn g00464e20_fn_0(env: &mut Env, a: u32, b: u32) -> i32 {
    let mut __pc: u32 = 5;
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
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(b + 4) as f64) > (env.fix::<f32>(a + 4) as f64)) { 2 } else { 1 };
    }
    4 => {
    return 1;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<f32>(a + 4) as f64) > (env.fix::<f32>(b + 4) as f64)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}
