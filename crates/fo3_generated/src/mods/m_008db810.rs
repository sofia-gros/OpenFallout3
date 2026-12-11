pub fn g008db810_fn_3(env: &mut Env, _X: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g008db810_fn_1(env, ((_X as f64) as f32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g008db810_fn_2(env: &mut Env, _X: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g008db810_fn_3(env, _X);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g008db810_fn_6(env: &mut Env, _X: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g008db810_fn_4(env, ((_X as f64) as f32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g008db810_fn_5(env: &mut Env, _X: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g008db810_fn_6(env, _X);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g008db810_fn_4(env: &mut Env, r: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g008db810_fn_5(env, r);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g008db810_fn_1(env: &mut Env, mut r: f32) -> f32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g008db810_fn_2(env, r);
    __pc = 0;
    }
    2 => {
    return r;
    __pc = 1;
    }
    3 => {
    let __t1 = (if ((r as f64) > env.r24((0) as f64)) { (0 as f32) } else { 3.14159265358979f32 });
    r = __t1;
    __pc = 2;
    }
    4 => {
    __pc = if ((g008db810_fn_4(env, r) as f64) >= (1.0f32 as f64)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g008db810_m_GetAngle_0(env: &mut Env, this_: u32) -> f32 {
    let mut angle: f32 = 0.0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return angle;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_mul((angle as f64), (2.0f32 as f64)) as f32);
    angle = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = g008db810_fn_1(env, angle);
    angle = __t2;
    __pc = 2;
    }
    4 => {
    angle = g008db810_fn_4(env, env.fix::<f32>((this_ + 0) + ((3 as u32) * 4)));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
