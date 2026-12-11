pub fn g00c4dcf0_m_GetPointSide_0(env: &mut Env, this_: u32, afX1: f32, afY1: f32, afUnused1: f32, afX2: f32, afY2: f32, afUnused2: f32, afX3: f32, afY3: f32, afUnused3: f32) -> i32 {
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1;
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 0;
    }
    3 => {
    return 0;
    __pc = 0;
    }
    4 => {
    __pc = if ((r as f64) > (0.0f64 as f64)) { 2 } else { 3 };
    }
    5 => {
    __pc = if ((r as f64) < (0.0f64 as f64)) { 1 } else { 4 };
    }
    6 => {
    r = (env.x87_sub(env.x87_mul(env.x87_sub((afX1 as f64), (afX2 as f64)), env.x87_sub((afY3 as f64), (afY1 as f64))), env.x87_mul(env.x87_sub((afY1 as f64), (afY2 as f64)), env.x87_sub((afX3 as f64), (afX1 as f64)))) as f32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
