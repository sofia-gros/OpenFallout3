pub fn g00476720_m_SquaredLength_1(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(this_ + 8) as f64))) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00476720_fn_0(env: &mut Env, vector: u32, mut radius: f32) -> i32 {
    let mut length: f32 = 0.0;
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
    __pc = if ((length as f64) > (radius as f64)) { 2 } else { 1 };
    }
    4 => {
    return (-1);
    __pc = 3;
    }
    5 => {
    __pc = if ((length as f64) < (radius as f64)) { 4 } else { 3 };
    }
    6 => {
    let __t1 = (env.x87_mul((radius as f64), (radius as f64)) as f32);
    radius = __t1;
    __pc = 5;
    }
    7 => {
    length = g00476720_m_SquaredLength_1(env, vector);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
