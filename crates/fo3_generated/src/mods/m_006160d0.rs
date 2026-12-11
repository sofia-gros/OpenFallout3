pub fn g006160d0_m_FUN_006160d0_0(env: &mut Env, this_: u32, point: u32) -> bool {
    let mut radius: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut x: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((x as f64) > (radius as f64)) { 2 } else { 1 };
    }
    4 => {
    x = ((env.x87_sub((env.fix::<f32>(point + 0) as f64), (env.fix::<f32>((this_ + 52) + 0) as f64)) as f32)).abs();
    __pc = 3;
    }
    5 => {
    return false;
    __pc = 4;
    }
    6 => {
    __pc = if ((y as f64) > (radius as f64)) { 5 } else { 4 };
    }
    7 => {
    y = ((env.x87_sub((env.fix::<f32>(point + 4) as f64), (env.fix::<f32>((this_ + 52) + 4) as f64)) as f32)).abs();
    __pc = 6;
    }
    8 => {
    radius = ((((env.fix::<u32>(this_ + 4) as f32) as f64) * (env.g::<f64>(90) as f64)) as f32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}
