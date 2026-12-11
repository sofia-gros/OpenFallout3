pub fn g00bbd3c0_m_FUN_00bbd320_1(env: &mut Env, this_: u32) -> f32 {
    let mut sum: f32 = 0.0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (sum).sqrt();
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 20) as i32)) { 4 } else { 1 };
    }
    4 => {
    let __t1 = (env.x87_add((sum as f64), env.x87_mul((env.fix::<f32>((this_ + 0) + ((i as u32) * 4)) as f64), (env.fix::<f32>((this_ + 0) + ((i as u32) * 4)) as f64))) as f32);
    sum = __t1;
    __pc = 2;
    }
    5 => {
    i = 0;
    __pc = 3;
    }
    6 => {
    sum = 0.0f32;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00bbd3c0_m_FUN_00bbd3c0_0(env: &mut Env, this_: u32) -> () {
    let mut divisor: f32 = 0.0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 20) as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (env.x87_div((env.fix::<f32>((this_ + 0) + ((i as u32) * 4)) as f64), (divisor as f64)) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    5 => {
    __pc = if ((divisor as f64) != (0.0f64 as f64)) { 4 } else { 0 };
    }
    6 => {
    divisor = g00bbd3c0_m_FUN_00bbd320_1(env, this_);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
