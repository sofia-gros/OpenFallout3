pub fn g005b86c0_fn_1(env: &mut Env, value: i32, limit: i32) -> i32 {
    let mut r: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = limit;
    r = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    r = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((value as i32) < (0 as i32)) { 3 } else { 1 };
    }
    5 => {
    __pc = if ((value as i32) > (limit as i32)) { 2 } else { 4 };
    }
    6 => {
    r = value;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005b86c0_m_FUN_005b86c0_0(env: &mut Env, this_: u32, point: u32, outY: u32, outX: u32) -> () {
    let mut y: f32 = 0.0;
    let mut x: f32 = 0.0;
    let mut ix: i32 = 0;
    let mut iy: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = g005b86c0_fn_1(env, iy, (((env.fix::<u32>(this_ + 0) as u32) - (1 as u32)) as i32));
    env.set_fix::<i32>(outY, __t1);
    __pc = 0;
    }
    2 => {
    iy = (env.x87_to_i64(((((y as f64)).floor() as f32) as f64)) as i32);
    __pc = 1;
    }
    3 => {
    let __t2 = g005b86c0_fn_1(env, ix, (((env.fix::<u32>(this_ + 0) as u32) - (1 as u32)) as i32));
    env.set_fix::<i32>(outX, __t2);
    __pc = 2;
    }
    4 => {
    ix = (env.x87_to_i64(((((x as f64)).floor() as f32) as f64)) as i32);
    __pc = 3;
    }
    5 => {
    let __t3 = (env.x87_div((x as f64), (env.fix::<f32>(this_ + 4) as f64)) as f32);
    x = __t3;
    __pc = 4;
    }
    6 => {
    x = (env.x87_sub((env.fix::<f32>(point + 0) as f64), (env.fix::<f32>(this_ + 12) as f64)) as f32);
    __pc = 5;
    }
    7 => {
    let __t4 = (env.x87_div((y as f64), (env.fix::<f32>(this_ + 8) as f64)) as f32);
    y = __t4;
    __pc = 6;
    }
    8 => {
    y = (env.x87_sub((env.fix::<f32>(point + 4) as f64), (env.fix::<f32>(this_ + 16) as f64)) as f32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
