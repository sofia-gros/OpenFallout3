pub fn g004759f0_fn_0(env: &mut Env, from: f32, to: f32, out: u32) -> f32 {
    let mut d: f32 = 0.0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return d;
    __pc = 0;
    }
    2 => {
    return (((env.g::<f64>(73) as f64) - (d as f64)) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = env.g::<f32>(74);
    env.set_fix::<f32>(out, __t1);
    __pc = 2;
    }
    4 => {
    __pc = if ((d as f64) > (env.g::<f64>(72) as f64)) { 3 } else { 1 };
    }
    5 => {
    return (((d as f64) + (env.g::<f64>(73) as f64)) as f32);
    __pc = 4;
    }
    6 => {
    return d;
    __pc = 5;
    }
    7 => {
    let __t2 = env.g::<f32>(74);
    env.set_fix::<f32>(out, __t2);
    __pc = 6;
    }
    8 => {
    __pc = if ((d as f64) > (env.g::<f64>(71) as f64)) { 7 } else { 5 };
    }
    9 => {
    __pc = if ((d as f64) < (0.0f32 as f64)) { 8 } else { 4 };
    }
    10 => {
    let __t3 = 1.0f32;
    env.set_fix::<f32>(out, __t3);
    __pc = 9;
    }
    11 => {
    __pc = if ((d as f64) != (0.0f32 as f64)) { 10 } else { 1 };
    }
    12 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(out, __t4);
    __pc = 11;
    }
    13 => {
    d = (env.x87_sub((to as f64), (from as f64)) as f32);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
