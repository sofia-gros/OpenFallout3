pub fn g00477f60_m_SquaredLength_2(env: &mut Env, this_: u32) -> f32 {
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

pub fn g00477f60_fn_1(env: &mut Env, vector: u32, mut radius: f32) -> i32 {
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
    length = g00477f60_m_SquaredLength_2(env, vector);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00477f60_fn_0(env: &mut Env, a: u32, b: u32, r: f32) -> i32 {
    let d: u32 = env.alloc(12);
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00477f60_fn_1(env, (d as u32), r);
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t3);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
