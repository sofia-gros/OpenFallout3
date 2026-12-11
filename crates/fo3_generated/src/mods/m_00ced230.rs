pub fn g00ced230_fn_1(env: &mut Env, x: f32, y: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((x as f64) < (y as f64)) { y } else { x });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00ced230_fn_2(env: &mut Env, x: f32, y: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((x as f64) > (y as f64)) { x } else { y });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00ced230_fn_0(env: &mut Env, afDivisor: f32, pData: u32) -> () {
    let mut a: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = g00ced230_fn_1(env, a, env.fix::<f32>(pData + 120));
    env.set_fix::<f32>(pData + 120, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = g00ced230_fn_1(env, a, env.fix::<f32>(pData + 100));
    env.set_fix::<f32>(pData + 100, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = g00ced230_fn_2(env, env.fix::<f32>(pData + 80), a);
    env.set_fix::<f32>(pData + 80, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_div((a as f64), (afDivisor as f64)) as f32);
    a = __t4;
    __pc = 3;
    }
    5 => {
    let __t5 = g00ced230_fn_2(env, a, env.fix::<f32>(pData + 120));
    a = __t5;
    __pc = 4;
    }
    6 => {
    let __t6 = g00ced230_fn_2(env, a, env.fix::<f32>(pData + 100));
    a = __t6;
    __pc = 5;
    }
    7 => {
    a = env.fix::<f32>(pData + 80);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
