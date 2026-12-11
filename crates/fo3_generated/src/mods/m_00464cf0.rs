pub fn g00464cf0_m_FUN_00464cf0_0(env: &mut Env, this_: u32, p: u32) -> i32 {
    let mut d: f32 = 0.0;
    let mut __pc: u32 = 6;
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
    __pc = if ((d as f64) > (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    return 2;
    __pc = 3;
    }
    5 => {
    __pc = if ((d as f64) < (0.0f32 as f64)) { 4 } else { 3 };
    }
    6 => {
    d = (env.x87_sub(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 0) + 0) as f64), (env.fix::<f32>(p + 0) as f64)), env.x87_mul((env.fix::<f32>((this_ + 0) + 4) as f64), (env.fix::<f32>(p + 4) as f64))), env.x87_mul((env.fix::<f32>((this_ + 0) + 8) as f64), (env.fix::<f32>(p + 8) as f64))), (env.fix::<f32>(this_ + 12) as f64)) as f32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
