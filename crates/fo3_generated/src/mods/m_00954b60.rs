pub fn g00954b60_fn_0(env: &mut Env) -> f32 {
    let mut value: u32 = 0;
    let mut result: f32 = 0.0;
    let mut __pc: u32 = 4;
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
    result = ((((value as f32) as f64) * (env.g::<f64>(113) as f64)) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = value;
    env.set_g::<u32>(112, __t1);
    __pc = 2;
    }
    4 => {
    value = ((((12345 as u32) - (((env.g::<u32>(112) as u32) * (1043968403 as u32 as u32)) as u32)) as u32) & (7 as u32 as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
