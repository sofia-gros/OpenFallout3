pub fn g00475970_fn_0(env: &mut Env, vec: u32) -> f32 {
    let mut angle: f32 = 0.0;
    let mut __pc: u32 = 9;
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
    let __t1 = (((angle as f64) + (3.1415927410125732f64 as f64)) as f32);
    angle = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(vec + ((1 as u32) * 4)) as f64) < (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = ((env.x87_div((env.fix::<f32>(vec + ((0 as u32) * 4)) as f64), (env.fix::<f32>(vec + ((1 as u32) * 4)) as f64))).atan() as f32);
    angle = __t2;
    __pc = 3;
    }
    5 => {
    let __t3 = 1.5707964f32;
    angle = __t3;
    __pc = 1;
    }
    6 => {
    let __t4 = 4.712389f32;
    angle = __t4;
    __pc = 1;
    }
    7 => {
    __pc = if ((env.fix::<f32>(vec + ((0 as u32) * 4)) as f64) > (0.0f32 as f64)) { 5 } else { 6 };
    }
    8 => {
    __pc = if ((env.fix::<f32>(vec + ((1 as u32) * 4)) as f64) != (0.0f32 as f64)) { 4 } else { 7 };
    }
    9 => {
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
