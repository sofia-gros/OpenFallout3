pub fn g004d3850_fn_1(env: &mut Env, firstX: f32, firstY: f32, secondX: f32, secondY: f32) -> f32 {
    let mut deltaX: f32 = 0.0;
    let mut deltaY: f32 = 0.0;
    let mut squared: f32 = 0.0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((squared as f64)).sqrt() as f32);
    __pc = 0;
    }
    2 => {
    squared = (env.x87_add((deltaX as f64), (deltaY as f64)) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = (env.x87_mul((deltaY as f64), (deltaY as f64)) as f32);
    deltaY = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = (env.x87_mul((deltaX as f64), (deltaX as f64)) as f32);
    deltaX = __t2;
    __pc = 3;
    }
    5 => {
    deltaY = (env.x87_sub((firstY as f64), (secondY as f64)) as f32);
    __pc = 4;
    }
    6 => {
    deltaX = (env.x87_sub((firstX as f64), (secondX as f64)) as f32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g004d3850_m_Y_2(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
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
    return env.fix::<i32>(env.fix::<u32>(this_ + 68) + 4);
    __pc = 1;
    }
    3 => {
    __pc = if ((!(((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0)) && (env.fix::<u32>(this_ + 68) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004d3850_m_X_3(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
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
    return env.fix::<i32>(env.fix::<u32>(this_ + 68) + 0);
    __pc = 1;
    }
    3 => {
    __pc = if ((!(((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0)) && (env.fix::<u32>(this_ + 68) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004d3850_m_FUN_004d3850_0(env: &mut Env, this_: u32, p: u32) -> f32 {
    let mut ix: i32 = 0;
    let mut iy: i32 = 0;
    let mut x: f32 = 0.0;
    let mut maxx: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut maxy: f32 = 0.0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0.0f32;
    __pc = 0;
    }
    2 => {
    return (env.x87_sub((y as f64), (env.fix::<f32>(p + 4) as f64)) as f32);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(p + 4) as f64) < (y as f64)) { 2 } else { 1 };
    }
    4 => {
    return (env.x87_sub((env.fix::<f32>(p + 4) as f64), (maxy as f64)) as f32);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<f32>(p + 4) as f64) > (maxy as f64)) { 4 } else { 3 };
    }
    6 => {
    return (env.x87_sub((x as f64), (env.fix::<f32>(p + 0) as f64)) as f32);
    __pc = 5;
    }
    7 => {
    return g004d3850_fn_1(env, env.fix::<f32>(p + 0), env.fix::<f32>(p + 4), maxx, y);
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<f32>(p + 4) as f64) < (y as f64)) { 7 } else { 6 };
    }
    9 => {
    return g004d3850_fn_1(env, env.fix::<f32>(p + 0), env.fix::<f32>(p + 4), maxx, maxy);
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<f32>(p + 4) as f64) > (maxy as f64)) { 9 } else { 8 };
    }
    11 => {
    __pc = if ((env.fix::<f32>(p + 0) as f64) > (maxx as f64)) { 10 } else { 5 };
    }
    12 => {
    return (env.x87_sub((x as f64), (env.fix::<f32>(p + 0) as f64)) as f32);
    __pc = 11;
    }
    13 => {
    return g004d3850_fn_1(env, env.fix::<f32>(p + 0), env.fix::<f32>(p + 4), x, y);
    __pc = 12;
    }
    14 => {
    __pc = if ((env.fix::<f32>(p + 4) as f64) < (y as f64)) { 13 } else { 12 };
    }
    15 => {
    return g004d3850_fn_1(env, env.fix::<f32>(p + 0), env.fix::<f32>(p + 4), x, maxy);
    __pc = 14;
    }
    16 => {
    __pc = if ((env.fix::<f32>(p + 4) as f64) > (maxy as f64)) { 15 } else { 14 };
    }
    17 => {
    __pc = if ((env.fix::<f32>(p + 0) as f64) < (x as f64)) { 16 } else { 11 };
    }
    18 => {
    maxy = (((y as f64) + (env.g::<f64>(100) as f64)) as f32);
    __pc = 17;
    }
    19 => {
    y = (((iy as i32) << ((12) as u32)) as f32);
    __pc = 18;
    }
    20 => {
    maxx = (((x as f64) + (env.g::<f64>(100) as f64)) as f32);
    __pc = 19;
    }
    21 => {
    x = (((ix as i32) << ((12) as u32)) as f32);
    __pc = 20;
    }
    22 => {
    iy = g004d3850_m_Y_2(env, this_);
    __pc = 21;
    }
    23 => {
    ix = g004d3850_m_X_3(env, this_);
    __pc = 22;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
